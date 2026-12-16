#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod config;
mod desktop;
mod glass;
mod optics;
#[cfg(test)]
mod optics_check;
mod overflow;
mod paint;
mod services;
mod shell;
mod ui;
mod window;

use crate::{
    config::*,
    desktop::*,
    glass::Engine,
    paint::{wide, Image},
    services::*,
    shell::*,
    ui::*,
    window::*,
};
use std::{
    mem::*,
    ptr::*,
    sync::mpsc::{Receiver, Sender},
    time::{Duration, Instant},
};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_SINGLETHREADED};
use windows_sys::Win32::{
    Foundation::*,
    System::{Power::SetSuspendState, Threading::*},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

struct Tray(NOTIFYICONDATAW);
impl Tray {
    unsafe fn new(h: HWND) -> Self {
        let mut d: NOTIFYICONDATAW = zeroed();
        d.cbSize = size_of_val(&d) as _;
        d.hWnd = h;
        d.uID = 1;
        d.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        d.uCallbackMessage = TRAY;
        d.hIcon = LoadImageW(
            null_mut(),
            wide(&old().join("Bloom.ico").to_string_lossy()).as_ptr(),
            IMAGE_ICON,
            32,
            32,
            LR_LOADFROMFILE,
        ) as _;
        if d.hIcon.is_null() {
            d.hIcon = CopyIcon(LoadIconW(
                windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
                101usize as _,
            ));
            if d.hIcon.is_null() {
                d.hIcon = CopyIcon(LoadIconW(null_mut(), IDI_APPLICATION));
            }
        }
        let tip = wide("Yozakura · Rust");
        d.szTip[..tip.len()].copy_from_slice(&tip);
        Shell_NotifyIconW(NIM_ADD, &d);
        Self(d)
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.0);
            DestroyIcon(self.0.hIcon);
        }
    }
}

