//! Geometry and controls of the original Hub and NoticeCenter.
use super::*;
use chrono::{Datelike, Months};

impl State {
    fn visible_search(&self, g: &Canvas) -> &str {
        let at = self.selection.1;
        let mut offsets = vec![(0, 0)];
        let mut n = 0;
        for (i, ch) in self.query.char_indices() {
            n += ch.len_utf16();
            if n > at {
                break;
            }
            offsets.push((i + ch.len_utf8(), n));
        }
        let end = offsets.last().unwrap().0;
        let start = offsets.partition_point(|(p, _)| g.text_width(&self.query[*p..end], 15) > 360);
        &self.query[offsets[start].0..]
    }
    pub fn search_position(&self, x: i32) -> usize {
        let g = Canvas::new(1, 1);
        let visible = self.visible_search(&g);
        let mut at = self.query.encode_utf16().count() - visible.encode_utf16().count();
        let mut last = 0;
        for (i, ch) in visible.char_indices() {
            let width = g.text_width(&visible[..i + ch.len_utf8()], 15);
            if x - 73 < (last + width) / 2 {
                break;
            }
            at += ch.len_utf16();
            last = width;
        }
        at
    }
    pub fn note_layout(&self) -> (i32, usize, i32) {
        if !self.calendar && glass("notes", &self.cfg) {
            return (
                0,
                ((self.note_height.min(660) - 120) / 51).max(1) as usize,
                51,
            );
        }
        let split = if self.calendar { 291 } else { 98 };
        let space = self.note_height - split - 141;
        let rows = (space / 98).max(1);
        (split, rows as usize, (space / rows).min(109))
    }
    pub fn clamp_notes(&mut self) {
        self.scroll = self
            .scroll
            .min(self.notes.len().saturating_sub(self.note_layout().1));
    }
}

