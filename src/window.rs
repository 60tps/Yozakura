use crate::optics::{self, Lens, Profile};
use crate::{glass::*, paint::*, ui::*};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    mem::*,
    ptr::*,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
thread_local! {
static EVENTS:RefCell<VecDeque<(isize,u32,usize,isize)>>=const{RefCell::new(VecDeque::new())};
static WIN:Cell<u16>=const{Cell::new(0)};
static MASK:Cell<u16>=const{Cell::new(0)};
}
pub fn next() -> Option<(isize, u32, usize, isize)> {
    EVENTS.with(|q| q.borrow_mut().pop_front())
}
fn event(h: HWND, m: u32, w: usize, l: isize) {
    EVENTS.with(|q| q.borrow_mut().push_back((h as _, m, w, l)))
}
pub fn init() {
    unsafe {
        let c = WNDCLASSW {
            lpfnWndProc: Some(wnd),
            hInstance: GetModuleHandleW(null()),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: windows_sys::w!("YozakuraRustWindow"),
            ..zeroed()
        };
        RegisterClassW(&c);
    }
}
pub const ACT: u32 = WM_APP + 10;
pub const TRAY: u32 = WM_APP + 11;
unsafe extern "system" fn wnd(h: HWND, m: u32, w: usize, l: isize) -> LRESULT {
    match m {
        WM_ACTIVATE if w & 65535 == 0 => {
            event(h, WM_ACTIVATE, w, l);
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut p = zeroed();
            BeginPaint(h, &mut p);
            EndPaint(h, &p);
            event(h, m, w, l);
            return 0;
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            SetCapture(h);
            event(h, m, w, l);
            return 0;
        }
        WM_LBUTTONUP | WM_RBUTTONUP => {
            // ReleaseCapture synchronously sends WM_CAPTURECHANGED. Queue the commit first.
            event(h, m, w, l);
            ReleaseCapture();
            return 0;
        }
        WM_CAPTURECHANGED => event(h, m, w, l),
        WM_MOUSEMOVE => {
            let mut info = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut info);
            event(h, m, w, l);
            return 0;
        }
        WM_CHAR | WM_KEYDOWN | WM_HOTKEY | WM_CLOSE | WM_MOUSEWHEEL | WM_KILLFOCUS
        | WM_DISPLAYCHANGE | 0x2a3 | TRAY | ACT => {
            event(h, m, w, l);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, m, w, l)
}
unsafe extern "system" fn keys(code: i32, msg: usize, l: isize) -> isize {
    if code >= 0 {
        let key = &*(l as *const KBDLLHOOKSTRUCT);
        if key.flags & LLKHF_INJECTED == 0 {
            let k = key.vkCode as u16;
            let up = key.flags & LLKHF_UP != 0;
            if !up
                && (k == VK_SNAPSHOT
                    || (k == 83
                        && GetAsyncKeyState(VK_SHIFT as _) < 0
                        && (WIN.get() != 0
                            || GetAsyncKeyState(VK_LWIN as _) < 0
                            || GetAsyncKeyState(VK_RWIN as _) < 0)))
            {
                optics::begin_shot();
            }
            if (k == VK_LWIN || k == VK_RWIN) && up && WIN.get() == u16::MAX {
                WIN.set(0);
                return 1;
            }
            if MASK.get() == k && k != 0 {
                if up {
                    MASK.set(0)
                }
                return 1;
            }
            if k == VK_ESCAPE
                && !up
                && GetAsyncKeyState(VK_CONTROL as _) < 0
                && GetAsyncKeyState(VK_SHIFT as _) >= 0
            {
                MASK.set(k);
                event(null_mut(), WM_HOTKEY, 9, 0);
                return 1;
            }
            if k == VK_LWIN || k == VK_RWIN {
                if !up {
                    if WIN.get() == 0 && GetAsyncKeyState(VK_MENU as _) >= 0 {
                        WIN.set(k);
                        return 1;
                    }
                    if WIN.get() == k {
                        return 1;
                    }
                } else if WIN.get() == k {
                    WIN.set(0);
                    event(null_mut(), WM_HOTKEY, 9, 0);
                    return 1;
                }
            } else if !up && WIN.get() != 0 && WIN.get() != u16::MAX {
                let ctrl = GetAsyncKeyState(VK_CONTROL as _) < 0;
                if matches!(k, VK_CONTROL | VK_LCONTROL | VK_RCONTROL) {
                    return CallNextHookEx(null_mut(), code, msg, l);
                }
                let id = match (k, ctrl) {
                    (83, false) => 8,
                    (65, false) => 20,
                    (86, false) => 22,
                    (86, true) => 21,
                    (78, false) => 23,
                    _ => 0,
                };
                if id != 0
                    && GetAsyncKeyState(VK_SHIFT as _) >= 0
                    && GetAsyncKeyState(VK_MENU as _) >= 0
                {
                    MASK.set(k);
                    event(null_mut(), WM_HOTKEY, id, 0);
                    WIN.set(u16::MAX);
                    return 1;
                }
                let held = WIN.replace(0);
                keybd_event(held as u8, 0, KEYEVENTF_EXTENDEDKEY, 0);
            }
        }
    }
    CallNextHookEx(null_mut(), code, msg, l)
}
pub struct Keys {
    hook: HHOOK,
    hwnd: HWND,
}
impl Keys {
    pub fn active(&self) -> bool {
        !self.hook.is_null()
    }
    pub unsafe fn new(hwnd: HWND, alt: bool, routes: bool) -> Self {
        for (id, k) in [
            (1, VK_LEFT),
            (2, VK_SPACE),
            (3, VK_RIGHT),
            (4, 87),
            (5, 80),
            (6, 73),
            (7, 89),
            (9, VK_HOME),
            (10, 71),
            (11, 70),
            (20, 81),
            (21, 66),
            (22, 86),
            (27, 75),
            (24, 85),
            (25, 74),
            (29, 84),
        ] {
            RegisterHotKey(hwnd, id, MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, k as _);
        }
        if alt {
            RegisterHotKey(hwnd, 8, MOD_NOREPEAT | MOD_ALT, VK_SPACE as _);
        }
        Self {
            hwnd,
            hook: if routes {
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(keys), GetModuleHandleW(null()), 0)
            } else {
                null_mut()
            },
        }
    }
}
impl Drop for Keys {
    fn drop(&mut self) {
        unsafe {
            UnhookWindowsHookEx(self.hook);
            for id in 1..=29 {
                UnregisterHotKey(self.hwnd, id);
            }
        }
    }
}
// Only differing ink pixels survive until the hover settles. Never cache desktop samples.
struct Fade {
    since: Instant,
    pixels: Vec<(usize, u32, u32)>,
}
impl Fade {
    fn apply(&self, data: &mut [u32], progress: f32) {
        let t = (256. * (1. - (1. - progress).powi(3))).round() as u32;
        for &(i, a, b) in &self.pixels {
            let channels = |a: u32, b: u32| {
                (((a & 0xff00ff) * (256 - t) + (b & 0xff00ff) * t) >> 8) & 0xff00ff
            };
            data[i] = channels(a, b) | (channels(a >> 8, b >> 8) << 8);
        }
    }
}
pub struct Window {
    fade: Option<Fade>,
    closing: Option<Instant>,
    pub hover_changed: bool,
    pub h: HWND,
    pub name: String,
    pub hits: Vec<Hit>,
    pub hot: (i32, i32),
    pub dirty: bool,
    pub visible: bool,
    pub pane: Option<Pane>,
    pub lens: Option<Lens>,
    pub retry_lens: Option<Instant>,
    ink: Option<Canvas>,
    dock: crate::ui::DockMotion,
    shine_pos: (i32, i32),
    pub touch: optics::Touch,
    last_view: String,
    pub light_moving: bool,
    last_glint: Instant,
    pub born: Instant,
    pub rect: [i32; 4],
    pub offscreen: bool,
    pub fault: bool,
}
impl Drop for Window {
    fn drop(&mut self) {
        self.lens = None;
        self.pane = None;
        unsafe {
            DestroyWindow(self.h);
        }
    }
}
impl Window {
    pub unsafe fn new(name: &str, offscreen: bool) -> Self {
        let child = name == "widget" && !offscreen;
        let parent = if child {
            crate::shell::find("Progman")
        } else {
            null_mut()
        };
        let sx = if name == "panel" {
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST
        } else {
            WS_EX_TOOLWINDOW
                | WS_EX_NOACTIVATE
                | if child { 0 } else { WS_EX_TOPMOST }
                | if name == "hud" { WS_EX_TRANSPARENT } else { 0 }
        };
        let h = CreateWindowExW(
            sx | WS_EX_LAYERED,
            windows_sys::w!("YozakuraRustWindow"),
            wide(&format!("Yozakura Rust · {name}")).as_ptr(),
            if child { WS_CHILD } else { WS_POPUP },
            -16000,
            -16000,
            1,
            1,
            parent,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        DwmSetWindowAttribute(
            h,
            DWMWA_BORDER_COLOR as _,
            &0xfffffffeu32 as *const _ as _,
            4,
        );
        Self {
            fade: None,
            closing: None,
            hover_changed: false,
            h,
            name: name.into(),
            hits: vec![],
            hot: (-1, -1),
            dirty: true,
            visible: false,
            pane: None,
            lens: None,
            retry_lens: None,
            ink: None,
            dock: Default::default(),
            shine_pos: (-1, -1),
            touch: Default::default(),
            last_view: String::new(),
            light_moving: false,
            last_glint: Instant::now(),
            born: Instant::now(),
            rect: [0; 4],
            offscreen,
            fault: false,
        }
    }
    pub fn dismiss(&mut self, s: &State) {
        if self.offscreen
            || s.cfg.n("anim", 100) <= 0
            || self.ink.is_none()
            || self.pane.is_some()
            || matches!(
                self.last_view.as_str(),
                "clip" | "file" | "notes" | "search" | "hidden" | "Locations"
            )
        {
            self.hide()
        } else if self.visible && self.closing.is_none() {
            self.closing = Some(Instant::now());
            self.hits.clear();
            self.fade = None;
            self.light_moving = true;
        }
    }
    pub fn finish_dismiss(&mut self, s: &State) {
        if self.closing.is_some() {
            let view = self.last_view.clone();
            self.render(s, None, &view, self.rect)
        }
    }
    pub fn hide(&mut self) {
        self.closing = None;
        if self.visible {
            unsafe {
                ShowWindow(self.h, SW_HIDE);
            }
            self.visible = false;
            self.touch = Default::default();
            self.fade = None;
            self.hover_changed = false;
            self.light_moving = false;
            self.shine_pos = (-1, -1);
            self.lens = None;
            self.retry_lens = None;
            self.ink = None;
            self.pane = None;
            self.hot = (-1, -1);
            self.hits.clear()
        }
    }
    pub fn press(&mut self, pos: (i32, i32), hit: &Hit) {
        self.touch.down(pos, hit, self.ink.as_ref());
        self.light_moving = true;
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        self.hits.iter().rev().find(|h| h.contains(x, y)).cloned()
    }
    pub fn render(&mut self, s: &State, engine: Option<&Engine>, view: &str, bounds: [i32; 4]) {
        let [mut x, mut y, w, h] = bounds;
        if self.closing.is_some() && !s.panel.is_empty() {
            self.closing = None;
            self.born = Instant::now();
            self.dirty = true;
        }
        let exit = self.closing.map(|at| {
            at.elapsed().as_secs_f32() * 1000.
                / (s.cfg.n("anim", 100).clamp(0, 180) as f32 * 1.12).max(1.)
        });
        if exit.is_some_and(|p| p >= 1.) {
            self.hide();
            return;
        }
        if self.offscreen {
            x = -15000;
            y = -15000
        }
        if !self.visible {
            self.born = Instant::now();
            self.dirty = true;
        }
        let [srcw, srch] = {
            let (a, b) = if view == "bar" && !self.offscreen {
                (w, h)
            } else {
                dims(view, s)
            };
            [a, b]
        };
        let live = glass(view, &s.cfg)
            && !self.offscreen
            && s.cfg.n("lens", 34) > 0
            && (optics::enabled() || cfg!(test) && self.name == "optical-test");
        let changing = self.last_view != view;
        if changing {
            if self.visible
                && !(matches!(self.last_view.as_str(), "start" | "search" | "all")
                    && matches!(view, "start" | "search" | "all"))
            {
                self.born = Instant::now();
            }
            self.fade = None;
            self.touch = Default::default();
            self.last_view = view.to_owned();
        }
        let speed = s.cfg.n("anim", 100).clamp(0, 180) as f32;
        let length = if self.offscreen {
            0.
        } else if self.name == "panel" || view == "island" {
            speed * if live { 2.25 } else { 1.8 }
        } else {
            speed * 1.35
        };
        let t = if length > 0. {
            (self.born.elapsed().as_millis() as f32 / length).min(1.)
        } else {
            1.
        };
        let a = 1. - (1. - t).powi(3);
        if self.name == "panel" && !live && exit.is_none() {
            y += ((1. - a) * 12.) as i32;
        }
        let [x, y, w, h] = [x, y, w.max(1), h.max(1)];
        let profile = Profile::from(&s.cfg, view, [x, y, w, h]);
        let was_live = self.lens.as_ref().is_some_and(|l| !l.pixels.is_empty());
        if !live {
            self.lens = None;
            self.retry_lens = None;
        } else if self.lens.as_ref().is_some_and(Lens::failed) {
            self.lens = None;
            self.retry_lens = Some(Instant::now() + std::time::Duration::from_secs(3));
            self.dirty = true;
        } else if self.lens.is_none() && self.retry_lens.is_none_or(|t| Instant::now() >= t) {
            self.lens = Lens::start(self.h, profile);
            if self.lens.is_none() {
                self.retry_lens = Some(Instant::now() + std::time::Duration::from_secs(3));
            }
        }
        let new_frame = self
            .lens
            .as_mut()
            .is_some_and(|l| l.refresh(profile, view == "island"));
        let optical = self.lens.as_ref().is_some_and(|l| !l.pixels.is_empty());
        if optical {
            self.retry_lens = None;
        }
        let use_lens = self.lens.is_some() && self.retry_lens.is_none();
        if use_lens || !glass(view, &s.cfg) {
            self.pane = None;
        }
        if was_live != optical {
            // Never tween a copy of the previous material into the new one.
            self.ink = None;
            self.fade = None;
            self.hover_changed = false;
            self.dirty = true;
        }
        // Keep the HWND measurable while the first sample arrives. A slow or
        // unsupported reader still gets the regular fallback after 100 ms.
        let priming = self.lens.is_some()
            && !optical
            && exit.is_none()
            && self.born.elapsed() < std::time::Duration::from_millis(100);
        let dock = view == "bar" && glass(view, &s.cfg);
        let moving_dock = dock
            && self.dock.tick(
                self.hot,
                self.last_glint.elapsed().as_secs_f32(),
                s.cfg.n("anim", 100),
                s.cfg.on("glow"),
            );
        let redraw = exit.is_none()
            && (self.dirty
                || moving_dock
                || (dock && self.light_moving)
                || self.rect != [x, y, w, h]
                || was_live != optical);
        let (pulse, animate_touch) = self.touch.frame(s.cfg.n("anim", 100));
        let glint = optical && self.shine_pos != self.hot;
        if !priming
            && !redraw
            && !new_frame
            && !glint
            && !self.light_moving
            && !animate_touch
            && t >= 1.
        {
            return;
        }
        let (mx, my) = self.hot;
        let (px, py) = self.shine_pos;
        let duration = s.cfg.n("anim", 100).clamp(0, 180) as f32 * 0.00042;
        self.shine_pos =
            if glint && duration > 0. && px >= 0 && py >= 0 && mx >= 0 && my >= 0 && self.visible {
                let dt = self.last_glint.elapsed().as_secs_f32().min(0.030);
                let k = 1. - (-dt / duration).exp();
                let follow = |x: i32, to: i32| {
                    if (x - to).abs() <= 2 {
                        to
                    } else {
                        x + ((to - x) as f32 * k).round() as i32
                    }
                };
                (follow(px, mx), follow(py, my))
            } else {
                self.hot
            };
        self.last_glint = Instant::now();
        self.light_moving =
            (view == "island" && s.expanded && s.island_motion.value < 1. && !self.offscreen)
                || exit.is_some()
                || moving_dock
                || priming
                || t < 1.
                || (optical && self.shine_pos != self.hot)
                || animate_touch;
        self.dirty = false;
        self.rect = [x, y, w, h];
        if redraw || self.ink.is_none() {
            let mut g = Canvas::new(srcw, srch);
            if dock {
                g.dock.set(self.dock);
            }
            self.hits = crate::ui::draw_panel(&mut g, s, view, self.hot, optical);
            let scaled = if w != srcw || h != srch {
                for hit in &mut self.hits {
                    hit.x = hit.x * w / srcw;
                    hit.w = hit.w * w / srcw;
                    hit.y = hit.y * h / srch;
                    hit.h = hit.h * h / srch;
                }
                Some(g.scale(w, h))
            } else {
                None
            };
            let next = scaled.unwrap_or(g);
            self.fade = None;
            if self.hover_changed
                && !dock
                && speed > 0.
                && !changing
                && !animate_touch
                && was_live == optical
            {
                if let Some(old) = self.ink.as_ref().filter(|o| o.w == next.w && o.h == next.h) {
                    let pixels: Vec<_> = old
                        .data
                        .iter()
                        .zip(&next.data)
                        .enumerate()
                        .filter(|(_, (a, b))| a != b)
                        .take(45001)
                        .map(|(i, (&a, &b))| (i, a, b))
                        .collect();
                    if !pixels.is_empty() && pixels.len() <= 45000 {
                        self.fade = Some(Fade {
                            since: Instant::now(),
                            pixels,
                        });
                    }
                }
            }
            self.hover_changed = false;
            self.ink = Some(next);
        }
        let g = self.ink.as_mut().unwrap();
        if let Some(f) = &self.fade {
            let p =
                (f.since.elapsed().as_secs_f32() * 1000. / (speed * 1.22).max(1.) + 0.045).min(1.);
            f.apply(&mut g.data, p);
            if p >= 1. {
                self.fade = None;
            } else {
                self.light_moving = true;
            }
        }
        let opacity = match view {
            "widget" => s.cfg.n("alpha", 100),
            "island" => s.cfg.n("ia", 100),
            _ => 100,
        }
        .clamp(20, 100);
        let radius = radius(view, &s.cfg);
        let key = [
            w,
            h,
            radius,
            s.cfg.n("blur", 19).clamp(0, 36),
            s.cfg.n("lens", 34).clamp(0, 100),
        ];
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as _,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..zeroed()
            };
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return;
            }
            let prev = SelectObject(dc, bmp);
            if let Some(l) = self.lens.as_ref().filter(|_| optical) {
                l.paint(
                    g,
                    std::slice::from_raw_parts_mut(bits.cast(), g.data.len()),
                    self.shine_pos,
                    pulse,
                );
            } else {
                copy_nonoverlapping(g.data.as_ptr(), bits.cast(), g.data.len());
            }
            if !optical && pulse.energy > 0. {
                let highlight = s.cfg.c("Primary");
                let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), g.data.len());
                let (cx, cy) = pulse.point;
                let r = (24. + pulse.spread * 33.) as i32;
                for j in (cy - r).max(0)..(cy + r).min(h) {
                    for i in (cx - r).max(0)..(cx + r).min(w) {
                        let px = &mut pixels[(j * w + i) as usize];
                        if *px >> 24 == 255 {
                            let a = (1.
                                - ((i - cx).pow(2) + (j - cy).pow(2)) as f32 / (r * r) as f32)
                                .max(0.);
                            *px = 0xff000000
                                | crate::config::blend(
                                    *px,
                                    highlight,
                                    (a * a * pulse.energy * 36.) as i32,
                                    255,
                                );
                        }
                    }
                }
            }
            if view == "island" && s.expanded && s.island_motion.value < 1. && !self.offscreen {
                optics::shape_island(
                    std::slice::from_raw_parts_mut(bits.cast(), g.data.len()),
                    profile,
                    s.island_motion.value,
                    self.lens
                        .as_ref()
                        .filter(|_| optical)
                        .map(|l| l.pixels.as_slice()),
                    glass(view, &s.cfg),
                );
            } else if live && t < 1. && view != "island" {
                optics::reveal(
                    std::slice::from_raw_parts_mut(bits.cast(), g.data.len()),
                    w,
                    h,
                    t,
                    view == "island",
                );
            }
            let fold_alpha = if view == "island" && s.expanded && s.island_motion.fade_on_fold {
                (s.island_motion.value * 5.).min(1.)
            } else {
                1.
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as _,
                BlendFlags: 0,
                SourceConstantAlpha: ((if priming { 0. } else { 0.16 + 0.84 * a })
                    * fold_alpha
                    * (1. - exit.unwrap_or(0.)).powi(2)
                    * 2.55
                    * opacity as f32)
                    .round() as u8,
                AlphaFormat: AC_SRC_ALPHA as _,
            };
            let painted = UpdateLayeredWindow(
                self.h,
                null_mut(),
                &POINT { x, y },
                &SIZE { cx: w, cy: h },
                dc,
                &POINT { x: 0, y: 0 },
                0,
                &blend,
                ULW_ALPHA,
            );
            if painted == 0 && !self.fault {
                crate::status(&format!(
                    "UpdateLayeredWindow {} {}",
                    self.name,
                    GetLastError()
                ));
                self.fault = true;
            }
            SelectObject(dc, prev);
            DeleteObject(bmp);
            DeleteDC(dc);
            if self.pane.as_ref().is_some_and(|p| p.key != key) || !glass(view, &s.cfg) || use_lens
            {
                self.pane = None
            }
            if let Some(engine) =
                engine.filter(|_| !dock && glass(view, &s.cfg) && !self.fault && !use_lens)
            {
                if self.pane.is_none() {
                    match engine.pane(self.h, key) {
                        Ok(p) => self.pane = Some(p),
                        Err(e) => {
                            crate::status(&format!("Composition {view}: {e}"));
                            self.fault = true
                        }
                    }
                }
                if let Some(pane) = self.pane.as_mut() {
                    if let Err(e) = pane.update(&g.data) {
                        crate::status(&format!("Upload {view}: {e}"));
                        self.pane = None;
                        self.fault = true
                    }
                }
            }
            if !self.visible {
                ShowWindow(
                    self.h,
                    if self.name == "panel" && !self.offscreen {
                        SW_SHOW
                    } else {
                        SW_SHOWNOACTIVATE
                    },
                );
                if IsWindowVisible(self.h) == 0 {
                    ShowWindow(self.h, SW_SHOWNOACTIVATE);
                }
                self.visible = true;
            }
        }
    }
}

