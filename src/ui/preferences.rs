use super::*;
const LANGS: [&str; 3] = ["English", "Polski", "Français"];
impl State {
    pub fn wallpapers(&self) -> Vec<String> {
        let mut v = vec![String::new(), desktop::original_wall()];
        let path = desktop::wall_path(&self.cfg);
        for p in std::iter::once(path.as_str()).chain(self.cfg.s("wallpaper").lines().skip(1)) {
            if p != "-" && !p.is_empty() && !v.iter().any(|a| a == p) && v.len() < 6 {
                v.push(p.into())
            }
        }
        v
    }
    pub fn load_thumbs(&mut self, all: bool) {
        let paths = if all {
            self.wallpapers()
        } else {
            vec![desktop::wall_path(&self.cfg)]
        };
        if self.thumbs.len() > 6 {
            self.thumbs.retain(|p, _| paths.contains(p))
        }
        for path in paths {
            if !path.is_empty() && !self.thumbs.contains_key(&path) {
                if let Some(img) = Image::thumbnail(&path) {
                    self.thumbs.insert(path, img);
                }
            }
        }
    }
}
impl Ui<'_> {
    pub(super) fn date_text(&self) -> String {
        let now = Local::now();
        format!(
            "{}{}{} {}",
            self.c.tr(&now.format("%A").to_string()),
            if self.c.lang == 2 { " " } else { ", " },
            now.format("%-d"),
            self.c.tr(&now.format("%B").to_string())
        )
    }
    pub(super) fn pill(&mut self, x: i32, y: i32, w: i32, label: &str, id: &str, strong: bool) {
        let hot = self.hit(x, y, w, 38, id);
        let fill = if strong {
            self.accent
        } else if hot {
            self.c.c("Divider")
        } else {
            self.c.c("Field")
        };
        if strong {
            self.tinted([x, y + 2, w, 34], 6, fill, hot)
        } else {
            self.frost([x, y + 2, w, 34], 6, fill, hot)
        }
        self.g.bold(
            self.c.tr(label),
            [x + 4, y, w - 8, 38],
            13,
            if strong { readable(fill) } else { self.ink },
            1,
        );
    }
    pub(super) fn switch_at(&mut self, x: i32, y: i32, on: bool, action: &str) {
        let hot = self.hit(x - 4, y - 15, 47, 30, action);
        let tint = if on { self.accent } else { self.c.c("Switch") };
        if on {
            self.tinted([x, y - 10, 39, 20], 10, tint, hot)
        } else {
            self.frost([x, y - 10, 39, 20], 10, tint, hot)
        }
        let r = if hot { 8 } else { 7 };
        self.knob(x + if on { 29 } else { 10 }, y, r, readable(tint), true);
    }
    fn switch(&mut self, y: i32, h: i32, id: &str, title: &str, hint: &str) {
        let cmd = format!("toggle:{id}");
        let classic = self.g.classic_style.get();
        let hot = if classic {
            self.hit(238, y, 632, h, &cmd)
        } else {
            self.hit(242, y, 622, h, &cmd)
        };
        if classic {
            let fill = if hot {
                self.c.c("Field")
            } else {
                self.c.c("Card")
            };
            self.g.rect(235, y + 2, 638, h - 4, 9, fill);
        } else if hot {
            self.g
                .rect(235, y + 3, 638, h - 6, 9, alpha(self.c.c("Field"), 72))
        }
        if hint.is_empty() {
            self.g
                .txt(self.c.tr(title), 248, y, 338, h, 14, self.ink, 0)
        } else {
            self.g.bold(
                self.c.tr(title),
                [248, y + h / 2 - 23, 558, 24],
                14,
                self.ink,
                0,
            );
            self.g
                .txt(self.c.tr(hint), 248, y + h / 2, 562, 23, 13, self.muted, 0);
        }
        self.switch_at(821, y + h / 2, self.c.on(id), &cmd)
    }
    fn line(&self, y: i32) {
        self.g.rect(
            248,
            y,
            612,
            1,
            0,
            if self.optical {
                alpha(self.c.c("Divider"), 65)
            } else if self.g.classic_style.get() {
                alpha(self.c.c("Divider"), 150)
            } else {
                self.c.c("Divider")
            },
        )
    }
    fn subtitle(&self, y: i32, label: &str) {
        self.g.bold(
            self.c.tr(label),
            [248, y, 600, 32],
            13,
            self.c.c("Secondary"),
            0,
        )
    }
    fn pref(&mut self, y: i32, key: &str, name: &str, range: (i32, i32, i32), unit: &str) {
        let (min, max, default) = range;
        let v = self.c.n(key, default).clamp(min, max);
        let hot = self.hit(
            465,
            y - 17,
            307,
            34,
            &format!("slide:pref:{key}:{min}:{max}"),
        );
        let x = 465 + 306 * (v - min) / (max - min);
        if hot {
            self.g.rect(
                236,
                y - 18,
                636,
                36,
                8,
                alpha(self.c.c("Field"), if self.optical { 72 } else { 185 }),
            );
        }
        self.g
            .txt(self.c.tr(name), 248, y - 19, 211, 38, 14, self.ink, 0);
        if self.g.classic_style.get() {
            self.g.bold(
                &format!("{v}{unit}"),
                [782, y - 16, 80, 32],
                13,
                if hot { self.ink } else { self.muted },
                2,
            );
        } else {
            self.g.txt(
                &format!("{v}{unit}"),
                780,
                y - 19,
                79,
                38,
                13,
                self.muted,
                2,
            );
        }
        self.g.rect(
            465,
            y - 2,
            307,
            4,
            2,
            blend(self.c.c("Divider"), self.muted, 1, 4),
        );
        self.g
            .rect(465, y - 2, x - 465, 4, 2, self.c.c("Secondary"));
        if !self.optical {
            self.g.rect(x - 7, y - 7, 14, 14, 7, self.c.c("Base"));
        }
        let r = if hot { 7 } else { 6 };
        self.knob(x, y, r, self.c.c("Secondary"), false);
    }
    fn keys(&self, y: i32, text: &str) {
        let mut end = 857;
        for key in text.split('+').rev() {
            let width = if key == "/" {
                16
            } else {
                (key.chars().count() as i32 * 7 + 21).max(28)
            };
            end -= width;
            if key != "/" {
                self.frost([end, y, width, 25], 5, self.c.c("Field"), false)
            }
            self.g.bold(key, [end, y, width, 25], 12, self.ink, 1);
            end -= 6;
        }
    }
    fn nav(&mut self, k: &str) {
        let g = self.g;
        let c = self.c;
        // Keep one continuous material across the window.
        if g.classic_style.get() {
            g.rect(215, 23, 1, 576, 0, alpha(c.c("Divider"), 112));
        }
        g.flower(33, 34, 11, self.accent);
        g.bold("Yozakura", [53, 13, 150, 40], 18, self.ink, 0);
        for (y, name) in [(57, "Workspace"), (174, "Personalization"), (351, "System")] {
            g.bold(c.tr(name), [23, y, 180, 24], 11, self.muted, 0)
        }
        let icons = [
            "\u{e7f4}", "\u{e8b9}", "\u{e707}", "\u{e8d6}", "\u{e91f}", "\u{e790}", "\u{e91b}",
            "\u{e7f4}", "\u{e713}", "\u{e916}", "\u{e9d9}", "\u{e765}", "\u{e774}",
        ];
        for (i, key) in NAV.iter().enumerate() {
            let y = [
                81, 111, 141, 198, 228, 258, 288, 318, 375, 405, 435, 465, 518,
            ][i];
            let hot = self.hit(10, y, 196, 30, &format!("go:{key}"));
            let sel = k == *key;
            if hot || sel {
                self.frost(
                    [10, y + 1, 196, 28],
                    6,
                    c.c(if sel { "Selected" } else { "Field" }),
                    hot,
                )
            }
            if sel {
                g.rect(16, y + 8, 3, 14, 1, self.accent);
            }
            let ink = if sel {
                self.accent
            } else if hot {
                self.ink
            } else {
                self.muted
            };
            if i == 4 {
                g.rect(23, y + 10, 18, 10, 5, ink);
                g.rect(
                    24,
                    y + 11,
                    16,
                    8,
                    4,
                    c.c(if sel {
                        "Selected"
                    } else if hot {
                        "Field"
                    } else {
                        "Card"
                    }),
                );
                g.rect(34, y + 13, 4, 4, 2, ink);
            } else {
                g.txt(icons[i], 17, y, 30, 30, -15, ink, 1)
            }
            let title = if i == 12 { LANGS[c.lang] } else { c.tr(key) };
            if sel {
                g.bold(title, [52, y, 149, 30], 13, self.accent, 0)
            } else {
                g.txt(title, 52, y, 149, 30, 13, self.ink, 0)
            }
            if i == 12 {
                g.txt("\u{e76c}", 170, y, 30, 30, -10, ink, 1)
            }
        }
        g.rect(
            22,
            503,
            172,
            1,
            0,
            if g.classic_style.get() {
                alpha(c.c("Divider"), 150)
            } else {
                c.c("Divider")
            },
        );
        if self.hit(10, 564, 196, 36, "go:quick") {
            self.frost([10, 565, 196, 34], 6, c.c("Field"), true)
        }
        g.txt("\u{e9e9}", 17, 564, 30, 36, -15, self.muted, 1);
        g.txt(c.tr("Quick settings"), 52, 564, 150, 36, 13, self.ink, 0);
    }
    fn backdrop(&self, rect: [i32; 4], radius: i32) {
        if let Some(img) = self.s.thumbs.get(&desktop::wall_path(self.c)) {
            self.g.cover(img, rect, radius)
        } else {
            let [x, y, w, h] = rect;
            if self.optical {
                self.frost(rect, radius, self.c.c("Card"), false)
            } else {
                self.g.rect(x, y, w, h, radius, self.c.c("Card"))
            }
        }
    }
    fn home(&mut self) {
        let g = self.g;
        let c = self.c;
        self.backdrop([216, 0, 676, 245], 0);
        for i in 0..338 {
            g.rect(
                216 + i * 2,
                0,
                2,
                245,
                0,
                alpha(c.c("Shade"), 217 - 205 * i / 337),
            )
        }
        g.bold(c.tr("Desktop"), [248, 14, 420, 38], 15, self.ink, 0);
        if !c.on("hidden") {
            g.txt(
                &Local::now().format("%H:%M").to_string(),
                246,
                73,
                321,
                92,
                c.n("zoom", 100).clamp(75, 135) * 57 / 100,
                alpha(self.ink, c.n("alpha", 100) * 255 / 100),
                0,
            );
            g.bold(&self.date_text(), [250, 160, 368, 28], 15, self.ink, 0);
        } else {
            g.txt(c.tr("Widgets hidden"), 248, 105, 322, 32, 15, self.ink, 0)
        }
        g.rect(846, 17, 30, 30, 15, alpha(c.c("Base"), 140));
        self.button(845, 16, 32, 32, "\u{e711}", "close", false);
        if self.s.preview {
            self.pill(502, 192, 228, "Desktop preview", "go:demo", false)
        }
        let hot = self.hit(743, 193, 129, 35, "go:Wallpaper");
        g.rect(
            743,
            193,
            129,
            35,
            6,
            alpha(c.c("Base"), if hot { 235 } else { 166 }),
        );
        g.txt("\u{e8b9}", 748, 193, 27, 35, -13, self.ink, 1);
        g.bold(c.tr("Wallpaper"), [777, 193, 93, 35], 13, self.ink, 0);
        g.bold(c.tr("Profile"), [248, 261, 135, 49], 14, self.ink, 0);
        for (i, label) in ["Automatic", "Day", "Night", "Gaming"].iter().enumerate() {
            let x = 392 + 117 * i as i32;
            let hot = self.hit(x, 261, 117, 49, &format!("profile:{i}"));
            if self.optical && (hot || c.n("profile", 0) == i as i32) {
                self.frost([x + 3, 268, 111, 35], 17, c.c("Selected"), hot);
            }
            if c.n("profile", 0) == i as i32 {
                g.bold(c.tr(label), [x, 261, 117, 49], 13, self.accent, 1);
                if !self.optical {
                    g.rect(x + 14, 308, 89, 3, 1, self.accent)
                }
            } else {
                g.txt(
                    c.tr(label),
                    x,
                    261,
                    117,
                    49,
                    13,
                    if hot { self.ink } else { self.muted },
                    1,
                )
            }
        }
        self.line(312);
        self.pref(352, "zoom", "Widget size", (75, 135, 100), "%");
        self.pref(414, "alpha", "Opacity", (55, 100, 100), "%");
        self.line(454);
        self.switch(
            462,
            68,
            "night",
            "Dim after sunset",
            "Use sunrise and sunset at the weather location.",
        );
        if self.hit(238, 556, 225, 38, "reset-position") {
            self.frost([238, 558, 225, 34], 6, c.c("Field"), true)
        }
        g.txt("\u{e777}", 238, 556, 38, 38, -14, self.muted, 1);
        g.txt(c.tr("Reset position"), 276, 556, 194, 38, 13, self.muted, 0);
        if let Some(link) = self.s.live.wired.as_ref() {
            let status = c.tr(if link.connected {
                "Connected"
            } else {
                "Disconnected"
            });
            let hot = self.hit(466, 556, 276, 38, "go:wifi");
            if hot {
                self.frost([466, 558, 276, 34], 8, c.c("Field"), true)
            }
            g.txt(
                "\u{e839}",
                466,
                556,
                38,
                38,
                -16,
                if link.connected {
                    self.accent
                } else {
                    self.muted
                },
                1,
            );
            g.txt(
                &format!("Ethernet  ·  {status}"),
                505,
                556,
                210,
                38,
                13,
                self.ink,
                0,
            );
            g.txt("\u{e76c}", 709, 556, 24, 38, -10, self.muted, 1);
        }
        self.pill(758, 556, 102, "Done", "close", true);
    }
    fn wallpaper(&mut self) {
        self.pill(632, 22, 177, "Choose video", "video", true);
        let g = self.g;
        let s = self.s;
        let files = s.wallpapers();
        let chosen = desktop::wall_path(self.c);
        g.txt(
            "MP4   ·   M4V   ·   WMV",
            248,
            78,
            450,
            36,
            12,
            self.muted,
            0,
        );
        let many = files.len() > 4;
        for (i, path) in files.iter().enumerate() {
            let x = 248 + (i as i32 % 2) * 316;
            let y = 122 + i as i32 / 2 * if many { 154 } else { 190 };
            let h = if many { 111 } else { 147 };
            let selected = *path == chosen && (i == 0 || !path.is_empty());
            let hot = self.hit(x, y, 296, h + 36, &format!("film:{i}"));
            if hot || selected {
                g.rect(
                    x - 3,
                    y - 3,
                    302,
                    h + 6,
                    10,
                    if selected { self.accent } else { self.muted },
                )
            }
            if let Some(img) = s.thumbs.get(path) {
                g.cover(img, [x, y, 296, h], 8)
            } else {
                g.rect(x, y, 296, h, 8, self.c.c("Card"));
                g.txt(
                    if i == 0 { "\u{e7f4}" } else { "\u{e714}" },
                    x,
                    y,
                    296,
                    h,
                    -29,
                    self.muted,
                    1,
                )
            }
            let label = match i {
                0 => self.c.tr("Windows wallpaper"),
                1 => self.c.tr("Original wallpaper"),
                _ => std::path::Path::new(path)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or(path),
            };
            g.txt(
                label,
                x,
                y + h,
                263,
                36,
                13,
                if selected { self.accent } else { self.ink },
                0,
            );
            if selected {
                g.txt("\u{e73e}", x + 261, y + h, 35, 36, -13, self.accent, 1)
            }
        }
    }
    fn places(&mut self) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        for i in 0..2 {
            let x = 248 + i as i32 * 316;
            let on = s.tab == i;
            let label = if i == 0 { "Weather" } else { "World clock" };
            let place = c
                .s("locations")
                .lines()
                .nth(i)
                .filter(|p| *p != "-")
                .and_then(|p| p.split('\t').next());
            let ink = if on { self.accent } else { self.ink };
            self.hit(x, 85, 296, 77, &format!("tab:{i}"));
            g.txt(
                if i == 0 { "\u{e753}" } else { "\u{e774}" },
                x,
                86,
                28,
                38,
                -16,
                ink,
                1,
            );
            g.bold(c.tr(label), [x + 36, 86, 240, 38], 14, ink, 0);
            g.txt(
                place.unwrap_or(c.tr("Not set")),
                x + 36,
                115,
                253,
                38,
                13,
                self.muted,
                0,
            );
            g.rect(
                x,
                160,
                296,
                2,
                1,
                if on { self.accent } else { c.c("Divider") },
            );
            if on && place.is_some() {
                self.button(x + 260, 91, 36, 36, "\u{e711}", "remove-city", false)
            }
        }
        g.bold(
            c.tr("City or country"),
            [248, 173, 480, 38],
            13,
            self.ink,
            0,
        );
        self.frost([248, 214, 462, 46], 8, c.c("Field"), false);
        g.txt("\u{e721}", 250, 214, 45, 46, -15, self.muted, 1);
        g.txt(&s.query, 294, 214, 400, 46, 15, self.ink, 0);
        self.pill(721, 218, 139, "Search", "find-city", true);
        if s.rows.is_empty() {
            g.txt(
                c.tr("Select a result to save it."),
                248,
                277,
                612,
                42,
                13,
                self.muted,
                0,
            )
        }
        for (i, (_, label)) in s.rows.iter().take(5).enumerate() {
            let y = 275 + i as i32 * 51;
            if self.hit(248, y, 612, 48, &format!("city:{i}")) {
                self.frost([248, y, 612, 48], 7, c.c("Field"), true)
            }
            g.txt(label, 260, y, 580, 48, 14, self.ink, 0)
        }
        self.line(541);
        g.txt(
            c.tr("Search and weather by Open-Meteo"),
            248,
            553,
            590,
            40,
            12,
            self.muted,
            0,
        );
    }
    fn material_preview(&self, key: &str, bounds: [i32; 4]) {
        // In the absence of a wallpaper thumbnail the live scene is not
        // available until compositing. Defer the lens to that pass.
        if self.optical && !self.s.thumbs.contains_key(&desktop::wall_path(self.c)) {
            self.frost(
                bounds,
                radius(key, self.c),
                self.c.c(super::key(key).0),
                false,
            );
        } else {
            crate::optics::preview(self.g, self.c, key, bounds)
        }
    }
    fn sample_island(&self) {
        let c = self.c;
        let g = self.g;
        let s = self.s;
        self.backdrop([248, 91, 612, 102], 8);
        let w = 300 * c.n("iw", 100).clamp(90, 130) / 100;
        let h = 56 * c.n("ih", 100).clamp(90, 130) / 100;
        let x = 554 - w / 2;
        if glass("island", c) {
            self.material_preview("island", [x, 142 - h / 2, w, h]);
        } else {
            g.rect(
                x,
                142 - h / 2,
                w,
                h,
                17,
                alpha(c.c("Island"), 249 * c.n("ia", 100) / 100),
            );
        }
        if let Some(img) = s.cover.as_ref().filter(|_| c.on("art")) {
            g.cover(img, [x + 12, 125, 34, 34], 6)
        } else {
            g.txt("\u{e8d6}", x + 11, 125, 34, 34, -17, c.c("Symbol"), 1)
        }
        let song = &s.live.song;
        g.bold(
            if song.title.is_empty() {
                c.tr("Player")
            } else {
                &song.title
            },
            [x + 57, 118, w - 165, 26],
            13,
            c.c("Head"),
            0,
        );
        g.txt(
            if song.artist.is_empty() {
                c.tr("Music")
            } else {
                &song.artist
            },
            x + 57,
            142,
            w - 165,
            20,
            12,
            c.c("Detail"),
            0,
        );
        for (i, key) in ["prev", "play", "next"].iter().enumerate() {
            g.transport(
                x + w - 85 + 30 * i as i32,
                142,
                key,
                song.playing,
                if i == 1 { 7 } else { 5 },
                c.c(if i == 1 { "IslandPlay" } else { "IslandSkip" }),
            );
        }
    }

    fn appearance(&mut self, bar: bool) {
        let g = self.g;
        let c = self.c;
        if !bar && !crate::optics::available() {
            g.bold(
                [
                    "Optional component",
                    "Opcjonalny składnik",
                    "Composant facultatif",
                ][c.lang],
                [248, 110, 610, 36],
                17,
                self.ink,
                0,
            );
            for (i, line) in [
                [
                    "Close Yozakura and run Setup again.",
                    "Zamknij Yozakurę i uruchom ponownie instalator.",
                    "Fermez Yozakura et relancez le programme d’installation.",
                ],
                [
                    "Select Liquid Glass and apply the change.",
                    "Zaznacz Liquid Glass i zastosuj zmianę.",
                    "Cochez Liquid Glass et appliquez la modification.",
                ],
                [
                    "To remove it later, clear the same checkbox.",
                    "Aby usunąć moduł, odznacz to samo pole.",
                    "Pour le retirer, décochez la même case.",
                ],
            ]
            .iter()
            .enumerate()
            {
                g.txt(
                    line[c.lang],
                    248,
                    158 + i as i32 * 32,
                    610,
                    32,
                    14,
                    self.muted,
                    0,
                );
            }
            return;
        }
        for (i, name) in ["Appearance", if bar { "Buttons" } else { "Surfaces" }]
            .iter()
            .enumerate()
        {
            let x = 246 + 155 * i as i32;
            let hot = self.hit(x, 81, 155, 44, &format!("tab:{i}"));
            if hot && self.s.tab != i {
                g.rect(x + 3, 84, 149, 35, 8, alpha(c.c("Field"), 125));
            }
            if self.s.tab == i {
                g.bold(c.tr(name), [x, 81, 155, 40], 14, self.ink, 1);
                g.rect(x + 55, 119, 45, 3, 1, self.accent);
            } else {
                g.txt(c.tr(name), x, 81, 155, 40, 14, self.muted, 1)
            }
        }
        self.pill(695, 83, 165, "Colors", "go:Colors", false);
        let id = if bar { "custom" } else { "glass" };
        g.txt(
            c.tr(if bar {
                "Yozakura taskbar"
            } else {
                "Liquid Glass"
            }),
            252,
            141,
            230,
            40,
            14,
            self.ink,
            0,
        );
        self.switch_at(
            if bar { 488 } else { 821 },
            161,
            c.on(id),
            &format!("toggle:{id}"),
        );
        if bar {
            g.txt(c.tr("Center icons"), 567, 141, 220, 40, 14, self.ink, 0);
            self.switch_at(813, 161, c.on("center"), "toggle:center");
        } else {
            self.line(188);
            if self.s.tab == 0 {
                for (y, h) in [(196, 158), (364, 158)] {
                    g.rect(
                        235,
                        y,
                        638,
                        h,
                        12,
                        alpha(c.c("Card"), if self.optical { 42 } else { 255 }),
                    );
                }
            }
        }
        if self.s.tab == 1 {
            let opts = if bar {
                [
                    ("search", "Search"),
                    ("pinned", "Pinned"),
                    ("windows", "Open windows"),
                    ("labels", "Window titles"),
                    ("quick", "Quick settings"),
                    ("clock", "Clock"),
                    ("showDate", "Date"),
                    ("glow", "Hover motion"),
                ]
            } else {
                [
                    ("launcher", "Start menu"),
                    ("controls", "Quick settings"),
                    ("notes", "Notifications"),
                    ("settings", "Settings"),
                    ("island", "Dynamic Island"),
                    ("bar", "Taskbar"),
                    ("tray", "Context menus"),
                    ("monitor", "Monitor"),
                ]
            };
            for (i, (key, label)) in opts.into_iter().enumerate() {
                let x = 248 + 315 * (i as i32 % 2);
                let y = 237 + 63 * (i as i32 / 2);
                if self.optical {
                    self.frost([x - 12, y - 24, 311, 48], 12, c.c("Card"), false)
                }
                g.txt(c.tr(label), x, y - 20, 235, 40, 14, self.ink, 0);
                self.switch_at(x + 250, y, c.on(key), &format!("toggle:{key}"))
            }
        } else if bar {
            let docked = glass("bar", c);
            if docked {
                let h = dock::dock_height(c);
                let bounds = [248, 239 - h / 2, 612, h];
                self.backdrop(bounds, c.n("radius", 12));
                self.material_preview("bar", bounds);
            } else {
                g.rect(248, 212, 612, 54, c.n("radius", 12), c.c("BarBg"));
            }
            let size = if docked {
                dock::dock_size(c)
            } else {
                c.n("size", 27)
            };
            let step = (size + 2 * c.n("gap", 9) + if docked { 4 } else { 0 }).min(88);
            let mut x = if c.on("center") { 554 - 3 * step } else { 278 };
            g.flower(x, 239, 11, c.c("BarInk"));
            for a in self.s.apps.iter().take(6) {
                x += step;
                self.icon(a, x - size / 2, 239 - size / 2, size)
            }
            for (i, (id, title, range, unit)) in [
                ("size", "Icon size", (16, 36, 27), " px"),
                ("gap", "Icon spacing", (2, 20, 9), " px"),
                ("radius", "Corner radius", (0, 24, 12), " px"),
                (
                    "dockHeight",
                    ["Dock height", "Wysokość Docka", "Hauteur du Dock"][c.lang],
                    (48, 80, 60),
                    " px",
                ),
                (
                    "dockTint",
                    ["Dock tint", "Przyciemnienie", "Teinte du Dock"][c.lang],
                    (0, 100, 0),
                    "%",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if docked || i < 3 {
                    self.pref(306 + 46 * i as i32, id, title, range, unit)
                }
            }
        } else {
            for (i, (id, title, range, unit)) in [
                ("opacity", "Tint opacity", (45, 100, 76), "%"),
                ("blur", "Blur", (4, 36, 19), " px"),
                ("shine", "Reflections", (0, 85, 28), "%"),
                ("lens", "Edge distortion", (0, 100, 34), "%"),
                (
                    "glassSaturation",
                    ["Colour saturation", "Nasycenie tła", "Saturation"][c.lang],
                    (0, 100, 62),
                    "%",
                ),
                (
                    "glassWash",
                    ["Surface wash", "Poświata tafli", "Voile de surface"][c.lang],
                    (0, 100, 50),
                    "%",
                ),
                ("curve", "Corner radius", (0, 30, 16), " px"),
                ("anim", "Animation duration", (0, 180, 100), "%"),
            ]
            .into_iter()
            .enumerate()
            {
                self.pref(
                    215 + 40 * i as i32 + if i >= 4 { 8 } else { 0 },
                    id,
                    title,
                    range,
                    unit,
                )
            }
        }
        if bar || self.s.tab != 0 {
            self.line(523);
        }
        if bar {
            self.keys(553, "Ctrl+Alt+T");
            self.button(248, 545, 280, 42, "Windows taskbar", "native", false)
        } else {
            g.txt(
                if self.optical {
                    [
                        "Live refraction · visible in screen sharing",
                        "Załamanie na żywo · widoczne na transmisji ekranu",
                        "Réfraction en direct · visible en partage d’écran",
                    ][c.lang]
                } else {
                    [
                        "Windows backdrop",
                        "Tło systemu Windows",
                        "Arrière-plan Windows",
                    ][c.lang]
                },
                248,
                547,
                435,
                40,
                13,
                self.muted,
                0,
            );
            self.pill(698, 549, 162, "Reset glass", "reset-glass", false)
        }
    }
    fn focus_clock(&mut self) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        let minutes = c
            .n(
                if s.rest { "rest" } else { "focus" },
                if s.rest { 5 } else { 25 },
            )
            .max(1);
        let full = minutes as u64 * 60;
        let left = s
            .focus
            .map(|t| t.saturating_duration_since(Instant::now()).as_secs())
            .unwrap_or(if s.remain > 0 { s.remain } else { full });
        for j in 0..60 {
            let a = j as f32 * std::f32::consts::TAU / 60.;
            let point = |r: f32| [554. + r * a.sin(), 208. - r * a.cos()];
            g.line(
                point(110.),
                point(if j % 5 == 0 { 118. } else { 114. }),
                1.,
                self.muted,
            );
        }
        g.arc(554, 208, 102, 1., c.c("Field"));
        g.arc(554, 208, 102, left as f32 / full as f32, self.accent);
        g.bold(
            &format!("{:02}:{:02}", left / 60, left % 60),
            [407, 164, 294, 66],
            42,
            self.ink,
            1,
        );
        g.txt(
            c.tr(if s.rest { "Break" } else { "Focus" }),
            404,
            226,
            300,
            32,
            14,
            self.muted,
            1,
        );
        self.pill(
            371,
            363,
            205,
            if s.focus.is_some() {
                "Pause"
            } else if s.remain > 0 {
                "Resume"
            } else {
                "Start focus"
            },
            "focus",
            true,
        );
        self.pill(587, 363, 150, "Stop", "stop", false);
        self.line(435);
        self.pref(481, "focus", "Session length", (1, 90, 25), " min");
        self.pref(545, "rest", "Break", (1, 30, 5), " min");
    }
    pub(super) fn settings(&mut self, k: &str) {
        self.nav(k);
        if k == "Desktop" {
            self.home();
            return;
        }
        let g = self.g;
        let c = self.c;
        g.bold(c.tr(k), [248, 17, 384, 46], 22, self.ink, 0);
        self.button(840, 24, 32, 32, "\u{e711}", "close", false);
        self.line(73);
        match k {
            "Wallpaper" => self.wallpaper(),
            "Locations" => self.places(),
            "Taskbar" | "Liquid Glass" => self.appearance(k == "Taskbar"),
            "Colors" => self.colors(),
            "Focus" => self.focus_clock(),
            "Media" => {
                self.subtitle(84, "Player");
                self.switch(
                    117,
                    68,
                    "art",
                    "Album artwork",
                    "Show the cover on the desktop and in the player.",
                );
                self.switch(
                    185,
                    68,
                    "dynamic",
                    "Artwork colors",
                    if g.classic_style.get() {
                        "Use the cover colors in the desktop widget."
                    } else {
                        "Use the colors of the current album."
                    },
                );
                self.switch(
                    253,
                    68,
                    "visual",
                    "Audio waveform",
                    if g.classic_style.get() {
                        "Follow the music as it plays."
                    } else {
                        "Follow the output volume during playback."
                    },
                );
                if g.classic_style.get() {
                    self.line(184);
                    self.line(252);
                } else {
                    self.line(330);
                }
                self.subtitle(342, "Dynamic Island");
                self.switch(
                    381,
                    68,
                    "islandOn",
                    "Show island",
                    "Move to the top center of the screen to expand it.",
                );
                self.switch(
                    449,
                    68,
                    "notify",
                    "Notification names",
                    "Show the app name without the message.",
                );
                if g.classic_style.get() {
                    self.line(448);
                } else {
                    self.line(532);
                }
                self.pill(662, 554, 198, "Open mixer", "go:mixer", false)
            }
            "Behavior" => {
                if g.classic_style.get() && c.on("custom") {
                    self.subtitle(84, "Desktop");
                    self.pill(248, 126, 262, "Taskbar", "go:Taskbar", false);
                    g.txt(
                        c.tr("Yozakura taskbar is on"),
                        532,
                        126,
                        312,
                        38,
                        13,
                        self.ink,
                        0,
                    );
                    g.txt(
                        c.tr("Use Ctrl + Alt + T to reveal the Windows taskbar."),
                        248,
                        174,
                        610,
                        44,
                        13,
                        self.muted,
                        0,
                    );
                } else {
                    self.subtitle(88, "Taskbar");
                    self.pill(248, 131, 244, "Taskbar", "go:Taskbar", false);
                    self.line(187);
                    self.subtitle(196, "Desktop");
                }
                self.switch(
                    232,
                    58,
                    "icons",
                    "Hide desktop icons",
                    "Move to the screen edges to show them.",
                );
                self.switch(290, 58, "cursor", "Animated cursor", "");
                self.line(350);
                self.subtitle(354, "Gaming");
                self.switch(
                    388,
                    62,
                    "gaming",
                    "Gaming mode",
                    "Pause the wallpaper behind full-screen apps.",
                );
                self.switch(
                    450,
                    62,
                    "overlay",
                    "Performance monitor",
                    "Show the selected readings in games.",
                );
                self.switch(
                    512,
                    62,
                    "altSpace",
                    "App launcher",
                    "Search apps from any window with Alt + Space.",
                )
            }
            "Dynamic Island" => {
                self.sample_island();
                self.pref(227, "iw", "Island width", (90, 130, 100), "%");
                self.pref(277, "ih", "Island height", (90, 130, 100), "%");
                self.pref(327, "ia", "Opacity", (45, 100, 100), "%");
                self.switch(
                    367,
                    58,
                    "islandOn",
                    "Show island",
                    "Move to the top center of the screen to expand it.",
                );
                self.switch(
                    425,
                    58,
                    "lyrics",
                    "Synced lyrics",
                    "Show lyrics when available.",
                );
                self.switch(
                    483,
                    58,
                    "events",
                    "Device and download alerts",
                    "Audio, microphone, Wi-Fi, Bluetooth and downloads",
                );
                for (i, (name, id)) in [
                    ("Output", "go:speakers"),
                    ("Clipboard", "go:clip"),
                    ("Focus / pause", "focus"),
                    ("Stop", "stop"),
                ]
                .into_iter()
                .enumerate()
                {
                    self.pill(248 + i as i32 * 155, 555, 145, name, id, false)
                }
            }
            "Monitor" => {
                self.switch(84, 68, "manual", "Always visible", "Pin outside games");
                self.line(160);
                self.subtitle(166, "Readings");
                let l = &self.s.live;
                for (i, (key, title, val)) in [
                    ("cpu", "CPU usage", Some(l.cpu)),
                    ("temp", "CPU temperature", l.temp),
                    ("ram", "RAM usage", Some(l.ram)),
                    ("gpu", "GPU usage", l.gpu.map(|x| x.0 as i32)),
                    ("gtemp", "GPU temperature", l.gpu.map(|x| x.1 as i32)),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 204 + i as i32 * 52;
                    self.switch(y, 52, key, title, "");
                    g.txt(
                        &val.map(|v| {
                            format!("{v}{}", if key.ends_with("temp") { "°C" } else { "%" })
                        })
                        .unwrap_or("—".into()),
                        654,
                        y,
                        126,
                        52,
                        14,
                        self.muted,
                        2,
                    )
                }
                self.line(468);
                self.pref(515, "shade", "Background", (0, 100, 0), "%");
                self.pill(685, 555, 175, "Core Temp", "core", false)
            }
            "Language" => {
                self.subtitle(96, "Interface language");
                for (i, label) in LANGS.iter().enumerate() {
                    let y = 149 + i as i32 * 59;
                    let hot = self.hit(248, y, 612, 52, &format!("lang:{i}"));
                    if self.optical || hot || i == c.lang {
                        self.frost(
                            [248, y, 612, 52],
                            7,
                            c.c(if i == c.lang { "Selected" } else { "Field" }),
                            hot,
                        )
                    }
                    g.txt(label, 268, y, 422, 52, 15, self.ink, 0);
                    if i == c.lang {
                        g.txt("\u{e73e}", 806, y, 38, 52, -14, self.accent, 1)
                    }
                }
            }
            "Shortcuts" => {
                for (i, (title, key)) in [
                    ("Start menu", "Win"),
                    ("Search apps", "Alt+Space"),
                    ("Quick settings", "Win+A"),
                    ("Notifications", "Win+N"),
                    ("Clipboard", "Win+V"),
                    ("Volume mixer", "Ctrl+Alt+B"),
                    ("Window layouts", "Ctrl+Alt+K"),
                    ("File preview", "Ctrl+Alt+U"),
                    ("Cinema mode", "Ctrl+Alt+J"),
                    ("Performance monitor", "Ctrl+Alt+G"),
                    ("Focus / pause", "Ctrl+Alt+F"),
                    ("Show or hide widgets", "Ctrl+Alt+W"),
                    ("Pause or resume wallpaper", "Ctrl+Alt+P"),
                    ("Settings", "Ctrl+Alt+Y"),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 88 + i as i32 * 37;
                    g.txt(c.tr(title), 249, y, 390, 25, 14, self.ink, 0);
                    self.keys(y, key)
                }
            }
            _ => {}
        }
    }
}