impl Ui<'_> {
    fn tool(&mut self, x: i32, y: i32, symbol: &str, cmd: &str) {
        let hub = self.scope == "launcher" && self.g.classic_style.get();
        let size = if self.scope == "notes" {
            32
        } else if hub {
            if cmd == "go:power" {
                42
            } else {
                36
            }
        } else {
            40
        };
        let d = size / 2;
        let hot = self.hit(x - d, y - d, size, size, cmd);
        if hot {
            self.frost(
                [x - d, y - d, size, size],
                if hub && cmd == "go:power" { 6 } else { 7 },
                self.c.c(if self.scope == "notes" {
                    "PanelHover"
                } else {
                    "StartField"
                }),
                true,
            );
        }
        let color = if hot && hub && cmd != "go:power" {
            self.ink
        } else if hot {
            self.accent
        } else if self.scope == "notes" || cmd == "go:power" {
            self.ink
        } else {
            self.muted
        };
        self.g.txt(
            symbol,
            x - d,
            y - d,
            size,
            size,
            if self.scope == "notes" {
                -14
            } else if hub {
                -17
            } else {
                -16
            },
            color,
            1,
        );
    }
    pub(super) fn launcher(&mut self, k: &str) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        let classic = !glass("start", c);
        let grid = k == "start" && s.query.trim().is_empty();
        let field = c.c("StartField");
        let pins = c.list("favorites");
        let results = s.results();
        let tiles = if grid {
            results
                .iter()
                .take_while(|i| pins.contains(&s.apps[**i].path))
                .count()
                .min(12)
        } else {
            0
        };
        if grid {
            if self.optical {
                self.frost([26, 23, 468, 40], 20, field, false);
            } else {
                g.rect(26, 23, 468, 40, 20, field);
            }
            self.hit(26, 23, 428, 40, "focus-search");
            self.tool(473, 43, "\u{e711}", "close");
        } else {
            if classic {
                let focus = !s.query.is_empty() || k == "search";
                g.rect(
                    28,
                    23,
                    464,
                    40,
                    20,
                    if focus {
                        self.accent
                    } else {
                        blend(field, self.ink, 22, 255)
                    },
                );
                g.rect(29, 24, 462, 38, 19, field);
            } else {
                self.frost([29, 25, 462, 36], 18, field, false);
            }
            self.hit(
                29,
                25,
                if classic && s.query.is_empty() {
                    462
                } else {
                    418
                },
                36,
                "focus-search",
            );
        }
        let mut displayed = s.query.as_str();
        if k != "power" {
            displayed = s.visible_search(g);
            let skipped = s.query.encode_utf16().count() - displayed.encode_utf16().count();
            let letters = displayed.encode_utf16().collect::<Vec<_>>();
            let offset = |n: usize| {
                g.text_width(
                    &String::from_utf16_lossy(
                        &letters[..n.saturating_sub(skipped).min(letters.len())],
                    ),
                    15,
                )
                .min(368)
            };
            let (a, b) = s.selection;
            if a != b {
                g.rect(
                    73 + offset(a),
                    33,
                    offset(b) - offset(a),
                    20,
                    1,
                    alpha(self.accent, 80),
                )
            } else if !s.query.is_empty() || k == "search" || k == "all" {
                g.rect(72 + offset(b), 34, 1, 18, 0, self.ink)
            }
        }
        if classic {
            g.magnifier(51, 43, 0.86, self.ink)
        } else {
            g.txt("\u{e721}", 34, 25, 34, 36, -15, self.ink, 1)
        }
        if s.query.is_empty() {
            g.txt(
                c.tr("Search applications"),
                73,
                25,
                370,
                36,
                if classic {
                    15
                } else if grid {
                    14
                } else {
                    13
                },
                self.muted,
                0,
            );
        } else {
            g.txt(displayed, 73, 25, 370, 36, 15, self.ink, 0);
            self.tool(469, 43, "\u{e711}", "reset-search");
        }
        let hidden = c.list("hidden-apps").len();
        if hidden > 0 && k != "hidden" {
            if self.hit(227, 77, 104, 34, "go:hidden") {
                self.frost([227, 77, 104, 34], 6, field, true)
            }
            g.txt(
                &format!("{} ({hidden})", c.tr("Hidden")),
                227,
                77,
                104,
                34,
                12,
                self.accent,
                1,
            );
        }
        if grid {
            g.bold(c.tr("Pinned"), [32, 77, 170, 34], 16, self.ink, 0);
            if tiles == 0 {
                g.txt(
                    c.tr("Choose stars in All apps to add favorites"),
                    28,
                    160,
                    464,
                    48,
                    14,
                    self.muted,
                    1,
                );
            }
            for (j, &idx) in results.iter().take(tiles).enumerate() {
                let a = &s.apps[idx];
                let x = 65 + (j % 6) as i32 * 78;
                let y = 140 + (j / 6) as i32 * 84;
                if self.hit(x - 37, y - 26, 74, 74, &format!("app:{idx}"))
                    || s.keyboard_selection && s.cursor == j
                {
                    g.rect(
                        x - 37,
                        y - 26,
                        74,
                        74,
                        10,
                        if self.optical {
                            alpha(0xffffff, 34)
                        } else {
                            c.c("Hover")
                        },
                    );
                }
                self.icon(a, x - 17, y - 17, 34);
                let label = if a.name == "Microsoft Edge" {
                    "Edge"
                } else {
                    c.tr(&a.name)
                };
                if let Some((l, r)) = label.split_once(' ').filter(|_| label.chars().count() > 13) {
                    g.txt(l, x - 38, y + 19, 76, 16, 11, self.ink, 1);
                    g.txt(r, x - 38, y + 34, 76, 16, 11, self.ink, 1);
                } else {
                    g.txt(
                        label,
                        x - 39,
                        y + 20,
                        78,
                        28,
                        if classic { 13 } else { 12 },
                        self.ink,
                        1,
                    )
                }
            }
        }
        if classic && grid {
            g.rect(32, 277, 456, 1, 0, alpha(c.c("Divider"), 140));
        }
        let cy = if grid { 310 } else { 94 };
        let target = c.tr(if grid { "Show all" } else { "Pinned" });
        let width = if grid {
            (38 + g.text_width(target, 13)).max(88)
        } else if classic {
            (36 + target.chars().count() as i32 * 7).max(93)
        } else {
            110
        };
        let x = if grid { 492 } else { 482 } - width;
        {
            let hot = self.hit(
                x,
                cy - 16,
                width,
                32,
                if grid { "go:all" } else { "go:start" },
            );
            self.frost(
                if classic && !grid {
                    [x, cy - 14, width, 28]
                } else {
                    [x, cy - 15, width, 30]
                },
                if classic && !grid { 5 } else { 7 },
                if hot { c.c("Hover") } else { field },
                hot,
            );
            g.txt(
                target,
                x + 4,
                cy - 14,
                width - 26,
                28,
                if grid { 13 } else { 12 },
                self.ink,
                1,
            );
            g.txt(
                if grid { "\u{e76c}" } else { "\u{e76b}" },
                x + width - 26,
                cy - 14,
                26,
                28,
                -10,
                self.ink,
                1,
            );
        }
        let title = if k == "hidden" {
            "Hidden"
        } else if s.query.is_empty() {
            "All apps"
        } else {
            "Results"
        };
        g.bold(
            c.tr(title),
            [if grid { 32 } else { 38 }, cy - 17, 185, 34],
            if grid { 16 } else { 14 },
            self.ink,
            0,
        );
        let start = if grid { tiles } else { s.scroll };
        for (j, &idx) in results
            .iter()
            .skip(start)
            .take(if grid { 4 } else { 6 })
            .enumerate()
        {
            if grid {
                let x = 34 + 235 * (j % 2) as i32;
                let y = 355 + 51 * (j / 2) as i32;
                let a = &s.apps[idx];
                let hot = self.hit(x - 9, y - 22, 198, 44, &format!("app:{idx}"));
                let star = self.hit(x + 189, y - 22, 36, 44, &format!("star:{idx}"));
                if hot || s.keyboard_selection && s.cursor == j + start {
                    g.rect(
                        x - 9,
                        y - 22,
                        225,
                        44,
                        9,
                        if self.optical {
                            alpha(0xffffff, 34)
                        } else {
                            c.c("Hover")
                        },
                    );
                }
                self.icon(a, x, y - 12, 24);
                let name = c.tr(&a.name);
                if let Some((head, tail)) = name
                    .rsplit_once(' ')
                    .filter(|_| g.text_width(name, 14) > 148)
                {
                    g.txt(head, x + 36, y - 19, 151, 19, 13, self.ink, 0);
                    g.txt(tail, x + 36, y, 151, 19, 13, self.muted, 0);
                } else {
                    g.txt(name, x + 36, y - 18, 151, 36, 14, self.ink, 0);
                }
                g.txt(
                    "\u{e734}",
                    x + 189,
                    y - 22,
                    36,
                    44,
                    -13,
                    if star { self.ink } else { self.muted },
                    1,
                );
                continue;
            }
            let (y, h, size, font) = (119 + 53 * j as i32, 50, 26, 14);
            let cy = y + h / 2;
            let a = &s.apps[idx];
            let hot = self.hit(28, y, 418, h, &format!("app:{idx}"));
            let selected = (!grid || s.keyboard_selection) && s.cursor == j + start;
            if hot || selected {
                self.frost([28, y, 458, h], 6, c.c("Hover"), true)
            }
            self.icon(a, 51 - size / 2, cy - size / 2, size);
            let name = c.tr(&a.name);
            if selected {
                g.bold(name, [82, y, 322, h], font, self.ink, 0)
            } else {
                g.txt(
                    name,
                    82,
                    y,
                    if hot { 322 } else { 355 },
                    h,
                    font,
                    self.ink,
                    0,
                )
            }
            if hot || selected {
                g.txt("\u{e751}", 409, y, 34, h, -13, c.c("Secondary"), 1)
            }
            let pinned = pins.contains(&a.path);
            let hover = self.hit(446, y, 40, h, &format!("star:{idx}"));
            let icon = if k == "hidden" {
                "\u{e7b3}"
            } else if pinned {
                "\u{e735}"
            } else {
                "\u{e734}"
            };
            g.txt(
                icon,
                446,
                y,
                40,
                h,
                -15,
                if hover {
                    self.ink
                } else if pinned {
                    self.accent
                } else {
                    self.muted
                },
                1,
            );
        }
        if !grid && results.len() > 6 {
            let thumb = (6 * 305 / results.len() as i32).max(22);
            g.rect(
                501,
                123 + s.scroll as i32 * (305 - thumb) / (results.len() as i32 - 6),
                3,
                thumb,
                1,
                c.c("Scroll"),
            );
        }
        if !grid && results.is_empty() {
            if classic {
                g.magnifier(260, 242, 1.2, self.muted)
            } else {
                g.txt("\u{e721}", 236, 220, 48, 44, -22, self.muted, 1)
            }
            g.txt(
                c.tr("No matching applications"),
                20,
                263,
                480,
                44,
                14,
                self.muted,
                1,
            );
        }
        if grid {
            g.rect(
                0,
                450,
                520,
                60,
                0,
                if self.optical {
                    alpha(0, 20)
                } else {
                    c.c("StartFooter")
                },
            );
            g.rect(0, 450, 520, 1, 0, alpha(self.ink, 23));
        } else if self.optical {
            self.frost([17, 454, 486, 47], 23, c.c("StartFooter"), false)
        } else {
            g.rect(0, 449, 520, 61, 0, c.c("StartFooter"));
            g.rect(
                0,
                449,
                520,
                1,
                0,
                if classic {
                    alpha(c.c("Divider"), 150)
                } else {
                    c.c("Divider")
                },
            );
        }
        let active = s.focus.is_some() || s.remain > 0;
        let (left, top) = if grid { (19, 459) } else { (28, 458) };
        if self.hit(left, top, 225, 42, "focus") {
            self.frost([left, top, 225, 42], 6, field, true)
        }
        g.txt(
            if !active {
                "\u{e916}"
            } else if s.focus.is_some() {
                "\u{e769}"
            } else {
                "\u{e768}"
            },
            left,
            top,
            42,
            42,
            if classic { -18 } else { -17 },
            if active { self.accent } else { self.ink },
            1,
        );
        g.txt(
            c.tr(if s.rest { "Break" } else { "Focus" }),
            left + 40,
            top,
            125,
            42,
            if grid { 14 } else { 13 },
            self.ink,
            0,
        );
        let status = if active {
            s.time()
        } else {
            format!("{} min", c.n("focus", 25))
        };
        g.txt(
            &status,
            if grid {
                [107, 150, 181][c.lang]
            } else {
                [121, 150, 181][c.lang]
            },
            top,
            80,
            42,
            if grid { 13 } else { 12 },
            self.muted,
            0,
        );
        if active {
            self.tool(278, 479, "\u{e71a}", "stop")
        }
        self.tool(
            if grid { 376 } else { 368 },
            top + 21,
            "\u{e9e9}",
            "go:quick",
        );
        self.tool(
            if grid { 426 } else { 417 },
            top + 21,
            "\u{e713}",
            "go:Desktop",
        );
        self.tool(
            if grid { 478 } else { 469 },
            top + 21,
            "\u{e7e8}",
            "go:power",
        );
    }

    fn date_grid(&mut self, contrast: u32) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        let now = Local::now().date_naive();
        let base = now.with_day(1).unwrap();
        let month = Months::new(s.month.unsigned_abs());
        let first = if s.month < 0 {
            base.checked_sub_months(month)
        } else {
            base.checked_add_months(month)
        }
        .unwrap_or(base);
        let today = first == base;
        let day = if today {
            c.tr(&now.format("%A").to_string()).to_owned()
        } else {
            ["Today", "Dzisiaj", "Aujourd’hui"][c.lang].into()
        };
        let name = c.tr(&first.format("%B").to_string()).to_string();
        let title = if today {
            format!("{} {name}", now.day())
        } else {
            format!("{name} {}", first.year())
        };
        g.bold(&day, [26, 17, 234, 32], 14, self.accent, 0);
        g.bold(
            &title,
            [25, 43, 254, 48],
            if title.chars().count() > 12 { 26 } else { 31 },
            self.ink,
            0,
        );
        if g.h >= 560 && self.hit(16, 12, 254, 80, "calendar") {
            g.txt(
                if s.calendar { "\u{e70e}" } else { "\u{e70d}" },
                224,
                17,
                32,
                32,
                -12,
                self.muted,
                1,
            )
        }
        if !s.calendar {
            return;
        }
        self.tool(302, 67, "\u{e76b}", "month-prev");
        self.tool(346, 67, "\u{e76c}", "month-next");
        let labels = [
            ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
            ["Pn", "Wt", "Śr", "Cz", "Pt", "So", "Nd"],
            ["Lu", "Ma", "Me", "Je", "Ve", "Sa", "Di"],
        ][c.lang];
        for (i, d) in labels.iter().enumerate() {
            g.txt(d, 21 + i as i32 * 48, 96, 48, 32, 11, self.muted, 1)
        }
        let days = (first.checked_add_months(Months::new(1)).unwrap() - first).num_days() as i32;
        let start = first.weekday().num_days_from_monday() as i32;
        let step = if start + days > 35 { 25 } else { 30 };
        for n in 1..=days {
            let i = n - 1 + start;
            let x = 45 + i % 7 * 48;
            let cy = 112 + step * (i / 7 + 1);
            if today && n == now.day() as i32 {
                let r = if step == 25 { 12 } else { 13 };
                self.tinted([x - r, cy - r, r * 2, r * 2], r, self.accent, false);
                g.bold(&n.to_string(), [x - 20, cy - 14, 40, 28], 13, contrast, 1);
            } else {
                g.txt(&n.to_string(), x - 20, cy - 14, 40, 28, 13, self.ink, 1)
            }
        }
    }

    fn compact_notes(&mut self) {
        let s = self.s;
        let c = self.c;
        let g = self.g;
        self.tool(
            31,
            29,
            "\u{e72b}",
            if s.note_open.is_some() {
                "back-notes"
            } else {
                "go:quick"
            },
        );
        self.tool(373, 29, "\u{e711}", "close");
        g.bold(c.tr("Notifications"), [63, 10, 285, 40], 18, self.ink, 0);
        if !self.optical {
            g.rect(19, 57, 372, 1, 0, alpha(c.c("Rule"), 185));
        }
        if s.note_confirm {
            self.hits.clear();
            g.bold(
                ["Clear all?", "Wyczyścić?", "Tout effacer ?"][c.lang],
                [24, 66, 133, 40],
                14,
                self.ink,
                0,
            );
            self.button(163, 66, 112, 40, "Cancel", "cancel-notes", false);
            self.button(280, 66, 110, 40, "Clear all", "clear-notes", true);
        } else {
            let active = s.focus.is_some() || s.remain > 0;
            let name = if active {
                s.time()
            } else {
                c.tr("Start focus").to_owned()
            };
            for (x, label, cmd) in [
                (20, c.tr("Clear all"), "ask-notes"),
                (
                    144,
                    ["Calendar", "Kalendarz", "Calendrier"][c.lang],
                    "calendar",
                ),
                (267, name.as_str(), "focus"),
            ] {
                if cmd == "calendar" && g.h < 560 {
                    continue;
                }
                let disabled = cmd == "ask-notes" && s.notes.is_empty();
                let hot = !disabled && self.hit(x, 66, 122, 40, cmd);
                if (cmd == "ask-notes" && !disabled) || hot {
                    self.frost(
                        [x, 66, 122, 40],
                        8,
                        c.c(if hot { "PanelHover" } else { "Active" }),
                        hot,
                    )
                }
                g.txt(
                    label,
                    x,
                    66,
                    122,
                    40,
                    13,
                    if disabled { self.muted } else { self.ink },
                    1,
                );
            }
        }
        let (_, rows, stride) = s.note_layout();
        if s.notes.is_empty() {
            g.txt(
                match s.note_ready {
                    None => "…",
                    Some(false) => c.tr("Access unavailable"),
                    Some(true) => [
                        "No notifications",
                        "Brak powiadomień",
                        "Aucune notification",
                    ][c.lang],
                },
                24,
                173,
                362,
                38,
                14,
                self.muted,
                1,
            );
        }
        let first = s
            .note_open
            .and_then(|id| s.notes.iter().position(|n| n.id == id))
            .unwrap_or(s.scroll);
        let open = s.note_open.is_some();
        for (j, n) in s
            .notes
            .iter()
            .skip(first)
            .take(if open { 1 } else { rows })
            .enumerate()
        {
            let y = 113 + j as i32 * stride;
            let hot = !s.note_confirm && self.hit(19, y, 325, 48, &format!("note:{}", n.id));
            if hot {
                g.rect(19, y, 325, 48, 10, alpha(c.c("PanelHover"), 135));
            }
            let title = format!("{}   {}", n.title, n.body).replace(['\n', '\r'], " ");
            if open {
                g.bold(&n.app, [30, y, 217, 46], 14, self.ink, 0);
                g.txt(&n.time, 245, y, 88, 46, 12, self.muted, 2);
                g.bold(&n.title, [30, y + 50, 345, 34], 16, self.ink, 0);
                g.paragraph(&n.body, [30, y + 94, 345, g.h - y - 120], self.ink);
            } else {
                g.bold(&n.app, [30, y + 1, 222, 23], 13, self.ink, 0);
                g.txt(&n.time, 254, y + 1, 79, 23, 11, self.muted, 2);
                g.txt(title.trim(), 30, y + 23, 303, 22, 13, self.muted, 0);
            }
            if !s.note_confirm {
                self.tool(366, y + 24, "\u{e711}", &format!("remove-note:{}", n.id))
            }
        }
    }
    pub(super) fn center(&mut self) {
        if !self.s.calendar && glass("notes", &self.s.cfg) {
            self.compact_notes();
            return;
        }
        let s = self.s;
        let g = self.g;
        let c = self.c;
        let (split, rows, stride) = s.note_layout();
        let rule = alpha(c.c("Rule"), 175);
        let rgb = self.accent;
        let light = ((rgb >> 16) * 299 + ((rgb >> 8) & 255) * 587 + (rgb & 255) * 114) > 142000;
        let contrast = if light { 0x151219 } else { 0xffffff };
        let before_focus = self.hits.len();
        self.date_grid(contrast);
        let y = split + 28;
        for top in [split, split + 56] {
            g.rect(26, top, 326, 1, 0, rule)
        }
        g.txt("\u{e916}", 20, y - 16, 32, 32, -17, self.accent, 1);
        g.bold(
            c.tr(if s.rest { "Break" } else { "Focus" }),
            [57, y - 16, 116, 32],
            14,
            self.ink,
            0,
        );
        if s.focus.is_some() || s.remain > 0 {
            g.bold(&s.time(), [180, y - 16, 90, 32], 14, self.ink, 1);
            self.tool(286, y, "\u{e71a}", "stop");
        } else {
            self.tool(189, y, "\u{e738}", "less-focus");
            g.txt(
                &format!("{} min", s.minutes),
                201,
                y - 16,
                75,
                32,
                13,
                self.ink,
                1,
            );
            self.tool(286, y, "\u{e710}", "more-focus");
        }
        let r = if self.hit(317, y - 20, 40, 40, "focus") {
            16
        } else {
            15
        };
        self.tinted([337 - r, y - r, 2 * r, 2 * r], r, self.accent, r == 16);
        g.txt(
            if s.focus.is_some() {
                "\u{e769}"
            } else {
                "\u{e768}"
            },
            321,
            y - 16,
            32,
            32,
            -13,
            contrast,
            1,
        );
        if s.note_confirm {
            self.hits.truncate(before_focus);
        }
        let y = split + 100;
        if s.note_confirm {
            self.hits.clear();
            g.bold(
                ["Clear all?", "Wyczyścić?", "Tout effacer ?"][c.lang],
                [21, y - 20, 132, 40],
                15,
                self.ink,
                0,
            );
            for (x, id, label) in [
                (150, "cancel-notes", c.tr("Cancel")),
                (260, "clear-notes", ["Clear", "Wyczyść", "Effacer"][c.lang]),
            ] {
                let hot = self.hit(x, y - 17, 99, 34, id);
                let area = [x, y - 17, 99, 34];
                if x == 260 {
                    self.tinted(area, 8, self.accent, hot)
                } else {
                    self.frost(
                        area,
                        8,
                        c.c(if hot { "PanelHover" } else { "PanelField" }),
                        hot,
                    )
                }
                g.bold(
                    label,
                    [x, y - 17, 99, 34],
                    12,
                    if x == 260 { contrast } else { self.ink },
                    1,
                );
            }
        } else {
            g.bold(
                c.tr("Notifications"),
                [25, y - 18, 202, 36],
                19,
                self.ink,
                0,
            );
            if !s.notes.is_empty() {
                let hot = self.hit(230, y - 18, 132, 36, "ask-notes");
                g.txt(
                    c.tr("Clear all"),
                    223,
                    y - 16,
                    128,
                    32,
                    12,
                    if hot { self.accent } else { self.muted },
                    2,
                )
            }
        }
        let start = y + 41;
        if s.notes.is_empty() {
            let cy = (g.h + start) / 2 - 12;
            g.txt("\u{ea8f}", 169, cy - 20, 40, 40, -23, self.accent, 1);
            let text = match s.note_ready {
                None => "…",
                Some(false) => c.tr("Access unavailable"),
                Some(true) => [
                    "No notifications",
                    "Brak powiadomień",
                    "Aucune notification",
                ][c.lang],
            };
            g.txt(text, 20, cy + 12, 338, 36, 14, self.muted, 1);
            return;
        }
        let first = s
            .note_open
            .and_then(|id| s.notes.iter().position(|n| n.id == id))
            .unwrap_or(s.scroll);
        let open = s.note_open.is_some();
        for (i, note) in s
            .notes
            .iter()
            .skip(first)
            .take(if open { 1 } else { rows })
            .enumerate()
        {
            let top = start + stride * i as i32;
            let h = if open { g.h - top - 6 } else { stride - 12 };
            if i > 0 {
                g.rect(76, top - 12, 276, 1, 0, rule)
            }
            let hot = !s.note_confirm && self.hit(18, top, 345, h, &format!("note:{}", note.id));
            let logo = s
                .note_logos
                .get(note.logo_key())
                .and_then(Option::as_ref)
                .or_else(|| {
                    s.apps
                        .iter()
                        .find(|a| {
                            a.name.eq_ignore_ascii_case(&note.app)
                                || (!note.app_id.is_empty()
                                    && a.path.eq_ignore_ascii_case(&note.app_id))
                        })
                        .and_then(|a| s.icons.get(&icon_key(a)))
                });
            if let Some(img) = logo {
                if glass("notes", c) {
                    g.image(img, 25, top + 12, 34, 34)
                } else {
                    g.cover(img, [25, top + 12, 34, 34], 7)
                }
            } else {
                g.txt("\u{ea8f}", 25, top + 12, 34, 34, -21, self.accent, 1)
            }
            g.txt(
                &note.app,
                76,
                top + 7,
                192,
                26,
                12,
                if hot { self.accent } else { self.muted },
                0,
            );
            if (hot || open) && !s.note_confirm {
                let close = self.hit(325, top, 38, 36, &format!("remove-note:{}", note.id));
                g.txt(
                    "\u{e711}",
                    325,
                    top + 2,
                    38,
                    36,
                    -13,
                    if close { self.ink } else { self.muted },
                    1,
                )
            } else {
                g.txt(&note.time, 259, top + 7, 92, 26, 11, self.muted, 2)
            }
            if open {
                g.paragraph(
                    &format!("{}\n{}", note.title, note.body),
                    [76, top + 36, 278, h - 43],
                    self.ink,
                );
            } else {
                g.bold(&note.title, [76, top + 30, 277, 26], 15, self.ink, 0);
                g.txt(&note.body, 76, top + 53, 278, 26, 13, self.ink, 0);
            }
        }
        if !open && s.notes.len() > rows {
            let span = rows as i32 * stride - 22;
            let h = (span * rows as i32 / s.notes.len() as i32).max(20);
            g.rect(
                369,
                start + 6 + (span - h) * s.scroll as i32 / (s.notes.len() - rows) as i32,
                3,
                h,
                1,
                alpha(self.muted, 95),
            );
        }
    }
}