/// A real single-line edit owns text input, paste, selection and IME. The layered panel paints its pixels.
pub struct SearchBox {
    pub h: HWND,
    panel: HWND,
}
impl SearchBox {
    pub unsafe fn new(panel: HWND) -> Self {
        let h = CreateWindowExW(
            0,
            windows_sys::w!("EDIT"),
            null(),
            WS_CHILD | ES_AUTOHSCROLL as u32,
            73,
            62,
            0,
            0,
            panel,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        SendMessageW(h, 0xc5, 160, 0);
        Self { h, panel }
    }
    pub fn reset(&self, on: bool) {
        unsafe {
            if !on && GetFocus() == self.h {
                SetFocus(self.panel);
            }
            SetWindowTextW(self.h, windows_sys::w!(""));
            ShowWindow(self.h, if on { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
    pub fn read(&self) -> (String, usize, usize) {
        unsafe {
            let mut buf = [0u16; 161];
            let n = GetWindowTextW(self.h, buf.as_mut_ptr(), 161).max(0) as usize;
            let range = SendMessageW(self.h, 0xb0, 0, 0) as u32;
            (
                String::from_utf16_lossy(&buf[..n]),
                (range & 65535) as usize,
                (range >> 16) as usize,
            )
        }
    }
    pub fn place(&self, n: usize) {
        unsafe {
            SendMessageW(self.h, 0xb1, n, n as isize);
        }
    }
    pub fn focus(&self) {
        unsafe {
            if IsWindowVisible(self.h) == 0 {
                return;
            }
            use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
            if !cfg!(test)
                && GetForegroundWindow() != self.panel
                && SetForegroundWindow(self.panel) == 0
            {
                // The taskbar uses WS_EX_NOACTIVATE. Transfer focus only on an explicit search request.
                let fg = GetForegroundWindow();
                let tid = GetWindowThreadProcessId(fg, null_mut());
                let own = GetCurrentThreadId();
                if tid != own && tid != 0 && AttachThreadInput(own, tid, 1) != 0 {
                    BringWindowToTop(self.panel);
                    SetForegroundWindow(self.panel);
                    SetActiveWindow(self.panel);
                    AttachThreadInput(own, tid, 0);
                }
            }
            SetFocus(self.h);
        }
    }
    pub fn pump(&self, m: &MSG) -> bool {
        unsafe {
            if m.hwnd != self.h || m.message != WM_KEYDOWN {
                return false;
            }
            let k = m.wParam as u16;
            if matches!(
                k,
                VK_RETURN | VK_ESCAPE | VK_DOWN | VK_UP | VK_F10 | VK_APPS
            ) {
                event(self.panel, WM_KEYDOWN, m.wParam, m.lParam);
                return true;
            }
            if k == 65 && GetKeyState(VK_CONTROL as i32) < 0 {
                SendMessageW(self.h, 0xb1, 0, -1);
                return true;
            }
            false
        }
    }
}
