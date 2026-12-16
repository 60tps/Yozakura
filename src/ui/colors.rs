use super::*;
const BASIC: [usize; 4] = [6, 0, 2, 4];
const LABELS: [&str; 4] = ["Accent", "Background", "Buttons and fields", "Text"];
const GROUPS: [usize; 8] = [0, 18, 35, 41, 57, 71, 81, 88];
impl State {
    pub fn edit_color(&mut self, value: Option<u32>) {
        let key = color_key(self.color);
        let linked: &[&str] = match (self.tab, key) {
            (2, "Base") => &["StartBg"],
            (2, "Field") => &["StartField", "StartFooter"],
            (2, "Main") => &["StartText"],
            _ => &[],
        };
        for name in std::iter::once(key).chain(linked.iter().copied()) {
            if let Some(rgb) = value {
                self.cfg.set(name, format!("#{rgb:06X}"))
            } else {
                self.cfg.data.remove(name);
            }
        }
    }
    pub fn color_range(&self) -> std::ops::Range<usize> {
        let i = self.group.min(6);
        GROUPS[i]..GROUPS[i + 1]
    }
    pub fn theme_count(&self) -> usize {
        PI.lines().count() + 1 + usize::from(!self.cfg.s("saved").is_empty())
    }
    pub fn discard_palette(&mut self) {
        if let Some(old) = self.original_colors.take() {
            for name in NAMES.lines().map(|l| l.split('|').next().unwrap()) {
                if let Some(value) = old.get(name) {
                    self.cfg.set(name, value)
                } else {
                    self.cfg.data.remove(name);
                }
            }
        }
    }
}
impl Ui<'_> {
    fn chip(&mut self, [x, y, w, h]: [i32; 4], id: usize, label: &str, basic: bool) {
        let c = self.c;
        let g = self.g;
        let selected = self.s.tab != 0 && self.s.color == id;
        let action = if basic { "basic" } else { "color" };
        let hot = self.hit(x, y, w, h, &format!("{action}:{id}"));
        if selected || hot {
            g.rect(
                x,
                y + 1,
                w,
                h - 2,
                6,
                c.c(if selected { "Selected" } else { "Field" }),
            )
        }
        g.rect(x + 11, y + h / 2 - 11, 22, 22, 11, c.c("Divider"));
        g.rect(x + 12, y + h / 2 - 10, 20, 20, 10, c.c(color_key(id)));
        g.txt(
            label,
            x + 44,
            y,
            w - 75,
            h,
            14,
            if selected { self.accent } else { self.ink },
            0,
        );
        if selected || basic {
            g.txt("\u{e76c}", x + w - 34, y, 30, h, -10, self.muted, 1)
        }
    }
    fn palette(&mut self) {
        let g = self.g;
        let c = self.c;
        let s = self.s;
        g.bold(c.tr("Presets"), [248, 83, 275, 37], 14, self.ink, 0);
        g.bold(c.tr("Customize"), [574, 83, 260, 37], 14, self.ink, 0);
        g.rect(554, 95, 1, 434, 0, c.c("Divider"));
        for i in s.scroll..(s.scroll + 5).min(s.theme_count()) {
            let y = 129 + 68 * (i - s.scroll) as i32;
            let saved = i > PI.lines().count();
            let row = PI.lines().nth(i.wrapping_sub(1)).unwrap_or("");
            let title = if saved {
                c.tr("Saved")
            } else if i == 0 {
                "Yozakura"
            } else {
                row.split(',').next().unwrap()
            };
            let opts = ["Base", "Field", "Primary", "Secondary", "Main"].map(|key| {
                if saved {
                    c.s("saved")
                        .lines()
                        .filter_map(|s| s.split_once('='))
                        .find(|p| p.0 == key)
                        .and_then(|p| hex(p.1))
                } else if i == 0 {
                    NAMES
                        .lines()
                        .find(|r| r.split('|').next() == Some(key))
                        .and_then(|l| hex(l.split('|').nth(1)?))
                } else {
                    hex(row
                        .split(',')
                        .nth(match key {
                            "Base" => 1,
                            "Field" => 2,
                            "Primary" => 3,
                            "Secondary" => 5,
                            _ => 4,
                        })
                        .unwrap_or(""))
                }
                .unwrap_or(c.c(key))
            });
            let active = opts == ["Base", "Field", "Primary", "Secondary", "Main"].map(|k| c.c(k));
            let action = if saved {
                "my-theme".into()
            } else {
                format!("theme:{i}")
            };
            if self.hit(245, y, 292, 61, &action) || active {
                g.rect(
                    245,
                    y,
                    292,
                    61,
                    7,
                    c.c(if active { "Selected" } else { "Field" }),
                )
            }
            for (j, rgb) in opts.into_iter().enumerate() {
                g.rect(256 + j as i32 * 16, y + 14, 16, 33, 0, rgb)
            }
            g.txt(
                title,
                351,
                y,
                145,
                if i == 0 { 40 } else { 61 },
                14,
                if active { self.accent } else { self.ink },
                0,
            );
            if i == 0 {
                g.txt(c.tr("Default"), 351, y + 29, 140, 24, 12, self.muted, 0)
            }
            if active {
                g.txt("\u{e73e}", 495, y, 35, 61, -13, self.accent, 1)
            }
        }
        self.button(246, 488, 194, 41, "Save as preset", "save-theme", false);
        if s.scroll > 0 {
            self.button(451, 489, 36, 37, "\u{e70e}", "page-up", false)
        }
        if s.scroll + 5 < s.theme_count() {
            self.button(494, 489, 36, 37, "\u{e70d}", "page-down", false)
        }
        g.rect(575, 133, 286, 131, 9, c.c("Divider"));
        g.rect(576, 134, 284, 129, 8, c.c("Panel"));
        g.rect(593, 149, 34, 34, 17, c.c("PanelField"));
        g.txt("\u{e701}", 593, 149, 34, 34, -16, c.c("Accent"), 1);
        g.bold("Wi-Fi", [638, 144, 167, 42], 14, c.c("PanelText"), 0);
        g.txt("\u{e76c}", 812, 144, 36, 42, -10, c.c("PanelMuted"), 1);
        g.rect(594, 198, 248, 1, 0, c.c("Rule"));
        g.txt("\u{e767}", 591, 210, 35, 38, -14, c.c("PanelText"), 1);
        g.rect(630, 220, 165, 18, 9, c.c("Slider"));
        g.rect(630, 220, 116, 18, 9, c.c("Accent"));
        g.rect(729, 221, 16, 16, 8, c.c("Knob"));
        g.txt("66%", 802, 211, 42, 38, 12, c.c("PanelText"), 2);
        for (j, id) in BASIC.into_iter().enumerate() {
            self.chip(
                [576, 287 + 53 * j as i32, 274, 52],
                id,
                c.tr(LABELS[j]),
                true,
            )
        }
        g.txt(
            c.tr("Select a preset, then apply."),
            251,
            553,
            324,
            45,
            14,
            self.muted,
            0,
        )
    }
    fn picker(&mut self) {
        let s = self.s;
        let g = self.g;
        let c = self.c;
        if s.tab == 1 {
            let x = [248, 310, 394, 474, 562, 637, 773, 860];
            for (j, label) in [
                "Menus",
                "Panel",
                "Desktop",
                "Music",
                "Island",
                "HUD & tray",
                "Taskbar",
            ]
            .into_iter()
            .enumerate()
            {
                let w = x[j + 1] - x[j];
                let on = j == s.group;
                self.hit(x[j], 78, w, 47, &format!("group:{j}"));
                g.txt(
                    c.tr(label),
                    x[j],
                    78,
                    w,
                    47,
                    13,
                    if on { self.accent } else { self.ink },
                    1,
                );
                if on {
                    g.rect(x[j] + 8, 123, w - 16, 2, 1, self.accent)
                }
            }
            let range = s.color_range();
            let count = range.len();
            for (j, id) in range.skip(s.scroll).take(8).enumerate() {
                let label = NAMES
                    .lines()
                    .nth(id)
                    .unwrap()
                    .split('|')
                    .nth(2 + c.lang)
                    .unwrap();
                self.chip([257, 147 + 42 * j as i32, 285, 41], id, label, false)
            }
            g.txt(
                &format!(
                    "{} – {}   /   {count}",
                    s.scroll + 1,
                    (s.scroll + 8).min(count)
                ),
                270,
                487,
                185,
                40,
                13,
                self.muted,
                0,
            );
            if s.scroll > 0 {
                self.button(454, 489, 36, 37, "\u{e70e}", "page-up", false)
            }
            if s.scroll + 8 < count {
                self.button(495, 489, 36, 37, "\u{e70d}", "page-down", false)
            }
        } else {
            for (j, id) in BASIC.into_iter().enumerate() {
                self.chip(
                    [257, 144 + 64 * j as i32, 285, 58],
                    id,
                    c.tr(LABELS[j]),
                    true,
                )
            }
        }
        g.rect(554, 144, 1, 378, 0, c.c("Divider"));
        self.frost([569, 148, 291, 385], 15, c.c("Card"), false);
        let col = c.c(color_key(s.color));
        let [r, bg, b] = [col >> 16, (col >> 8) & 255, col & 255];
        let hi = r.max(bg).max(b);
        let lo = r.min(bg).min(b);
        let dist = hi - lo;
        let hue = if dist == 0 {
            0.
        } else if hi == r {
            bg as f32 - b as f32
        } else if hi == bg {
            b as f32 - r as f32 + 2. * dist as f32
        } else {
            r as f32 - bg as f32 + 4. * dist as f32
        } * std::f32::consts::PI
            / (3. * dist.max(1) as f32);
        let rad = 107. * dist as f32 / hi.max(1) as f32;
        let mut disc = Canvas::new(214, 214);
        for (i, px) in disc.data.iter_mut().enumerate() {
            let x = i as i32 % 214 - 107;
            let y = i as i32 / 214 - 107;
            if x * x + y * y <= 107 * 107 {
                *px = 0xff000000 | wheel(x, y, 255)
            }
        }
        g.blit(&disc, 607, 159);
        self.hit(607, 159, 214, 214, "wheel");
        let x = 714 + (hue.cos() * rad) as i32;
        let y = 266 + (hue.sin() * rad) as i32;
        for (n, color) in [(8, 0x151515), (7, 0xffffff), (5, col)] {
            g.rect(x - n, y - n, n * 2, n * 2, n, color)
        }
        let saturated = if hi == 0 {
            0xffffff
        } else {
            [0u32, 8, 16]
                .iter()
                .fold(0, |t, &n| t | ((((col >> n) & 255) * 255 / hi) << n))
        };
        for j in 0..214 {
            g.rect(607 + j, 397, 1, 8, 0, blend(0, saturated, j, 213))
        }
        self.hit(607, 385, 214, 29, "slide:brightness");
        let x = 607 + 213 * hi as i32 / 255;
        g.rect(x - 8, 393, 16, 16, 8, 0xffffff);
        g.rect(x - 6, 395, 12, 12, 6, col);
        g.txt(c.tr("Brightness"), 601, 411, 144, 30, 13, self.muted, 0);
        g.txt(
            &format!("{}%", hi * 100 / 255),
            755,
            411,
            63,
            30,
            13,
            self.muted,
            2,
        );
        self.frost([589, 444, 170, 42], 8, c.c("Field"), false);
        g.rect(598, 452, 28, 26, 6, col);
        let code = if s.query.is_empty() {
            format!("#{col:06X}")
        } else {
            format!("#{}|", s.query)
        };
        g.txt(&code, 629, 444, 125, 42, 16, self.ink, 1);
        self.pill(767, 446, 81, "Reset", "reset-color", false);
        g.txt(
            c.tr(if s.query.is_empty() {
                "Custom color"
            } else {
                "Enter ↵"
            }),
            585,
            488,
            260,
            38,
            13,
            self.muted,
            1,
        );
        self.pill(249, 558, 155, "Reset all", "theme:0", false);
        self.pill(412, 558, 161, "Save as preset", "save-theme", false)
    }
    pub(super) fn colors(&mut self) {
        let edit = self.s.tab != 0;
        self.pill(
            661,
            23,
            152,
            if edit { "Presets" } else { "Advanced" },
            if edit { "tab:0" } else { "group:0" },
            false,
        );
        if edit {
            self.picker()
        } else {
            self.palette()
        }
        self.g.rect(248, 541, 612, 1, 0, self.c.c("Divider"));
        self.pill(589, 558, 121, "Cancel", "go:Desktop", false);
        self.pill(721, 558, 139, "Apply", "apply-theme", true)
    }
}
