use crate::{config::*, desktop, paint::*, services::*, shell::*};
use chrono::Local;
mod classic;
use std::{collections::HashMap, time::Instant};
mod colors;
mod deck;
mod media;
mod menus;
mod preferences;
fn readable(c: u32) -> u32 {
    if ((c >> 16) & 255) * 299 + ((c >> 8) & 255) * 587 + (c & 255) * 114 > 140000 {
        0x151219
    } else {
        0xffffff
    }
}
mod dock;
pub use dock::{bar_height, DockMotion};
pub const NAV: [&str; 13] = [
    "Desktop",
    "Wallpaper",
    "Locations",
    "Media",
    "Dynamic Island",
    "Colors",
    "Liquid Glass",
    "Taskbar",
    "Behavior",
    "Focus",
    "Monitor",
    "Shortcuts",
    "Language",
];
pub fn dims(k: &str, s: &State) -> (i32, i32) {
    match k {
        #[cfg(test)]
        "calibration" => (590, 580),
        "bar" if glass("bar", &s.cfg) => (s.dock_metrics().width, dock::dock_height(&s.cfg) + 24),
        "bar" => (s.screen.0, 48),
        "widget" => (360, 350),
        "hud" => (
            (s.monitor().chars().count() as i32 * 8 + 44).clamp(110, 512),
            36,
        ),
        "island" => {
            if s.expanded {
                (358, 144)
            } else if s.volume_tip() {
                (224, 36)
            } else {
                (254, 34)
            }
        }
        "start" | "search" | "all" | "hidden" | "power" => (520, 510),
        "app" => s.app_size(),
        "tray" => (360, 566),
        "overflow" => (
            254,
            58 + 46 * (s.overflow.len().clamp(1, 30).div_ceil(5) as i32),
        ),
        "music-menu" => (233, 112),
        "sources" => (264, 144),
        "speakers" => (326, 24 + (s.rows.len() as i32).clamp(1, 8) * 38),
        "notes" => {
            if s.calendar || !glass("notes", &s.cfg) {
                (378, s.note_height)
            } else {
                (410, s.note_height.min(660))
            }
        }
        "quick" | "mixer" | "clip" | "tools" | "wifi" | "bt" | "arrange" => (398, 486),
        _ => (892, 622),
    }
}
pub struct State {
    labels: std::rc::Rc<LabelCache>,
    pub gain: Option<i32>,
    pub cover_color: Option<u32>,
    pub signal: String,
    pub thumbs: HashMap<String, Image>,
    pub group: usize,
    pub original_colors: Option<std::collections::BTreeMap<String, String>>,
    pub anchor: (i32, i32),
    pub lyrics: Vec<(u64, String)>,
    pub target: isize,
    pub file: Option<Image>,
    pub filename: String,
    pub text: Vec<String>,
    pub wave: [i32; 28],
    pub cfg: Config,
    pub screen: (i32, i32),
    pub apps: Vec<App>,
    pub tasks: Vec<App>,
    pub icons: HashMap<String, Image>,
    pub overflow: Vec<(String, Option<Image>)>,
    start_icons: HashMap<String, Option<Image>>,
    pub note_logos: HashMap<String, Option<Image>>,
    pub live: Reading,
    pub panel: String,
    pub query: String,
    pub selection: (usize, usize),
    pub tab: usize,
    pub scroll: usize,
    pub cursor: usize,
    pub selected: Option<App>,
    pub bar_context: bool,
    pub color: usize,
    pub calendar: bool,
    pub note_height: i32,
    pub notes: Vec<Note>,
    pub note_open: Option<u32>,
    pub note_ready: Option<bool>,
    pub note_confirm: bool,
    pub minutes: i32,
    pub keyboard_selection: bool,
    pub month: i32,
    pub rows: Vec<(String, String)>,
    pub radio: [Option<bool>; 2],
    pub light: i32,
    pub notice: String,
    pub weather: String,
    pub expanded: bool,
    pub island_motion: crate::optics::IslandMotion,
    pub focus: Option<Instant>,
    pub remain: u64,
    pub rest: bool,
    pub preview: bool,
    pub fg: isize,
    pub seek_value: Option<i32>,
    pub cover: Option<Image>,
    pub bar_page: usize,
}
type BarSlot<'a> = (&'a App, String, Option<&'a App>);
impl State {
    pub fn new(preview: bool, screen: (i32, i32)) -> Self {
        Self {
            labels: Default::default(),
            overflow: vec![],
            gain: None,
            cover_color: None,
            signal: String::new(),
            thumbs: HashMap::new(),
            group: 0,
            original_colors: None,
            anchor: (0, 0),
            lyrics: vec![],
            target: 0,
            file: None,
            filename: String::new(),
            text: vec![],
            wave: [0; 28],
            cfg: Config::load(),
            screen,
            apps: vec![],
            tasks: vec![],
            icons: HashMap::new(),
            start_icons: HashMap::new(),
            note_logos: HashMap::new(),
            live: Reading::default(),
            panel: "Desktop".into(),
            query: String::new(),
            selection: (0, 0),
            tab: 0,
            scroll: 0,
            cursor: 0,
            selected: None,
            bar_context: false,
            color: 0,
            calendar: true,
            note_height: (screen.1 - 76).clamp(380, 778),
            notes: vec![],
            note_open: None,
            note_ready: None,
            note_confirm: false,
            minutes: 25,
            keyboard_selection: false,
            month: 0,
            rows: vec![],
            radio: [None, None],
            light: -1,
            notice: String::new(),
            weather: String::new(),
            expanded: false,
            island_motion: Default::default(),
            focus: None,
            remain: 0,
            rest: false,
            preview,
            fg: 0,
            seek_value: None,
            cover: None,
            bar_page: 0,
        }
    }
    fn bar_slots(&self) -> (Vec<BarSlot<'_>>, usize) {
        let s = self;
        let c = &s.cfg;
        let mut slots = vec![];
        let mut taken = vec![];

        if c.on("pinned") {
            for path in c.list("bar-pins") {
                if let Some((i, a)) = s.apps.iter().enumerate().find(|(_, a)| {
                    a.path == path && !s.cfg.s("hidden-apps").lines().any(|e| e == a.path)
                }) {
                    let matched =
                        s.tasks.iter().enumerate().find(|(i, t)| {
                            c.on("windows") && !taken.contains(i) && t.matches_app(a)
                        });
                    let win = matched.map(|(i, t)| {
                        taken.push(i);
                        t
                    });
                    slots.push((
                        a,
                        format!("pin:{i}:{}", matched.map(|(j, _)| j).unwrap_or(usize::MAX)),
                        win,
                    ))
                }
            }
        }
        let pin_count = slots.len();
        if c.on("windows") {
            for (i, t) in s.tasks.iter().enumerate() {
                if !taken.contains(&i) {
                    slots.push((t, format!("win:{i}"), Some(t)))
                }
            }
        }
        (slots, pin_count)
    }
    pub fn window_app(&self, task: &App) -> App {
        let mut a = self
            .apps
            .iter()
            .find(|a| task.matches_app(a))
            .cloned()
            .unwrap_or_else(|| {
                let path = std::path::Path::new(&task.path);
                let name = path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let valid = path.is_file()
                    && !matches!(
                        stem(&task.path).as_str(),
                        "applicationframehost" | "rundll32" | "dllhost" | "svchost"
                    );
                App {
                    name,
                    path: if valid {
                        task.path.clone()
                    } else {
                        String::new()
                    },
                    hwnd: 0,
                    pid: 0,
                }
            });
        a.hwnd = task.hwnd;
        a.pid = task.pid;
        a
    }
    pub fn update_catalog(&mut self, mut apps: Vec<App>) {
        for path in self
            .cfg
            .list("bar-pins")
            .into_iter()
            .chain(self.cfg.list("favorites"))
        {
            let file = std::path::Path::new(&path);
            if path.to_ascii_lowercase().ends_with(".exe")
                && file.is_file()
                && !apps.iter().any(|a| a.path.eq_ignore_ascii_case(&path))
            {
                let name = file
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                apps.push(App {
                    name,
                    path,
                    pid: 0,
                    hwnd: 0,
                });
            }
        }
        self.apps = apps;
        for (key, names) in [
            ("favorites", "Firefox|Spotifast|Discord|Steam|File Explorer|Telegram|Photos|Notepad|Calculator|Terminal|Paint|Settings"),
            ("bar-pins", "File Explorer|Firefox|Spotifast|Discord")
        ] {
            if !self.cfg.data.contains_key(key) {
                let pins = names.split('|').filter_map(|n| self.apps.iter().find(|a| a.name.eq_ignore_ascii_case(n)).map(|a| a.path.clone())).collect::<Vec<_>>();
                self.cfg.set(key, pins.join("\n"));
            }
        }
    }
    pub fn is_launcher(&self) -> bool {
        matches!(self.panel.as_str(), "start" | "search" | "all" | "hidden")
    }
    pub fn results(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        let compact = q.replace(' ', "");
        let hidden = self.cfg.list("hidden-apps");
        let pins = self.cfg.list("favorites");
        let mut v = self
            .apps
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                hidden.contains(&a.path) == (self.panel == "hidden")
                    && (a.name.to_lowercase().replace(' ', "").contains(&compact)
                        || self.cfg.tr(&a.name).to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        if self.panel == "start" && q.is_empty() {
            v.sort_by_key(|i| {
                pins.iter()
                    .position(|v| *v == self.apps[*i].path)
                    .unwrap_or(999)
            });
            let end = v
                .iter()
                .take_while(|i| pins.contains(&self.apps[**i].path))
                .count();
            let pinned = end.min(12);
            v.drain(pinned..end);
            v.truncate(pinned + 4);
        } else if !q.is_empty() {
            v.sort_by_key(|i| {
                !self
                    .cfg
                    .tr(&self.apps[*i].name)
                    .to_lowercase()
                    .starts_with(&q)
            });
        }
        v
    }
    pub fn launcher_step(&self, vertical: i32) -> i32 {
        if self.panel != "start" || !self.query.trim().is_empty() {
            return vertical;
        }
        let pins = self.cfg.list("favorites");
        let tiles = self
            .results()
            .iter()
            .take_while(|i| pins.contains(&self.apps[**i].path))
            .count()
            .min(12);
        if self.cursor >= tiles {
            let j = self.cursor - tiles;
            if vertical < 0 && j < 2 && tiles > 0 {
                let last = (tiles - 1) / 6 * 6;
                (last + (j * 3 + 1).min(tiles - last - 1)) as i32 - self.cursor as i32
            } else {
                vertical * 2
            }
        } else if vertical < 0 {
            -6
        } else if self.cursor + 6 < tiles {
            6
        } else {
            (tiles + (self.cursor % 6) / 3) as i32 - self.cursor as i32
        }
    }
    pub fn time(&self) -> String {
        let t = self
            .focus
            .map(|t| t.saturating_duration_since(Instant::now()).as_secs())
            .unwrap_or(self.remain);
        format!("{:02}:{:02}", t / 60, t % 60)
    }
    pub fn monitor(&self) -> String {
        let l = &self.live;
        let mut v = vec![];
        if self.cfg.on("cpu") {
            v.push(format!("CPU {}%", l.cpu))
        }
        if self.cfg.on("temp") {
            v.push(l.temp.map(|x| format!("{x}°C")).unwrap_or("—".into()))
        }
        if self.cfg.on("ram") {
            v.push(format!("RAM {}%", l.ram))
        }
        if let Some((gpu, t)) = l.gpu {
            if self.cfg.on("gpu") {
                v.push(format!("GPU {gpu}%"))
            }
            if self.cfg.on("gtemp") {
                v.push(format!("{t}°C"))
            }
        }
        v.join("    ")
    }
    pub fn update_overflow(&mut self, items: Vec<(String, Vec<u8>)>) {
        self.overflow = items
            .into_iter()
            .map(|(name, data)| {
                let size = data
                    .get(16..20)
                    .map(|p| u32::from_be_bytes(p.try_into().unwrap()))
                    .unwrap_or(0);
                let label = name.trim().to_lowercase();
                let title = label
                    .split(['\n', '·'])
                    .next()
                    .unwrap_or("")
                    .split(" - ")
                    .next()
                    .unwrap_or("")
                    .trim();
                let app = self
                    .apps
                    .iter()
                    .find(|a| a.name.eq_ignore_ascii_case(title));
                let high = if size < 64 {
                    let running = self
                        .tasks
                        .iter()
                        .find(|t| t.name.eq_ignore_ascii_case(title));
                    app.or(running)
                        .and_then(|a| a.launcher_icon())
                        .filter(|img| img.bitmap_width() >= 32)
                } else {
                    None
                };
                let icon = high.or_else(|| Image::thumbnail_bytes(&data, size.clamp(1, 64) as i32));
                (name, icon)
            })
            .collect()
    }
    pub fn load_icons(&mut self) {
        if self.icons.len() > 125 {
            self.icons.clear()
        }
        let mut requested = self
            .results()
            .into_iter()
            .skip(self.scroll)
            .take(16)
            .collect::<Vec<_>>();
        if self.is_launcher() {
            if self.start_icons.len() > 48 {
                self.start_icons.clear();
            }
            let count = if self.panel == "start" && self.query.trim().is_empty() {
                16
            } else {
                6
            };
            for a in requested
                .iter()
                .take(count)
                .filter_map(|i| self.apps.get(*i))
            {
                if !self.cfg.s("bar-icons").lines().any(|line| {
                    line.split_once('\t')
                        .is_some_and(|(path, _)| path == a.path)
                }) {
                    self.start_icons
                        .entry(a.path.clone())
                        .or_insert_with(|| a.launcher_icon());
                }
            }
        }
        if self.panel == "notes" {
            for note in self
                .notes
                .iter()
                .skip(self.scroll)
                .take(self.note_layout().1)
            {
                if let Some(i) = self.apps.iter().position(|a| {
                    a.name.eq_ignore_ascii_case(&note.app)
                        || (!note.app_id.is_empty() && a.path.eq_ignore_ascii_case(&note.app_id))
                }) {
                    requested.push(i)
                }
            }
        }
        let pins = self.cfg.list("bar-pins");
        requested.extend(
            self.apps
                .iter()
                .enumerate()
                .filter_map(|(i, a)| pins.contains(&a.path).then_some(i)),
        );
        for a in requested
            .iter()
            .filter_map(|i| self.apps.get(*i))
            .chain(self.tasks.iter())
        {
            let key = icon_key(a);
            if self.icons.contains_key(&key) {
                continue;
            }
            let path = self
                .cfg
                .s("bar-icons")
                .lines()
                .filter_map(|v| v.split_once('\t'))
                .find(|(k, _)| *k == a.path)
                .map(|(_, v)| v);
            let bar_icon = || {
                if a.hwnd != 0 || pins.contains(&a.path) {
                    a.launcher_icon().filter(|v| v.bitmap_width() >= 48)
                } else {
                    None
                }
            };
            if let Some(img) = path
                .and_then(Image::file)
                .or_else(bar_icon)
                .or_else(|| a.icon())
            {
                self.icons.insert(key, img);
            }
        }
    }
}
fn icon_key(a: &App) -> String {
    if a.hwnd != 0 {
        format!("{}:{}", a.pid, a.hwnd)
    } else {
        a.path.clone()
    }
}
#[derive(Clone, Debug)]
pub struct Hit {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: String,
}
impl Hit {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
pub struct Ui<'a> {
    g: &'a Canvas,
    s: &'a State,
    c: &'a Config,
    hot: (i32, i32),
    hits: Vec<Hit>,
    optical: bool,
    scope: &'static str,
    ink: u32,
    muted: u32,
    accent: u32,
}
pub fn key(k: &str) -> (&'static str, &'static str) {
    match k {
        "bar" => ("BarBg", "bar"),
        "island" => ("Island", "island"),
        "hud" => ("Hud", "monitor"),
        "file" => ("Preview", "settings"),
        "widget" => ("Base", "widget"),
        "demo" => ("Shade", "settings"),
        "notes" => ("Panel", "notes"),
        "app" | "tray" | "overflow" | "music-menu" | "sources" | "speakers" => ("Tray", "tray"),
        "power" => ("StartBg", "launcher"),
        "start" | "search" | "all" | "hidden" => ("StartBg", "launcher"),
        "quick" | "bt" | "wifi" | "clip" | "tools" | "mixer" | "arrange" => ("Panel", "controls"),
        _ => ("Base", "settings"),
    }
}
pub fn radius(k: &str, c: &Config) -> i32 {
    match k {
        "bar" => c.n("radius", 12),
        "island" => 20,
        "app" | "tray" | "speakers" | "sources" | "music-menu" => 8,
        "start" if !glass(k, c) => 18,
        "search" | "all" | "hidden" | "power" if !glass(k, c) => 16,
        "widget" => 0,
        "hud" => 11,
        _ => c.n("curve", 16),
    }
    .clamp(0, 30)
}
pub fn glass(k: &str, c: &Config) -> bool {
    #[cfg(test)]
    if k == "calibration" {
        return false;
    }
    k != "widget" && (k != "hud" || c.n("shade", 0) > 0) && c.on("glass") && c.on(key(k).1)
}
pub fn draw(g: &mut Canvas, s: &State, k: &str, hot: (i32, i32)) -> Vec<Hit> {
    draw_panel(g, s, k, hot, false)
}
pub fn draw_panel(g: &mut Canvas, s: &State, k: &str, hot: (i32, i32), optical: bool) -> Vec<Hit> {
    let hits = draw_layer(g, s, k, hot, optical);
    if k != "island" && g.classic_style.get() {
        // Apply coverage once, after all sidebars, footers and previews have painted.
        let r = radius(k, &s.cfg).min(g.w / 2).min(g.h / 2);
        for y in 0..r {
            for x in 0..r {
                let d = (r - x) as f32 - 0.5;
                let e = (r - y) as f32 - 0.5;
                let a =
                    ((r as f32 + 0.5 - (d * d + e * e).sqrt()).clamp(0., 1.) * 255.).round() as u32;
                if a == 255 {
                    continue;
                }
                for row in [y, g.h - 1 - y] {
                    for col in [x, g.w - 1 - x] {
                        let p = &mut g.data[(row * g.w + col) as usize];
                        let ch = |shift: u32| (((*p >> shift) & 255) * a + 127) / 255;
                        *p = (a << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0);
                    }
                }
            }
        }
    }
    hits
}
pub fn draw_layer(g: &Canvas, s: &State, k: &str, hot: (i32, i32), optical: bool) -> Vec<Hit> {
    #[cfg(test)]
    if k == "calibration" {
        crate::optics_check::pattern(g, s.cursor as i32);
        return vec![];
    }
    let c = &s.cfg;
    let (bg, scope) = key(k);
    g.classic_style
        .set(!glass(k, c) && !matches!(k, "widget" | "hud"));
    let _ = g.labels.set(s.labels.clone());
    g.private_from.set(match k {
        "notes" => s.note_layout().0 + 120,
        "clip" | "file" | "Locations" | "speakers" | "wifi" | "bt" => 0,
        _ => i32::MAX,
    });
    let a = match k {
        "widget" => 0,
        "hud" => c.n("shade", 0),
        _ if !glass(k, c) => 100,
        "bar" => c.n("dockTint", 0),
        _ => c.n("opacity", 76),
    }
    .clamp(0, 100);
    let r = radius(k, c);
    if a > 0 && !optical && !(k == "bar" && glass(k, c)) {
        if k != "island" && g.classic_style.get() {
            g.rect(0, 0, g.w, g.h, 0, c.c(bg));
        } else if k == "island" && g.classic_style.get() {
            g.rect(0, 0, g.w, g.h, r, blend(c.c(bg), c.c("Rim"), 20, 255));
            g.rect(1, 1, g.w - 2, g.h - 2, r - 1, c.c(bg));
        } else if k == "island" && !c.s("Rim").is_empty() {
            g.rect(0, 0, g.w, g.h, r, alpha(c.c("Rim"), 82));
            g.rect(1, 1, g.w - 2, g.h - 2, r - 1, alpha(c.c(bg), 255 * a / 100));
        } else {
            g.rect(0, 0, g.w, g.h, r, alpha(c.c(bg), 255 * a / 100));
        }
        if glass(k, c) {
            let shine = c.n("shine", 28).clamp(0, 85);
            if shine > 0 {
                for i in 0..(g.h / 4).clamp(8, 50) {
                    let shade = shine * 8 / (8 + i * 2);
                    let px = if i < r {
                        r - (((r * r - (r - i) * (r - i)) as f32).sqrt() as i32)
                    } else {
                        0
                    };
                    g.rect(px, i, g.w - 2 * px, 1, 0, alpha(c.c("GlassLight"), shade));
                }
                g.rect(r, 0, g.w - r * 2, 1, 0, alpha(c.c("GlassLight"), shine * 3));
            }
            if c.n("lens", 34) > 0 {
                g.rect(
                    0,
                    0,
                    g.w,
                    g.h,
                    r,
                    alpha(c.c("GlassTint"), c.n("lens", 34) / 4),
                );
            }
        }
    }
    let (ink, muted, accent) = match scope {
        "launcher" => ("StartText", "Muted", "Primary"),
        "settings" => ("Main", "Muted", "Primary"),
        "bar" => ("BarInk", "BarIdle", "BarAccent"),
        "island" => ("Head", "Detail", "Level"),
        "tray" => ("TrayText", "TrayHint", "TrayIcon"),
        _ => ("PanelText", "PanelMuted", "Accent"),
    };
    let mut u = Ui {
        g,
        s,
        c,
        hot,
        hits: vec![],
        scope,
        optical,
        ink: c.c(ink),
        muted: c.c(muted),
        accent: c.c(accent),
    };
    match k {
        "bar" if glass(k, c) => u.dock(),
        "bar" => u.bar(),
        "overflow" => u.overflow(),
        "widget" | "hud" | "island" => u.desktop(k),
        "file" => u.file(),
        "demo" => u.demo(),
        _ => match scope {
            "controls" => u.deck(k),
            "notes" => u.center(),
            "launcher" if k != "power" => u.launcher(k),
            "launcher" | "tray" => u.menu(k),
            _ => u.settings(k),
        },
    }
    if !s.notice.is_empty() && k == s.panel {
        u.frost([18, g.h - 46, g.w - 36, 36], 9, c.c("Selected"), false);
        g.txt(&s.notice, 26, g.h - 46, g.w - 52, 36, 13, c.c("Main"), 1);
    }
    u.hits
}
impl Ui<'_> {
    fn translucent(&self, rgb: u32, opacity: i32) -> u32 {
        if self.optical {
            alpha(rgb, opacity)
        } else {
            rgb
        }
    }
    fn frost(&self, [x, y, w, h]: [i32; 4], radius: i32, base: u32, hot: bool) {
        if !self.optical {
            self.g.rect(x, y, w, h, radius, base);
            return;
        }
        let radius = if h <= 55 {
            (w.min(h) / 2).max(1)
        } else {
            (radius + 11).min(w.min(h) / 2)
        };
        self.g.lenses.borrow_mut().push([x, y, w, h, radius]);
        let tint = self.c.c("GlassLight");
        let shine = self.c.n("shine", 28).clamp(0, 85);
        self.g
            .rect(x, y, w, h, radius, alpha(base, if hot { 37 } else { 11 }));
        if shine > 0 {
            self.g.rect(
                x,
                y,
                w,
                h,
                radius,
                alpha(tint, if hot { shine * 3 / 4 } else { shine / 3 }),
            )
        }
    }
    fn tinted(&self, [x, y, w, h]: [i32; 4], r: i32, base: u32, hot: bool) {
        if self.optical {
            self.frost([x, y, w, h], r, base, hot);
            self.g.rect(
                x,
                y,
                w,
                h,
                w.min(h) / 2,
                alpha(base, if hot { 202 } else { 180 }),
            );
        } else {
            self.g.rect(x, y, w, h, r, base);
        }
    }
    fn knob(&self, x: i32, y: i32, r: i32, color: u32, toggle: bool) {
        if self.optical {
            self.g.knobs.borrow_mut().push(crate::paint::Knob {
                x,
                y,
                r: r + 2,
                color,
                toggle,
            });
        } else {
            self.g.rect(x - r, y - r, 2 * r, 2 * r, r, color);
        }
    }
    fn hit(&mut self, x: i32, y: i32, w: i32, h: i32, id: &str) -> bool {
        let v = Hit {
            x,
            y,
            w,
            h,
            action: id.to_string(),
        };
        let hot = v.contains(self.hot.0, self.hot.1);
        self.hits.push(v);
        hot
    }
    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, id: &str, on: bool) {
        let hot = self.hit(x, y, w, h, id);
        if hot || on {
            self.frost(
                [x, y, w, h],
                8,
                match (self.scope, hot, on) {
                    ("tray", true, _) => self.c.c("TrayHover"),
                    ("widget", true, _) => alpha(self.c.c("MusicHover"), 80),
                    ("island", true, _) => alpha(self.c.c("IslandHover"), 95),
                    ("bar", true, _) => self.c.c("BarHover"),
                    ("settings", false, true) if id.starts_with("profile:") => self.c.c("Profile"),
                    ("controls" | "notes", true, true) => self.c.c("ActiveHover"),
                    ("controls" | "notes", false, true) => self.c.c("Active"),
                    _ => self.c.c(if hot { "PanelHover" } else { "Selected" }),
                },
                hot,
            )
        }
        let icon = label.starts_with('\u{e000}')
            || label
                .chars()
                .next()
                .is_some_and(|x| ('\u{e000}'..='\u{f8ff}').contains(&x));
        self.g.txt(
            self.c.tr(label),
            x + 2,
            y,
            w - 4,
            h,
            if icon {
                -17
            } else if label == "✿" {
                26
            } else {
                14
            },
            match (self.scope, id) {
                ("widget", "play") => self.c.c("Play"),
                ("widget", "prev" | "next") => self.c.c("Skip"),
                ("island", "play") => self.c.c("IslandPlay"),
                ("island", "prev" | "next") => self.c.c("IslandSkip"),
                ("island", "go:speakers") => self.c.c("Sound"),
                ("island", _) if icon => self.c.c("Symbol"),
                ("controls" | "notes", _) if icon => self.c.c("Paper"),
                _ if on => self.accent,
                _ => self.ink,
            },
            1,
        );
    }
    fn icon(&self, a: &App, x: i32, y: i32, size: i32) {
        let high = if self.scope == "launcher" {
            self.s.start_icons.get(&a.path).and_then(Option::as_ref)
        } else {
            None
        };
        if let Some(b) = high.or_else(|| self.s.icons.get(&icon_key(a))) {
            self.g.image(b, x, y, size, size)
        } else {
            self.g.txt("\u{e8a7}", x, y, size, size, -20, self.muted, 1)
        }
    }
    fn classic_bar_button(&mut self, x: i32, w: i32, id: &str) -> bool {
        let hot = self.hit(x, 0, w, 48, id);
        if hot {
            self.g.rect(
                x + 1,
                4,
                w - 2,
                40,
                self.c.n("radius", 12).clamp(3, 10),
                alpha(self.c.c("BarHover"), 150),
            );
        }
        hot
    }
    fn overflow(&mut self) {
        let s = self.s;
        let g = self.g;
        let mut label = ["Hidden icons", "Ukryte ikony", "Icônes masquées"][s.cfg.lang];
        let count = s.overflow.len();
        let start = s.scroll.min(count.saturating_sub(30));
        for (i, (name, img)) in s.overflow.iter().enumerate().skip(start).take(30) {
            let j = (i - start) as i32;
            let x = 12 + j % 5 * 46;
            let y = 12 + j / 5 * 46;
            let hot = self.hit(x, y, 46, 46, &format!("tray-item:{i}"));
            if hot {
                label = name.lines().next().unwrap_or("").trim();
                self.frost([x + 2, y + 2, 42, 42], 10, self.c.c("TrayHover"), true);
            }
            if let Some(icon) = img {
                let side = icon.bitmap_width().clamp(1, 26);
                let inset = (46 - side) / 2;
                g.image(icon, x + inset, y + inset, side, side)
            } else {
                let icon = if name.contains("Bluetooth") {
                    Some("\u{e702}")
                } else if name.contains("Safely") {
                    Some("\u{e88e}")
                } else {
                    None
                };
                if let Some(icon) = icon {
                    g.txt(icon, x, y, 46, 46, -19, self.ink, 1)
                } else {
                    let short = name
                        .trim()
                        .chars()
                        .take(2)
                        .collect::<String>()
                        .to_uppercase();
                    g.bold(&short, [x, y, 46, 46], 14, self.ink, 1)
                }
            }
        }
        let y = g.h - 42;
        if self.optical {
            self.frost([10, y - 2, 234, 36], 18, self.c.c("Tray"), false);
        }
        if count == 0 {
            self.button(12, 12, 230, 42, "Windows taskbar", "native-icons", false);
        }
        g.txt(label, 16, y, 184, 34, 13, self.ink, 0);
        self.button(206, y, 34, 34, "\u{e8a7}", "native-icons", false);
    }
    fn bar(&mut self) {
        let s = self.s;
        let c = self.c;
        let w = self.g.w;
        let classic = self.g.classic_style.get();
        let mut right;
        let network = if s.live.wired.as_ref().is_some_and(|v| v.connected) {
            "\u{e839}"
        } else {
            "\u{e9e9}"
        };
        if classic {
            right = w - 44;
            let hot = self.classic_bar_button(right, 37, "native");
            self.g.txt(
                "\u{e7f4}",
                right,
                0,
                37,
                48,
                -18,
                if hot { self.accent } else { self.ink },
                1,
            );
            if c.on("clock") {
                right -= 87;
                self.classic_bar_button(right, 87, "go:notes");
                let now = Local::now();
                let date = c.on("showDate");
                self.g.bold(
                    &now.format("%H:%M").to_string(),
                    [
                        right,
                        if date { 5 } else { 9 },
                        87,
                        if date { 21 } else { 30 },
                    ],
                    13,
                    self.ink,
                    1,
                );
                if date {
                    let month = c
                        .tr(&now.format("%B").to_string())
                        .chars()
                        .take(3)
                        .collect::<String>();
                    self.g.txt(
                        &format!("{} {}", now.format("%-d"), month),
                        right,
                        24,
                        87,
                        21,
                        11,
                        self.ink,
                        1,
                    );
                }
            }
            if c.on("quick") {
                right -= 66;
                self.classic_bar_button(right, 66, "go:quick");
                self.g.txt(network, right + 1, 0, 34, 48, -17, self.ink, 1);
                self.g.txt(
                    if s.live.muted || s.live.volume == 0 {
                        "\u{e74f}"
                    } else {
                        "\u{e767}"
                    },
                    right + 28,
                    0,
                    34,
                    48,
                    -17,
                    self.ink,
                    1,
                );
            }
        } else {
            right = w - 10;
            self.button(right - 32, 6, 32, 36, "\u{e7f4}", "native", false);
            right -= 34;
            if c.on("clock") {
                right -= 85;
                let now = Local::now();
                self.g.txt(
                    &now.format("%H:%M").to_string(),
                    right,
                    if c.on("showDate") { 3 } else { 12 },
                    85,
                    24,
                    14,
                    self.ink,
                    1,
                );
                if c.on("showDate") {
                    self.g.txt(
                        &now.format("%d %b").to_string(),
                        right,
                        24,
                        85,
                        21,
                        12,
                        self.muted,
                        1,
                    )
                }
                self.hit(right, 0, 85, 48, "go:notes");
            }
            if c.on("quick") {
                right -= 68;
                self.button(right, 6, 34, 36, network, "go:quick", false);
                self.button(
                    right + 34,
                    6,
                    34,
                    36,
                    if s.live.muted { "\u{e74f}" } else { "\u{e767}" },
                    "go:quick",
                    false,
                );
            }
        }
        right -= 38;
        if classic {
            self.classic_bar_button(right, 36, "overflow");
            self.g.txt("\u{e70e}", right, 0, 36, 48, -13, self.ink, 1);
        } else {
            self.button(right, 6, 36, 36, "\u{e70e}", "overflow", false);
        }
        let (slots, pin_count) = s.bar_slots();
        let sz = c.n("size", 27).clamp(16, 36);
        let pitch = sz + c.n("gap", 9).clamp(2, 20) * 2;
        let icon_pitch = pitch;
        let pitch = if c.on("labels") {
            pitch.max(if classic { 124 } else { 136 })
        } else {
            pitch
        };
        let base = if classic {
            48 + 41 * i32::from(c.on("search"))
        } else if c.on("search") {
            88
        } else {
            44
        };
        let count = ((right - base - 90) / pitch).max(1) as usize;
        let overflow = slots.len() > count;
        let start = s.bar_page.min(slots.len().saturating_sub(count));
        let span = |running: bool| {
            if classic && !running {
                icon_pitch
            } else {
                pitch
            }
        };
        let shown = slots.iter().skip(start).take(count);
        let divider = classic && start < pin_count && start + shown.len() > pin_count;
        let used = base
            + shown
                .clone()
                .map(|(_, _, t)| span(t.is_some()))
                .sum::<i32>()
            + if overflow { 64 } else { 0 }
            + if divider { 11 } else { 0 };
        let mut x = if c.on("center") {
            ((w - used) / 2).min(right - used - 6).max(6)
        } else {
            6
        };
        if classic {
            x = if c.on("center") {
                ((w - used) / 2).min(right - used - 19).max(9)
            } else {
                9
            };
            let hot = self.classic_bar_button(x, 48, "go:start");
            self.g.flower(x + 24, 24, 12 + i32::from(hot), self.accent);
            x += 48;
            if c.on("search") {
                let hot = self.classic_bar_button(x, 41, "go:search");
                self.g
                    .magnifier(x + 20, 24, 1.02, if hot { self.accent } else { self.ink });
                x += 41;
            }
        } else {
            if self.hit(x, 4, 43, 40, "go:start") {
                self.frost([x, 4, 43, 40], 9, c.c("BarHover"), true)
            }
            self.g.flower(x + 21, 24, 12, self.ink);
            x += 44;
            if c.on("search") {
                self.button(x, 4, 43, 40, "\u{e721}", "go:search", false);
                x += 44
            }
        }
        if overflow {
            self.button(x, 6, 32, 36, "\u{e76b}", "left", false);
            x += 32
        }
        for (j, (a, id, running)) in shown.enumerate() {
            if divider && j + start == pin_count {
                self.g.rect(x + 5, 14, 1, 20, 0, alpha(self.ink, 110));
                x += 11;
            }
            let pitch = span(running.is_some());
            let on = running.is_some_and(|t| t.hwnd == s.fg);
            let hot = self.hit(x, 1, pitch, 46, id);
            if self.optical && (hot || on) {
                self.frost([x + 1, 4, pitch - 2, 40], 9, c.c("BarHover"), hot)
            } else if hot || on {
                self.g.rect(
                    x + 1,
                    4,
                    pitch - 2,
                    40,
                    9,
                    alpha(
                        c.c("BarHover"),
                        if classic {
                            150 * i32::from(hot) + 82 * i32::from(on)
                        } else if hot {
                            195
                        } else {
                            115
                        },
                    ),
                );
            }
            let size = sz + if hot && c.on("glow") { 2 } else { 0 };
            self.icon(
                a,
                x + if classic {
                    (icon_pitch - size) / 2
                } else if c.on("labels") {
                    6
                } else {
                    (pitch - size) / 2
                },
                (48 - size) / 2,
                size,
            );
            if classic && c.on("labels") {
                if let Some(window) = running {
                    self.g.txt(
                        &window.name,
                        x + icon_pitch,
                        0,
                        pitch - icon_pitch - 6,
                        48,
                        12,
                        self.ink,
                        0,
                    );
                }
            } else if c.on("labels") {
                self.g.txt(
                    &a.name,
                    x + sz + 12,
                    0,
                    pitch - sz - 16,
                    46,
                    12,
                    self.ink,
                    0,
                )
            }
            if running.is_some() {
                let len = if on { 20 } else { 7 };
                self.g.rect(
                    x + (pitch - len) / 2,
                    43,
                    len,
                    3,
                    1,
                    if on { self.accent } else { self.muted },
                )
            }
            x += pitch;
        }
        if overflow {
            self.button(x, 6, 32, 36, "\u{e76c}", "right", false)
        }
    }
    fn demo(&mut self) {
        let g = self.g;
        self.button(21, 19, 192, 42, "Back to settings", "go:Desktop", false);
        self.button(824, 18, 42, 42, "\u{e711}", "close", false);
        for (name, x, y, w, h) in [
            ("widget", 260, 152, 360, 350),
            ("island", 319, 78, 254, 34),
            ("bar", 0, 574, 892, 48),
        ] {
            let mut layer = Canvas::new(w, h);
            draw(&mut layer, self.s, name, (-1, -1));
            g.blit(&layer, x, y);
        }
        self.button(254, 501, 174, 42, "Start menu", "go:start", true);
        self.button(455, 501, 180, 42, "Quick settings", "go:quick", true);
    }
    fn file(&mut self) {
        let s = self.s;
        self.g
            .txt(&s.filename, 25, 13, 763, 44, 17, self.c.c("PreviewText"), 0);
        self.button(827, 12, 43, 43, "\u{e711}", "close", false);
        if let Some(img) = &s.file {
            img.fit(self.g, 18, 60, 856, 523)
        } else {
            for (i, line) in s.text.iter().skip(s.scroll).take(22).enumerate() {
                self.g.txt(
                    line,
                    25,
                    65 + i as i32 * 24,
                    840,
                    24,
                    14,
                    self.c.c("PreviewText"),
                    0,
                )
            }
        }
    }
}
pub fn color_key(idx: usize) -> &'static str {
    NAMES.lines().nth(idx).unwrap().split('|').next().unwrap()
}
pub fn wheel(x: i32, y: i32, v: u32) -> u32 {
    let h = (y as f32).atan2(x as f32).to_degrees().rem_euclid(360.) / 60.;
    let s = (x as f32).hypot(y as f32).min(107.) / 107.;
    let f = |i: f32| {
        let a = (i + h) % 6.;
        (v as f32 * (1. - s * a.min(4. - a).clamp(0., 1.))) as u32
    };
    f(5.) << 16 | f(3.) << 8 | f(1.)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_picker_extremes() {
        assert_eq!(wheel(0, 0, 255), 0xffffff);
        assert_eq!(wheel(107, 0, 255), 0xff0000);
        assert_eq!(wheel(-107, 0, 255), 0x00ffff);
        assert_eq!(wheel(i16::MIN.into(), i16::MIN.into(), 0), 0);
    }
    #[test]
    fn original_hub_and_notifications() {
        let mut s = State::new(true, (1920, 1080));
        s.cfg.set("glass", false);
        s.cfg.set("hidden-apps", "0");
        s.cfg.set(
            "favorites",
            (1..=12)
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        );
        s.apps = (0..24)
            .map(|i| App {
                name: format!("App {i}"),
                path: i.to_string(),
                hwnd: 0,
                pid: 0,
            })
            .collect();
        s.panel = "start".into();
        assert_eq!(s.results(), (1..=16).collect::<Vec<_>>());
        for (cursor, step) in [(0, 6), (6, 6), (11, 2), (12, 2), (13, 2)] {
            s.cursor = cursor;
            assert_eq!(s.launcher_step(1), step);
        }
        s.cfg.set("favorites", "");
        assert_eq!(s.results(), vec![1, 2, 3, 4]);
        s.panel = "notes".into();
        for (height, expanded, rows) in [
            (778, false, 5),
            (778, true, 3),
            (380, false, 1),
            (560, true, 1),
        ] {
            s.note_height = height;
            s.calendar = expanded;
            assert_eq!(dims("notes", &s), (378, height));
            let (top, n, stride) = s.note_layout();
            assert_eq!(n, rows);
            assert!(top + 141 + stride * n as i32 <= height);
        }
        s.cfg.set("glass", true);
        s.cfg.set("notes", true);
        s.calendar = false;
        s.note_height = 778;
        assert_eq!(dims("notes", &s), (410, 660));
    }
    #[test]
    fn hub_palette_and_corners() {
        crate::paint::start();
        let mut s = State::new(true, (1920, 1080));
        s.cfg.set("glass", false);
        s.cfg.set("curve", 0);
        s.tab = 2;
        for (i, color) in [(0, 0x163452), (2, 0x693844), (4, 0xaabbcc)] {
            s.color = i;
            s.edit_color(Some(color));
        }
        assert_eq!(s.cfg.c("StartText"), 0xaabbcc);
        s.tab = 1;
        s.color = 16;
        s.edit_color(Some(0x447755));
        assert_eq!(s.cfg.c("Field"), 0x693844);
        for k in ["start", "search", "all", "hidden", "power"] {
            s.panel = k.into();
            let mut g = Canvas::new(520, 510);
            draw(&mut g, &s, k, (-1, -1));
            let pixel = |x: usize, y: usize| g.data[y * 520 + x];
            for (x, y) in [(0, 0), (519, 0), (0, 509), (519, 509)] {
                assert_eq!(pixel(x, y), 0);
            }
            if k != "power" {
                assert_eq!(pixel(24, 70), 0xff163452);
                assert_eq!(pixel(400, 42), 0xff447755);
                assert_eq!(pixel(24, 500), 0xff693844);
                for y in 0..16 {
                    for x in 0..16 {
                        assert_eq!(pixel(x, y) >> 24, pixel(x, 509 - y) >> 24);
                        assert_eq!(pixel(x, y) >> 24, pixel(519 - x, y) >> 24);
                    }
                }
            }
        }
    }
    #[test]
    fn menu_layout() {
        let mut s = State::new(true, (1920, 1080));
        s.cfg.set("favorites", "a\nb");
        s.cfg.set("hidden-apps", "b");
        s.apps = ["a", "b", "c"]
            .map(|v| App {
                name: v.into(),
                path: v.into(),
                hwnd: 0,
                pid: 0,
            })
            .into();
        s.panel = "start".into();
        s.cfg.set("glass", true);
        s.cfg.set("launcher", true);
        assert_eq!(s.results(), vec![0, 2]);
        s.cfg.set("glass", false);
        assert_eq!(s.results(), vec![0, 2]);
        assert_eq!(dims("start", &s), dims("search", &s));
        s.panel = "search".into();
        s.query = "C".into();
        assert_eq!(s.results(), vec![2]);
        s.query.clear();
        s.panel = "hidden".into();
        assert_eq!(s.results(), vec![1]);
    }
}