struct Runtime {
    search: SearchBox,
    lease: Option<Lease>,
    _tray: Option<Tray>,
    _keys: Option<Keys>,
    wins: Vec<Window>,
    engine: Option<Engine>,
    attempted_gpu: bool,
    s: State,
    tx: Sender<(String, i32)>,
    rx: Receiver<Msg>,
    movie: Option<Movie>,
    extras: Option<Extras>,
    hover_until: Instant,
    island_tick: Instant,
    running: bool,
    original: bool,
    rect: RECT,
    notice_until: Instant,
    next_poll: Instant,
    next_weather: Instant,
    next_notes: Instant,
    drag: Option<(Hit, usize)>,
    moving: Option<(i32, i32)>,
    show_island: Instant,
}
const PANEL: usize = 0;
const BAR: usize = 1;
const WIDGET: usize = 2;
const ISLAND: usize = 3;
const HUD: usize = 4;
unsafe fn area() -> RECT {
    shell::task_monitor().rcWork
}
impl Runtime {
    unsafe fn new(preview: bool) -> Self {
        let wins = ["panel", "bar", "widget", "island", "hud"]
            .into_iter()
            .map(|name| Window::new(name, preview && name != "panel"))
            .collect::<Vec<_>>();
        let mut s = State::new(preview, (GetSystemMetrics(0), GetSystemMetrics(1)));
        let mut tray = None;
        let mut keys = None;
        let mut movie = None;
        if !preview {
            s.panel.clear();
            tray = Some(Tray::new(wins[BAR].h));
            keys = Some(Keys::new(
                wins[BAR].h,
                s.cfg.on("altSpace"),
                s.cfg.on("routes"),
            ));
            let file = wall_path(&s.cfg);
            if !file.is_empty() {
                movie = Movie::open(&file).ok();
            }
        }
        let (tx, rx) = services::work();
        let now = Instant::now();
        if !preview && !find("TopLevelWindowForOverflowXamlIsland").is_null() {
            let _ = tx.send(("tray-list".into(), 0));
        }
        let mut rt = Self {
            extras: (!preview).then(|| Extras::new()),
            hover_until: now,
            island_tick: now,
            search: SearchBox::new(wins[PANEL].h),
            lease: None,
            _tray: tray,
            _keys: keys,
            wins,
            engine: None,
            attempted_gpu: false,
            s,
            tx,
            rx,
            movie,
            running: true,
            original: false,
            rect: zeroed(),
            notice_until: now,
            next_poll: now,
            next_weather: now,
            next_notes: now,
            drag: None,
            moving: None,
            show_island: now,
        };
        rt.bar();
        rt
    }
    fn bar(&mut self) {
        unsafe {
            if self.s.preview {
                return;
            }
            if self.original || !self.s.cfg.on("custom") {
                self.wins[BAR].hide();
                self.lease = None;
                return;
            }
            if self.lease.is_none() {
                self.lease = Lease::take(self.wins[BAR].h)
            }
            if let Some(ref b) = self.lease {
                self.rect = b.rect(ui::bar_height(&self.s.cfg));
                self.s.screen.0 = self.rect.right - self.rect.left;
            } else {
                self.original = true;
                self.notify("Windows taskbar active");
            }
        }
    }
    fn request(&self, op: &str, v: i32) {
        let _ = self.tx.send((op.into(), v));
    }
    // Only ask Windows for logos visible in the classic notification list.
    fn request_note_icons(&mut self) {
        let s = &mut self.s;
        if s.panel != "notes" || glass("notes", &s.cfg) {
            return;
        }
        let rows = s.note_layout().1;
        let first = s
            .note_open
            .and_then(|id| s.notes.iter().position(|n| n.id == id))
            .unwrap_or(s.scroll);
        let visible = &s.notes[first.min(s.notes.len())..s.notes.len().min(first + rows)];
        if s.note_logos.len() > 16 {
            s.note_logos
                .retain(|key, _| visible.iter().any(|n| n.logo_key() == key));
        }
        for n in visible {
            if !s.note_logos.contains_key(n.logo_key()) {
                s.note_logos.insert(n.logo_key().to_string(), None);
                let _ = self.tx.send(("note-logo".into(), n.id as i32));
            }
        }
    }
    fn all(&mut self) {
        for win in &mut self.wins {
            win.dirty = true
        }
    }
    fn save(&mut self) {
        if self.s.original_colors.is_some() {
            self.all();
            return;
        }
        if self.s.cfg.save().is_err() {
            self.notify("Save failed")
        }
        self.all()
    }
    fn notify(&mut self, s: &str) {
        self.s.notice = self.s.cfg.tr(s).to_string();
        self.notice_until = Instant::now() + Duration::from_secs(3);
        self.wins[PANEL].dirty = true;
    }
    fn close(&mut self) {
        self.s.discard_palette();
        self.all();
        self.drag = None;
        self.s.text.clear();
        self.s.file = None;
        self.s.rows.clear();
        self.s.query.clear();
        self.search.reset(false);
        self.s.panel.clear();
        self.s.notes.clear();
        self.s.note_logos.clear();
        self.s.thumbs.clear();
        self.s.start_icons.clear();
        self.wins[PANEL].dismiss(&self.s);
        if self.s.preview {
            self.running = false
        }
    }
    fn go(&mut self, p: &str) {
        if self.s.original_colors.is_some() {
            self.s.discard_palette();
            self.all()
        }
        if matches!(p, "tray" | "app" | "speakers") {
            unsafe {
                let mut pt = zeroed();
                GetCursorPos(&mut pt);
                self.s.anchor = (pt.x, pt.y);
            }
        }
        if matches!(p, "Desktop" | "Wallpaper" | "Dynamic Island") {
            self.s.load_thumbs(p == "Wallpaper")
        }
        if self.s.panel.is_empty() {
            self.s.target = unsafe { GetForegroundWindow() } as isize;
        }
        self.s.notes.clear();
        self.s.keyboard_selection = false;
        self.s.panel = p.into();
        self.search.reset(self.s.is_launcher());
        self.s.selection = (0, 0);
        self.s.cursor = 0;
        self.s.query.clear();
        self.s.scroll = 0;
        self.s.tab = 0;
        self.s.notice.clear();
        self.s.rows.clear();
        self.wins[PANEL].dirty = true;
        self.wins[PANEL].hot = (-1, -1);
        if self.s.is_launcher() && self.wins[PANEL].visible {
            self.search.focus()
        }
        match p {
            "start" | "search" | "all" | "hidden" => {
                self.request("refresh", 0);
                self.s.load_icons();
            }
            "quick" => {
                self.request("radio", 0);
                self.request("light", -1);
            }
            "clip" => match clipboard() {
                Ok(items) => self.s.rows = items,
                Err(_) => self.notify("History unavailable"),
            },
            "notes" => {
                let bounds = unsafe { area() };
                self.s.note_height = (bounds.bottom - bounds.top - 28).clamp(380, 778);
                self.s.calendar = !glass("notes", &self.s.cfg) && self.s.note_height >= 560;
                self.s.month = 0;
                self.s.note_open = None;
                self.s.note_ready = None;
                self.s.note_confirm = false;
                self.s.minutes = self.s.cfg.n("focus", 25).clamp(1, 90);
                self.next_notes = Instant::now();
            }
            "wifi" | "bt" | "speakers" => {
                self.request(p, 0);
                if p != "speakers" {
                    self.request("radio", 0);
                }
            }
            "Colors" => {
                self.s.original_colors = Some(self.s.cfg.data.clone());
                self.s.group = 0;
                self.s.color = 0;
            }
            _ => {}
        }
    }
    fn panel(&mut self, p: &str) {
        if self.s.panel == p && !self.s.preview && p != "app" {
            self.close()
        } else {
            self.go(p);
            self.render();
            unsafe {
                if self.s.is_launcher() {
                    self.search.focus()
                } else {
                    if !self.wins[PANEL].offscreen {
                        SetForegroundWindow(self.wins[PANEL].h);
                    }
                    SetFocus(self.wins[PANEL].h);
                }
            }
        }
    }
    fn set_wall(&mut self, file: String) {
        if self.s.preview {
            self.notify("Desktop mode required");
            return;
        }
        let mut next = None;
        if !file.is_empty() {
            match unsafe { Movie::open(&file) } {
                Ok(m) => next = Some(m),
                Err(_) => {
                    self.notify("Video not found");
                    return;
                }
            }
        }
        self.movie = next;
        let current = if file.is_empty() { "-" } else { file.as_str() };
        let mut paths = vec![current.to_string()];
        paths.extend(
            self.s
                .wallpapers()
                .into_iter()
                .skip(2)
                .filter(|p| p != current)
                .take(4),
        );
        self.s.cfg.set("wallpaper", paths.join("\n"));
        self.s.load_thumbs(true);
        self.save()
    }
    fn update(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Gain(v) => {
                    self.s.gain = v;
                    self.wins[ISLAND].dirty = true;
                }
                Msg::Wave(v) => {
                    let l = self.s.wave;
                    let w = &mut self.s.wave;
                    for i in 0..27 {
                        w[i] = (l[i] + l[i + 1] * 2) / 3
                    }
                    w[27] = (l[27] + 2 * v) / 3;
                    if *w != l {
                        self.wins[WIDGET].dirty = true;
                    }
                }
                Msg::Alert(label, detail) => {
                    if !self.s.preview && self.s.focus.is_none() && !self.s.cfg.on("cinema") {
                        self.s.signal = format!("{}  {}", self.s.cfg.tr(&label), detail);
                        self.show_island = Instant::now() + Duration::from_secs(3);
                        self.wins[ISLAND].dirty = true;
                    }
                }
                Msg::Overflow(icons) => {
                    self.s.update_overflow(icons);
                    if self.s.panel == "overflow" {
                        self.wins[PANEL].dirty = true;
                    }
                }
                Msg::Apps(v) => {
                    if self.drag.as_ref().is_some_and(|(h, _)| {
                        matches!(h.action.split(':').next(), Some("app" | "menu" | "pin"))
                    }) {
                        self.drag = None;
                    }
                    self.s.update_catalog(v);
                    self.s.load_icons();
                    self.all();
                }
                Msg::Stats(r) => {
                    if self.s.live.song.app != r.song.app {
                        self.s.gain = None;
                        if self.s.expanded && r.song.app.to_lowercase().contains("spotifast") {
                            self.request("spot", -1);
                        }
                    }
                    if self.s.live.song.title != r.song.title || r.volume != self.s.live.volume {
                        self.show_island = Instant::now() + Duration::from_secs(4);
                    }
                    if r.volume != self.s.live.volume && self.s.live.volume > 0 {
                        self.s.signal = format!("{}  {}%", self.s.cfg.tr("Sound"), r.volume)
                    }
                    if self.s.live.song.title != r.song.title
                        || self.s.live.song.artist != r.song.artist
                    {
                        self.s.lyrics = lyric_file(&r.song)
                    }
                    self.s.wave.rotate_left(1);
                    self.s.wave[27] = r.peak;
                    self.s.live = r;
                    self.s.seek_value = None;
                    if let Some((hit, idx)) = self.drag.clone().filter(|(hit, _)| {
                        hit.action.starts_with("slide:")
                            && !hit.action.starts_with("slide:pref:")
                            && hit.action != "slide:brightness"
                    }) {
                        let (x, y) = self.wins[idx].hot;
                        if x >= 0 {
                            self.adjust(&hit, x, y, false)
                        }
                    }
                    for id in [BAR, ISLAND, HUD, WIDGET] {
                        self.wins[id].dirty = true
                    }
                    if !self.s.panel.is_empty() {
                        self.wins[PANEL].dirty = true
                    }
                }
                Msg::NoteLogo(id, bytes) => {
                    if self.s.panel == "notes" {
                        if let Some(n) = self.s.notes.iter().find(|n| n.id == id) {
                            if let Some(img) = paint::Image::thumbnail_bytes(&bytes, 40) {
                                self.s
                                    .note_logos
                                    .insert(n.logo_key().to_string(), Some(img));
                                self.wins[PANEL].dirty = true;
                            }
                        }
                    }
                }
                Msg::Notes(v) => {
                    if self.s.panel == "notes" && !self.s.note_confirm {
                        let s = &mut self.s;
                        let top = s.notes.get(s.scroll).map(|n| n.id);
                        s.note_ready = Some(v.is_some());
                        s.notes = v.unwrap_or_default();
                        if s.scroll > 0 {
                            if let Some(i) = s.notes.iter().position(|n| Some(n.id) == top) {
                                s.scroll = i;
                            }
                        }
                        if !s.notes.iter().any(|n| Some(n.id) == s.note_open) {
                            s.note_open = None
                        }
                        s.clamp_notes();
                        s.load_icons();
                        self.request_note_icons();
                        self.wins[PANEL].dirty = true;
                    }
                }
                Msg::Rows(k, v) => {
                    if k == self.s.panel {
                        self.s.rows = v;
                        self.wins[PANEL].dirty = true
                    }
                }
                Msg::Light(x) => {
                    self.s.light = x;
                    self.wins[PANEL].dirty = true
                }
                Msg::Radios(r) => {
                    self.s.radio = r;
                    self.wins[PANEL].dirty = true
                }
                Msg::Weather(place, v) => {
                    if self.s.cfg.s("locations").lines().next() == Some(place.as_str()) {
                        self.s.weather = v;
                        self.wins[WIDGET].dirty = true
                    }
                }
                Msg::Cities(query, rows) => {
                    if self.s.panel == "Locations" && self.s.query == query {
                        self.s.rows = rows;
                        self.wins[PANEL].dirty = true
                    }
                }
                Msg::Error(x) => self.notify(&x),
                Msg::Cover(b) => {
                    self.s.cover = if !b.is_empty() {
                        Image::album(&b)
                    } else {
                        None
                    };
                    self.s.cover_color = self.s.cover.as_ref().and_then(Image::accent);
                    self.all()
                }
            }
        }
        let now = Instant::now();
        if self.s.focus.is_some_and(|t| t <= now) {
            self.s.remain = 0;
            self.s.rest = !self.s.rest;
            self.s.focus = self.s.rest.then(|| {
                now + Duration::from_secs(60 * self.s.cfg.n("rest", 5).clamp(1, 30) as u64)
            });
            self.s.signal = self
                .s
                .cfg
                .tr(if self.s.rest {
                    "Focus complete  ·  Take a break"
                } else {
                    "Break complete"
                })
                .to_string();
            self.show_island = now + Duration::from_secs(4);
        }
        if !self.s.notice.is_empty() && now > self.notice_until {
            self.s.notice.clear();
            self.wins[PANEL].dirty = true
        }
        if self.s.panel == "notes"
            && !self.s.note_confirm
            && self.drag.is_none()
            && now >= self.next_notes
        {
            self.next_notes = now + Duration::from_secs(4);
            self.request("notes", 0);
        }
        if now >= self.next_weather {
            self.next_weather = now + Duration::from_secs(1200);
            if let Some(p) = self
                .s
                .cfg
                .s("locations")
                .lines()
                .next()
                .filter(|v| *v != "-")
            {
                if !self.s.preview {
                    self.request(&format!("forecast:{p}"), 0)
                }
            }
        }
        if now >= self.show_island && !self.s.signal.is_empty() {
            self.s.signal.clear();
            self.wins[ISLAND].dirty = true;
        }
        if self.s.preview {
            return;
        }
        if self.s.cfg.on("islandOn") {
            let mut point = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut point);
            }
            let w = &self.wins[ISLAND];
            let [x, y, a, b] = w.rect;
            let (offset, width, height) = if self.s.expanded {
                optics::island_bounds(a, b, self.s.island_motion.value)
            } else {
                (0, a, b)
            };
            if (point.y <= 7 && (point.x - unsafe { GetSystemMetrics(0) } / 2).abs() < 82)
                || (w.visible
                    && point.x >= x + offset
                    && point.x < x + offset + width
                    && point.y >= y
                    && point.y < y + height)
                || self.s.panel == "speakers"
            {
                self.hover_until = now + Duration::from_millis(330);
            }
            let expand = now < self.hover_until;
            let tick = now
                .saturating_duration_since(self.island_tick)
                .as_secs_f32();
            self.island_tick = now;
            let speed = self.s.cfg.n("anim", 100);
            let motion = &mut self.s.island_motion;
            motion.fade_on_fold =
                !expand && self.s.focus.is_none() && self.s.remain == 0 && now >= self.show_island;
            let previous = motion.value;
            motion.step(expand, tick, speed);
            let visible = expand || motion.value > 0.;
            if previous != motion.value {
                self.wins[ISLAND].light_moving = true;
            }
            if self.s.expanded != visible {
                if visible && self.s.live.song.app.to_lowercase().contains("spotifast") {
                    self.request("spot", -1);
                }
                self.s.expanded = visible;
                self.wins[ISLAND].dirty = true;
            }
        } else {
            self.island_tick = now;
            self.s.island_motion = Default::default();
            self.s.expanded = false;
        }
        if now >= self.next_poll {
            if let Some(extras) = &mut self.extras {
                unsafe {
                    extras.step(&self.s.cfg, self.movie.as_ref(), &self.s.weather);
                }
            }
            let c = &self.s.cfg;
            let active = c.on("islandOn")
                && c.on("notify")
                && !c.on("cinema")
                && !full()
                && self.s.focus.is_none();
            self.request(
                "flags",
                i32::from(active)
                    + 2 * i32::from(active && c.on("events"))
                    + 4 * i32::from(
                        c.on("visual")
                            && self.wins[WIDGET].visible
                            && !covered(self.wins[WIDGET].rect),
                    ),
            );
            self.next_poll = now + Duration::from_millis(850);
            if self.lease.as_mut().is_some_and(|b| !b.alive()) {
                self.original = true;
                self.bar();
                unsafe {
                    ShowWindowAsync(find("Shell_TrayWnd"), SW_SHOWNOACTIVATE);
                }
            }
            if self.lease.is_some() {
                let known = std::mem::take(&mut self.s.tasks);
                let mut fresh = unsafe { shell::windows() };
                fresh.sort_by_key(|t| {
                    known
                        .iter()
                        .position(|a| a.hwnd == t.hwnd && a.pid == t.pid)
                        .unwrap_or(usize::MAX)
                });
                if let Some(i) = self
                    .drag
                    .as_ref()
                    .and_then(|(hit, _)| hit.action.strip_prefix("win:")?.parse::<usize>().ok())
                {
                    let same = known
                        .get(i)
                        .zip(fresh.get(i))
                        .is_some_and(|(a, b)| a.hwnd == b.hwnd && a.pid == b.pid);
                    if !same {
                        self.drag = None;
                    }
                }
                self.s.tasks = fresh;
                self.s.load_icons();
                self.wins[BAR].dirty = true
            }
            if let Some(m) = &self.movie {
                m.tick(self.s.cfg.on("paused") || full())
            }
        }
        let fg = unsafe { GetForegroundWindow() } as isize;
        if self.s.fg != fg {
            if !self.s.preview && shell::snipping(fg as _) {
                optics::begin_shot();
            }
            self.s.fg = fg;
            self.wins[BAR].dirty = true;
        }
    }
    fn render(&mut self) {
        optics::tick_shot();
        // Live refraction uses the local reader. Only the fallback needs D3D.
        let fallback = self.s.cfg.on("glass")
            && optics::available()
            && (self.s.cfg.n("lens", 34) == 0
                || !optics::enabled()
                || self.wins.iter().any(|w| w.retry_lens.is_some()));
        if fallback && !self.attempted_gpu {
            self.attempted_gpu = true;
            self.engine = unsafe { Engine::new() }.ok();
        } else if !fallback && self.attempted_gpu {
            for win in &mut self.wins {
                win.pane = None;
            }
            self.engine = None;
            self.attempted_gpu = false;
        }
        let s = &self.s;
        let c = &s.cfg;
        let sw = unsafe { GetSystemMetrics(0) };
        let sh = s.screen.1;
        let fullscreen = !s.preview && full() && s.panel.is_empty();
        let game = c.n("profile", 0) == 3 || c.n("profile", 0) == 0 && c.on("gaming") && fullscreen;
        if !s.preview {
            if !fullscreen && self.lease.as_mut().is_some_and(Lease::can_show) {
                let r = self.rect;
                let (bw, bh) = dims("bar", s);
                let bx = if c.on("center") {
                    r.left + (r.right - r.left - bw) / 2
                } else if glass("bar", c) {
                    r.left + 10
                } else {
                    r.left
                };
                self.wins[BAR].render(s, self.engine.as_ref(), "bar", [bx, r.bottom - bh, bw, bh]);
            } else {
                self.wins[BAR].hide()
            }
            let quiet = c.on("cinema") || s.focus.is_some() && !s.rest || game;
            if !quiet && !c.on("hidden") {
                let z = c.n("zoom", 100).clamp(75, 135);
                let (w, h) = (360 * z / 100, 350 * z / 100);
                self.wins[WIDGET].render(
                    s,
                    None,
                    "widget",
                    [
                        c.n("x", (sw - w) / 2).clamp(0, (sw - w).max(0)),
                        c.n("y", 50).clamp(0, (sh - h).max(0)),
                        w,
                        h,
                    ],
                )
            } else {
                self.wins[WIDGET].hide()
            }
            if !c.on("cinema") && (c.on("manual") || game && c.on("overlay")) {
                let width = dims("hud", s).0;
                self.wins[HUD].render(
                    s,
                    self.engine.as_ref(),
                    "hud",
                    [sw - width - 18, 18, width, 36],
                )
            } else {
                self.wins[HUD].hide()
            }
            if c.on("islandOn")
                && !game
                && !c.on("cinema")
                && (s.expanded
                    || s.focus.is_some()
                    || s.remain > 0
                    || Instant::now() < self.show_island)
            {
                let (w, h) = dims("island", s);
                let w = w * c.n("iw", 100).clamp(90, 130) / 100;
                let h = h * c.n("ih", 100).clamp(90, 130) / 100;
                self.wins[ISLAND].render(s, self.engine.as_ref(), "island", [(sw - w) / 2, 8, w, h])
            } else {
                self.wins[ISLAND].hide()
            }
        }
        if !s.panel.is_empty() {
            let k = &s.panel;
            let (w, h) = dims(k, s);
            let r = unsafe { area() };
            let center_x = r.left + (r.right - r.left - w) / 2;
            let (x, y) = match key(k).1 {
                "controls" | "notes" if glass("bar", c) && self.wins[BAR].visible => {
                    let [left, _, width, _] = self.wins[BAR].rect;
                    (
                        (left + width - w).clamp(r.left, (r.right - w - 10).max(r.left)),
                        r.bottom - h - 12,
                    )
                }
                "controls" | "notes" => (r.right - w - 14, r.bottom - h - 12),
                "tray" if k == "overflow" => {
                    let offset = 64 + 85 * i32::from(c.on("clock")) + 68 * i32::from(c.on("quick"));
                    let center = if glass("bar", c) {
                        let bar = &self.wins[BAR];
                        bar.hits
                            .iter()
                            .find(|hit| hit.action == "overflow")
                            .map_or(r.right - offset, |hit| bar.rect[0] + hit.x + hit.w / 2)
                    } else {
                        r.right - offset
                    };
                    (
                        (center - w / 2).clamp(r.left, (r.right - w - 10).max(r.left)),
                        r.bottom - h - 10,
                    )
                }
                "tray" => (
                    s.anchor.0.min(r.right - w - 8).max(r.left),
                    s.anchor.1.min(r.bottom - h - 8).max(r.top),
                ),
                "launcher" => (center_x, r.bottom - h - 12),
                _ => (center_x, r.top + (r.bottom - r.top - h) / 2),
            };
            self.wins[PANEL].render(
                s,
                self.engine.as_ref(),
                k,
                [x.max(r.left), y.max(r.top), w, h],
            );
        } else {
            self.wins[PANEL].finish_dismiss(s);
        }
    }
    fn scroll(&mut self, d: i32) {
        let s = &mut self.s;
        let max = match s.panel.as_str() {
            "Colors" if s.tab == 1 => s.color_range().len().saturating_sub(8),
            "Colors" if s.tab == 0 => s.theme_count().saturating_sub(5),
            "wifi" | "bt" => s.rows.len().saturating_sub(5),
            "speakers" => s.rows.len().saturating_sub(8),
            "overflow" => s.overflow.len().saturating_sub(30),
            "start" if s.query.is_empty() => 0,
            "start" | "all" | "search" | "hidden" => s.results().len().saturating_sub(6),
            "mixer" => s.live.mixer.len().saturating_sub(4),
            "file" => s.text.len().saturating_sub(22),
            "clip" => s
                .rows
                .iter()
                .filter(|r| r.1.to_lowercase().contains(&s.query.to_lowercase()))
                .count()
                .saturating_sub(6),
            "notes" => {
                if s.note_confirm {
                    return;
                }
                s.note_open = None;
                s.notes.len().saturating_sub(s.note_layout().1)
            }
            _ => s.rows.len().saturating_sub(6),
        };
        s.scroll = (s.scroll as i32 + d).clamp(0, max as i32) as usize;
        s.load_icons();
        self.request_note_icons();
        self.wins[PANEL].dirty = true;
    }
    fn adjust(&mut self, h: &Hit, x: i32, y: i32, commit: bool) {
        let v = ((x - h.x) * 100 / (h.w - 1).max(1)).clamp(0, 100);
        let k = h.action.strip_prefix("slide:").unwrap_or(&h.action);
        match k {
            "wheel" | "brightness" => {
                let key = color_key(self.s.color);
                let prev = self.s.cfg.c(key);
                let max = (prev >> 16).max((prev >> 8) & 255).max(prev & 255).max(1);
                let color = if k == "wheel" {
                    wheel(x - h.x - 107, y - h.y - 107, max.max(60))
                } else {
                    let mut value = 0;
                    let prev = if prev == 0 { 0x010101 } else { prev };
                    for shift in [0, 8, 16] {
                        value |= (((prev >> shift) & 255) * v as u32 * 255 / (max * 100)) << shift
                    }
                    value
                };
                self.s.edit_color(Some(color));
                self.s.query.clear();
                if commit {
                    self.save()
                }
            }
            _ if k.starts_with("pref:") => {
                let p = k.split(':').collect::<Vec<_>>();
                let (min, max): (i32, i32) = (p[2].parse().unwrap(), p[3].parse().unwrap());
                let span = (h.w - 1).max(1);
                self.s.cfg.set(
                    p[1],
                    min + ((max - min) * (x - h.x).clamp(0, span) + span / 2) / span,
                );
                if commit {
                    if p[1] == "dockHeight" {
                        self.bar();
                    }
                    self.save()
                }
            }
            _ => {
                match k {
                    "spot" => self.s.gain = Some(v),
                    "volume" => self.s.live.volume = v,
                    "light" => self.s.light = v,
                    "seek" => self.s.seek_value = Some(v),
                    _ => {
                        for (name, val) in &mut self.s.live.mixer {
                            if k.strip_prefix("mix:") == Some(name.as_str())
                                || k == "mix:@music" && music(name)
                            {
                                *val = v
                            }
                        }
                    }
                }
                if commit {
                    if !self.s.preview {
                        self.request(k, v)
                    } else {
                        self.notify("Desktop mode required")
                    }
                }
            }
        }
        self.all()
    }
    fn preview_file(&mut self) {
        let Some(p) = (unsafe { explorer_selection() }) else {
            self.s.signal = self.s.cfg.tr("Select a file in Explorer first").to_string();
            self.show_island = Instant::now() + Duration::from_secs(3);
            return;
        };
        let path = std::path::Path::new(&p);
        if !path
            .metadata()
            .is_ok_and(|v| v.is_file() && v.len() <= 32 * 1024 * 1024)
        {
            return;
        }
        self.s.filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        self.s.text.clear();
        self.s.file = None;
        match path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
            .as_str()
        {
            "png" | "ico" | "jpg" | "jpeg" | "bmp" | "gif" => self.s.file = Image::file(&p),
            _ => {
                if let Ok(txt) = std::fs::read_to_string(path) {
                    self.s.text = txt
                        .lines()
                        .take(5000)
                        .map(|s| s.chars().take(260).collect())
                        .collect()
                }
            }
        }
        if self.s.text.is_empty() && self.s.file.is_none() {
            self.s
                .text
                .push(self.s.cfg.tr("Preview unavailable").into())
        }
        self.panel("file")
    }
    fn app_action(&mut self, cmd: &str) {
        let Some(a) = self.s.selected.clone() else {
            return;
        };
        let target = a.target();
        match cmd {
            "fav" | "dock" | "hide-app" => {
                let key = match cmd {
                    "fav" => "favorites",
                    "dock" => "bar-pins",
                    _ => "hidden-apps",
                };
                if key == "favorites"
                    && self.s.cfg.list(key).len() >= 12
                    && !self.s.cfg.list(key).contains(&a.path)
                {
                    self.notify("Unpin an app first");
                    return;
                }
                self.s.cfg.flip(key, &a.path);
                if self.s.bar_context && !self.s.apps.iter().any(|v| v.path == a.path) {
                    self.s.apps.push(App {
                        hwnd: 0,
                        pid: 0,
                        ..a
                    });
                }
                self.save();
                if self.s.bar_context {
                    self.close()
                } else {
                    self.go("start");
                }
                self.s.load_icons()
            }
            "move-left" | "move-right" => {
                let mut pins = self.s.cfg.list("bar-pins");
                if let Some(i) = pins.iter().position(|k| k == &a.path) {
                    let j = if cmd == "move-left" {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(pins.len() - 1)
                    };
                    pins.swap(i, j);
                    self.s.cfg.set("bar-pins", pins.join("\n"));
                    self.save();
                }
            }
            "reset-icon" => {
                let mut v = self.s.cfg.list("bar-icons");
                v.retain(|l| l.split('\t').next() != Some(&a.path));
                self.s.cfg.set("bar-icons", v.join("\n"));
                self.s.icons.remove(&a.path);
                self.s.load_icons();
                self.save();
            }
            "icon" => {
                if let Some(file) = pick(true) {
                    let mut v = self.s.cfg.list("bar-icons");
                    v.retain(|l| l.split('\t').next() != Some(&a.path));
                    v.push(format!("{}\t{}", a.path, file));
                    self.s.cfg.set("bar-icons", v.join("\n"));
                    self.s.icons.remove(&a.path);
                    self.s.load_icons();
                    self.save();
                }
            }
            _ if self.s.preview => self.notify("Desktop mode required"),
            "folder" => {
                if std::path::Path::new(&a.path).exists() {
                    launch("explorer.exe", "open", &format!("/select,\"{}\"", a.path));
                } else {
                    launch("shell:AppsFolder", "open", "");
                }
            }
            "uninstall" => {
                if confirm(&format!(
                    "{}{}?",
                    self.s.cfg.tr("Open Installed apps to find and uninstall "),
                    a.name
                )) {
                    launch("ms-settings:appsfeatures", "open", "");
                }
            }
            _ => {
                let verb = match cmd {
                    "admin" => "runas",
                    "props" => "properties",
                    _ => "open",
                };
                if launch(&target, verb, "") {
                    self.close()
                } else {
                    self.notify("Unavailable on this device")
                }
            }
        }
    }
    fn action(&mut self, id: &str, right: bool, from: usize) {
        let (cmd, arg) = id.split_once(':').unwrap_or((id, ""));
        let i = arg
            .split(':')
            .next()
            .unwrap_or("")
            .parse::<usize>()
            .unwrap_or(0);
        self.all();
        match cmd {
            "go" => {
                if from == PANEL {
                    self.go(arg)
                } else {
                    self.panel(arg)
                }
            }
            "overflow" if from == BAR && !self.s.preview => {
                self.request("tray-list", 0);
                self.panel("overflow");
            }
            "native-icons" => {
                self.close();
                self.request("overflow", 0);
            }
            "tray-item" if self.s.panel == "overflow" => {
                if let Some((name, _)) = self.s.overflow.get(i) {
                    let op = format!("tray-icon:{name}");
                    self.close();
                    self.request(&op, (i as i32 + 1) * if right { -1 } else { 1 });
                }
            }
            "close" => self.close(),
            "exit" => self.running = false,
            "left" => self.s.bar_page = self.s.bar_page.saturating_sub(1),
            "right" => {
                self.s.bar_page = (self.s.bar_page + 1)
                    .min(self.s.tasks.len() + self.s.cfg.list("bar-pins").len())
            }
            "native" => {
                self.original = !self.original;
                self.bar()
            }
            "win" => {
                if let Some(t) = self.s.tasks.get(i) {
                    if right {
                        self.s.selected = Some(self.s.window_app(t));
                        self.s.bar_context = true;
                        self.panel("app")
                    } else {
                        t.activate(false)
                    }
                }
            }
            "switch-window" | "close-window" => {
                let close = cmd == "close-window";
                if let Some(task) = self
                    .s
                    .selected
                    .clone()
                    .filter(|a| a.hwnd != 0 && !self.s.preview)
                {
                    self.close();
                    task.activate(close);
                }
            }
            "app" | "menu" | "pin" => {
                if let Some(mut a) = self.s.apps.get(i).cloned() {
                    if self.s.panel == "hidden" && cmd == "app" {
                        self.s.cfg.flip("hidden-apps", &a.path);
                        self.save();
                        self.go("hidden")
                    } else if right || cmd == "menu" || self.s.preview {
                        self.s.bar_context = cmd == "pin";
                        if self.s.bar_context {
                            if let Some(t) = arg
                                .split(':')
                                .nth(1)
                                .and_then(|v| v.parse::<usize>().ok())
                                .and_then(|j| self.s.tasks.get(j))
                                .filter(|t| t.matches_app(&a))
                            {
                                a.pid = t.pid;
                                a.hwnd = t.hwnd;
                            }
                        }
                        self.s.selected = Some(a);
                        self.panel("app")
                    } else if let Some(t) = arg
                        .split(':')
                        .nth(1)
                        .and_then(|v| v.parse::<usize>().ok())
                        .and_then(|j| self.s.tasks.get(j))
                    {
                        t.activate(false)
                    } else {
                        self.close();
                        a.activate(false)
                    }
                }
            }
            "fav" | "dock" | "hide-app" | "open" | "folder" | "uninstall" | "props" | "admin"
            | "icon" | "move-left" | "move-right" | "reset-icon" => self.app_action(cmd),
            "toggle" => {
                if arg == "cursor" {
                    if self.s.preview {
                        self.notify("Desktop mode required");
                        return;
                    }
                    if !cursor_style(!self.s.cfg.on("cursor")) {
                        self.notify("Unavailable on this device");
                        return;
                    }
                }
                let c = &mut self.s.cfg;
                c.set(arg, !c.on(arg));
                if arg == "custom" {
                    self.original = false;
                    self.bar()
                }
                if matches!(arg, "glass" | "bar") {
                    self.bar();
                }
                if (arg == "altSpace" || arg == "routes") && !self.s.preview {
                    self._keys = None;
                    self._keys = Some(unsafe {
                        Keys::new(
                            self.wins[BAR].h,
                            self.s.cfg.on("altSpace"),
                            self.s.cfg.on("routes"),
                        )
                    });
                }
                self.save()
            }
            "focus-search" => {
                if self.s.panel == "start" && self.s.query.is_empty() {
                    self.go("search")
                }
                self.search.focus()
            }
            "reset-search" => {
                self.search.reset(true);
                self.search.focus();
                self.s.query.clear();
                self.s.cursor = 0;
                self.s.keyboard_selection = false;
                self.s.scroll = 0;
                self.s.load_icons()
            }
            "star" => {
                if let Some(a) = self.s.apps.get(i).cloned() {
                    if self.s.panel == "hidden" {
                        self.s.cfg.flip("hidden-apps", &a.path)
                    } else {
                        let mut pins = self.s.cfg.list("favorites");
                        if pins.contains(&a.path) {
                            pins.retain(|p| p != &a.path)
                        } else {
                            if pins.len() >= 12 {
                                let last = self
                                    .s
                                    .apps
                                    .iter()
                                    .find(|v| Some(&v.path) == pins.last())
                                    .map_or("", |v| v.name.as_str());
                                let text = [
                                    format!("Replace {last} with {}?", a.name),
                                    format!("Zamienić {last} na {}?", a.name),
                                    format!("Remplacer {last} par {} ?", a.name),
                                ];
                                if !confirm(&text[self.s.cfg.lang]) {
                                    return;
                                }
                                pins.pop();
                            }
                            pins.insert(0, a.path);
                        }
                        self.s.cfg.set("favorites", pins.join("\n"));
                    }
                    let count = self.s.results().len();
                    self.s.scroll = self.s.scroll.min(count.saturating_sub(6));
                    self.s.cursor = self.s.cursor.min(count.saturating_sub(1));
                    self.save();
                    self.s.load_icons();
                }
            }
            "back-notes" => self.s.note_open = None,
            "calendar" => {
                if self.s.month != 0 {
                    self.s.month = 0;
                    self.s.calendar = true;
                } else {
                    self.s.calendar = !self.s.calendar;
                }
                self.s.note_open = None;
                self.s.clamp_notes();
                self.s.load_icons();
                self.request_note_icons();
            }
            "less-focus" => self.s.minutes = (self.s.minutes - 5).max(1),
            "more-focus" => self.s.minutes = (self.s.minutes + 5).min(90),
            "month-prev" => self.s.month = (self.s.month - 1).max(-1200),
            "month-next" => self.s.month = (self.s.month + 1).min(1200),
            "page-up" => self.scroll(-1),
            "page-down" => self.scroll(1),
            "apply-theme" => {
                if !self.s.query.is_empty() {
                    if hex(&self.s.query).is_none() {
                        return;
                    }
                    self.action("hex", false, PANEL)
                }
                self.s.original_colors = None;
                self.save();
                self.go("Desktop")
            }
            "basic" => {
                self.s.tab = 2;
                self.s.color = i;
                self.s.scroll = 0;
                self.s.query.clear()
            }
            "group" => {
                self.s.group = i;
                self.s.tab = 1;
                self.s.color = self.s.color_range().start;
                self.s.scroll = 0;
                self.s.query.clear()
            }
            "tab" => {
                self.s.tab = i;
                self.s.scroll = 0;
                self.s.rows.clear();
                self.s.query.clear()
            }
            "lang" => {
                self.s.cfg.lang = i;
                self.s.cfg.set("language", ["en-GB", "pl-PL", "fr-FR"][i]);
                self.save()
            }
            "color" => {
                self.s.color = i;
                self.s.query.clear()
            }
            "theme" => {
                self.s.query.clear();
                self.s
                    .cfg
                    .preset(PI.lines().nth(i.wrapping_sub(1)).unwrap_or(""));
                self.save()
            }
            "save-theme" => {
                let values = NAMES
                    .lines()
                    .map(|row| {
                        let k = row.split('|').next().unwrap();
                        format!("{k}={:06X}", self.s.cfg.c(k))
                    })
                    .collect::<Vec<_>>();
                self.s.cfg.set("saved", values.join("\n"));
                let pending = self.s.cfg.data.clone();
                self.s.discard_palette();
                self.save();
                self.s.original_colors = Some(std::mem::replace(&mut self.s.cfg.data, pending));
                self.notify("Preset saved")
            }
            "my-theme" => {
                for v in self.s.cfg.list("saved") {
                    if let Some((id, c)) = v.split_once('=') {
                        self.s.cfg.set(id, c)
                    }
                }
                self.save()
            }
            "reset-color" => {
                self.s.edit_color(None);
                self.s.query.clear();
                self.save()
            }
            "hex" => {
                if let Some(num) = hex(&self.s.query) {
                    self.s.edit_color(Some(num));
                    self.s.query.clear();
                    self.save()
                }
            }
            "reset-position" => {
                self.s.cfg.data.remove("x");
                self.s.cfg.data.remove("y");
                self.save()
            }
            "reset-glass" => {
                for k in [
                    "blur",
                    "opacity",
                    "lens",
                    "shine",
                    "curve",
                    "anim",
                    "glassSaturation",
                    "glassWash",
                ] {
                    self.s.cfg.data.remove(k);
                }
                self.save()
            }
            "pin-icons" => {
                if let Some(extra) = self.extras.as_mut() {
                    extra.pinned = !extra.pinned;
                }
            }
            "profile" => {
                self.s.cfg.set("profile", i);
                self.save()
            }
            "expand" | "fold" => {
                self.hover_until = if cmd == "expand" {
                    Instant::now() + Duration::from_millis(500)
                } else {
                    Instant::now()
                };
                self.show_island = Instant::now() + Duration::from_secs(3);
            }
            "focus" => {
                if let Some(t) = self.s.focus.take() {
                    self.s.remain = t.saturating_duration_since(Instant::now()).as_secs()
                } else {
                    let secs = if self.s.remain > 0 {
                        self.s.remain
                    } else {
                        if self.s.panel == "notes" {
                            self.s.minutes as u64 * 60
                        } else {
                            self.s.cfg.n("focus", 25).clamp(1, 90) as u64 * 60
                        }
                    };
                    self.s.focus = Some(Instant::now() + Duration::from_secs(secs));
                }
            }
            "stop" => {
                self.s.focus = None;
                self.s.remain = 0;
                self.s.rest = false
            }
            "find-city" => {
                if self.s.query.chars().count() > 1 {
                    self.request(&format!("cities:{}", self.s.query), self.s.cfg.lang as _)
                }
            }
            "city" | "remove-city" => {
                if self.s.tab > 1 {
                    return;
                }
                let mut l = self.s.cfg.list("locations");
                l.resize(2, "-".into());
                l[self.s.tab] = if cmd == "remove-city" {
                    "-".into()
                } else {
                    let Some((place, _)) = self.s.rows.get(i) else {
                        return;
                    };
                    place.clone()
                };
                self.s.cfg.set("locations", l.join("\n"));
                self.s.rows.clear();
                self.s.query.clear();
                self.s.weather.clear();
                self.next_weather = Instant::now();
                self.save()
            }
            "video" => {
                if let Some(file) = pick(false) {
                    self.set_wall(file)
                }
            }
            _ if self.s.preview => self.notify("Desktop mode required"),
            "film" => {
                if let Some(path) = self.s.wallpapers().get(i) {
                    if i == 1 && path.is_empty() {
                        self.notify("Video not found")
                    } else {
                        self.set_wall(path.clone())
                    }
                }
            }
            "windows-mixer" | "history-settings" => {
                self.close();
                launch(
                    if cmd == "windows-mixer" {
                        "ms-settings:apps-volume"
                    } else {
                        "ms-settings:clipboard"
                    },
                    "open",
                    "",
                );
            }
            "wall-off" => self.set_wall(String::new()),
            "wall-reset" => {
                let mut c = Config::load();
                c.data.remove("wallpaper");
                self.set_wall(wall_path(&c))
            }
            "snap" => {
                self.close();
                unsafe { arrange(self.s.target, i) }
            }
            "preview" => self.preview_file(),
            "mute" => self.request(arg, -1),
            "play" | "prev" | "next" => self.request(cmd, 0),
            "bt-toggle" | "wifi-toggle" => {
                self.request(cmd, 0);
                self.request(cmd.trim_end_matches("-toggle"), 0)
            }
            "row" | "delete" => {
                if let Some((key, _)) = self.s.rows.get(i) {
                    if self.s.panel == "speakers" {
                        self.request(&format!("speaker:{key}"), 0);
                        self.close();
                    } else if self.s.panel == "clip" && paste(key, cmd == "delete").is_ok() {
                        if cmd == "delete" {
                            self.s.rows.remove(i);
                        } else {
                            self.close()
                        }
                    }
                }
            }
            "note" => {
                let id = i as u32;
                self.s.note_open = if self.s.note_open == Some(id) {
                    None
                } else {
                    Some(id)
                };
            }
            "remove-note" if self.s.notes.iter().any(|n| n.id == i as u32) => {
                self.request(&format!("dismiss:{i}"), 0);
                self.s.notes.retain(|n| n.id != i as u32);
                self.s.note_open = None;
                self.s.clamp_notes();
            }
            "ask-notes" => self.s.note_confirm = true,
            "cancel-notes" => self.s.note_confirm = false,
            "clear-notes" if self.s.note_confirm => {
                let ids = self
                    .s
                    .notes
                    .iter()
                    .map(|n| n.id.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                self.request(&format!("dismiss:{ids}"), 0);
                self.s.note_confirm = false;
                self.s.note_open = None;
                self.s.notes.clear();
                self.s.scroll = 0;
            }
            "core" => {
                let path = old().join("CoreTemp/Core Temp.exe");
                if path.exists() {
                    launch(&path.to_string_lossy(), "runas", "-minimized");
                } else {
                    self.notify("Core Temp not found")
                }
            }
            "restart" | "shutdown" | "logout" | "lock" | "sleep"
                if confirm(&format!(
                    "{}?",
                    self.s.cfg.tr(match cmd {
                        "restart" => "Restart",
                        "shutdown" => "Shut down",
                        "logout" => "Sign out",
                        "lock" => "Lock",
                        _ => "Sleep",
                    })
                )) =>
            {
                match cmd {
                    "lock" => unsafe {
                        if LockWorkStation() == 0 {
                            self.notify("Unavailable on this device");
                        }
                    },
                    "sleep" => unsafe {
                        if SetSuspendState(0, 0, 0) == 0 {
                            self.notify("Unavailable on this device");
                        }
                    },
                    _ => {
                        let mut buf = [0u16; 32768];
                        let n = unsafe {
                            windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(
                                buf.as_mut_ptr(),
                                buf.len() as u32,
                            )
                        } as usize;
                        if n == 0
                            || n >= buf.len()
                            || !launch(
                                &format!(r"{}\shutdown.exe", String::from_utf16_lossy(&buf[..n])),
                                "open",
                                match cmd {
                                    "restart" => "/r /t 0",
                                    "logout" => "/l",
                                    _ => "/s /t 0",
                                },
                            )
                        {
                            self.notify("Unavailable on this device")
                        }
                    }
                }
            }
            _ => (),
        }
    }

    fn keyboard(&mut self, code: u16) {
        let s = &mut self.s;
        match code {
            VK_ESCAPE if s.panel == "notes" && s.note_confirm => s.note_confirm = false,
            VK_ESCAPE if s.panel == "notes" && s.note_open.is_some() => s.note_open = None,
            VK_UP | VK_DOWN if s.panel == "notes" => {
                self.scroll(if code == VK_UP { -1 } else { 1 })
            }
            VK_ESCAPE => {
                if !s.query.is_empty() {
                    if s.is_launcher() {
                        self.search.reset(true);
                        self.search.focus();
                    }
                    s.query.clear();
                    if s.panel == "Locations" {
                        s.rows.clear();
                    }
                    s.cursor = 0;
                    s.scroll = 0
                } else if s.preview && s.panel != "Desktop" {
                    self.go("Desktop")
                } else {
                    self.close()
                }
            }
            VK_RETURN => match s.panel.as_str() {
                "Colors" => self.action("hex", false, PANEL),
                "Locations" => self.action("find-city", false, PANEL),
                "start" | "search" | "all" | "hidden" => {
                    if let Some(i) = s.results().get(s.cursor) {
                        self.action(&format!("app:{i}"), false, PANEL)
                    }
                }
                _ => {}
            },
            VK_BACK => {
                s.query.pop();
                if s.panel == "Locations" {
                    s.rows.clear();
                }
                s.cursor = 0;
                s.scroll = 0;
                s.load_icons()
            }
            VK_APPS | VK_F10 if matches!(s.panel.as_str(), "start" | "search" | "all") => {
                if let Some(i) = s.results().get(s.cursor) {
                    self.action(&format!("menu:{i}"), false, PANEL)
                }
            }
            VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
                let grid = s.panel == "start" && s.query.is_empty();
                let add = match code {
                    VK_UP => s.launcher_step(-1),
                    VK_DOWN => s.launcher_step(1),
                    VK_LEFT => -1,
                    _ => 1,
                };
                let step = if grid && !s.keyboard_selection {
                    0
                } else {
                    add
                };
                s.keyboard_selection = true;
                s.cursor = (s.cursor as i32 + step)
                    .clamp(0, s.results().len().saturating_sub(1) as i32)
                    as usize;
                if !grid {
                    s.scroll = s.scroll.min(s.cursor).max(s.cursor.saturating_sub(5));
                    s.load_icons();
                }
            }
            _ => {}
        }
        self.wins[PANEL].dirty = true
    }
    fn event(&mut self, h: isize, m: u32, w: usize, l: isize) {
        if m == WM_HOTKEY {
            let cmd = match w {
                1 => "prev",
                2 => "play",
                3 => "next",
                4 => "toggle:hidden",
                5 => "toggle:paused",
                6 => "pin-icons",
                7 => "go:Desktop",
                8 => "go:search",
                9 => "go:start",
                10 => "toggle:manual",
                11 => "focus",
                20 => "go:quick",
                21 => "go:mixer",
                22 => "go:clip",
                23 => "go:notes",
                27 => "go:tools",
                24 => "preview",
                25 => "toggle:cinema",
                29 => "native",
                _ => "",
            };
            self.action(cmd, false, BAR);
            return;
        }
        let Some(idx) = self.wins.iter().position(|v| v.h as isize == h) else {
            return;
        };
        let x = l as i16 as i32;
        let y = (l >> 16) as i16 as i32;
        match m {
            TRAY if l as u32 == WM_LBUTTONUP => self.panel("Desktop"),
            TRAY if l as u32 == WM_RBUTTONUP => self.panel("tray"),
            ACT if w == 1 => {
                if let Some(ref b) = self.lease {
                    let work = unsafe { area() };
                    if work.bottom != self.rect.top {
                        self.rect = unsafe { b.rect(ui::bar_height(&self.s.cfg)) };
                    }
                }
            }
            WM_DISPLAYCHANGE => unsafe {
                self.s.screen = (GetSystemMetrics(0), GetSystemMetrics(1));
                self.bar();
                self.all()
            },
            WM_CLOSE => self.close(),
            WM_ACTIVATE
                if idx == PANEL
                    && !self.s.preview
                    && unsafe { GetForegroundWindow() } != self.wins[PANEL].h
                    && !optics::taking_shot()
                    && !shell::snipping(unsafe { GetForegroundWindow() })
                    && !NAV.contains(&self.s.panel.as_str()) =>
            {
                self.close()
            }
            WM_PAINT => self.wins[idx].dirty = true,
            WM_MOUSEWHEEL => self.scroll(
                -((w >> 16) as i16 as i32).signum() * if self.s.panel == "notes" { 1 } else { 2 },
            ),
            WM_KEYDOWN if idx == PANEL => self.keyboard(w as u16),
            WM_CHAR if idx == PANEL => {
                if let Some(ch) = char::from_u32(w as u32).filter(|v| !v.is_control()) {
                    let s = &mut self.s;
                    match s.panel.as_str() {
                        "start" | "all" | "search" | "hidden" | "Locations" | "clip"
                            if s.query.len() < 160 =>
                        {
                            s.keyboard_selection = false;
                            s.query.push(ch);
                            if s.panel == "Locations" {
                                s.rows.clear();
                            }
                            s.scroll = 0;
                            s.cursor = 0;
                            s.load_icons()
                        }
                        "Colors" if s.tab != 0 && ch.is_ascii_hexdigit() => {
                            if s.query.len() == 6 {
                                s.query.clear()
                            }
                            s.query.push(ch.to_ascii_uppercase());
                        }
                        _ => {}
                    }
                    self.wins[PANEL].dirty = true
                }
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
                self.drag = None;
                if let Some(hit) = self.wins[idx].hit(x, y) {
                    if m == WM_RBUTTONDOWN
                        && !matches!(
                            hit.action.split(':').next(),
                            Some("app" | "menu" | "pin" | "win" | "tray-item")
                        )
                    {
                        if idx == BAR {
                            self.panel("Taskbar")
                        }
                        return;
                    }
                    if m == WM_LBUTTONDOWN
                        && (hit.action.starts_with("slide:") || hit.action == "wheel")
                    {
                        self.adjust(&hit, x, y, false)
                    }
                    if m == WM_LBUTTONDOWN {
                        self.wins[idx].press((x, y), &hit);
                    }
                    self.drag = Some((hit, idx));
                } else if idx == WIDGET && m == WM_LBUTTONDOWN {
                    self.moving = Some((x, y))
                } else if idx == BAR && m == WM_RBUTTONDOWN {
                    self.panel("Taskbar")
                }
            }
            WM_MOUSEMOVE => {
                if let Some((a, b)) = self.moving {
                    unsafe {
                        let mut p = zeroed();
                        GetCursorPos(&mut p);
                        self.s.cfg.set("x", p.x - a);
                        self.s.cfg.set("y", p.y - b);
                        self.wins[WIDGET].dirty = true;
                    }
                } else if let Some((hit, _)) = self
                    .drag
                    .clone()
                    .filter(|(h, _)| h.action.starts_with("slide:") || h.action == "wheel")
                {
                    self.adjust(&hit, x, y, false)
                }
                let win = &mut self.wins[idx];
                win.touch.drag(x, y);
                let before = win.hit(win.hot.0, win.hot.1).map(|h| h.action);
                if idx == BAR && win.hot != (x, y) && glass("bar", &self.s.cfg) {
                    win.dirty = true;
                }
                win.hot = (x, y);
                if before != win.hit(x, y).map(|h| h.action) {
                    win.hover_changed = true;
                    win.dirty = true
                }
            }
            0x2a3 => {
                self.wins[idx].hover_changed = true;
                self.wins[idx].hot = (-1, -1);
                self.wins[idx].dirty = true;
            }
            WM_CAPTURECHANGED => {
                self.wins[idx].touch.up();
                if self.drag.as_ref().is_some_and(|(_, from)| *from == idx) {
                    self.drag = None;
                }
                if idx == WIDGET {
                    self.moving = None;
                }
            }
            WM_LBUTTONUP | WM_RBUTTONUP => {
                self.wins[idx].touch.up();
                if self.moving.take().is_some() {
                    self.save();
                }
                if let Some((hit, from)) = self.drag.take().filter(|(_, i)| *i == idx) {
                    if hit.action.starts_with("slide:") || hit.action == "wheel" {
                        if m == WM_LBUTTONUP {
                            self.adjust(&hit, x, y, true)
                        }
                    } else if hit.contains(x, y) {
                        self.action(&hit.action, m == WM_RBUTTONUP, from);
                        if hit.action == "focus-search" {
                            self.search.place(self.s.search_position(x))
                        }
                    }
                }
            }
            _ => {}
        }
    }
    unsafe fn run(&mut self, quit: HANDLE) {
        let start = Instant::now();
        let mut logged = false;
        while self.running {
            if !quit.is_null() && WaitForSingleObject(quit, 0) == 0 {
                break;
            }
            if !logged && !self.s.preview && start.elapsed().as_secs() >= 4 {
                logged = true;
                if let Some(movie) = &self.movie {
                    status(&format!("Wallpaper state={}", movie.state()));
                }
                status(&format!("Catalog={} windows={} mixer={} bar={} glass={} widget={} fullscreen={} monitor={} WM errors={}",self.s.apps.len(),self.s.tasks.len(),self.s.live.mixer.len(),self.wins[BAR].visible,self.wins[BAR].pane.is_some()||self.wins[BAR].lens.as_ref().is_some_and(|l| !l.pixels.is_empty()),self.wins[WIDGET].visible,full(),self.s.live.gpu.is_some(),self.wins.iter().filter(|w|w.fault).count()));
            }
            let frame_start = Instant::now();
            self.pump_input();
            self.update();
            self.render();
            let ms = if self
                .wins
                .iter()
                .any(|w| w.visible && (w.dirty || w.light_moving))
            {
                // Include rendering in the animation budget.
                16u32
                    .saturating_sub(frame_start.elapsed().as_millis() as u32)
                    .max(1)
            } else if self.wins[WIDGET].visible
                && self.s.live.song.playing
                && self.s.cfg.on("visual")
            {
                40
            } else {
                100
            };
            MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
    }
    unsafe fn pump_input(&mut self) {
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if m.message == WM_QUIT {
                self.running = false;
                break;
            }
            if self.s.is_launcher() && self.search.pump(&m) {
                continue;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if self.s.is_launcher() {
            let (query, a, b) = self.search.read();
            if self.s.query != query {
                self.s.query = query;
                self.s.keyboard_selection = false;
                self.s.cursor = 0;
                self.s.scroll = 0;
                self.s.load_icons();
                self.wins[PANEL].dirty = true;
            }
            if (a, b) != self.s.selection {
                self.s.selection = (a, b);
                self.wins[PANEL].dirty = true;
            }
        }
        for _ in 0..250 {
            let Some((h, m, w, l)) = window::next() else {
                break;
            };
            self.event(h, m, w, l);
            if !self.running {
                break;
            }
        }
    }
}
#[test]
#[ignore = "opens the Windows notification overflow on an interactive desktop"]
fn native_overflow_and_link() {
    unsafe {
        RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED).unwrap();
        let visible = || IsWindowVisible(find("TopLevelWindowForOverflowXamlIsland")) != 0;
        assert!(!full() && !visible());
        let before = IsWindowVisible(find("Shell_TrayWnd"));
        assert!(tray_overflow(), "Explorer overflow button unavailable");
        std::thread::sleep(Duration::from_millis(650));
        assert!(visible(), "overflow did not open");
        assert!(tray_overflow());
        std::thread::sleep(Duration::from_millis(600));
        assert!(!visible());
        assert_eq!(before, IsWindowVisible(find("Shell_TrayWnd")));
        if let Some(link) = ethernet() {
            println!(
                "Ethernet: connected={}, link={} Mbps",
                link.connected, link.mbps
            );
            assert!(link.connected || link.mbps == 0);
        }
    }
}

