use super::*;

// Extra transparent space above the reserved work area accommodates the lift.
pub fn dock_height(c: &Config) -> i32 {
    c.n("dockHeight", 60).clamp(48, 80)
}
pub fn dock_size(c: &Config) -> i32 {
    let height = dock_height(c);
    ((c.n("size", 27).clamp(16, 36) + 6) * height + 30) / 60
}
pub fn bar_height(c: &Config) -> i32 {
    if glass("bar", c) {
        dock_height(c) + 10
    } else {
        48
    }
}

#[derive(Clone, Copy, Default)]
pub struct DockMotion {
    pub x: f32,
    pub amount: f32,
}
impl DockMotion {
    pub fn tick(&mut self, hot: (i32, i32), dt: f32, speed: i32, enabled: bool) -> bool {
        let inside = enabled && hot.0 >= 0 && hot.1 >= 0;
        let target = if inside { 1. } else { 0. };
        let k = if speed <= 0 {
            1.
        } else {
            1. - (-dt.clamp(0.001, 0.06) / (0.055 * speed as f32 / 100.)).exp()
        };
        if inside {
            let dx = hot.0 as f32 - self.x;
            if self.amount == 0. || dx.abs() < 0.5 || dx.abs() > 190. {
                self.x = hot.0 as f32
            } else {
                self.x += dx * k;
            }
        }
        self.amount += (target - self.amount) * k;
        if (target - self.amount).abs() < 0.01 {
            self.amount = target;
        }
        self.amount != target || (inside && self.x != hot.0 as f32)
    }
    fn focus(self, cx: i32, pitch: i32) -> f32 {
        let d = (self.x - cx as f32) / (pitch as f32 * 1.72);
        self.amount * (1. - d * d).max(0.).powi(2)
    }
}
pub(super) struct Metrics {
    pub width: i32,
    pitch: i32,
    size: i32,
    count: usize,
    overflow: bool,
}
impl State {
    pub(super) fn dock_metrics(&self) -> Metrics {
        self.measure_dock(self.bar_slots().0.len())
    }
    fn measure_dock(&self, n: usize) -> Metrics {
        let c = &self.cfg;
        let size = dock_size(c);
        let pitch = if c.on("labels") {
            146
        } else {
            size + 2 * c.n("gap", 9).clamp(2, 20) + 4
        };
        let fixed = 24
            + 44
            + 40 * i32::from(c.on("search"))
            + 16
            + 34
            + 60 * i32::from(c.on("quick"))
            + 76 * i32::from(c.on("clock"));
        let limit = (self.screen.0 - 20).max(fixed + pitch + 56);
        let overflow = fixed + n as i32 * pitch > limit;
        let fixed = fixed + 56 * i32::from(overflow);
        let count = n.min(((limit - fixed) / pitch).max(1) as usize);
        Metrics {
            width: fixed + count as i32 * pitch,
            pitch,
            size,
            count,
            overflow,
        }
    }
}
impl Ui<'_> {
    pub(super) fn dock(&mut self) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        let (slots, _) = s.bar_slots();
        let Metrics {
            pitch,
            size,
            count,
            overflow,
            ..
        } = s.measure_dock(slots.len());
        let start = s.bar_page.min(slots.len().saturating_sub(count));
        let motion = g.dock.get();
        let height = dock_height(c);
        let mid = 16 + height / 2;
        let bottom = 16 + height;
        let row = mid - 21;
        if !self.optical {
            let tint = c.n("dockTint", 0).clamp(0, 100);
            if tint > 0 {
                g.rect(
                    0,
                    16,
                    g.w,
                    height,
                    22,
                    alpha(c.c("BarBg"), tint * 255 / 100),
                );
            }
            g.rect(22, 16, g.w - 44, 1, 0, alpha(c.c("GlassLight"), 86));
        }
        let mut x = 12;
        self.hit(x, 16, 44, height, "go:start");
        let lift = motion.focus(x + 22, 44);
        g.flower(
            x + 22,
            mid - (lift * 8.) as i32,
            14 + (lift * 5.) as i32,
            self.accent,
        );
        x += 44;
        if c.on("search") {
            self.hit(x, 16, 40, height, "go:search");
            let lift = motion.focus(x + 20, 40);
            g.magnifier(
                x + 20,
                mid - (lift * 7.) as i32,
                1.12 + lift * 0.32,
                self.ink,
            );
            x += 40;
        }
        if overflow {
            self.button(x, row, 28, 42, "\u{e76b}", "left", false);
            x += 28;
        }
        for (app, id, running) in slots.iter().skip(start).take(count) {
            let on = running.is_some_and(|t| t.hwnd == s.fg);
            let labels = c.on("labels");
            let cx = x + if labels { 34 } else { pitch / 2 };
            let lift = motion.focus(cx, pitch.min(65));
            let sz = size
                + ((size as f32 * 0.62)
                    .min((pitch - size + 1).max(3) as f32)
                    .min(20.)
                    * lift)
                    .round() as i32;
            let y = (mid - sz / 2 - (lift * 12.).round() as i32).max(1);
            self.hit(x, y.min(16), pitch, bottom - y.min(16), id);
            self.icon(app, cx - sz / 2, y, sz);
            if labels {
                g.txt(&app.name, x + 66, mid - 22, pitch - 68, 44, 12, self.ink, 0);
            }
            if running.is_some() {
                let len = if on { 14 } else { 5 };
                g.rect(
                    cx - len / 2,
                    bottom - 7,
                    len,
                    3,
                    1,
                    if on { self.ink } else { alpha(self.ink, 190) },
                );
            }
            x += pitch;
        }
        if overflow {
            self.button(x, row, 28, 42, "\u{e76c}", "right", false);
            x += 28;
        }
        g.rect(x + 7, mid - 17, 1, 34, 0, alpha(self.ink, 58));
        x += 16;
        self.button(x, row, 34, 42, "\u{e70e}", "overflow", false);
        x += 34;
        if c.on("quick") {
            let wired = s.live.wired.as_ref().is_some_and(|v| v.connected);
            self.button(
                x,
                row,
                30,
                42,
                if wired { "\u{e839}" } else { "\u{e9e9}" },
                "go:quick",
                false,
            );
            self.button(
                x + 30,
                row,
                30,
                42,
                if s.live.muted || s.live.volume == 0 {
                    "\u{e74f}"
                } else {
                    "\u{e767}"
                },
                "go:quick",
                false,
            );
            x += 60;
        }
        if c.on("clock") {
            self.hit(x, 16, 76, height, "go:notes");
            let now = Local::now();
            let date = c.on("showDate");
            g.bold(
                &now.format("%H:%M").to_string(),
                [x, if date { mid - 22 } else { mid - 12 }, 76, 24],
                14,
                self.ink,
                1,
            );
            if date {
                g.txt(
                    &now.format("%d %b").to_string(),
                    x,
                    mid,
                    76,
                    20,
                    12,
                    self.muted,
                    1,
                );
            }
        }
    }
}
