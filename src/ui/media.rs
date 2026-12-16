use super::*;
impl State {
    pub fn volume_tip(&self) -> bool {
        !self.expanded
            && self
                .signal
                .starts_with(&format!("{}  ", self.cfg.tr("Sound")))
    }
    pub fn percent(&self) -> i32 {
        self.seek_value
            .unwrap_or((self.live.song.pos * 100 / self.live.song.len.max(1)) as i32)
            .clamp(0, 100)
    }
    fn lyric(&self) -> Option<&str> {
        self.lyrics
            .iter()
            .rev()
            .find(|x| x.0 <= self.live.song.pos.max(0) as u64 * 1000)
            .filter(|_| self.cfg.on("lyrics"))
            .map(|x| x.1.as_str())
    }
}
impl Ui<'_> {
    pub(super) fn timeline(&mut self, x: i32, y: i32, w: i32, v: i32, track: u32, ink: u32) {
        let n = w * v.clamp(0, 100) / 100;
        let hot = self.hit(x, y - 9, w + 1, 19, "slide:seek");
        let h = if self.scope == "widget" { 1 } else { 3 };
        self.g.rect(x, y - h / 2, w, h, 1, track);
        self.g.rect(x, y - h / 2, n, h, 1, ink);
        if self.scope != "widget" || hot {
            let r = if hot { 5 } else { 3 };
            self.knob(x + n, y, r, ink, false);
        }
    }
    pub(super) fn media_keys(&mut self, x: i32, y: i32, gap: i32, size: i32) {
        for (i, key) in ["prev", "play", "next"].iter().enumerate() {
            let x = x + i as i32 * gap;
            let center = i == 1;
            let is_island = self.scope == "island";
            let color = match self.scope {
                "widget" => self.c.c(if center { "Play" } else { "Skip" }),
                "island" => self.c.c(if center { "IslandPlay" } else { "IslandSkip" }),
                _ => self.c.c("Paper"),
            };
            let hot = self.hit(x - 18, y - 16, 36, 32, key);
            if self.optical && (hot || is_island && center) {
                self.frost(
                    [x - 16, y - 16, 32, 32],
                    16,
                    self.c.c(if is_island { "IslandHover" } else { "Accent" }),
                    hot,
                )
            } else if hot || is_island && center {
                let base = if is_island {
                    self.c.c("IslandHover")
                } else if self.scope == "widget" {
                    self.c.c("MusicHover")
                } else {
                    self.c.c("Accent")
                };
                self.g.rect(
                    x - 16,
                    y - 16,
                    32,
                    32,
                    16,
                    alpha(base, if hot { 58 } else { 25 }),
                );
            }
            self.g.transport(
                x,
                y,
                key,
                self.s.live.song.playing,
                size + i32::from(center),
                color,
            );
        }
    }
    fn island(&mut self) {
        let g = self.g;
        let s = self.s;
        let c = self.c;
        let l = &s.live;
        if !s.expanded {
            if s.volume_tip() {
                g.txt(
                    if l.muted { "\u{e74f}" } else { "\u{e767}" },
                    4,
                    0,
                    34,
                    36,
                    -16,
                    c.c("Sound"),
                    1,
                );
                self.rail(41, 18, 121, l.volume, "volume");
                g.bold(
                    &if l.muted {
                        c.tr("Off").into()
                    } else {
                        format!("{}%", l.volume)
                    },
                    [168, 0, 46, 36],
                    12,
                    self.ink,
                    1,
                )
            } else {
                let text = if !s.signal.is_empty() {
                    s.signal.clone()
                } else if s.focus.is_some() || s.remain > 0 {
                    format!(
                        "{}   {}",
                        c.tr(if s.rest { "Break" } else { "Focus" }),
                        s.time()
                    )
                } else if !l.song.title.is_empty() {
                    l.song.title.clone()
                } else {
                    Local::now().format("%H:%M").to_string()
                };
                let label = text.trim();
                if g.classic_style.get()
                    && (label == c.tr("Microphone muted") || label == c.tr("Microphone on"))
                {
                    g.txt(
                        if label == c.tr("Microphone muted") {
                            "\u{ec54}"
                        } else {
                            "\u{e720}"
                        },
                        8,
                        0,
                        34,
                        34,
                        -17,
                        c.c("Symbol"),
                        1,
                    );
                    g.bold(label, [47, 0, 197, 34], 13, self.ink, 0);
                } else if let Some(app) = label
                    .strip_prefix(c.tr("New notification"))
                    .filter(|_| g.classic_style.get())
                {
                    let app = app.trim();
                    if let Some(icon) = s
                        .apps
                        .iter()
                        .find(|a| a.name.eq_ignore_ascii_case(app))
                        .and_then(|a| s.icons.get(&icon_key(a)))
                    {
                        g.cover(icon, [14, 7, 20, 20], 5)
                    } else {
                        g.txt("\u{ea8f}", 10, 0, 28, 34, -17, c.c("Symbol"), 1);
                    }
                    g.bold(app, [44, 0, 193, 34], 13, self.ink, 0);
                } else {
                    g.bold(&text, [8, 0, g.w - 16, g.h], 13, self.ink, 1);
                }
            }
            self.hit(0, 0, g.w, g.h, "expand");
            return;
        }
        let timer = s.focus.is_some() || s.remain > 0;
        if let Some(img) = s.cover.as_ref().filter(|_| c.on("art") && !timer) {
            g.cover(img, [14, 12, 56, 56], 8)
        } else {
            self.frost([14, 12, 56, 56], 8, c.c("Tile"), false);
            g.txt(
                if timer { "\u{e916}" } else { "\u{e8d6}" },
                14,
                12,
                56,
                56,
                -22,
                c.c("Symbol"),
                1,
            );
        }
        let time = s.time();
        let title = if timer {
            c.tr(if s.rest { "Break" } else { "Focus" })
        } else if l.song.title.is_empty() {
            c.tr("Player")
        } else {
            &l.song.title
        };
        let artist = if timer {
            &time
        } else {
            s.lyric().unwrap_or(if l.song.artist.is_empty() {
                &l.song.app
            } else {
                &l.song.artist
            })
        };
        g.bold(title, [83, 10, 151, 23], 15, self.ink, 0);
        g.txt(artist, 83, 32, 151, 19, 12, self.muted, 0);
        self.media_keys(254, 30, if g.classic_style.get() { 37 } else { 38 }, 6);
        self.timeline(83, 62, 256, s.percent(), c.c("Track"), self.ink);
        let app = l.song.app.to_lowercase();
        let session = l
            .mixer
            .iter()
            .find(|(n, _)| music(n) && app.contains(&n.to_lowercase()));
        let target = if let Some(v) = s.gain.filter(|_| app.contains("spotifast")) {
            Some(("spot".to_string(), v))
        } else if let Some((id, v)) = session {
            Some((format!("mix:{id}"), *v))
        } else if music(&app) {
            None
        } else {
            Some(("volume".to_string(), l.volume))
        };
        if let Some((id, v)) = target {
            let muted = v == 0 || id == "volume" && l.muted;
            let hot = self.hit(9, 72, 30, 28, "go:speakers");
            g.txt(
                if muted { "\u{e74f}" } else { "\u{e767}" },
                9,
                72,
                30,
                28,
                -16,
                c.c(if hot { "IslandHover" } else { "Sound" }),
                1,
            );
            let d = 294 * v.clamp(0, 100) / 100;
            let hot = self.hit(43, 74, 295, 24, &format!("slide:{id}"));
            g.rect(43, 85, 294, 3, 1, c.c("Track"));
            g.rect(
                43,
                85,
                d,
                3,
                1,
                c.c(if muted { "Silence" } else { "Level" }),
            );
            let r = if hot { 5 } else { 3 };
            self.knob(43 + d, 86, r, c.c("Thumb"), false);
        } else {
            g.txt(
                c.tr("Player volume unavailable"),
                43,
                73,
                294,
                26,
                12,
                self.muted,
                0,
            )
        }
        g.rect(18, 101, 322, 1, 0, alpha(self.muted, 55));
        g.rect(197, 113, 1, 18, 0, alpha(self.muted, 65));
        for (i, (k, v)) in [
            ("CPU", format!("{}%", l.cpu)),
            (
                "GPU",
                l.gpu.map(|v| format!("{}%", v.0)).unwrap_or("—".into()),
            ),
            ("RAM", format!("{}%", l.ram)),
        ]
        .iter()
        .enumerate()
        {
            let x = 9 + 60 * i as i32;
            g.txt(k, x, 104, 60, 15, 10, self.muted, 1);
            g.bold(v, [x, 117, 60, 20], 13, self.ink, 1);
        }
        for (i, (icon, id)) in [
            ("\u{e7f4}", "go:speakers"),
            ("\u{e77f}", "go:clip"),
            (
                if s.focus.is_some() {
                    "\u{e769}"
                } else {
                    "\u{e916}"
                },
                "focus",
            ),
            ("\u{e71a}", "stop"),
        ]
        .iter()
        .enumerate()
        {
            let x = 222 + i as i32 * 35;
            let hot = self.hit(x - 16, 105, 32, 34, id);
            if hot {
                self.frost([x - 15, 107, 30, 30], 8, c.c("Tile"), true)
            }
            let ink = c.c(if hot { "IslandHover" } else { "Symbol" });
            g.txt(
                icon,
                x - 16,
                105,
                32,
                34,
                -16,
                if i == 3 && !timer {
                    alpha(ink, 80)
                } else {
                    ink
                },
                1,
            );
        }
    }
    pub(super) fn desktop(&mut self, k: &str) {
        let s = self.s;
        let c = self.c;
        let l = &s.live;
        let g = self.g;
        if k == "hud" {
            let text = s.monitor();
            for (x, y) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                g.bold(&text, [x, y, g.w, 36], 14, alpha(c.c("HudShadow"), 168), 1)
            }
            g.bold(&text, [0, 0, g.w, 36], 14, c.c("HudText"), 1);
            return;
        }
        if k == "island" {
            self.island();
            return;
        }
        let now = Local::now();
        let label = |v: &str, cy: i32, px: i32, width: i32, key: &str| {
            let x = (360 - width) / 2;
            for (dx, dy, ink) in [
                (0, 1, alpha(c.c("Shadow"), 137)),
                (1, 1, alpha(c.c("Shadow"), 137)),
                (0, 0, c.c(key)),
            ] {
                if key == "Clock" {
                    g.txt(v, x + dx, cy - px + dy, width, px * 2, px, ink, 1)
                } else {
                    g.bold(
                        v,
                        [x + dx, cy - px + dy, width, px * 2],
                        px - i32::from(px < 19),
                        ink,
                        1,
                    )
                }
            }
        };
        label(&now.format("%H:%M").to_string(), 43, 76, 276, "Clock");
        label(&self.date_text(), 95, 22, 316, "Date");
        let forecast: Vec<_> = s.weather.split('\t').collect();
        if forecast.len() == 3 {
            label(
                &format!("{}    {}", forecast[0], c.tr(forecast[1])),
                124,
                18,
                308,
                "Weather",
            );
        }
        label(
            &format!(
                "{}    {}",
                forecast.get(2).unwrap_or(&""),
                desktop::world(c)
            ),
            149,
            16,
            330,
            "Sun",
        );
        let gpu = l
            .gpu
            .map(|(u, t)| format!("GPU {u}%   {t}°C"))
            .unwrap_or_default();
        label(
            &format!("CPU {}%    RAM {}%    {gpu}", l.cpu, l.ram),
            173,
            16,
            355,
            "Metrics",
        );
        let (x, width) = if let Some(img) = s.cover.as_ref().filter(|_| c.on("art")) {
            g.cover(img, [48, 197, 54, 54], 8);
            (113, 198)
        } else {
            (50, 260)
        };
        let title = if l.song.title.is_empty() {
            if l.song.app.is_empty() {
                c.tr("Player")
            } else {
                &l.song.app
            }
        } else {
            &l.song.title
        };
        let artist = s.lyric().unwrap_or(&l.song.artist);
        let tint = s
            .cover_color
            .filter(|_| c.on("dynamic"))
            .map(|v| {
                if c.n("profile", 0) == 2 && c.s("Music").is_empty() {
                    blend(v, c.c("Night"), 32, 100)
                } else {
                    v
                }
            })
            .unwrap_or(c.c("Artist"));
        for (v, y, px, ink) in [(title, 196, 20, c.c("Song")), (artist, 222, 16, tint)] {
            g.bold(
                v,
                [x + 1, y + 1, width, 28],
                px,
                alpha(c.c("SongShadow"), 175),
                0,
            );
            g.bold(v, [x, y, width, 28], px, ink, 0);
        }
        self.timeline(48, 264, 264, s.percent(), c.c("Timeline"), c.c("Position"));
        self.media_keys(122, 295, 58, 8);
        if c.on("visual") && s.wave.iter().any(|v| *v > 0) {
            let mut last = [84., 330.];
            let mut echo = last;
            let shades = ["WaveA", "WaveB", "WaveC", "WaveD", "WaveE"];
            let phase =
                now.timestamp_millis().rem_euclid(2000) as f32 * std::f32::consts::TAU / 2000.;
            for i in 1..=96 {
                let x = (i - 48) as f32 / 48.;
                let amp =
                    (s.wave[(i * 27 / 96) as usize] as f32 * 0.19).min(14.) * (1. - x * x).powi(2);
                let pt = [
                    84. + i as f32 * 2.,
                    330. + amp
                        * (0.75 * (9. * x - phase * 2.).sin() + 0.25 * (16. * x + phase).sin()),
                ];
                let trail = [pt[0], 330. + amp * 0.7 * (8. * x + phase).sin()];
                let j = ((i - 1) / 24) as usize;
                g.line(echo, trail, 0.95, c.c("Echo"));
                g.line(
                    last,
                    pt,
                    1.65,
                    blend(c.c(shades[j]), c.c(shades[j + 1]), (i - 1) % 24, 24),
                );
                last = pt;
                echo = trail;
            }
        }
    }
}