#[test]
#[ignore = "interactive test using a dedicated offscreen target"]
fn close_without_prompt() {
    unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        paint::start();
        window::init();
        let mut rt = Runtime::new(true);
        let target = Window::new("close-test", true);
        rt.s.selected = Some(App {
            name: "Test".into(),
            path: String::new(),
            hwnd: target.h as isize,
            pid: GetCurrentProcessId(),
        });
        rt.s.preview = false;
        rt.action("close-window", false, PANEL);
        let mut msg: MSG = zeroed();
        assert_ne!(
            PeekMessageW(&mut msg, target.h, WM_CLOSE, WM_CLOSE, PM_REMOVE),
            0
        );
        assert_eq!(msg.message, WM_CLOSE);
    }
}
#[test]
#[ignore = "requires an interactive Windows compositor"]
fn launcher_input() {
    unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        paint::start();
        window::init();
        let mut rt = Runtime::new(true);
        rt.wins[PANEL].offscreen = true;
        rt.s.cfg.set("search", true);
        rt.s.cfg.set("hidden-apps", "");
        rt.s.cfg.lang = 0;
        rt.s.update_catalog(vec![App {
            name: "Calculator".into(),
            path: "test-calc".into(),
            pid: 0,
            hwnd: 0,
        }]);
        let click = |idx: usize, action: &str, rt: &mut Runtime| {
            let h = rt.wins[idx]
                .hits
                .iter()
                .find(|h| h.action == action)
                .unwrap();
            let point = ((h.y + h.h / 2) << 16) + (h.x + h.w / 2);
            for msg in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
                rt.event(rt.wins[idx].h as isize, msg, 0, point as isize)
            }
            rt.render();
        };
        let edit = rt.search.h;
        let bar = rt.wins[BAR].h;
        let (width, bh) = dims("bar", &rt.s);
        rt.wins[BAR].render(&rt.s, rt.engine.as_ref(), "bar", [0, 0, width, bh]);
        click(BAR, "go:search", &mut rt);
        assert_eq!(rt.s.panel, "search");
        assert_eq!(GetFocus(), edit);
        for ch in "calc".encode_utf16() {
            PostMessageW(edit, WM_CHAR, ch as usize, 1);
        }
        rt.pump_input();
        rt.render();
        assert_eq!(rt.s.query, "calc");
        assert_eq!(rt.s.results(), vec![0]);
        assert!(rt.wins[PANEL].hits.iter().any(|h| h.action == "app:0"));
        PostMessageW(edit, WM_KEYDOWN, VK_ESCAPE as usize, 0);
        rt.pump_input();
        assert!(rt.s.query.is_empty());
        PostMessageW(bar, WM_HOTKEY, 9, 0);
        rt.pump_input();
        rt.render();
        assert_eq!(rt.s.panel, "start");
        assert_eq!(GetFocus(), edit);
        click(PANEL, "focus-search", &mut rt);
        assert_eq!(rt.s.panel, "search");
        assert_eq!(GetFocus(), edit);
        PostMessageW(bar, WM_HOTKEY, 8, 0);
        rt.pump_input();
        assert_eq!(GetFocus(), edit);
        for ch in "calc".encode_utf16() {
            PostMessageW(edit, WM_CHAR, ch as usize, 1);
        }
        PostMessageW(edit, WM_KEYDOWN, VK_RETURN as usize, 0);
        rt.pump_input();
        // Preview mode routes Enter to the context menu and never launches a real app.
        assert_eq!(rt.s.panel, "app");
        assert_eq!(rt.s.selected.as_ref().unwrap().name, "Calculator");
        assert!(!rt.wins[PANEL].fault);
        rt.s.tasks = vec![App {
            name: "Untitled".into(),
            path: "Calculator.exe".into(),
            hwnd: 123,
            pid: 456,
        }];
        rt.s.cfg.set("bar-pins", "");
        rt.action("win:0", true, BAR);
        assert_eq!(rt.s.panel, "app");
        let actions = || {
            rt.wins[PANEL]
                .hits
                .iter()
                .map(|h| h.action.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            actions(),
            ["switch-window", "folder", "dock", "fav", "close-window"]
        );
        assert_eq!(rt.s.selected.as_ref().unwrap().hwnd, 123);
        rt.s.cfg.set("bar-pins", "test-calc");
        rt.action("pin:0:0", true, BAR);
        for id in ["admin", "move-left", "icon", "close-window"] {
            assert!(rt.wins[PANEL].hits.iter().any(|h| h.action == id), "{id}");
        }
        rt.action("pin:0:999", true, BAR);
        assert!(!rt.wins[PANEL]
            .hits
            .iter()
            .any(|h| h.action == "close-window"));
        rt.s.cfg.set("glass", false);
        rt.s.cfg.set("anim", 100);
        rt.panel("quick");
        // Exercise the real fade state without ever moving the hidden panel on screen.
        rt.wins[PANEL].offscreen = false;
        rt.close();
        rt.wins[PANEL].offscreen = true;
        rt.render();
        assert!(rt.wins[PANEL].visible && rt.wins[PANEL].hits.is_empty());
        rt.panel("start");
        assert!(rt.wins[PANEL].hits.iter().any(|h| h.action == "go:all"));
        rt.wins[PANEL].offscreen = false;
        rt.close();
        rt.wins[PANEL].offscreen = true;
        std::thread::sleep(Duration::from_millis(145));
        rt.render();
        assert!(!rt.wins[PANEL].visible);
    }
}
#[test]
#[ignore = "uses an externally staged temporary Windows Start menu shortcut"]
fn installed_shortcut() {
    unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        paint::start();
        window::init();
        let name = std::env::var("YOZA_INSTALL_FIXTURE").unwrap();
        assert!(name.starts_with("YozakuraProbe"));
        let mut rt = Runtime::new(true);
        rt.wins[PANEL].offscreen = true;
        rt.s.cfg.set("glass", false);
        let mut refresh = |page: &str, expected: bool| {
            rt.go(page);
            let deadline = Instant::now() + Duration::from_secs(8);
            loop {
                if let Ok(Msg::Apps(apps)) = rt.rx.recv_timeout(Duration::from_millis(300)) {
                    rt.s.update_catalog(apps);
                    if rt.s.apps.iter().any(|a| a.name == name) == expected {
                        break;
                    }
                }
                assert!(
                    Instant::now() < deadline,
                    "catalog {page} expected={expected}"
                );
            }
            if page == "search" {
                rt.s.query = name.clone();
            }
            if expected {
                let found = rt.s.results();
                let row = found
                    .iter()
                    .position(|&i| rt.s.apps[i].name == name)
                    .expect("missing in results");
                if page == "search" {
                    assert_eq!(row, 0);
                }
                rt.s.scroll = row.saturating_sub(2);
                rt.s.load_icons();
                rt.render();
                let id = format!("app:{}", found[row]);
                assert!(rt.wins[PANEL].hits.iter().any(|h| h.action == id));
            }
            println!("{page}: present={expected}");
        };
        refresh("start", false);
        for (marker, expected) in [("add", true), ("remove", false)] {
            let path = std::path::Path::new("target").join(format!("{name}.{marker}"));
            std::fs::write(&path, []).unwrap();
            let start = Instant::now();
            while path.exists() {
                assert!(start.elapsed() < Duration::from_secs(12));
                std::thread::sleep(Duration::from_millis(40));
            }
            refresh("all", expected);
            refresh("search", expected);
        }
    }
}
unsafe fn smoke() {
    let engine = Engine::new().expect("Windows Composition device");
    let mut s = State::new(true, (1920, 1080));
    // Exercise the non-refractive layouts without touching the saved profile.
    if std::env::args().any(|a| a == "--glass-smoke") {
        assert!(optics::verify_renderer(), "Glass renderer unavailable");
        s.cfg.set("glass", true);
    } else if std::env::args().any(|a| a == "--classic-smoke") {
        s.cfg.set("glass", false);
        s.radio = [Some(true), Some(false)];
    }
    s.minutes = s.cfg.n("focus", 25).clamp(1, 90);
    s.update_catalog(catalog());
    s.tasks = shell::windows();
    s.load_icons();
    println!(
        "Apps {} · windows {} · icons {}",
        s.apps.len(),
        s.tasks.len(),
        s.icons.len()
    );
    assert!(s.apps.len() > 5);
    assert!(s.icons.len() > 2);
    let mut win = Window::new("probe", true);
    let edit = SearchBox::new(win.h);
    s.live.song.title = "Midnight".into();
    s.live.wired = Some(services::Wired {
        name: "Ethernet 2".into(),
        mbps: 426,
        connected: true,
    });
    s.live.song.artist = "Sample".into();
    s.live.song.len = 241;
    s.live.song.pos = 87;
    s.live.song.playing = true;
    s.live.volume = 67;
    s.light = 70;
    let mut frames = 0;
    for lang in 0..3 {
        s.cfg.lang = lang;
        for &name in NAV.iter().chain(
            [
                "start",
                "all",
                "hidden",
                "search",
                "app",
                "power",
                "quick",
                "notes",
                "bt",
                "wifi",
                "clip",
                "tools",
                "mixer",
                "speakers",
                "overflow",
                "arrange",
                "file",
                "demo",
                "bar",
                "island",
                "widget",
                "hud",
                "tray",
                "music-menu",
                "sources",
            ]
            .iter(),
        ) {
            s.panel = name.into();
            if name == "overflow" {
                s.overflow = (0..15).map(|i| (format!("App {i}"), None)).collect();
            }
            if name == "notes" {
                s.notes = [
                    (
                        "Telegram",
                        "Mika",
                        "Meet me at the station at seven?",
                        "18:34",
                    ),
                    (
                        "Discord",
                        "Design club",
                        "Leo sent a photo in #photography",
                        "18:17",
                    ),
                    ("Firefox", "Download complete", "Night sky.zip", "17:52"),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (app, title, body, time))| Note {
                    id: i as u32,
                    app: app.into(),
                    title: title.into(),
                    body: body.into(),
                    time: time.into(),
                    ..Default::default()
                })
                .collect();
                s.note_ready = Some(true);
            }
            if matches!(name, "start" | "notes" | "search" | "all") {
                s.load_icons();
            }
            s.selected = s.apps.first().cloned();
            for tab in 0..=usize::from(name == "Colors")
                + usize::from(matches!(
                    name,
                    "Taskbar" | "Liquid Glass" | "Colors" | "island" | "notes"
                ))
            {
                s.calendar = tab == 1;
                s.tab = tab;
                s.expanded = tab == 1;
                let (w, h) = dims(name, &s);
                if lang == 0
                    && [
                        "demo",
                        "Media",
                        "Dynamic Island",
                        "island",
                        "tray",
                        "widget",
                        "tools",
                        "power",
                        "Monitor",
                        "Focus",
                        "mixer",
                        "Language",
                        "Colors",
                        "Taskbar",
                        "Liquid Glass",
                        "Desktop",
                        "quick",
                        "wifi",
                        "bar",
                        "start",
                        "notes",
                        "search",
                    ]
                    .contains(&name)
                {
                    let mut c = paint::Canvas::new(w, h);
                    draw(&mut c, &s, name, (-1, -1));
                    if c.classic_style.get()
                        && !matches!(name, "island")
                        && radius(name, &s.cfg) >= 6
                    {
                        for i in [0, w - 1, w * (h - 1), w * h - 1] {
                            assert_eq!(c.data[i as usize], 0, "unmasked corner: {name}");
                        }
                    }
                    c.export(&format!("{name}{tab}")).unwrap();
                }
                win.dirty = true;
                win.render(&s, Some(&engine), name, [0, 0, w, h]);
                // Exercise the same compositor callbacks as the desktop message loop.
                let mut msg: MSG = zeroed();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                frames += 1;
                assert!(!win.fault, "render {name}");
                for &action in match name {
                    "bar" if glass(name, &s.cfg) => &["overflow"][..],
                    "bar" => &["overflow", "native"][..],
                    "wifi" => &["wifi-toggle", "go:quick", "go:wifi"],
                    "overflow" => &["tray-item:0", "tray-item:14", "native-icons"],
                    "Desktop" | "quick" => &["go:wifi"],
                    _ => &[],
                } {
                    assert!(
                        win.hits.iter().any(|hit| hit.action == action),
                        "{name}: missing {action}"
                    );
                }
                if name == "bar" {
                    let center = |action: &str| {
                        let h = win.hits.iter().find(|h| h.action == action).unwrap();
                        (h.x + h.w / 2, h.y + h.h / 2)
                    };
                    let (x, y) = center("overflow");
                    assert_eq!(win.hit(x, y).unwrap().action, "overflow");
                    if glass(name, &s.cfg) {
                        assert!(!win.hits.iter().any(|h| h.action == "native"));
                    } else {
                        assert!(x < center("native").0);
                    }
                }
                if name == "bar" && s.cfg.on("search") {
                    assert!(win.hits.iter().any(|hit| hit.action == "go:search"));
                }
                if name == "search" {
                    assert_eq!(win.hit(120, 44).unwrap().action, "focus-search");
                    edit.reset(true);
                    assert!(IsWindowVisible(edit.h) != 0);
                    for ch in "calc".encode_utf16() {
                        SendMessageW(edit.h, WM_CHAR, ch as usize, 1);
                    }
                    let (q, a, b) = edit.read();
                    assert_eq!((&*q, a, b), ("calc", 4, 4));
                    s.query = q;
                    s.selection = (a, b);
                    assert_eq!(s.search_position(75), 0);
                    assert_eq!(s.search_position(400), 4);
                    let results = s.results();
                    if lang == 0 {
                        assert!(!results.is_empty());
                        let mut c = paint::Canvas::new(w, h);
                        let hits = draw(&mut c, &s, name, (-1, -1));
                        assert!(hits
                            .iter()
                            .any(|hit| hit.action == format!("app:{}", results[0])));
                        c.export("searchFiltered").unwrap();
                    }
                    edit.place(2);
                    SendMessageW(edit.h, WM_CHAR, b'x' as usize, 1);
                    assert_eq!(edit.read().0, "caxlc");
                    edit.reset(false);
                    assert!(edit.read().0.is_empty());
                    s.query.clear();
                    s.selection = (0, 0);
                    println!("Search filter, caret and reset passed");
                }
                if name == "start" {
                    {
                        let rows = win
                            .hits
                            .iter()
                            .filter(|h| h.y >= 317 && h.action.starts_with("app:"))
                            .count();
                        assert_eq!(
                            rows,
                            s.results()
                                .iter()
                                .filter(|&&i| !s.cfg.list("favorites").contains(&s.apps[i].path))
                                .count()
                                .min(4)
                        );
                    }
                    for id in [
                        "go:all",
                        "go:quick",
                        "go:Desktop",
                        "go:power",
                        "focus",
                        "focus-search",
                    ] {
                        assert!(win.hits.iter().any(|hit| hit.action == id), "missing {id}");
                    }
                }
                if name == "notes" && !glass("notes", &s.cfg) {
                    assert_eq!(w, 378);
                    assert!(win.hits.iter().any(|h| h.action == "calendar"));
                    assert_eq!(
                        win.hits.iter().any(|h| h.action == "month-next"),
                        s.calendar
                    );
                }
                if name == "notes" {
                    assert_eq!(
                        win.hits
                            .iter()
                            .filter(|hit| hit.action.starts_with("note:"))
                            .count(),
                        3
                    );
                    assert!(win.hits.iter().any(|hit| hit.action == "ask-notes"));
                }
                if name == "bar" && glass(name, &s.cfg) {
                    // A rectangular DWM pane would fill the transparent space over the dock.
                    assert!(win.pane.is_none());
                    optics::verify_dock(&s, w, h);
                } else if glass(name, &s.cfg) {
                    assert!(win.pane.is_some())
                }
                if name != "hud" {
                    assert!(!win.hits.is_empty(), "{name}");
                    for hit in &win.hits {
                        assert!(
                            hit.x >= 0
                                && hit.y >= 0
                                && hit.w > 0
                                && hit.h > 0
                                && hit.x + hit.w <= w
                                && hit.y + hit.h <= h,
                            "Invalid control {name} {}x{} at {},{} in {w}x{h}",
                            hit.w,
                            hit.h,
                            hit.x,
                            hit.y
                        );
                    }
                }
            }
        }
    }
    println!("{frames} view renders passed");
    let (tx, rx) = work();
    let mut stats = false;
    for _ in 0..3 {
        if let Ok(Msg::Stats(v)) = rx.recv_timeout(Duration::from_secs(8)) {
            println!("RAM {}% CPU {}% GPU available={} CPU sensor={} media={} mixer channels={} volume={}",v.ram,v.cpu,v.gpu.is_some(),v.temp.is_some(),!v.song.title.is_empty(),v.mixer.len(),v.volume);
            stats = true;
            break;
        }
    }
    drop(tx);
    // Let the audio and GPU worker release its COM and NVML handles first.
    while rx.recv_timeout(Duration::from_secs(2)).is_ok() {}
    println!("Worker stopped");
    drop(win);
    println!("Probe closed");
    drop(s);
    println!("Labels released");
    drop(engine);
    println!("Composition closed");
    assert!(stats, "service timeout");
}
const EXIT_EVENT: &str = "Local\\YozakuraRustStop";
fn status(msg: &str) {
    use std::io::Write;
    let dir = local("Yozakura-Rust");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut log) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(dir.join("runtime.log"))
    {
        let _ = writeln!(log, "{}  {msg}", chrono::Local::now().format("%F %T"));
    }
}
#[test]
#[ignore = "Runs the local rendering and media stack in hidden windows"]
fn memory_probe() {
    unsafe {
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        paint::start();
        window::init();
        let show = |stage: &str| {
            use windows_sys::Win32::System::ProcessStatus::*;
            let mut counters: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            counters.cb = size_of_val(&counters) as u32;
            assert_ne!(
                K32GetProcessMemoryInfo(
                    GetCurrentProcess(),
                    (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
                    counters.cb
                ),
                0
            );
            println!(
                "{stage}: private commit {} MiB, total WS {} MiB",
                counters.PrivateUsage >> 20,
                counters.WorkingSetSize >> 20
            );
        };
        show("initial");
        let mut s = State::new(true, (1920, 1080));
        s.cfg.set("glass", false);
        s.update_catalog(catalog());
        s.tasks = shell::windows();
        s.load_icons();
        show("catalog");
        let mut win = Window::new("memory", true);
        for i in 0..15 {
            for name in ["start", "Desktop", "Liquid Glass", "quick", "Media"] {
                s.panel = name.into();
                s.load_icons();
                let (w, h) = dims(name, &s);
                win.dirty = true;
                win.render(&s, None, name, [-4000, 0, w, h]);
                win.hide();
            }
            if matches!(i, 0 | 7 | 14) {
                show(&format!("menu cycle {}", i + 1));
            }
        }
        let engine = Engine::new().ok();
        show("with fallback GPU device");
        drop(engine);
        show("after GPU release");
        let path = wall_path(&s.cfg);
        if !path.is_empty() {
            use windows::Win32::Media::MediaFoundation::*;
            let mut player = None;
            MFPCreateMediaPlayer(
                windows::core::PCWSTR(wide(&path).as_ptr()),
                false,
                MFP_CREATION_OPTIONS(0),
                None,
                windows::Win32::Foundation::HWND(win.h),
                Some(&mut player),
            )
            .unwrap();
            let player = player.unwrap();
            player.SetMute(true).unwrap();
            player.Play().unwrap();
            for _ in 0..150 {
                let mut msg = zeroed();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            println!("Playback state {:?}", player.GetState().unwrap().0);
            show("video playback");
            player.Shutdown().unwrap();
            drop(player);
            show("video stopped");
        }
    }
}
unsafe fn entry() {
    let args: Vec<_> = std::env::args().collect();
    if args.iter().any(|a| a == "--verify-renderer") {
        std::process::exit(if optics::verify_renderer() { 0 } else { 1 });
    }
    if args.iter().any(|a| a == "--quit") {
        let ev = OpenEventW(EVENT_MODIFY_STATE, 0, wide(EXIT_EVENT).as_ptr());
        if !ev.is_null() {
            SetEvent(ev);
            CloseHandle(ev);
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("--icon-guard") {
        if let (Some(id), Some(pid)) = (
            args.get(2).and_then(|v| v.parse().ok()),
            args.get(3).and_then(|v| v.parse().ok()),
        ) {
            desktop::icon_guard(id, pid);
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("--guard") {
        if let Some(pid) = args.get(2).and_then(|v| v.parse().ok()) {
            guard(pid)
        }
        return;
    }
    SetProcessDPIAware();
    let _ = RoInitialize(RO_INIT_SINGLETHREADED);
    paint::start();
    window::init();
    if args.iter().any(|a| a == "--smoke") {
        smoke();
        println!("Smoke complete");
        return;
    }
    let legacy = OpenMutexW(0x100000, 0, wide("YozakuraDesktopD12").as_ptr());
    let old_active = !legacy.is_null();
    if old_active {
        CloseHandle(legacy);
    }
    let preview = old_active || !args.iter().any(|s| s == "--desktop");
    let name = if preview {
        "Local\\YozakuraRustPreview"
    } else {
        "Local\\YozakuraRustDesktop"
    };
    let mutex = CreateMutexW(null(), 0, wide(name).as_ptr());
    if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
        return;
    }
    let quit = if preview {
        null_mut()
    } else {
        CreateEventW(null(), 1, 0, wide(EXIT_EVENT).as_ptr())
    };
    let mut app = Runtime::new(preview);
    if !preview {
        status(&format!(
            "Rust startup · GPU={} wallpaper={} appbar={} keyboard={}",
            app.engine.is_some(),
            app.movie.is_some(),
            app.lease.is_some(),
            app._keys.as_ref().is_some_and(|k| k.active())
        ));
    }
    if !preview {
        app.s.panel.clear()
    } else {
        app.s.load_thumbs(false)
    }
    if let Some(name) = args.iter().find_map(|s| s.strip_prefix("--page=")) {
        if NAV.contains(&name) || matches!(name, "quick" | "start" | "search" | "mixer" | "tools") {
            app.panel(name)
        }
    }
    app.run(quit);
    drop(app);
    if !quit.is_null() {
        CloseHandle(quit);
        status("Clean exit");
    }
    CloseHandle(mutex);
}
#[link(name = "user32")]
extern "system" {
    fn LockWorkStation() -> i32;
}
fn main() {
    std::panic::set_hook(Box::new(|err| {
        let info = err
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        status(&format!("Rust panic · {info}"));
        eprintln!("{err}");
    }));
    unsafe { entry() }
}
