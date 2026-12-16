/// Pause the high-frequency meter while an opaque foreground window covers the widget.
pub fn covered([x, y, w, h]: [i32; 4]) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        let mut r = zeroed();
        !fg.is_null()
            && fg != GetShellWindow()
            && fg != find("Progman")
            && fg != find("WorkerW")
            && GetWindowLongW(fg, GWL_EXSTYLE) as u32 & (WS_EX_LAYERED | WS_EX_TRANSPARENT) == 0
            && GetWindowRect(fg, &mut r) != 0
            && r.left <= x
            && r.top <= y
            && r.right >= x + w
            && r.bottom >= y + h
    }
}
use crate::paint::{wide, Image};
use std::{mem::*, os::windows::process::CommandExt, path::Path, process::Command, ptr::*};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Dwm::*,
    System::{Com::CoTaskMemFree, Threading::*},
    UI::{Controls::Dialogs::*, Shell::*, WindowsAndMessaging::*},
};
pub fn process(pid: u32) -> String {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let mut buf = [0; 1024];
        let mut len = 1024;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            String::new()
        } else {
            String::from_utf16_lossy(&buf[..len as usize])
        }
    }
}
pub fn stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
        .replace([' ', '-', '_'], "")
}
#[derive(Clone, Debug)]
pub struct App {
    pub name: String,
    pub path: String,
    pub hwnd: isize,
    pub pid: u32,
}
pub unsafe fn windows() -> Vec<App> {
    unsafe extern "system" fn visit(h: HWND, p: LPARAM) -> BOOL {
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == 0 || pid == GetCurrentProcessId() || IsWindowVisible(h) == 0 {
            return 1;
        }
        let style = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if style & WS_EX_APPWINDOW == 0
            && (style & (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) != 0
                || !GetWindow(h, GW_OWNER).is_null())
        {
            return 1;
        }
        let mut hidden = 0i32;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as _, &mut hidden as *mut _ as _, 4);
        if hidden != 0 {
            return 1;
        }
        let mut text = [0; 320];
        let n = GetWindowTextW(h, text.as_mut_ptr(), 320);
        if n > 0 {
            let name = String::from_utf16_lossy(&text[..n as usize]);
            if name != "Program Manager" {
                (*(p as *mut Vec<App>)).push(App {
                    name,
                    path: process(pid),
                    hwnd: h as _,
                    pid,
                })
            }
        }
        1
    }
    let mut v = vec![];
    EnumWindows(Some(visit), &mut v as *mut _ as _);
    v
}
pub unsafe fn catalog() -> Vec<App> {
    use windows::Win32::UI::Shell as sh;
    let mut all = vec![];
    if let Ok(folder) = sh::SHGetKnownFolderItem::<_, sh::IShellItem>(
        &sh::FOLDERID_AppsFolder,
        sh::KF_FLAG_DEFAULT,
        None,
    ) {
        if let Ok(items) = folder.BindToHandler::<_, sh::IEnumShellItems>(None, &sh::BHID_EnumItems)
        {
            loop {
                let mut next = [None];
                if items.Next(&mut next, None).is_err() {
                    break;
                }
                let Some(item) = next[0].take() else { break };
                let get = |kind| {
                    if let Ok(mem) = item.GetDisplayName(kind) {
                        let s = mem.to_string().unwrap_or_default();
                        CoTaskMemFree(mem.0.cast());
                        s
                    } else {
                        String::new()
                    }
                };
                let name = get(sh::SIGDN_NORMALDISPLAY);
                let mut path = get(sh::SIGDN_PARENTRELATIVEPARSING);
                if path.is_empty() {
                    path = get(sh::SIGDN_DESKTOPABSOLUTEPARSING)
                }
                if !name.is_empty() && !path.is_empty() && !name.starts_with("Uninstall") {
                    all.push(App {
                        name,
                        path,
                        hwnd: 0,
                        pid: 0,
                    });
                }
            }
        }
    }
    fn links(dir: &Path, all: &mut Vec<App>, depth: u8) {
        if depth > 7 {
            return;
        }
        if let Ok(files) = dir.read_dir() {
            for f in files.flatten() {
                let p = f.path();
                if p.is_dir() {
                    if !p.is_symlink() {
                        links(&p, all, depth + 1)
                    }
                    continue;
                }
                if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                    continue;
                }
                let name = p
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                if !name.starts_with("Uninstall")
                    && !all.iter().any(|a| a.name.eq_ignore_ascii_case(&name))
                {
                    all.push(App {
                        name,
                        path: p.to_string_lossy().into_owned(),
                        hwnd: 0,
                        pid: 0,
                    })
                }
            }
        }
    }
    for env in ["APPDATA", "ProgramData"] {
        if let Ok(dir) = std::env::var(env) {
            links(
                &Path::new(&dir).join("Microsoft/Windows/Start Menu/Programs"),
                &mut all,
                0,
            )
        }
    }
    all.sort_by_key(|a| a.name.to_lowercase());
    all
}
impl App {
    pub fn launcher_icon(&self) -> Option<Image> {
        use windows::{
            core::PCWSTR,
            Win32::{Foundation::SIZE, UI::Shell as sh},
        };
        unsafe {
            let path = wide(&self.target());
            let factory: sh::IShellItemImageFactory =
                sh::SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;
            let bitmap = factory
                .GetImage(SIZE { cx: 96, cy: 96 }, sh::SIIGBF_ICONONLY)
                .ok()?;
            let img = Image::from_bitmap(bitmap.0);
            windows_sys::Win32::Graphics::Gdi::DeleteObject(bitmap.0);
            img
        }
    }
    pub fn matches_app(&self, a: &App) -> bool {
        if self.path.is_empty() {
            return false;
        }
        if a.path.to_ascii_lowercase().ends_with(".exe") {
            return self.path.eq_ignore_ascii_case(&a.path);
        }
        let key = stem(&self.path);
        key == stem(&a.name)
            || a.name == "File Explorer" && key == "explorer"
            || a.name == "Microsoft Edge" && key == "msedge"
            || a.name == "Terminal" && key == "windowsterminal"
    }
    pub fn target(&self) -> String {
        if Path::new(&self.path).is_absolute() || self.path.starts_with("::") {
            self.path.clone()
        } else {
            format!(r"shell:AppsFolder\{}", self.path)
        }
    }
    pub fn icon(&self) -> Option<Image> {
        unsafe {
            let mut ico = null_mut();
            if self.hwnd != 0 && stem(&self.path) == "applicationframehost" {
                use windows::Win32::UI::Shell::PropertiesSystem::*;
                if let Ok(bag) = SHGetPropertyStoreForWindow::<_, IPropertyStore>(
                    windows::Win32::Foundation::HWND(self.hwnd as _),
                ) {
                    if let Ok(val) = bag.GetValue(&PROPERTYKEY {
                        fmtid: windows::core::GUID::from_u128(
                            0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3,
                        ),
                        pid: 5,
                    }) {
                        let id = val.to_string();
                        if id.contains('!') {
                            let a = App {
                                name: String::new(),
                                hwnd: 0,
                                pid: 0,
                                path: id,
                            };
                            if let Some(img) = a.icon() {
                                return Some(img);
                            }
                        }
                    }
                }
            }
            if self.path.to_ascii_lowercase().ends_with(".exe")
                && !matches!(
                    stem(&self.path).as_str(),
                    "chatgpt" | "explorer" | "applicationframehost"
                )
            {
                PrivateExtractIconsW(
                    wide(&self.path).as_ptr(),
                    0,
                    256,
                    256,
                    &mut ico,
                    null_mut(),
                    1,
                    0,
                );
            }
            if !ico.is_null() {
                let img = Image::icon(ico);
                DestroyIcon(ico);
                return img;
            }
            if self.hwnd != 0 {
                let mut h = 0;
                SendMessageTimeoutW(
                    self.hwnd as _,
                    WM_GETICON,
                    1,
                    0,
                    SMTO_ABORTIFHUNG,
                    25,
                    &mut h,
                );
                if h != 0 {
                    return Image::icon(h as _);
                }
            }
            let mut info: SHFILEINFOW = zeroed();
            let mut pidl = null_mut();
            if SHParseDisplayName(
                wide(&self.target()).as_ptr(),
                null_mut(),
                &mut pidl,
                0,
                null_mut(),
            ) >= 0
            {
                SHGetFileInfoW(
                    pidl.cast(),
                    0,
                    &mut info,
                    size_of::<SHFILEINFOW>() as _,
                    SHGFI_ICON | SHGFI_PIDL,
                );
                CoTaskMemFree(pidl.cast());
            }
            let img = Image::icon(info.hIcon);
            if !info.hIcon.is_null() {
                DestroyIcon(info.hIcon);
            }
            img
        }
    }
    pub fn activate(&self, close: bool) {
        unsafe {
            if self.hwnd == 0 {
                if !close {
                    launch(&self.target(), "open", "");
                }
                return;
            }
            let h = self.hwnd as HWND;
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            if self.pid != pid {
                return;
            }
            if close {
                PostMessageW(h, WM_CLOSE, 0, 0);
            } else if GetForegroundWindow() == h {
                ShowWindowAsync(h, SW_MINIMIZE);
            } else {
                if IsIconic(h) != 0 {
                    ShowWindowAsync(h, SW_RESTORE);
                }
                SetForegroundWindow(h);
            }
        }
    }
}
pub fn launch(path: &str, verb: &str, args: &str) -> bool {
    unsafe {
        let mut info: SHELLEXECUTEINFOW = zeroed();
        let (path, verb, args) = (wide(path), wide(verb), wide(args));
        info.cbSize = size_of_val(&info) as _;
        info.fMask = SEE_MASK_INVOKEIDLIST;
        info.lpFile = path.as_ptr();
        info.lpVerb = verb.as_ptr();
        info.lpParameters = args.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        ShellExecuteExW(&mut info) != 0
    }
}
pub fn confirm(question: &str) -> bool {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(question).as_ptr(),
            wide("Yozakura").as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION | MB_TOPMOST,
        ) == IDYES
    }
}
pub fn pick(icon: bool) -> Option<String> {
    unsafe {
        let mut f: OPENFILENAMEW = zeroed();
        let mut b = [0u16; 2048];
        let filter = wide(if icon {
            "Icons\0*.ico;*.png\0\0"
        } else {
            "Videos\0*.mp4;*.wmv;*.mov;*.m4v\0\0"
        });
        f.lStructSize = size_of_val(&f) as _;
        f.lpstrFilter = filter.as_ptr();
        f.lpstrFile = b.as_mut_ptr();
        f.nMaxFile = 2048;
        f.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut f) == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(
            &b[..b.iter().position(|v| *v == 0)?],
        ))
    }
}
// Explorer owns the overflow and routes each icon's clicks to the original app.
// Its XAML bridge stays accessible even when Shell_TrayWnd is hidden.
pub fn tray_overflow() -> bool {
    unsafe extern "system" fn bridge(h: HWND, param: LPARAM) -> BOOL {
        let mut class = [0u16; 96];
        let n = GetClassNameW(h, class.as_mut_ptr(), 96);
        if String::from_utf16_lossy(&class[..n as usize])
            == "Windows.UI.Composition.DesktopWindowContentBridge"
        {
            *(param as *mut HWND) = h;
            return 0;
        }
        1
    }
    unsafe fn invoke() -> windows::core::Result<bool> {
        use windows::Win32::{
            System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
            UI::Accessibility::*,
        };
        let native = find("Shell_TrayWnd");
        if native.is_null() {
            return Ok(false);
        }
        let mut child: HWND = null_mut();
        EnumChildWindows(native, Some(bridge), &mut child as *mut HWND as isize);
        if child.is_null() {
            return Ok(false);
        }
        let api: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let root = api.ElementFromHandle(windows::Win32::Foundation::HWND(child))?;
        let controls = root.FindAll(TreeScope_Descendants, &api.CreateTrueCondition()?)?;
        for i in 0..controls.Length()? {
            let el = controls.GetElement(i)?;
            if el.CurrentClassName()? != "SystemTray.NormalButton"
                || el.CurrentAutomationId()? != "SystemTrayIcon"
            {
                continue;
            }
            let name = el.CurrentName()?.to_string().to_lowercase();
            if ![
                "hidden icons",
                "hidden system tray",
                "ukryte ikony",
                "icônes masquées",
                "icônes cachées",
            ]
            .iter()
            .any(|part| name.contains(part))
            {
                continue;
            }
            let action: IUIAutomationInvokePattern = el.GetCurrentPatternAs(UIA_InvokePatternId)?;
            action.Invoke()?;
            return Ok(true);
        }
        Ok(false)
    }
    unsafe { invoke().unwrap_or(false) }
}
pub fn find(class: &str) -> HWND {
    unsafe { FindWindowW(wide(class).as_ptr(), null()) }
}
pub unsafe fn task_monitor() -> windows_sys::Win32::Graphics::Gdi::MONITORINFO {
    use windows_sys::Win32::Graphics::Gdi::*;
    let h = MonitorFromWindow(find("Shell_TrayWnd"), MONITOR_DEFAULTTOPRIMARY);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..zeroed()
    };
    if GetMonitorInfoW(h, &mut info) == 0 {
        info.rcMonitor = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(0),
            bottom: GetSystemMetrics(1),
        };
        info.rcWork = info.rcMonitor;
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut info.rcWork as *mut _ as _, 0);
    }
    info
}
pub fn full() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = zeroed();
        GetWindowRect(h, &mut r);
        h != GetShellWindow()
            && h != find("Progman")
            && h != find("WorkerW")
            && r.left <= 0
            && r.top <= 0
            && r.right >= GetSystemMetrics(0)
            && r.bottom >= GetSystemMetrics(1)
            && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == 0
            && !snipping(h)
    }
}
pub fn snipping(h: HWND) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, &mut pid);
    }
    matches!(
        stem(&process(pid)).as_str(),
        "screenclippinghost" | "snippingtool" | "screensketch" | "screencapturehost"
    )
}
unsafe fn data(h: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as _,
        hWnd: h,
        uCallbackMessage: WM_APP + 10,
        uEdge: ABE_BOTTOM,
        ..zeroed()
    }
}
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
unsafe extern "system" fn native_show(
    _: HWINEVENTHOOK,
    _: u32,
    h: windows::Win32::Foundation::HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if object == 0
        && child == 0
        && !h.0.is_null()
        && h.0 == find("Shell_TrayWnd")
        && IsWindowVisible(h.0) != 0
    {
        ShowWindowAsync(h.0, SW_HIDE);
    }
}
pub struct Lease {
    show_hook: HWINEVENTHOOK,
    hidden_since: std::time::Instant,
    settled: bool,
    native: HWND,
    hwnd: HWND,
    event: HANDLE,
    child: std::process::Child,
    saved: usize,
}
/// Shell state changes send synchronous notifications to GUI threads. Process those
/// while waiting for the guard so Explorer never waits on the thread waiting for it.
unsafe fn wait_gui(handles: &[HANDLE], timeout_ms: u32) -> bool {
    let start = std::time::Instant::now();
    loop {
        let left = timeout_ms.saturating_sub(start.elapsed().as_millis() as u32);
        if left == 0 {
            return false;
        }
        let result = MsgWaitForMultipleObjectsEx(
            handles.len() as u32,
            handles.as_ptr(),
            left,
            QS_SENDMESSAGE,
            MWMO_INPUTAVAILABLE,
        );
        if result != handles.len() as u32 {
            return result == WAIT_OBJECT_0;
        }
        let mut msg: MSG = zeroed();
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE);
    }
}
impl Lease {
    pub unsafe fn take(h: HWND) -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        // At sign-in Run entries may start before Explorer creates its taskbar.
        let mut native = find("Shell_TrayWnd");
        for _ in 0..50 {
            if !native.is_null() {
                break;
            }
            wait_gui(&[], 100);
            native = find("Shell_TrayWnd");
        }
        if native.is_null() {
            return None;
        }
        let saved = SHAppBarMessage(ABM_GETSTATE, &mut data(native));
        let tag = format!("Local\\YozakuraRust-{}", GetCurrentProcessId());
        let event = CreateEventW(null(), 1, 0, wide(&tag).as_ptr());
        let ready = CreateEventW(null(), 1, 0, wide(&(tag + "-ready")).as_ptr());
        if event.is_null() || ready.is_null() {
            if !event.is_null() {
                CloseHandle(event);
            }
            if !ready.is_null() {
                CloseHandle(ready);
            }
            return None;
        }
        let Ok(child) = Command::new(exe)
            .args(["--guard", &GetCurrentProcessId().to_string()])
            .creation_flags(0x08000000)
            .spawn()
        else {
            CloseHandle(event);
            CloseHandle(ready);
            return None;
        };
        use std::os::windows::io::AsRawHandle;
        let ok = wait_gui(&[ready, child.as_raw_handle()], 7000);
        CloseHandle(ready);
        if !ok || SHAppBarMessage(ABM_NEW, &mut data(h)) == 0 {
            SetEvent(event);
            CloseHandle(event);
            wait_gui(&[child.as_raw_handle()], 4000);
            // Closing the handle must not block recovery if Explorer stalled.
            restore_native(saved);
            crate::status(if ok {
                "AppBar registration failed"
            } else {
                "Guard startup failed"
            });
            return None;
        }
        // Listen only to Explorer's taskbar thread while we own the AppBar.
        let mut pid = 0;
        let tid = GetWindowThreadProcessId(native, &mut pid);
        let show_hook = if tid != 0 {
            SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_SHOW,
                None,
                Some(native_show),
                pid,
                tid,
                WINEVENT_OUTOFCONTEXT,
            )
        } else {
            HWINEVENTHOOK::default()
        };
        Some(Self {
            show_hook,
            hidden_since: std::time::Instant::now(),
            settled: false,
            hwnd: h,
            native,
            event,
            child,
            saved,
        })
    }
    pub fn can_show(&mut self) -> bool {
        unsafe {
            if IsWindow(self.native) == 0 || IsWindowVisible(self.native) != 0 {
                self.hidden_since = std::time::Instant::now();
                self.settled = false;
                return false;
            }
            if !self.settled {
                // AppBar registration may itself restart Explorer's hide transition.
                if self.hidden_since.elapsed().as_millis() < 320 {
                    return false;
                }
                windows_sys::Win32::Graphics::Dwm::DwmFlush();
                self.settled = IsWindowVisible(self.native) == 0;
            }
            self.settled
        }
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
    pub unsafe fn rect(&self, height: i32) -> RECT {
        let mut v = data(self.hwnd);
        v.rc = task_monitor().rcMonitor;
        v.rc.top = v.rc.bottom - height;
        SHAppBarMessage(ABM_QUERYPOS, &mut v);
        v.rc.top = v.rc.bottom - height;
        SHAppBarMessage(ABM_SETPOS, &mut v);
        v.rc
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        unsafe {
            if !self.show_hook.0.is_null() {
                let _ = UnhookWinEvent(self.show_hook);
            }
            ShowWindow(self.hwnd, SW_HIDE);
            windows_sys::Win32::Graphics::Dwm::DwmFlush();
            SHAppBarMessage(ABM_REMOVE, &mut data(self.hwnd));
            SetEvent(self.event);
            use std::os::windows::io::AsRawHandle;
            wait_gui(&[self.child.as_raw_handle()], 4000);
            // The bounded GUI wait above is the only wait on the guard.
            CloseHandle(self.event);
            restore_native(self.saved);
        }
    }
}
/// Explorer can finish an auto-hide transition after the shell API has returned.
unsafe fn restore_native(saved: usize) {
    let mut consecutive = 0;
    for i in 0..28 {
        let h = find("Shell_TrayWnd");
        if !h.is_null() {
            let mut v = data(h);
            let restored = SHAppBarMessage(ABM_GETSTATE, &mut v) & 1 == saved & 1;
            if !restored && i % 4 == 0 {
                v.lParam = saved as isize;
                SHAppBarMessage(ABM_SETSTATE, &mut v);
            }
            let visible = IsWindowVisible(h) != 0;
            if !visible {
                ShowWindowAsync(h, SW_SHOWNOACTIVATE);
            }
            if visible && restored {
                consecutive += 1;
                if consecutive >= 5 {
                    return;
                }
            } else {
                consecutive = 0
            }
        }
        Sleep(25);
    }
}
pub unsafe fn guard(pid: u32) {
    crate::status("Guard start");
    let name = format!("Local\\YozakuraRust-{pid}");
    let parent = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
    let done = OpenEventW(0x100000, 0, wide(&name).as_ptr());
    let ready = OpenEventW(EVENT_MODIFY_STATE, 0, wide(&(name + "-ready")).as_ptr());
    let h = find("Shell_TrayWnd");
    if parent.is_null()
        || ready.is_null()
        || done.is_null()
        || h.is_null()
        || WaitForSingleObject(parent, 0) != WAIT_TIMEOUT
    {
        return;
    }
    let mut v = data(h);
    let original = SHAppBarMessage(ABM_GETSTATE, &mut v);
    crate::status(&format!("Guard original={original}"));
    for _ in 0..5 {
        if SHAppBarMessage(ABM_GETSTATE, &mut v) & 1 == 1 {
            break;
        }
        if WaitForSingleObject(done, 0) != WAIT_TIMEOUT {
            break;
        }
        v.lParam = (original | 1) as isize;
        SHAppBarMessage(ABM_SETSTATE, &mut v);
        Sleep(60);
    }
    if SHAppBarMessage(ABM_GETSTATE, &mut v) & 1 == 1
        && WaitForSingleObject(done, 0) == WAIT_TIMEOUT
    {
        // SW_HIDE is asynchronous. Let the bar finish auto-hide before the
        // main window reserves space or takes its first backdrop sample.
        let handles = [parent, done];
        let mut settled = 0;
        let mut started = false;
        let mut ticks = 0;
        loop {
            let bar = find("Shell_TrayWnd");
            if bar != h || SHAppBarMessage(ABM_GETSTATE, &mut v) & 1 == 0 {
                crate::status("Windows shell state changed");
                break;
            }
            if IsWindowVisible(bar) != 0 {
                ShowWindowAsync(bar, SW_HIDE);
                settled = 0;
            } else if !started {
                settled += 1;
                if settled == 5 {
                    crate::status("Guard ready");
                    SetEvent(ready);
                    started = true;
                }
            }
            ticks = (ticks + 1).min(100);
            let delay = if ticks < 100 { 25 } else { 350 };
            if WaitForMultipleObjects(2, handles.as_ptr(), 0, delay) != WAIT_TIMEOUT {
                break;
            }
        }
    }
    restore_native(original);
    crate::status("Guard restored native");
    for handle in [parent, done, ready] {
        CloseHandle(handle);
    }
}
pub unsafe fn explorer_selection() -> Option<String> {
    use windows::{
        core::{Interface, VARIANT},
        Win32::{System::Com::*, UI::Shell as sh},
    };
    let h = GetForegroundWindow();
    let items: sh::IShellWindows = CoCreateInstance(&sh::ShellWindows, None, CLSCTX_ALL).ok()?;
    for i in 0..items.Count().ok()? {
        let Ok(item) = items.Item(&VARIANT::from(i)) else {
            continue;
        };
        let Ok(browser) = item.cast::<sh::IWebBrowser2>() else {
            continue;
        };
        if browser.HWND().map(|v| v.0).unwrap_or_default() != h as isize {
            continue;
        }
        let driver: IServiceProvider = item.cast().ok()?;
        let shell: sh::IShellBrowser = driver.QueryService(&sh::SID_STopLevelBrowser).ok()?;
        let view: sh::IFolderView2 = shell.QueryActiveShellView().ok()?.cast().ok()?;
        let selection = view.GetSelection(false).ok()?;
        let mem = selection
            .GetItemAt(0)
            .ok()?
            .GetDisplayName(sh::SIGDN_FILESYSPATH)
            .ok()?;
        let path = mem.to_string().ok();
        CoTaskMemFree(Some(mem.0.cast()));
        return path;
    }
    None
}
pub unsafe fn arrange(hwnd: isize, index: usize) {
    use windows_sys::Win32::Graphics::Gdi::*;
    let h = hwnd as HWND;
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid == 0
        || pid == GetCurrentProcessId()
        || h == find("Progman")
        || h == find("WorkerW")
        || h == find("Shell_TrayWnd")
        || index >= 6
    {
        return;
    }
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..zeroed()
    };
    if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
        return;
    }
    let r = info.rcWork;
    let width = r.right - r.left;
    if IsZoomed(h) != 0 {
        ShowWindow(h, SW_RESTORE);
    }
    SetWindowPos(
        h,
        null_mut(),
        r.left + width * [0, 3, 1, 0, 2, 4][index] / 6 + 6,
        r.top + 6,
        width * [3, 3, 4, 2, 2, 2][index] / 6 - 12,
        r.bottom - r.top - 12,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    SetForegroundWindow(h);
}
