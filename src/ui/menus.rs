use super::*;
type MenuRow = (&'static str, &'static str, &'static str, &'static str);
impl State {
    fn app_rows(&self) -> Vec<MenuRow> {
        let c = &self.cfg;
        let s = self;
        let mut rows = vec![];
        let path = s.selected.as_ref().map(|a| &a.path);
        let pinned = path.is_some_and(|p| c.list("bar-pins").contains(p));
        let fav = path.is_some_and(|p| c.list("favorites").contains(p));
        let live = s.selected.as_ref().is_some_and(|a| a.hwnd != 0);
        if live && !pinned {
            rows.push(("\u{e8a7}", "Switch to window", "", "switch-window"));
            if path.is_some_and(|p| !p.is_empty()) {
                rows.extend([
                    ("\u{e838}", "Open file location", "", "folder"),
                    ("", "", "", ""),
                    ("\u{e718}", "Pin to taskbar", "", "dock"),
                    (
                        "\u{e734}",
                        if fav {
                            "Unpin from Start"
                        } else {
                            "Pin to Start"
                        },
                        "",
                        "fav",
                    ),
                ]);
            }
        } else {
            rows.extend([
                ("\u{e8e5}", "Open", "", "open"),
                ("\u{ea18}", "Run as administrator", "", "admin"),
                ("\u{e838}", "Open file location", "", "folder"),
                ("", "", "", ""),
                (
                    "\u{e734}",
                    if fav {
                        "Unpin from Start"
                    } else {
                        "Pin to Start"
                    },
                    "",
                    "fav",
                ),
                (
                    "\u{e718}",
                    if pinned {
                        "Unpin from taskbar"
                    } else {
                        "Pin to taskbar"
                    },
                    "",
                    "dock",
                ),
            ]);
            if pinned {
                rows.extend([
                    ("\u{e72b}", "Move left", "", "move-left"),
                    ("\u{e72a}", "Move right", "", "move-right"),
                    ("\u{e91b}", "Choose icon…", "", "icon"),
                    ("\u{e777}", "Reset icon", "", "reset-icon"),
                    ("", "", "", ""),
                ])
            }
            rows.extend([
                ("\u{ed1a}", "Hide from launcher", "", "hide-app"),
                ("", "", "", ""),
                ("\u{e946}", "Properties", "", "props"),
                ("\u{e74d}", "Uninstall…", "", "uninstall"),
            ]);
        }
        if live {
            rows.extend([
                ("", "", "", ""),
                ("\u{e711}", "Close window", "", "close-window"),
            ]);
        }
        rows
    }
    pub(super) fn app_size(&self) -> (i32, i32) {
        let rows = self.app_rows();
        (
            if rows.len() <= 7 { 260 } else { 306 },
            14 + rows
                .iter()
                .map(|r| if r.3.is_empty() { 6 } else { 32 })
                .sum::<i32>(),
        )
    }
}
impl Ui<'_> {
    fn menu_row(&mut self, y: i32, icon: &str, title: &str, key: &str, id: &str) {
        let g = self.g;
        let c = self.c;
        let w = g.w;
        let hot = self.hit(5, y, w - 10, 32, id);
        if hot {
            self.frost([5, y, w - 10, 32], 5, c.c("TrayHover"), true)
        }
        g.txt(icon, 9, y, 30, 32, -15, self.accent, 1);
        let label = c.tr(title);
        let room = if key.is_empty() {
            w - 58
        } else if key == ">" {
            w - 85
        } else {
            w - 167
        };
        if icon == "\u{e73e}" {
            g.bold(label, [45, y, room, 32], 14, self.ink, 0)
        } else {
            g.txt(label, 45, y, room, 32, 14, self.ink, 0)
        }
        if key == ">" {
            g.txt("\u{e76c}", w - 42, y, 24, 32, -10, self.muted, 1)
        } else {
            g.txt(key, w - 133, y, 110, 32, 13, self.muted, 2)
        }
    }
    pub(super) fn menu(&mut self, k: &str) {
        let c = self.c;
        let g = self.g;
        let s = self.s;
        if k == "power" {
            self.launcher("start");
            self.hits.clear();
            self.hit(0, 0, g.w, g.h, "go:start");
            g.rect(0, 0, g.w, g.h, radius(k, c), alpha(0, 112));
            self.frost([224, 166, 276, 268], 13, c.c("StartFooter"), false);
            g.bold(c.tr("Power"), [247, 174, 205, 40], 16, self.ink, 0);
            for (i, (icon, label, id)) in [
                ("\u{e72e}", "Lock", "lock"),
                ("\u{e708}", "Sleep", "sleep"),
                ("\u{e8ac}", "Sign out", "logout"),
                ("\u{e777}", "Restart", "restart"),
                ("\u{e7e8}", "Shut down", "shutdown"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 215 + i as i32 * 41;
                if self.hit(232, y, 260, 40, id) {
                    self.frost([232, y, 260, 40], 6, c.c("StartField"), true)
                }
                g.txt(icon, 239, y, 34, 40, -16, self.ink, 1);
                g.txt(c.tr(label), 286, y, 203, 40, 14, self.ink, 0)
            }
            return;
        }
        if k == "speakers" {
            if s.rows.is_empty() {
                self.button(7, 12, g.w - 14, 38, "Audio output", "close", false)
            }
            for (j, (i, (_, name))) in s.rows.iter().enumerate().skip(s.scroll).take(8).enumerate()
            {
                self.menu_row(
                    15 + 38 * j as i32,
                    "\u{e767}",
                    name,
                    "",
                    &format!("row:{i}"),
                )
            }
            return;
        }
        let mut rows = vec![];
        if k == "app" {
            rows = self.s.app_rows();
        } else if k == "tray" {
            rows.extend([
                ("\u{e9e9}", "Quick settings", "Win + A", "go:quick"),
                ("\u{e80a}", "Start menu", "Win", "go:start"),
                ("\u{e721}", "Search apps", "Alt + Space", "go:search"),
                ("\u{e77f}", "Clipboard", "Win + V", "go:clip"),
                ("\u{e767}", "Volume mixer", "Ctrl + Alt + B", "go:mixer"),
                ("", "", "", ""),
                ("\u{e916}", "Focus / pause", "Ctrl + Alt + F", "focus"),
                ("\u{e71a}", "End timer", "", "stop"),
                ("\u{e714}", "Cinema mode", "Ctrl + Alt + J", "toggle:cinema"),
                (
                    "\u{e9d9}",
                    "Performance monitor",
                    "Ctrl + Alt + G",
                    "toggle:manual",
                ),
                ("\u{e8d6}", "Music", ">", "go:music-menu"),
                ("", "", "", ""),
                (
                    "\u{e769}",
                    if c.on("paused") {
                        "Resume"
                    } else {
                        "Pause wallpaper"
                    },
                    "Ctrl + Alt + P",
                    "toggle:paused",
                ),
                (
                    "\u{e7b3}",
                    if c.on("hidden") {
                        "Show widgets"
                    } else {
                        "Hide widgets"
                    },
                    "Ctrl + Alt + W",
                    "toggle:hidden",
                ),
                ("\u{e7a7}", "Reset clock position", "", "reset-position"),
                ("\u{e71b}", "Sources", ">", "go:sources"),
                ("", "", "", ""),
                (
                    if c.on("routes") {
                        "\u{e73e}"
                    } else {
                        "\u{e739}"
                    },
                    "Use Yozakura for Windows controls",
                    "",
                    "toggle:routes",
                ),
                ("\u{e713}", "Settings", "Ctrl + Alt + Y", "go:Desktop"),
                ("\u{e7e8}", "Exit", "", "exit"),
            ])
        } else if k == "sources" {
            rows.extend([
                ("\u{e767}", "Audio output", "", "go:speakers"),
                ("\u{e714}", "Wallpaper", "", "go:Wallpaper"),
                ("\u{e774}", "Locations", "", "go:Locations"),
                ("\u{e72b}", "Settings", "", "go:Desktop"),
            ])
        } else {
            rows.extend([
                ("\u{e892}", "Previous track", "", "prev"),
                ("\u{e768}", "Play / Pause", "", "play"),
                ("\u{e893}", "Next track", "", "next"),
            ])
        }
        let mut y = if k == "tray" { 2 } else { 7 };
        for (icon, label, hint, cmd) in rows {
            if cmd.is_empty() {
                g.rect(19, y + 3, g.w - 38, 1, 0, c.c("Divider"));
                y += 6
            } else {
                self.menu_row(y, icon, label, hint, cmd);
                y += 32
            }
        }
    }
}
