use crate::{config::*, paint::wide, shell::find};
use std::ptr::*;
use windows::{core::*, Foundation::Uri, Web::Http::HttpClient, Win32::Media::MediaFoundation::*};
use windows_sys::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
pub fn wall_path(c: &Config) -> String {
    match c.s("wallpaper").lines().next() {
        Some("-") => String::new(),
        Some(s) => s.to_string(),
        None => original_wall(),
    }
}
pub fn original_wall() -> String {
    ["NightNative.mp4", "Night4k.mp4", "Night.mp4"]
        .iter()
        .map(|n| old().join(n))
        .find(|x| x.exists())
        .unwrap_or_default()
        .to_string_lossy()
        .to_string()
}
pub struct Movie {
    win: HWND,
    player: IMFPMediaPlayer,
}
impl Movie {
    pub unsafe fn open(file: &str) -> Result<Self> {
        let root = find("Progman");
        let view = FindWindowExW(root, null_mut(), wide("SHELLDLL_DefView").as_ptr(), null());
        if root.is_null() || view.is_null() {
            return Err(windows::Win32::Foundation::E_FAIL.into());
        }
        let mut response = 0;
        SendMessageTimeoutW(root, 0x52c, 13, 1, SMTO_ABORTIFHUNG, 500, &mut response);
        let w = GetSystemMetrics(0);
        let h = GetSystemMetrics(1);
        let win = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            wide("STATIC").as_ptr(),
            wide("Yozakura Rust wallpaper").as_ptr(),
            WS_CHILD,
            0,
            0,
            w,
            h,
            root,
            null_mut(),
            null_mut(),
            null(),
        );
        if win.is_null() {
            return Err(Error::from_win32());
        }
        let mut candidate = None;
        if let Err(e) = MFPCreateMediaPlayer(
            PCWSTR(wide(file).as_ptr()),
            false,
            MFP_CREATION_OPTIONS(0),
            None,
            windows::Win32::Foundation::HWND(win),
            Some(&mut candidate),
        ) {
            DestroyWindow(win);
            return Err(e);
        }
        let obj = Self {
            win,
            player: candidate.unwrap(),
        };
        obj.player.SetMute(true)?;
        SetLayeredWindowAttributes(win, 0, 255, LWA_ALPHA);
        SetWindowPos(win, view, 0, 0, w, h, SWP_SHOWWINDOW | SWP_NOACTIVATE);
        obj.player.Play()?;
        Ok(obj)
    }
    pub fn state(&self) -> i32 {
        unsafe { self.player.GetState().map(|s| s.0).unwrap_or(-1) }
    }
    pub fn tick(&self, pause: bool) {
        unsafe {
            if let Ok(s) = self.player.GetState() {
                match (s.0, pause) {
                    (2, true) => {
                        let _ = self.player.Pause();
                    }
                    (1 | 3, false) => {
                        let _ = self.player.Play();
                    }
                    _ => {}
                }
            }
        }
    }
}
impl Drop for Movie {
    fn drop(&mut self) {
        unsafe {
            let _ = self.player.Shutdown();
            DestroyWindow(self.win);
        }
    }
}
pub fn world(c: &Config) -> String {
    let Some(s) = c.s("locations").lines().nth(1) else {
        return String::new();
    };
    let mut cols = s.split('\t');
    let name = cols.next().unwrap_or("");
    let Some(Ok(zone)) = cols.nth(1).map(|id| id.parse::<chrono_tz::Tz>()) else {
        return String::new();
    };
    format!(
        "{name} {}",
        chrono::Utc::now().with_timezone(&zone).format("%H:%M")
    )
}
fn encode(v: &str) -> String {
    v.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn json(url: &str) -> Option<serde_json::Value> {
    let op = HttpClient::new()
        .ok()?
        .GetStringAsync(&Uri::CreateUri(&HSTRING::from(url)).ok()?)
        .ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    while op.Status().ok()?.0 == 0 {
        if std::time::Instant::now() > deadline {
            let _ = op.Cancel();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    serde_json::from_str(&op.GetResults().ok()?.to_string()).ok()
}
pub fn cities(q: &str, lang: &str) -> Vec<(String, String)> {
    let Some(data) = json(&format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=5&language={lang}",
        encode(q)
    )) else {
        return vec![];
    };
    data["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let name = row["name"].as_str()?;
            let area = row["country"].as_str().unwrap_or("");
            let zone = row["timezone"].as_str()?;
            Some((
                format!(
                    "{name}\t{area}\t{zone}\t{}\t{}",
                    row["latitude"], row["longitude"]
                ),
                format!("{name}    {area}"),
            ))
        })
        .collect()
}
pub fn forecast(place: &str) -> Option<String> {
    let v = place.split('\t').collect::<Vec<_>>();
    if v.len() != 5 {
        return None;
    }
    let d=json(&format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code&daily=sunrise,sunset&timezone={}&forecast_days=1",encode(v[3]),encode(v[4]),encode(v[2])))?;
    let temp = d["current"]["temperature_2m"].as_f64()?;
    let desc = match d["current"]["weather_code"].as_u64()? {
        0 => "Clear sky",
        1 | 2 => "Partly cloudy",
        3 => "Overcast",
        4..=49 => "Fog",
        50..=59 => "Drizzle",
        60..=69 => "Rain",
        70..=79 | 83..=89 => "Snow",
        80..=82 => "Rain showers",
        _ => "Thunderstorms",
    };
    let time = |k: &str| {
        d["daily"][k][0]
            .as_str()
            .and_then(|s| s.get(11..16))
            .unwrap_or("")
    };
    Some(format!(
        "{temp:.0}°C\t{desc}\t↑ {}    ↓ {}",
        time("sunrise"),
        time("sunset")
    ))
}
// The writer end lives in Extras. A crash closes it even when Drop cannot run.
pub unsafe fn icon_guard(id: usize, pid: u32) {
    use std::io::Read;
    let _ = std::io::stdin().read(&mut [0u8; 1]);
    let h = id as HWND;
    let key = wide("YozakuraHiddenIcons");
    if pid != 0 && GetPropW(h, key.as_ptr()) as usize == pid as usize {
        ShowWindowAsync(h, SW_SHOWNOACTIVATE);
        RemovePropW(h, key.as_ptr());
    }
}
pub struct Extras {
    watcher: Option<std::process::Child>,
    icons: HWND,
    hidden: bool,
    shade: HWND,
    reveal: std::time::Instant,
    pub pinned: bool,
}
impl Extras {
    pub unsafe fn new() -> Self {
        let root = find("Progman");
        let view = FindWindowExW(root, null_mut(), wide("SHELLDLL_DefView").as_ptr(), null());
        let icons = if view.is_null() {
            null_mut()
        } else {
            FindWindowExW(view, null_mut(), wide("SysListView32").as_ptr(), null())
        };
        let mut shade = null_mut();
        if !view.is_null() {
            shade = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                wide("STATIC").as_ptr(),
                null(),
                WS_CHILD | 4,
                0,
                0,
                GetSystemMetrics(0),
                GetSystemMetrics(1),
                root,
                null_mut(),
                null_mut(),
                null(),
            );
            SetLayeredWindowAttributes(shade, 0, 43, LWA_ALPHA);
            SetWindowPos(
                shade,
                view,
                0,
                0,
                GetSystemMetrics(0),
                GetSystemMetrics(1),
                SWP_NOACTIVATE,
            );
        }
        Self {
            icons,
            watcher: None,
            hidden: false,
            shade,
            reveal: std::time::Instant::now() + std::time::Duration::from_secs(8),
            pinned: false,
        }
    }
    unsafe fn protect_icons(&mut self) -> bool {
        use std::{
            os::windows::process::CommandExt,
            process::{Command, Stdio},
        };
        if !self
            .watcher
            .as_mut()
            .is_some_and(|p| matches!(p.try_wait(), Ok(None)))
        {
            let Ok(exe) = std::env::current_exe() else {
                return false;
            };
            self.watcher = Command::new(exe)
                .arg("--icon-guard")
                .arg((self.icons as usize).to_string())
                .arg(std::process::id().to_string())
                .creation_flags(0x08000000)
                .stdin(Stdio::piped())
                .spawn()
                .ok();
        }
        self.watcher.is_some()
            && SetPropW(
                self.icons,
                wide("YozakuraHiddenIcons").as_ptr(),
                std::process::id() as usize as HANDLE,
            ) != 0
    }
    unsafe fn reveal_icons(&mut self) {
        if self.hidden && ShowWindowAsync(self.icons, SW_SHOWNOACTIVATE) != 0 {
            RemovePropW(self.icons, wide("YozakuraHiddenIcons").as_ptr());
            self.hidden = false;
        }
    }
    pub unsafe fn step(&mut self, c: &Config, movie: Option<&Movie>, weather: &str) {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let now = std::time::Instant::now();
        if p.x < 88 || p.x > GetSystemMetrics(0) - 90 || p.y > GetSystemMetrics(1) - 70 {
            self.reveal = now + std::time::Duration::from_secs(5)
        }
        let show = !c.on("icons") || self.pinned || now < self.reveal;
        if show {
            self.reveal_icons();
            if !c.on("icons") && !self.hidden {
                self.watcher = None;
            }
        } else if !self.hidden && IsWindowVisible(self.icons) != 0 && self.protect_icons() {
            self.hidden = ShowWindowAsync(self.icons, SW_HIDE) != 0;
        }
        let times = weather
            .split('\t')
            .nth(2)
            .unwrap_or("")
            .split_whitespace()
            .filter(|v| v.contains(':'))
            .collect::<Vec<_>>();
        let time = chrono::Local::now().format("%H:%M").to_string();
        let t = time.as_str();
        let dark = if times.len() == 2 {
            t < times[0] || t >= times[1]
        } else {
            !("07:00".."20:00").contains(&t)
        };
        let profile = c.n("profile", 0);
        let dim = movie.is_some() && (profile == 2 || (profile == 0 && dark && c.on("night")));
        if dim != (IsWindowVisible(self.shade) != 0) {
            ShowWindow(self.shade, if dim { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
        if dim {
            if let Some(m) = movie {
                SetWindowPos(
                    m.win,
                    self.shade,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}
impl Drop for Extras {
    fn drop(&mut self) {
        unsafe {
            self.reveal_icons();
            if !self.shade.is_null() {
                DestroyWindow(self.shade);
            }
        }
    }
}
// Only a user click may switch between the two cursor files supported by the legacy app.
pub fn cursor_style(animated: bool) -> bool {
    use windows_sys::Win32::System::Registry::*;
    let Some(windows) = std::env::var_os("WINDIR") else {
        return false;
    };
    let stock = std::path::PathBuf::from(windows).join("Cursors/aero_arrow.cur");
    let stock = stock.to_string_lossy().replace('/', "\\");
    let file = old().join("Petal.ani");
    if animated && !file.exists() {
        let bytes = include_bytes!("../setup/Petal.ani");
        if std::fs::create_dir_all(old()).is_err() || std::fs::write(&file, bytes).is_err() {
            return false;
        }
    }
    let petal = file.to_string_lossy().into_owned();
    let next = wide(if animated { &petal } else { &stock });
    unsafe {
        let test = LoadCursorFromFileW(next.as_ptr());
        if test.is_null() {
            return false;
        }
        DestroyCursor(test);
        let mut key = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(r"Control Panel\Cursors").as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            &mut key,
        ) != 0
        {
            return false;
        }
        let result = (|| {
            let arrow = wide("Arrow");
            let mut raw = [0u16; 2048];
            let mut bytes = std::mem::size_of_val(&raw) as u32;
            let mut kind = 0;
            if RegQueryValueExW(
                key,
                arrow.as_ptr(),
                null(),
                &mut kind,
                raw.as_mut_ptr().cast(),
                &mut bytes,
            ) != 0
                || !matches!(kind, REG_SZ | REG_EXPAND_SZ)
            {
                return false;
            }
            let current = String::from_utf16_lossy(&raw[..bytes as usize / 2]);
            let current = current.trim_end_matches('\0');
            if !current.eq_ignore_ascii_case(&stock)
                && !current.eq_ignore_ascii_case(&petal)
                && !current.eq_ignore_ascii_case(r"%SystemRoot%\cursors\aero_arrow.cur")
            {
                return false;
            }
            if RegSetValueExW(
                key,
                arrow.as_ptr(),
                0,
                REG_SZ,
                next.as_ptr().cast(),
                (next.len() * 2) as u32,
            ) != 0
            {
                return false;
            }
            if SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) == 0 {
                RegSetValueExW(key, arrow.as_ptr(), 0, kind, raw.as_ptr().cast(), bytes);
                return false;
            }
            true
        })();
        RegCloseKey(key);
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn query() {
        assert_eq!(encode("A & B"), "A%20%26%20B");
        assert!(forecast("-").is_none());
    }
}
