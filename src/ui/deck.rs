use super::*;
impl Ui<'_> {
    pub(super) fn rail(&mut self, x: i32, y: i32, w: i32, percent: i32, id: &str) {
        let g = self.g;
        let n = percent.clamp(0, 100) * w / 100;
        let hot = self.hit(x, y - 13, w + 1, 26, &format!("slide:{id}"));
        let r = if hot { 6 } else { 5 };
        g.rect(x, y - 2, w, 4, 2, self.c.c("Slider"));
        g.rect(x, y - 2, n, 4, 2, self.accent);
        self.knob(x + n, y, r, self.c.c("Knob"), false);
    }
    pub(super) fn device_icon(&self, x: i32, y: i32, icon: &str, on: bool) {
        let cell = [x - 17, y - 17, 34, 34];
        if on {
            self.tinted(cell, 17, self.accent, false)
        } else {
            self.frost(cell, 17, self.c.c("PanelField"), false)
        }
        self.g.txt(
            icon,
            x - 16,
            y - 16,
            32,
            32,
            if self.g.classic_style.get() { -17 } else { -16 },
            if on {
                readable(self.accent)
            } else {
                self.c.c("PanelIcon")
            },
            1,
        );
    }
    fn quick(&mut self) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        let classic = g.classic_style.get();
        let rail = hex(c.s("Card")).unwrap_or_else(|| c.c("PlayerB"));
        let wired = s.live.wired.as_ref().is_some_and(|v| v.connected);
        for (i, (label, icon, cmd)) in [
            ("Wi-Fi", "\u{e701}", "go:wifi"),
            ("Bluetooth", "\u{e702}", "go:bt"),
            ("Focus", "\u{e916}", "focus"),
            ("Clipboard", "\u{e77f}", "go:clip"),
        ]
        .iter()
        .enumerate()
        {
            let ethernet = i == 0 && wired;
            let (label, icon) = if ethernet {
                ("Ethernet", "\u{e839}")
            } else {
                (*label, *icon)
            };
            let shift = i32::from(classic);
            let x = if classic {
                if i < 2 {
                    16
                } else {
                    204
                }
            } else if i < 2 {
                17
            } else {
                209
            };
            let y = 58 + 60 * (i as i32 % 2);
            let w = if classic {
                178
            } else if i < 2 {
                181
            } else {
                173
            };
            if i % 2 == 0 {
                self.frost(
                    [x, 21 - shift, w, 135 + shift],
                    14,
                    if classic {
                        rail
                    } else {
                        blend(c.c("Panel"), c.c("PanelField"), 55, 100)
                    },
                    false,
                );
            }
            if classic && i % 2 == 0 {
                g.rect(x + 56, y + 30, w - 70, 1, 0, alpha(c.c("Rule"), 150));
            }
            let hot = self.hit(x + 5, y - 28, w - 10, 56, cmd);
            let on = if i < 2 {
                ethernet || s.radio[i] == Some(true)
            } else {
                i == 2 && s.focus.is_some()
            };
            if hot {
                self.frost(
                    [x + 5, y - 28, w - 10, 56],
                    10,
                    if classic {
                        blend(rail, c.c("PanelHover"), 78, 100)
                    } else {
                        c.c(if on { "ActiveHover" } else { "PanelHover" })
                    },
                    true,
                );
            }
            self.device_icon(x + 29, y, icon, on);
            let detail = if ethernet {
                c.tr("Connected").to_string()
            } else if i < 2 {
                match s.radio[i] {
                    Some(true) => c.tr("On").to_string(),
                    Some(false) => c.tr("Off").to_string(),
                    None => "…".into(),
                }
            } else if i == 2 && (s.focus.is_some() || s.remain > 0) {
                s.time()
            } else {
                String::new()
            };
            let text_x = x + 55 + shift;
            if detail.is_empty() {
                g.bold(
                    c.tr(label),
                    [text_x, y - 17, w - 59, 34],
                    13 + shift,
                    self.ink,
                    0,
                )
            } else {
                g.bold(
                    c.tr(label),
                    [text_x, y - 21, w - 62, 24],
                    13 + shift,
                    self.ink,
                    0,
                );
                g.txt(
                    &detail,
                    text_x,
                    y + 2,
                    w - if i < 2 { 82 } else { 60 },
                    18,
                    11 + shift,
                    if on { self.accent } else { self.muted },
                    0,
                )
            }
            if i < 2 {
                g.txt("\u{e76c}", x + w - 34, y - 12, 28, 24, -10, self.muted, 1);
            }
        }
        for (i, (title, v, id)) in [
            ("Display", s.light, "light"),
            ("Sound", s.live.volume, "volume"),
        ]
        .into_iter()
        .enumerate()
        {
            let cy = 226 + i as i32 * 71;
            g.bold(c.tr(title), [22, cy - 41, 260, 24], 13, self.ink, 0);
            let pct = if v < 0 {
                "—".to_string()
            } else {
                format!("{v}%")
            };
            g.txt(&pct, 283, cy - 41, 92, 24, 12, self.muted, 2);
            let n = v.clamp(0, 100) * 330 / 100;
            let muted = i == 1 && s.live.muted;
            self.frost([22, cy - 12, 354, 24], 12, c.c("Slider"), false);
            g.rect(
                22,
                cy - 12,
                if self.optical {
                    (n + 14).max(24)
                } else {
                    n + 24
                },
                24,
                12,
                self.translucent(if muted { self.muted } else { self.accent }, 189),
            );
            self.hit(34, cy - 15, 331, 30, &format!("slide:{id}"));
            let icon = if i == 0 {
                "\u{e706}"
            } else if muted || v == 0 {
                "\u{e74f}"
            } else {
                "\u{e767}"
            };
            g.txt(
                icon,
                24,
                cy - 12,
                27,
                24,
                -15,
                readable(if n < 15 { c.c("Slider") } else { self.accent }),
                1,
            );
            let r = if self.hot.1.abs_diff(cy) < 14 && self.hot.0 > 22 && self.hot.0 < 376 {
                11
            } else {
                10
            };
            self.knob(34 + n, cy, r, c.c("Knob"), false);
            if i == 1 {
                self.hit(22, cy - 42, 135, 26, "mute:volume");
                if n > 22 {
                    self.hit(22, cy - 12, 28, 24, "mute:volume");
                }
            }
        }
        if self.optical {
            self.frost([15, 327, 368, 98], 16, c.c("Panel"), false)
        } else if classic {
            g.rect(16, 326, 366, 96, 14, rail);
        } else {
            g.rect(22, 325, 354, 1, 0, c.c("Rule"));
        }
        let song = &s.live.song;
        if let Some(img) = s.cover.as_ref().filter(|_| c.on("art")) {
            g.cover(img, [24, 337, 54, 54], if classic { 5 } else { 7 })
        } else {
            self.frost(
                [24, 337, 54, 54],
                7,
                if classic {
                    c.c("PlayerA")
                } else {
                    blend(c.c("Panel"), self.accent, 15, 100)
                },
                false,
            );
            g.txt("\u{e8d6}", 24, 337, 54, 54, -20, self.accent, 1)
        }
        g.bold(
            if song.title.is_empty() {
                c.tr("Player")
            } else {
                &song.title
            },
            if classic {
                [92, 339, 147, 26]
            } else {
                [92, 340, 156, 26]
            },
            15,
            self.ink,
            0,
        );
        g.txt(
            if song.artist.is_empty() {
                &song.app
            } else {
                &song.artist
            },
            92,
            if classic { 363 } else { 366 },
            if classic { 147 } else { 156 },
            22,
            12,
            self.muted,
            0,
        );
        if classic {
            self.media_keys(266, 364, 43, 6)
        } else {
            self.media_keys(267, 364, 42, 6);
        }
        let time = |v: i64| format!("{}:{:02}", v.max(0) / 60, v.max(0) % 60);
        let pct = s
            .seek_value
            .unwrap_or((song.pos * 100 / song.len.max(1)) as i32);
        g.txt(
            &time(if s.seek_value.is_some() {
                song.len * pct as i64 / 100
            } else {
                song.pos
            }),
            24,
            395,
            42,
            24,
            11,
            self.muted,
            0,
        );
        g.txt(&time(song.len), 333, 395, 38, 24, 11, self.muted, 2);
        self.timeline(66, 407, 265, pct, c.c("Seek"), self.accent);
        let shelf = blend(c.c("Panel"), c.c("PanelField"), 60, 100);
        if self.optical {
            self.frost([12, 435, 374, 44], 22, shelf, false);
        } else {
            g.rect(0, 431, 398, 55, 0, if classic { rail } else { shelf });
            g.rect(
                0,
                431,
                398,
                1,
                0,
                if classic {
                    alpha(c.c("Rule"), 150)
                } else {
                    c.c("Rule")
                },
            );
        }
        for (x, w, icon, name, cmd) in [
            (17, 128, "\u{e7f4}", "Tools", "go:tools"),
            (158, 123, "\u{e9e9}", "Mixer", "go:mixer"),
            (293, 40, "\u{e713}", "", "go:Desktop"),
            (343, 40, "\u{e711}", "", "close"),
        ] {
            let x = if classic {
                match cmd {
                    "go:tools" => 14,
                    "go:mixer" => 155,
                    "close" => 342,
                    _ => x,
                }
            } else {
                x
            };
            if self.hit(x, 439, w, 39, cmd) {
                self.frost([x, 439, w, 39], 7, c.c("PanelHover"), true)
            }
            g.txt(
                icon,
                x,
                438,
                40,
                40,
                if cmd == "close" { -13 } else { -17 },
                self.ink,
                1,
            );
            if !name.is_empty() {
                g.bold(c.tr(name), [x + 39, 438, w - 40, 40], 14, self.ink, 0)
            }
        }
    }
    pub(super) fn deck(&mut self, k: &str) {
        if k == "quick" {
            self.quick();
            return;
        }
        let g = self.g;
        let c = self.c;
        let s = self.s;
        let k = if k == "arrange" { "tools" } else { k };
        let devices = matches!(k, "wifi" | "bt");
        let cable = if k == "wifi" {
            s.live.wired.as_ref()
        } else {
            None
        };
        let dy = if cable.is_some() { 58 } else { 0 };
        if let Some(wired) = cable {
            let state = c.tr(if wired.connected {
                "Connected"
            } else {
                "Disconnected"
            });
            let text = if wired.mbps > 0 {
                format!("{state}  ·  {} Mbps", wired.mbps)
            } else {
                state.to_string()
            };
            self.device_icon(80, 35, "\u{e839}", wired.connected);
            let name = if wired.name.is_empty() {
                "Ethernet"
            } else {
                wired.name.as_str()
            };
            g.bold(name, [108, 11, 220, 24], 15, self.ink, 0);
            g.txt(
                &text,
                108,
                33,
                230,
                22,
                12,
                if wired.connected {
                    self.accent
                } else {
                    self.muted
                },
                0,
            );
            g.rect(22, 67, 354, 1, 0, alpha(c.c("Rule"), 170));
        }
        self.button(349, 14, 32, 36, "\u{e711}", "close", false);
        if devices {
            let i = usize::from(k == "bt");
            self.button(
                13,
                if dy > 0 { 15 } else { 10 },
                40,
                38,
                "\u{e72b}",
                "go:quick",
                false,
            );
            g.bold(
                if i == 0 { "Wi-Fi" } else { "Bluetooth" },
                [if dy > 0 { 22 } else { 62 }, 10 + dy, 149, 40],
                17,
                self.ink,
                0,
            );
            let on = s.radio[i];
            g.txt(
                on.map(|b| c.tr(if b { "On" } else { "Off" }))
                    .unwrap_or("—"),
                212,
                11 + dy,
                62,
                38,
                13,
                self.muted,
                1,
            );
            self.switch_at(287, 31 + dy, on == Some(true), &format!("{k}-toggle"));
            g.bold(
                c.tr(if i == 0 {
                    "Available networks"
                } else {
                    "Bluetooth devices"
                }),
                [22, 69 + dy, 298, 42],
                13,
                self.muted,
                0,
            );
            self.button(337, 68 + dy, 40, 40, "\u{e72c}", &format!("go:{k}"), false);
        } else {
            for (i, (key, label)) in [
                ("quick", "Controls"),
                ("mixer", "Mixer"),
                ("clip", "Clipboard"),
                ("tools", "Tools"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 18 + 84 * i as i32;
                let hot = self.hit(x, 12, 82, 44, &format!("go:{key}"));
                if self.optical && (hot || key == k) {
                    self.frost([x, 14, 82, 36], 18, c.c("PanelField"), hot);
                }
                if key == k {
                    let width = (label.len() as i32 * 8 + 5).min(78);
                    if !self.optical {
                        g.rect(x + 41 - width / 2, 55, width, 2, 1, self.accent);
                    }
                    g.bold(c.tr(label), [x, 10, 82, 44], 13, self.accent, 1)
                } else {
                    g.txt(
                        c.tr(label),
                        x,
                        10,
                        82,
                        44,
                        13,
                        if hot { self.ink } else { self.muted },
                        1,
                    )
                }
            }
        }
        if g.classic_style.get() {
            g.rect(
                0,
                if devices { 60 + dy } else { 57 },
                398,
                1,
                0,
                alpha(c.c("Rule"), 150),
            );
        } else {
            g.rect(
                22,
                if devices { 60 + dy } else { 57 },
                354,
                1,
                0,
                c.c("Rule"),
            );
        }
        if k == "tools" {
            g.bold(
                c.tr("Arrange active window"),
                [22, 68, 354, 40],
                15,
                self.ink,
                0,
            );
            for (i, label) in [
                "Left half",
                "Right half",
                "Center",
                "Left third",
                "Middle",
                "Right third",
            ]
            .iter()
            .enumerate()
            {
                let x = 77 + 122 * (i as i32 % 3);
                let y = 118 + 74 * (i as i32 / 3);
                let hot = self.hit(x - 56, y - 6, 112, 68, &format!("snap:{i}"));
                if hot {
                    self.frost([x - 56, y - 6, 112, 68], 9, c.c("PanelHover"), true)
                }
                g.rect(x - 27, y, 55, 33, 5, self.muted);
                g.rect(
                    x - 26,
                    y + 1,
                    53,
                    31,
                    4,
                    if hot { c.c("PanelHover") } else { c.c("Panel") },
                );
                g.rect(x - 26, y + 6, 53, 1, 0, self.muted);
                g.rect(
                    x - 23 + [0, 24, 8, 0, 16, 32][i],
                    y + 10,
                    [23, 23, 31, 15, 15, 15][i],
                    19,
                    3,
                    self.accent,
                );
                g.txt(c.tr(label), x - 56, y + 34, 112, 25, 12, self.ink, 1);
            }
            g.rect(22, 265, 354, 1, 0, c.c("Rule"));
            g.bold(c.tr("Shortcuts"), [22, 271, 354, 34], 14, self.ink, 0);
            for (i, (label, key, action)) in [
                ("Controls", "Q", "go:quick"),
                ("Volume mixer", "B", "go:mixer"),
                ("Clipboard search", "V", "go:clip"),
                ("Window layouts", "K", "go:arrange"),
                ("File preview", "U", "preview"),
                ("Cinema mode", "J", "toggle:cinema"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 305 + 29 * i as i32;
                if self.hit(17, y, 363, 28, action) {
                    self.frost([17, y, 363, 28], 5, c.c("PanelHover"), true)
                }
                g.txt(c.tr(label), 22, y, 226, 28, 13, self.muted, 0);
                g.bold(
                    &format!("Ctrl    +    Alt    +    {key}"),
                    [235, y, 138, 28],
                    12,
                    self.ink,
                    2,
                )
            }
            return;
        }
        let mut count = s.rows.len();
        let mut cap = 5;
        if k == "mixer" {
            count = s.live.mixer.len();
            cap = 4;
            g.bold(c.tr("Master volume"), [25, 72, 329, 38], 15, self.ink, 0);
            g.rect(22, 152, 352, 1, 0, c.c("Rule"));
            for (i, (label, v)) in std::iter::once((String::new(), s.live.volume))
                .chain(s.live.mixer.iter().skip(s.scroll).take(4).cloned())
                .enumerate()
            {
                let y = if i == 0 {
                    124
                } else {
                    206 + 64 * (i as i32 - 1)
                };
                let id = if i == 0 {
                    "volume".into()
                } else {
                    format!("mix:{label}")
                };
                if i != 0 {
                    g.txt(&label, 26, y - 43, 340, 27, 13, self.ink, 0)
                }
                let mute = v == 0 || i == 0 && s.live.muted;
                self.button(
                    18,
                    y - 16,
                    37,
                    32,
                    if mute { "\u{e74f}" } else { "\u{e767}" },
                    &format!("mute:{id}"),
                    false,
                );
                self.rail(67, y, 252, v, &id);
                g.txt(&format!("{v}%"), 322, y - 14, 50, 28, 13, self.ink, 2)
            }
        } else if k == "clip" {
            cap = 6;
            self.frost([21, 79, 357, 43], 8, c.c("PanelField"), false);
            g.txt("\u{e721}", 25, 79, 38, 43, -15, self.accent, 1);
            g.txt(
                if s.query.is_empty() {
                    c.tr("Search copied text")
                } else {
                    &s.query
                },
                67,
                79,
                305,
                43,
                14,
                self.muted,
                0,
            );
            let list: Vec<_> = s
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| r.1.to_lowercase().contains(&s.query.to_lowercase()))
                .collect();
            count = list.len();
            for (j, (i, (_, text))) in list.into_iter().skip(s.scroll).take(cap).enumerate() {
                let y = 134 + j as i32 * 47;
                let hot = self.hit(19, y, 360, 45, &format!("row:{i}"));
                if hot {
                    self.frost([19, y, 360, 45], 6, c.c("PanelHover"), true);
                    self.button(
                        342,
                        y + 5,
                        32,
                        34,
                        "\u{e711}",
                        &format!("delete:{i}"),
                        false,
                    );
                }
                g.txt(
                    if text.starts_with("http") {
                        "\u{e71b}"
                    } else {
                        "\u{e8a5}"
                    },
                    23,
                    y,
                    38,
                    45,
                    -15,
                    self.muted,
                    1,
                );
                g.txt(
                    &text.replace(['\r', '\n'], " "),
                    64,
                    y,
                    272,
                    45,
                    14,
                    self.ink,
                    0,
                );
            }
        } else {
            for (j, (_, row)) in s.rows.iter().skip(s.scroll).take(cap).enumerate() {
                let y = 117 + dy + j as i32 * if dy > 0 { 50 } else { 61 };
                let parts: Vec<_> = row.split('\t').collect();
                let connected = parts.get(1) == Some(&"Connected");
                if connected {
                    self.frost(
                        [17, y, 365, if dy > 0 { 48 } else { 54 }],
                        8,
                        c.c("PanelField"),
                        false,
                    )
                }
                g.txt(
                    if k == "bt" {
                        "\u{e702}"
                    } else if connected {
                        "\u{e701}"
                    } else {
                        "\u{e72e}"
                    },
                    23,
                    y,
                    40,
                    47,
                    -16,
                    if connected { self.accent } else { self.muted },
                    1,
                );
                g.txt(parts[0], 71, y + 4, 252, 25, 14, self.ink, 0);
                g.txt(
                    c.tr(parts.get(1).copied().unwrap_or("")),
                    71,
                    y + 22,
                    245,
                    24,
                    12,
                    if connected { self.accent } else { self.muted },
                    0,
                );
                if connected {
                    g.txt("\u{e73e}", 329, y, 40, 47, -14, self.accent, 1)
                } else if let Some(level) = parts.get(2).and_then(|v| v.parse::<i32>().ok()) {
                    for b in 0..5 {
                        g.rect(
                            340 + 5 * b,
                            y + 34 - b * 3,
                            2,
                            4 + b * 3,
                            1,
                            if level > b * 20 {
                                self.muted
                            } else {
                                c.c("Slider")
                            },
                        )
                    }
                }
            }
        }
        if count == 0 && k != "mixer" {
            g.txt(c.tr("No items"), 22, 186, 354, 40, 14, self.muted, 1)
        }
        g.rect(22, 425, 354, 1, 0, c.c("Rule"));
        if !devices {
            self.button(
                22,
                432,
                175,
                44,
                if k == "clip" {
                    "History settings"
                } else {
                    "Windows mixer"
                },
                if k == "clip" {
                    "history-settings"
                } else {
                    "windows-mixer"
                },
                false,
            )
        }
        let x = if devices { 23 } else { 220 };
        if count > 0 {
            g.txt(
                &format!(
                    "{}–{}  /  {count}",
                    s.scroll + 1,
                    (s.scroll + cap).min(count)
                ),
                x,
                432,
                96,
                44,
                12,
                self.muted,
                0,
            );
        }
        if s.scroll > 0 {
            self.button(305, 435, 31, 35, "\u{e70e}", "page-up", false)
        }
        if s.scroll + cap < count {
            self.button(338, 435, 34, 35, "\u{e70d}", "page-down", false)
        }
    }
}
