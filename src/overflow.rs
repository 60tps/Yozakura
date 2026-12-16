//! Explorer remains the owner of the actual notification icons.
use crate::{
    paint::wide,
    shell::{find, tray_overflow},
};
use std::ptr::*;
use windows::{
    core::{Interface, Result},
    Win32::{System::Com::*, UI::Accessibility::*},
};
use windows_sys::Win32::{Foundation::*, System::Registry::*, UI::WindowsAndMessaging::*};

unsafe extern "system" fn bridge(h: HWND, p: LPARAM) -> BOOL {
    let mut name = [0u16; 96];
    let len = GetClassNameW(h, name.as_mut_ptr(), 96);
    if String::from_utf16_lossy(&name[..len as usize]).ends_with("DesktopWindowContentBridge") {
        *(p as *mut HWND) = h;
        return 0;
    }
    1
}
unsafe fn items() -> Result<Vec<(String, IUIAutomationElement)>> {
    let h = find("TopLevelWindowForOverflowXamlIsland");
    if h.is_null() {
        return Ok(vec![]);
    }
    let mut root = h;
    EnumChildWindows(h, Some(bridge), &mut root as *mut HWND as isize);
    let api: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
    let parent = api.ElementFromHandle(windows::Win32::Foundation::HWND(root))?;
    let nodes = parent.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
    let mut live = vec![];
    for i in 0..nodes.Length()? {
        let el = nodes.GetElement(i)?;
        if el.CurrentAutomationId()? == "NotifyItemIcon"
            && el.CurrentClassName()? == "SystemTray.NormalButton"
        {
            live.push((el.CurrentName()?.to_string(), el))
        }
    }
    Ok(live)
}

unsafe fn value(key: HKEY, name: &str, kind: u32) -> Vec<u8> {
    let mut len = 0;
    let name = wide(name);
    if RegGetValueW(
        key,
        null(),
        name.as_ptr(),
        kind,
        null_mut(),
        null_mut(),
        &mut len,
    ) != 0
        || len > 262144
        || len == 0
    {
        return vec![];
    }
    let mut data = vec![0u8; len as usize];
    if RegGetValueW(
        key,
        null(),
        name.as_ptr(),
        kind,
        null_mut(),
        data.as_mut_ptr().cast(),
        &mut len,
    ) != 0
    {
        return vec![];
    }
    data
}
unsafe fn label(key: HKEY, name: &str) -> String {
    let v = value(key, name, RRF_RT_REG_SZ);
    String::from_utf16_lossy(
        &v.as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .take_while(|c| *c != 0)
            .collect::<Vec<_>>(),
    )
    .trim()
    .to_lowercase()
}
fn score(name: &str, tip: &str, exe: &str) -> usize {
    if !tip.is_empty() && name == tip {
        return 10000;
    }
    let stem = exe
        .rsplit('\\')
        .next()
        .unwrap_or("")
        .trim_end_matches(".exe");
    let prefix = tip.split(" - ").next().unwrap_or("");
    if prefix.len() >= 3 && name.starts_with(prefix) {
        return 500 + prefix.len();
    }
    if stem.len() >= 3 && name.starts_with(stem) {
        return 300 + stem.len();
    }
    let n = tip
        .chars()
        .zip(name.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if n >= 5 {
        n
    } else {
        0
    }
}
unsafe fn snapshots(names: &[String]) -> Vec<Vec<u8>> {
    let mut result = vec![vec![]; names.len()];
    let mut best = vec![0; names.len()];
    let mut root = null_mut();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        wide(r"Control Panel\NotifyIconSettings").as_ptr(),
        0,
        KEY_READ,
        &mut root,
    ) != 0
    {
        return result;
    }
    for i in 0..4096 {
        let mut id = [0; 256];
        let mut n = id.len() as u32;
        if RegEnumKeyExW(
            root,
            i,
            id.as_mut_ptr(),
            &mut n,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        ) != 0
        {
            break;
        }
        let mut key = null_mut();
        if RegOpenKeyExW(root, id.as_ptr(), 0, KEY_READ, &mut key) != 0 {
            continue;
        }
        let tip = label(key, "InitialTooltip");
        let exe = label(key, "ExecutablePath");
        for (j, name) in names.iter().enumerate() {
            let rank = score(name, &tip, &exe);
            if rank > best[j] {
                let png = value(key, "IconSnapshot", RRF_RT_REG_BINARY);
                if png.starts_with(b"\x89PNG\r\n\x1a\n")
                    && png.len() >= 24
                    && [16, 20]
                        .iter()
                        .all(|&i| u32::from_be_bytes(png[i..i + 4].try_into().unwrap()) <= 256)
                {
                    best[j] = rank;
                    result[j] = png;
                }
            }
        }
        RegCloseKey(key);
    }
    RegCloseKey(root);
    result
}
pub fn list() -> Vec<(String, Vec<u8>)> {
    unsafe {
        let mut live = items().unwrap_or_default();
        if live.is_empty()
            && find("TopLevelWindowForOverflowXamlIsland").is_null()
            && tray_overflow()
        {
            // Explorer may create the accessibility tree lazily after sign-in.
            for _ in 0..15 {
                std::thread::sleep(std::time::Duration::from_millis(20));
                if IsWindowVisible(find("TopLevelWindowForOverflowXamlIsland")) != 0 {
                    tray_overflow();
                    break;
                }
            }
            live = items().unwrap_or_default();
        }
        let names = live
            .iter()
            .map(|(n, _)| n.trim().to_lowercase())
            .collect::<Vec<_>>();
        let png = snapshots(&names);
        live.into_iter().map(|(n, _)| n).zip(png).collect()
    }
}
pub fn activate(index: usize, name: &str, right: bool) -> bool {
    unsafe {
        let Ok(live) = items() else { return false };
        let Some((_, el)) = live.get(index).filter(|(n, _)| n == name) else {
            return false;
        };
        if right {
            el.cast::<IUIAutomationElement3>()
                .and_then(|e| e.ShowContextMenu())
                .is_ok()
        } else {
            el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .and_then(|e| e.Invoke())
                .is_ok()
        }
    }
}
#[test]
#[ignore = "interactive test on the running Yozakura tray icon only"]
fn own_icon() {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap() }
    let icons = list();
    let (i, (name, _)) = icons
        .iter()
        .enumerate()
        .find(|(_, v)| v.0.starts_with("Yozakura ·"))
        .unwrap();
    let right = std::env::var_os("YOZ_RIGHT").is_some();
    assert!(activate(i, name, right));
}
#[test]
#[ignore = "interactive Explorer session"]
fn live_icons() {
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap() }
    let icons = list();
    println!(
        "{} icons, {} matched",
        icons.len(),
        icons.iter().filter(|(_, p)| !p.is_empty()).count()
    );
    for (n, p) in &icons {
        if p.is_empty() {
            println!("No bitmap for {}", n.chars().take(11).collect::<String>())
        }
    }
    assert!(!icons.is_empty());
}
