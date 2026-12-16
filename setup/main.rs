#![windows_subsystem = "windows"]
mod night;
#[allow(dead_code)]
#[path = "../src/paint.rs"]
mod paint;
mod ui {
    #[derive(Default)]
    pub struct DockMotion;
}
use paint::{wide, Canvas};
use std::{cell::RefCell, mem::*, path::PathBuf, process::Command, ptr::*};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
const MSI: &[u8] = include_bytes!(env!("YOZA_MSI"));
const W: i32 = 704;
const H: i32 = 432;
const DONE: u32 = WM_APP + 1;
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(h: HWND, id: u32, v: *const i32, n: u32) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn GetKeyState(key: i32) -> i16;
    fn GetDpiForSystem() -> u32;
    fn AdjustWindowRectExForDpi(r: *mut RECT, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
}
const PRODUCT: &str = "{CCA64CE0-71E7-440A-84AD-9C3F38F78E40}";
const FEATURES: [&str; 3] = ["DesktopIcon", "SignIn", "LiquidGlass"];
#[link(name = "msi")]
extern "system" {
    fn MsiQueryFeatureStateW(product: *const u16, feature: *const u16) -> i32;
}
fn present(product: &str, feature: &str) -> bool {
    unsafe { MsiQueryFeatureStateW(wide(product).as_ptr(), wide(feature).as_ptr()) == 3 }
}
fn selection(opts: [bool; 3], maintenance: bool) -> Vec<String> {
    let mut add = vec!["Main"];
    let mut remove = Vec::new();
    for (enabled, name) in opts.into_iter().zip(FEATURES) {
        if enabled {
            add.push(name)
        } else {
            remove.push(name)
        }
    }
    let mut args = vec![format!("ADDLOCAL={}", add.join(","))];
    if maintenance && !remove.is_empty() {
        args.push(format!("REMOVE={}", remove.join(",")));
    }
    args
}
#[test]
fn feature_changes_preserve_unrelated_options() {
    for mask in 0..8 {
        let flags = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0];
        for maintenance in [false, true] {
            let args = selection(flags, maintenance);
            let selected = args[0]
                .strip_prefix("ADDLOCAL=")
                .unwrap()
                .split(',')
                .collect::<Vec<_>>();
            let removed = args
                .get(1)
                .map(|v| v.strip_prefix("REMOVE=").unwrap())
                .unwrap_or("")
                .split(',')
                .collect::<Vec<_>>();
            assert!(selected.contains(&"Main") && !removed.contains(&"Main"));
            for (name, on) in FEATURES.iter().zip(flags) {
                assert_eq!(selected.contains(name), on);
                assert_eq!(removed.contains(name), maintenance && !on);
            }
        }
    }
}
struct Setup {
    maintenance: bool,
    art: Canvas,
    lang: usize,
    check: [bool; 3],
    hot: i32,
    focus: i32,
    down: i32,
    busy: bool,
    done: bool,
    error: u32,
}
thread_local! {static STATE:RefCell<Setup>=RefCell::new(Setup::new());}
fn installed() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Yozakura 2")
        .join("Yozakura.exe")
}
fn install(opts: [bool; 3]) -> std::io::Result<u32> {
    use std::fs;
    let id = windows::core::GUID::new().map_err(std::io::Error::other)?;
    let dir = std::env::temp_dir().join(format!("Yozakura-{id:?}"));
    fs::create_dir(&dir)?;
    let msi = dir.join("Yozakura.msi");
    let result = (|| {
        fs::write(&msi, MSI)?;
        let mut cmd = Command::new(
            PathBuf::from(std::env::var_os("SystemRoot").ok_or(std::io::ErrorKind::NotFound)?)
                .join("System32/msiexec.exe"),
        );
        cmd.arg("/i").arg(&msi).args(["/qn", "/norestart"]);
        cmd.args(selection(opts, present(PRODUCT, "Main")));
        Ok(cmd.status()?.code().unwrap_or(1603) as u32)
    })();
    let _ = fs::remove_file(msi);
    let _ = fs::remove_dir(dir);
    result
}
impl Setup {
    fn new() -> Self {
        let maintenance = present(PRODUCT, "Main");
        let mut check = FEATURES.map(|key| present(PRODUCT, key));
        if !maintenance {
            let old = "{F66A2D35-C225-41A1-BECF-A2E5FE4BD2FD}";
            if present(old, "Main") {
                use windows_sys::Win32::System::Registry::*;
                for (i, key) in ["Desktop", "SignIn"].iter().enumerate() {
                    check[i] = unsafe {
                        RegGetValueW(
                            HKEY_CURRENT_USER,
                            wide(r"Software\Yozakura2\Setup").as_ptr(),
                            wide(key).as_ptr(),
                            RRF_RT_REG_DWORD,
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                        ) == 0
                    };
                }
            }
        }
        Self {
            maintenance,
            art: night::illustration(),
            lang: 0,
            check,
            hot: -1,
            focus: -1,
            down: -1,
            busy: false,
            done: false,
            error: 0,
        }
    }
    fn hit(&self, x: i32, y: i32) -> i32 {
        if self.busy {
            return -1;
        }
        match (x, y) {
            (554..=666, 22..=60) => (x - 554) / 38,
            (296..=666, 179..=213) if !self.done => 3,
            (296..=666, 214..=248) if !self.done => 4,
            (296..=666, 249..=283) if !self.done => 5,
            (296..=446, 355..=399) => 6,
            (472..=666, 355..=399) => 7,
            _ => -1,
        }
    }
    fn draw(&self) -> Canvas {
        let g = Canvas::new(W, H);
        let l = self.lang;
        let ink = 0xfff7fc;
        let muted = 0xbeb4c5;
        let pink = 0xffb4ca;
        g.rect(0, 0, W, H, 0, 0x19161f);
        g.blit(&self.art, 0, 0);
        g.flower(308, 41, 11, pink);
        g.bold("Yozakura", [328, 22, 180, 38], 17, ink, 0);
        let active = |i| self.hot == i || self.focus == i;
        for i in 0..3 {
            let x = 554 + i * 38;
            if active(i) || i == l as i32 {
                g.rect(
                    x,
                    26,
                    36,
                    30,
                    7,
                    if active(i) { 0x453544 } else { 0x332935 },
                );
            }
            g.bold(
                ["EN", "PL", "FR"][i as usize],
                [x, 26, 36, 30],
                12,
                if i == l as i32 { pink } else { muted },
                1,
            );
        }
        let title = if self.done {
            ["Ready to go", "Gotowe", "Installation terminée"]
        } else if self.busy {
            ["Installing…", "Instalowanie…", "Installation…"]
        } else if self.maintenance {
            ["Modify Yozakura", "Zmień składniki", "Modifier Yozakura"]
        } else {
            [
                "Install Yozakura",
                "Zainstaluj Yozakurę",
                "Installer Yozakura",
            ]
        };
        g.bold(title[l], [296, 84, 385, 49], 30, ink, 0);
        g.txt(
            "2.0.1    /    Windows 11   ·   x64",
            298,
            133,
            360,
            24,
            14,
            muted,
            0,
        );
        g.rect(298, 175, 368, 1, 0, 0x38313d);
        if self.done {
            g.bold(
                [
                    "Open settings with Ctrl + Alt + Y",
                    "Ustawienia otworzysz przez Ctrl + Alt + Y",
                    "Réglages avec Ctrl + Alt + Y",
                ][l],
                [298, 200, 370, 36],
                16,
                ink,
                0,
            );
            g.txt(
                [
                    "Use Ctrl + Alt + T to restore the Windows taskbar.",
                    "Ctrl + Alt + T przywraca pasek zadań Windows.",
                    "Ctrl + Alt + T rétablit la barre des tâches Windows.",
                ][l],
                298,
                238,
                372,
                32,
                14,
                muted,
                0,
            );
        } else if self.busy {
            g.txt(
                [
                    "Windows is installing Yozakura for your account.",
                    "System instaluje Yozakurę na Twoim koncie.",
                    "Installation sur votre compte Windows en cours.",
                ][l],
                298,
                207,
                376,
                42,
                15,
                ink,
                0,
            );
        } else {
            for (i, names) in [
                [
                    "Create a desktop shortcut",
                    "Dodaj skrót na pulpicie",
                    "Créer un raccourci sur le bureau",
                ],
                [
                    "Start when I sign in",
                    "Uruchamiaj po zalogowaniu",
                    "Lancer à l’ouverture de session",
                ],
                [
                    "Liquid Glass (optional)",
                    "Liquid Glass (opcjonalnie)",
                    "Liquid Glass (facultatif)",
                ],
            ]
            .iter()
            .enumerate()
            {
                let y = 196 + i as i32 * 35;
                let on = self.check[i];
                let hot = active(3 + i as i32);
                g.rect(
                    298,
                    y - 9,
                    18,
                    18,
                    5,
                    if on || hot { pink } else { 0x9b90a7 },
                );
                if on {
                    g.line([302., y as f32], [306., y as f32 + 4.], 2., 0x241322);
                    g.line([305., y as f32 + 4.], [312., y as f32 - 4.], 2., 0x241322)
                } else {
                    g.rect(299, y - 8, 16, 16, 4, 0x19161f)
                }
                g.txt(
                    names[l],
                    329,
                    y - 16,
                    340,
                    32,
                    15,
                    if hot { pink } else { ink },
                    0,
                );
            }
            if self.error == 0 {
                g.txt(
                    if self.check[2] {
                        [
                            "Glass reads the screen behind panels locally.",
                            "Szkło lokalnie odczytuje tło za panelami.",
                            "Le verre lit localement le fond des panneaux.",
                        ][l]
                    } else {
                        [
                            "Classic mode without the glass module.",
                            "Tryb klasyczny bez modułu szkła.",
                            "Mode classique sans le module de verre.",
                        ][l]
                    },
                    298,
                    284,
                    370,
                    24,
                    13,
                    muted,
                    0,
                );
                g.txt(
                    if self.maintenance {
                        [
                            "Close Yozakura before applying changes.",
                            "Przed zmianą zamknij Yozakurę.",
                            "Fermez Yozakura avant toute modification.",
                        ][l]
                    } else {
                        r"%LOCALAPPDATA%\Yozakura 2"
                    },
                    298,
                    306,
                    370,
                    24,
                    13,
                    muted,
                    0,
                );
            } else {
                g.txt(
                    &format!(
                        "{}  ·  {}",
                        ["Setup failed", "Błąd instalacji", "Échec de l’installation"][l],
                        self.error
                    ),
                    298,
                    284,
                    374,
                    24,
                    14,
                    pink,
                    0,
                );
                g.txt(
                    [
                        "Close Yozakura and try again.",
                        "Zamknij Yozakurę i spróbuj ponownie.",
                        "Fermez Yozakura et réessayez.",
                    ][l],
                    298,
                    306,
                    374,
                    24,
                    13,
                    ink,
                    0,
                );
            }
        }
        if !self.busy {
            let cancel = if self.done {
                ["Close", "Zamknij", "Fermer"]
            } else {
                ["Cancel", "Anuluj", "Annuler"]
            };
            let primary = if self.done {
                ["Open Yozakura", "Otwórz Yozakurę", "Ouvrir Yozakura"]
            } else {
                if self.maintenance {
                    ["Apply changes", "Zastosuj zmiany", "Appliquer"]
                } else {
                    ["Install", "Zainstaluj", "Installer"]
                }
            };
            g.bold(
                cancel[l],
                [298, 355, 145, 44],
                15,
                if active(6) { pink } else { muted },
                0,
            );
            g.rect(
                472,
                355,
                194,
                44,
                10,
                if self.down == 7 {
                    0xe897b6
                } else if active(7) {
                    0xffcede
                } else {
                    pink
                },
            );
            g.bold(primary[l], [472, 355, 194, 44], 15, 0x291824, 1);
        }
        g
    }
    fn act(&mut self, h: HWND, i: i32) {
        if self.busy {
            return;
        }
        match i {
            0..=2 => self.lang = i as usize,
            3..=5 if !self.done => self.check[i as usize - 3] ^= true,
            6 => unsafe {
                PostMessageW(h, WM_CLOSE, 0, 0);
            },
            7 if self.done => {
                if Command::new(installed()).arg("--desktop").spawn().is_ok() {
                    unsafe {
                        PostMessageW(h, WM_CLOSE, 0, 0);
                    }
                } else {
                    self.done = false;
                    self.error = 2;
                }
            }
            7 => {
                self.busy = true;
                let options = self.check;
                let hwnd = h as usize;
                std::thread::spawn(move || {
                    let code = install(options)
                        .unwrap_or_else(|e| e.raw_os_error().unwrap_or(1603) as u32);
                    unsafe {
                        PostMessageW(hwnd as HWND, DONE, code as usize, 0);
                    }
                });
            }
            _ => {}
        }
    }
}
unsafe extern "system" fn wnd(h: HWND, m: u32, w: usize, l: isize) -> LRESULT {
    if !matches!(
        m,
        WM_CLOSE
            | WM_ERASEBKGND
            | WM_PAINT
            | WM_MOUSEMOVE
            | WM_LBUTTONDOWN
            | WM_LBUTTONUP
            | WM_KEYDOWN
            | DONE
            | WM_DESTROY
    ) {
        return DefWindowProcW(h, m, w, l);
    }
    if m == WM_DESTROY {
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_CLOSE {
        if STATE.with_borrow(|s| !s.busy) {
            DestroyWindow(h);
        }
        return 0;
    }
    if m == WM_ERASEBKGND {
        return 1;
    }
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    if m == WM_PAINT {
        let mut ps = zeroed();
        let dc = BeginPaint(h, &mut ps);
        let g = STATE.with_borrow(Setup::draw);
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: W,
            biHeight: -H,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        SetStretchBltMode(dc, HALFTONE);
        StretchDIBits(
            dc,
            0,
            0,
            r.right,
            r.bottom,
            0,
            0,
            W,
            H,
            g.data.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        EndPaint(h, &ps);
        return 0;
    }
    STATE.with_borrow_mut(|s| {
        let id = s.hit(
            (l as i16 as i32) * W / r.right.max(1),
            ((l >> 16) as i16 as i32) * H / r.bottom.max(1),
        );
        match m {
            WM_MOUSEMOVE => {
                if id == s.hot {
                    return;
                }
                s.hot = id;
            }
            WM_LBUTTONDOWN => {
                s.down = id;
                s.focus = -1;
                SetCapture(h);
            }
            WM_LBUTTONUP => {
                ReleaseCapture();
                if id == s.down {
                    s.act(h, id)
                }
                s.down = -1;
            }
            WM_KEYDOWN => match w {
                27 => s.act(h, 6),
                9 => {
                    let step = if GetKeyState(16) < 0 { 7 } else { 1 };
                    s.focus = if s.focus < 0 {
                        if step == 1 {
                            0
                        } else {
                            7
                        }
                    } else {
                        (s.focus + step) % 8
                    };
                    if s.done && (3..=5).contains(&s.focus) {
                        s.focus = if step == 1 { 6 } else { 2 }
                    }
                }
                13 | 32 => s.act(h, if s.focus < 0 { 7 } else { s.focus }),
                _ => {}
            },
            DONE => {
                s.busy = false;
                s.done = matches!(w, 0 | 3010) && installed().is_file();
                s.error = w as u32;
                s.focus = -1;
                s.hot = -1;
            }
            _ => {}
        }
        InvalidateRect(h, null(), 0);
    });
    0
}
fn main() {
    unsafe {
        SetProcessDPIAware();
        paint::start();
        if std::env::args().any(|a| a == "--preview-files") {
            let mut s = Setup::new();
            assert_eq!(s.lang, 0);
            for lang in 0..3 {
                s.lang = lang;
                s.draw().export(&format!("installer-{lang}")).unwrap();
            }
            s.done = true;
            s.draw().export("installer-finish").unwrap();
            return;
        }
        let module = GetModuleHandleW(null());
        let class = wide("YozakuraSetup");
        let wc = WNDCLASSW {
            hInstance: module,
            lpfnWndProc: Some(wnd),
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(module, 101usize as _),
            ..zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let dpi = GetDpiForSystem();
        let mut r = RECT {
            left: 0,
            top: 0,
            right: W * dpi as i32 / 96,
            bottom: H * dpi as i32 / 96,
        };
        AdjustWindowRectExForDpi(&mut r, style, 0, 0, dpi);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("Yozakura").as_ptr(),
            style,
            (GetSystemMetrics(0) - w) / 2,
            (GetSystemMetrics(1) - h) / 2,
            w,
            h,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        DwmSetWindowAttribute(hwnd, 20, &1, 4);
        DwmSetWindowAttribute(hwnd, 35, &0x1f1619, 4);
        ShowWindow(hwnd, SW_SHOW);
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
