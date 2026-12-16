use crate::{paint::wide, shell::*};
use std::{ptr::*, sync::mpsc::*, time::Duration};
use windows::{
    core::*,
    ApplicationModel::DataTransfer::Clipboard,
    Devices::{Bluetooth::BluetoothDevice, Enumeration::DeviceInformation, Radios::*},
    Media::Control::*,
    Win32::{
        Media::Audio::{Endpoints::*, *},
        NetworkManagement::WiFi::*,
        System::{Com::*, WinRT::*},
    },
    UI::Notifications::{Management::*, NotificationKinds},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::*, Memory::*, SystemInformation::*, Threading::*},
};

#[derive(Default, Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub app: String,
    pub playing: bool,
    pub pos: i64,
    pub len: i64,
}
type Player = GlobalSystemMediaTransportControlsSession;
fn player() -> Result<Player> {
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()?;
    let items = mgr.GetSessions()?;
    let mut best = None;
    for i in 0..items.Size()? {
        let s = items.GetAt(i)?;
        if music(&s.SourceAppUserModelId()?.to_string()) {
            if s.GetPlaybackInfo()?.PlaybackStatus()?
                == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
            {
                return Ok(s);
            }
            best = Some(s)
        }
    }
    best.map(Ok).unwrap_or_else(|| mgr.GetCurrentSession())
}
pub fn music(name: &str) -> bool {
    let s = name.to_lowercase();
    s.contains("spotify") || s.contains("spotifast")
}
fn cover() -> Result<Vec<u8>> {
    let stream = player()?
        .TryGetMediaPropertiesAsync()?
        .get()?
        .Thumbnail()?
        .OpenReadAsync()?
        .get()?;
    let n = stream.Size()?;
    if n == 0 || n > 6000000 {
        return Ok(vec![]);
    }
    let read =
        windows::Storage::Streams::DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let mut data = vec![0; read.LoadAsync(n as u32)?.get()? as usize];
    read.ReadBytes(&mut data)?;
    Ok(data)
}
pub fn now() -> Result<Song> {
    let p = player()?;
    let props = p.TryGetMediaPropertiesAsync()?.get()?;
    let t = p.GetTimelineProperties()?;
    Ok(Song {
        title: props.Title()?.to_string(),
        artist: props.Artist()?.to_string(),
        app: p.SourceAppUserModelId()?.to_string(),
        playing: p.GetPlaybackInfo()?.PlaybackStatus()?
            == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing,
        pos: t.Position()?.Duration / 10000000,
        len: t.EndTime()?.Duration / 10000000,
    })
}
fn transport(op: &str, value: i32) -> Result<bool> {
    let p = player()?;
    match op {
        "prev" => p.TrySkipPreviousAsync()?,
        "next" => p.TrySkipNextAsync()?,
        "seek" => p.TryChangePlaybackPositionAsync(
            p.GetTimelineProperties()?.EndTime()?.Duration / 100 * value as i64,
        )?,
        _ => p.TryTogglePlayPauseAsync()?,
    }
    .get()
    .and_then(|ok| {
        if ok {
            Ok(true)
        } else {
            Err(windows::Win32::Foundation::E_FAIL.into())
        }
    })
}
unsafe fn output() -> Result<IMMDevice> {
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    devices.GetDefaultAudioEndpoint(eRender, eMultimedia)
}
pub unsafe fn master(change: Option<i32>) -> Result<(i32, bool)> {
    let ep: IAudioEndpointVolume = output()?.Activate(CLSCTX_ALL, None)?;
    if let Some(v) = change {
        if v < 0 {
            ep.SetMute(!ep.GetMute()?.as_bool(), null())?
        } else {
            ep.SetMasterVolumeLevelScalar(v.clamp(0, 100) as f32 / 100., null())?;
            if v > 0 && ep.GetMute()?.as_bool() {
                ep.SetMute(false, null())?
            }
        }
    }
    Ok((
        (ep.GetMasterVolumeLevelScalar()? * 100.).round() as i32,
        ep.GetMute()?.as_bool(),
    ))
}
pub unsafe fn mixer(target: &str, change: Option<i32>) -> Result<Vec<(String, i32)>> {
    let mut rows = std::collections::BTreeMap::new();
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    for j in 0..outputs.GetCount()? {
        let Ok(mgr) = outputs
            .Item(j)?
            .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
        else {
            continue;
        };
        let sessions = mgr.GetSessionEnumerator()?;
        for i in 0..sessions.GetCount()? {
            let Ok(item) = sessions.GetSession(i) else {
                continue;
            };
            let control: IAudioSessionControl2 = item.cast()?;
            let Ok(pid) = control.GetProcessId() else {
                continue;
            };
            let label = stem(&process(pid));
            if label.is_empty() || control.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let vol: ISimpleAudioVolume = item.cast()?;
            if let Some(v) = change {
                if label == target || (target == "@music" && music(&label)) {
                    if v < 0 {
                        vol.SetMute(!vol.GetMute()?.as_bool(), null())?
                    } else {
                        vol.SetMasterVolume(v.clamp(0, 100) as f32 / 100., null())?;
                        if v > 0 {
                            vol.SetMute(false, null())?
                        }
                    }
                }
            }
            let level = (vol.GetMasterVolume()? * 100.).round() as i32;
            if control.GetState()? == AudioSessionStateActive {
                rows.insert(label, level);
            } else {
                rows.entry(label).or_insert(level);
            }
        }
    }
    Ok(rows.into_iter().collect())
}
pub fn clipboard() -> Result<Vec<(String, String)>> {
    let items = Clipboard::GetHistoryItemsAsync()?.get()?.Items()?;
    let mut result = vec![];
    for i in 0..items.Size()?.min(80) {
        let v = items.GetAt(i)?;
        if let Ok(t) = v.Content()?.GetTextAsync().and_then(|op| op.get()) {
            result.push((
                v.Id()?.to_string(),
                t.to_string().chars().take(240).collect(),
            ))
        }
    }
    Ok(result)
}
pub fn paste(id: &str, delete: bool) -> Result<()> {
    let items = Clipboard::GetHistoryItemsAsync()?.get()?.Items()?;
    for i in 0..items.Size()? {
        let v = items.GetAt(i)?;
        if v.Id()? == id {
            if delete {
                Clipboard::DeleteItemFromHistory(&v)?;
            } else {
                Clipboard::SetHistoryItemAsContent(&v)?;
            }
            break;
        }
    }
    Ok(())
}
#[derive(Default)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub app_id: String,
    pub title: String,
    pub body: String,
    pub time: String,
}
fn read_note(n: windows::UI::Notifications::UserNotification) -> Result<(i64, Note)> {
    let stamp = n.CreationTime()?.UniversalTime;
    let seconds = stamp / 10_000_000 - 11_644_473_600;
    let time = chrono::DateTime::from_timestamp(seconds, 0)
        .map(|utc| {
            let local = utc.with_timezone(&chrono::Local);
            let same = local.date_naive() == chrono::Local::now().date_naive();
            local
                .format(if same { "%H:%M" } else { "%d/%m %H:%M" })
                .to_string()
        })
        .unwrap_or_default();
    let info = n.AppInfo()?;
    let app = info.DisplayInfo()?.DisplayName()?.to_string();
    let app_id = info.AppUserModelId().unwrap_or_default().to_string();
    let mut lines = Vec::new();
    if let Ok(b) = n.Notification()?.Visual()?.Bindings()?.GetAt(0) {
        let texts = b.GetTextElements()?;
        for j in 0..texts.Size()?.min(16) {
            let text = texts
                .GetAt(j)?
                .Text()?
                .to_string()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !text.is_empty() {
                lines.push(text)
            }
        }
    }
    let title = lines.first().cloned().unwrap_or_else(|| app.clone());
    let body = lines.into_iter().skip(1).collect::<Vec<_>>().join(" ");
    Ok((
        stamp,
        Note {
            id: n.Id()?,
            app,
            app_id,
            title,
            body,
            time,
        },
    ))
}
fn note_logo(id: u32) -> Result<Vec<u8>> {
    let source = UserNotificationListener::Current()?
        .GetNotification(id)?
        .AppInfo()?
        .DisplayInfo()?
        .GetLogo(windows::Foundation::Size {
            Width: 40.,
            Height: 40.,
        })?;
    let stream = source.OpenReadAsync()?.get()?;
    let size = stream.Size()?;
    if !(1..=1_000_000).contains(&size) {
        return Ok(Vec::new());
    }
    let reader =
        windows::Storage::Streams::DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
    let mut bytes = vec![0; reader.LoadAsync(size as u32)?.get()? as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}
impl Note {
    pub fn logo_key(&self) -> &str {
        if self.app_id.is_empty() {
            &self.app
        } else {
            &self.app_id
        }
    }
}
fn notes() -> Result<Vec<Note>> {
    let l = UserNotificationListener::Current()?;
    if l.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed {
        return Err(windows::Win32::Foundation::E_ACCESSDENIED.into());
    }
    let items = l.GetNotificationsAsync(NotificationKinds::Toast)?.get()?;
    let mut out: Vec<_> = (0..items.Size()?)
        .filter_map(|i| items.GetAt(i).and_then(read_note).ok())
        .collect();
    out.sort_by_key(|(stamp, _)| std::cmp::Reverse(*stamp));
    Ok(out.into_iter().map(|(_, n)| n).collect())
}
pub fn radios(toggle: Option<RadioKind>) -> Result<[Option<bool>; 2]> {
    let mut v = [None, None];
    let list = Radio::GetRadiosAsync()?.get()?;
    let mut matching = Vec::new();
    for i in 0..list.Size()? {
        let r = list.GetAt(i)?;
        let k = r.Kind()?;
        let n = if k == RadioKind::WiFi {
            0
        } else if k == RadioKind::Bluetooth {
            1
        } else {
            continue;
        };
        let on = r.State()? == RadioState::On;
        v[n] = Some(v[n].unwrap_or(false) || on);
        matching.push((r, k));
    }
    if let Some(kind) = toggle {
        let n = if kind == RadioKind::WiFi { 0 } else { 1 };
        if v[n].is_none() {
            return Err(windows::Win32::Foundation::E_FAIL.into());
        }
        let desired = if v[n].unwrap_or(false) {
            RadioState::Off
        } else {
            RadioState::On
        };
        for (radio, k) in &matching {
            if *k == kind
                && radio.State()? != desired
                && radio.SetStateAsync(desired)?.get()? != RadioAccessStatus::Allowed
            {
                return Err(windows::Win32::Foundation::E_ACCESSDENIED.into());
            }
        }
        v[n] = Some(desired == RadioState::On);
    }
    Ok(v)
}
pub fn bluetooth() -> Result<Vec<String>> {
    let list =
        DeviceInformation::FindAllAsyncAqsFilter(&BluetoothDevice::GetDeviceSelector()?)?.get()?;
    let mut ids = Vec::new();
    if let Ok(connected) = BluetoothDevice::GetDeviceSelectorFromConnectionStatus(
        windows::Devices::Bluetooth::BluetoothConnectionStatus::Connected,
    )
    .and_then(|q| DeviceInformation::FindAllAsyncAqsFilter(&q))
    .and_then(|op| op.get())
    {
        for i in 0..connected.Size()? {
            ids.push(connected.GetAt(i)?.Id()?);
        }
    }
    (0..list.Size()?)
        .map(|i| {
            let d = list.GetAt(i)?;
            Ok(format!(
                "{}\t{}",
                d.Name()?.to_string().replace('\t', " "),
                if ids.contains(&d.Id()?) {
                    "Connected"
                } else {
                    "Paired"
                }
            ))
        })
        .collect()
}
pub unsafe fn wifi() -> Vec<String> {
    let mut out = vec![];
    let mut ver = 0;
    let mut client = windows::Win32::Foundation::HANDLE::default();
    if WlanOpenHandle(2, None, &mut ver, &mut client) != 0 {
        return out;
    }
    let mut ptr = null_mut();
    if WlanEnumInterfaces(client, None, &mut ptr) == 0 {
        for iface in std::slice::from_raw_parts(
            (*ptr).InterfaceInfo.as_ptr(),
            (*ptr).dwNumberOfItems as usize,
        ) {
            let mut items = null_mut();
            if WlanGetAvailableNetworkList(client, &iface.InterfaceGuid, 0, None, &mut items) == 0 {
                for item in std::slice::from_raw_parts(
                    (*items).Network.as_ptr(),
                    (*items).dwNumberOfItems as usize,
                ) {
                    let ssid = item.dot11Ssid;
                    let n = ssid.uSSIDLength.min(32) as usize;
                    if n > 0 {
                        out.push(format!(
                            "{}\t{}\t{}",
                            String::from_utf8_lossy(&ssid.ucSSID[..n]).replace('\t', " "),
                            if item.dwFlags & 1 != 0 {
                                "Connected"
                            } else if item.bSecurityEnabled.as_bool() {
                                "Secured"
                            } else {
                                "Open"
                            },
                            item.wlanSignalQuality
                        ))
                    }
                }
                WlanFreeMemory(items.cast());
            }
        }
        WlanFreeMemory(ptr.cast());
    }
    let _ = WlanCloseHandle(client, None);
    out.sort();
    out.dedup();
    out
}
#[repr(C)]
struct Monitor {
    h: HANDLE,
    _name: [u16; 128],
}
#[link(name = "dxva2")]
extern "system" {
    fn GetNumberOfPhysicalMonitorsFromHMONITOR(h: HANDLE, count: *mut u32) -> i32;
    fn GetPhysicalMonitorsFromHMONITOR(h: HANDLE, count: u32, m: *mut Monitor) -> i32;
    fn GetMonitorBrightness(h: HANDLE, min: *mut u32, v: *mut u32, max: *mut u32) -> i32;
    fn SetMonitorBrightness(h: HANDLE, v: u32) -> i32;
    fn DestroyPhysicalMonitors(count: u32, m: *mut Monitor) -> i32;
}
unsafe fn light(change: Option<i32>) -> Option<i32> {
    let h = windows_sys::Win32::Graphics::Gdi::MonitorFromPoint(POINT { x: 0, y: 0 }, 1);
    let mut count = 0;
    if GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut count) == 0 || count != 1 {
        return None;
    }
    let mut m: Monitor = std::mem::zeroed();
    if GetPhysicalMonitorsFromHMONITOR(h, 1, &mut m) == 0 {
        return None;
    }
    let (mut lo, mut cur, mut hi) = (0, 0, 0);
    let mut result = None;
    if GetMonitorBrightness(m.h, &mut lo, &mut cur, &mut hi) != 0 && hi > lo {
        result = if let Some(v) = change {
            let x = v.clamp(0, 100);
            (SetMonitorBrightness(m.h, lo + (hi - lo) * x as u32 / 100) != 0).then_some(x)
        } else {
            Some(((cur.saturating_sub(lo)) * 100 / (hi - lo)) as i32)
        };
    }
    DestroyPhysicalMonitors(1, &mut m);
    result
}
unsafe fn temperature() -> Option<i32> {
    let h = OpenFileMappingW(FILE_MAP_READ, 0, wide("CoreTempMappingObjectEx").as_ptr());
    if h.is_null() {
        return None;
    }
    let view = MapViewOfFile(h, FILE_MAP_READ, 0, 0, 2685);
    let b = view.Value.cast::<u8>();
    let mut t = 0f32;
    if !b.is_null() {
        let n = b.add(1536).cast::<u32>().read_unaligned().min(256);
        for i in 0..n {
            let mut v = b.add(1544 + 4 * i as usize).cast::<f32>().read_unaligned();
            if *b.add(2684) != 0 {
                v = (v - 32.) / 1.8
            }
            if v < 125. {
                t = t.max(v)
            }
        }
        UnmapViewOfFile(view);
    }
    CloseHandle(h);
    (t > 0.).then_some(t.round() as i32)
}
struct Gpu {
    module: HMODULE,
    device: *mut std::ffi::c_void,
}
impl Gpu {
    unsafe fn init() -> Option<Self> {
        let m = LoadLibraryExW(
            wide("nvml.dll").as_ptr(),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if m.is_null() {
            return None;
        }
        let device = (|| {
            let init: unsafe extern "C" fn() -> i32 =
                std::mem::transmute(GetProcAddress(m, c"nvmlInit_v2".as_ptr().cast())?);
            let shutdown: unsafe extern "C" fn() -> i32 =
                std::mem::transmute(GetProcAddress(m, c"nvmlShutdown".as_ptr().cast())?);
            let get: unsafe extern "C" fn(u32, *mut HANDLE) -> i32 = std::mem::transmute(
                GetProcAddress(m, c"nvmlDeviceGetHandleByIndex_v2".as_ptr().cast())?,
            );
            if init() != 0 {
                return None;
            }
            let mut d = null_mut();
            if get(0, &mut d) != 0 || d.is_null() {
                shutdown();
                return None;
            }
            Some(d)
        })();
        if let Some(device) = device {
            Some(Self { module: m, device })
        } else {
            FreeLibrary(m);
            None
        }
    }
    unsafe fn poll(&self) -> Option<(u32, u32)> {
        let load: unsafe extern "C" fn(HANDLE, *mut u64) -> i32 =
            std::mem::transmute(GetProcAddress(
                self.module,
                c"nvmlDeviceGetUtilizationRates".as_ptr().cast(),
            )?);
        let heat: unsafe extern "C" fn(HANDLE, u32, *mut u32) -> i32 = std::mem::transmute(
            GetProcAddress(self.module, c"nvmlDeviceGetTemperature".as_ptr().cast())?,
        );
        let mut usage = 0;
        let mut t = 0;
        if load(self.device, &mut usage) == 0 && heat(self.device, 0, &mut t) == 0 {
            Some((usage as u32, t))
        } else {
            None
        }
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            if let Some(p) = GetProcAddress(self.module, c"nvmlShutdown".as_ptr().cast()) {
                let f: unsafe extern "C" fn() -> i32 = std::mem::transmute(p);
                f();
            }
            FreeLibrary(self.module);
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wired {
    pub name: String,
    pub mbps: u64,
    pub connected: bool,
}
pub fn ethernet() -> Option<Wired> {
    use windows_sys::Win32::NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp};
    // Prefer the adapter Windows is actually using. In particular, do not
    // show an idle VM switch or VPN tunnel as an active network cable.
    let route =
        windows::Networking::Connectivity::NetworkInformation::GetInternetConnectionProfile()
            .and_then(|p| p.NetworkAdapter())
            .and_then(|a| a.NetworkAdapterId())
            .ok();
    let primary = |a: &MIB_IF_ROW2| {
        let id = &a.InterfaceGuid;
        route.is_some_and(|g| {
            (g.data1, g.data2, g.data3, g.data4) == (id.data1, id.data2, id.data3, id.data4)
        })
    };
    unsafe {
        let mut table = null_mut();
        if GetIfTable2(&mut table) != 0 || table.is_null() {
            return None;
        }
        let rows =
            std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
        let result = rows
            .iter()
            .filter(|a| {
                a.Type == IF_TYPE_ETHERNET_CSMACD
                    && (a.InterfaceAndOperStatusFlags._bitfield & 1 != 0 || primary(a))
            })
            .max_by_key(|a| (a.OperStatus == IfOperStatusUp, primary(a)))
            .map(|a| {
                let len = a
                    .Alias
                    .iter()
                    .position(|&x| x == 0)
                    .unwrap_or(a.Alias.len());
                let connected = a.OperStatus == IfOperStatusUp;
                let rate = a.ReceiveLinkSpeed;
                Wired {
                    name: String::from_utf16_lossy(&a.Alias[..len]),
                    connected,
                    mbps: if connected && rate != u64::MAX {
                        rate / 1_000_000
                    } else {
                        0
                    },
                }
            });
        FreeMibTable(table.cast());
        result
    }
}
#[derive(Default, Clone)]
pub struct Reading {
    pub wired: Option<Wired>,
    pub cpu: i32,
    pub ram: i32,
    pub temp: Option<i32>,
    pub gpu: Option<(u32, u32)>,
    pub volume: i32,
    pub muted: bool,
    pub song: Song,
    pub mixer: Vec<(String, i32)>,
    pub peak: i32,
}
unsafe fn sample(prev: &mut (usize, usize), gpu: &Option<Gpu>) -> Reading {
    let mut mem: MEMORYSTATUSEX = std::mem::zeroed();
    mem.dwLength = std::mem::size_of_val(&mem) as _;
    GlobalMemoryStatusEx(&mut mem);
    let (mut i, mut k, mut u) = (0u64, 0u64, 0u64);
    GetSystemTimes(
        (&mut i as *mut u64).cast(),
        (&mut k as *mut u64).cast(),
        (&mut u as *mut u64).cast(),
    );
    let total = (u + k) as usize;
    let cpu = 100usize.saturating_sub(
        (i as usize).saturating_sub(prev.0) * 100 / total.saturating_sub(prev.1).max(1),
    );
    *prev = (i as usize, total);
    let (volume, muted) = master(None).unwrap_or_default();
    let peak = output()
        .and_then(|o| {
            o.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)?
                .GetPeakValue()
        })
        .unwrap_or_default();
    Reading {
        wired: ethernet(),
        cpu: cpu as i32,
        ram: mem.dwMemoryLoad as _,
        temp: temperature(),
        gpu: gpu.as_ref().and_then(|v| v.poll()),
        volume,
        muted,
        song: now().unwrap_or_default(),
        mixer: mixer("", None).unwrap_or_default(),
        peak: (peak * 100.) as i32,
    }
}
pub enum Msg {
    Gain(Option<i32>),
    Alert(String, String),
    Wave(i32),
    Cover(Vec<u8>),
    Stats(Reading),
    Apps(Vec<App>),
    Overflow(Vec<(String, Vec<u8>)>),
    Radios([Option<bool>; 2]),
    Light(i32),
    Rows(String, Vec<(String, String)>),
    Notes(Option<Vec<Note>>),
    NoteLogo(u32, Vec<u8>),
    Error(String),
    Weather(String, String),
    Cities(String, Vec<(String, String)>),
}
pub fn work() -> (Sender<(String, i32)>, Receiver<Msg>) {
    let (tx, rx) = channel::<(String, i32)>();
    let (a, b) = channel();
    let send = a.clone();
    // Keep network and player commands off the device/statistics thread.
    let (weather_tx, weather_rx) = channel::<String>();
    let weather_send = a.clone();
    std::thread::spawn(move || {
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        while let Ok(first) = weather_rx.recv() {
            let mut city = None;
            let mut forecast = None;
            for op in std::iter::once(first).chain(weather_rx.try_iter()) {
                if op.starts_with("cities:") {
                    city = Some(op);
                } else if op.starts_with("forecast:") {
                    forecast = Some(op);
                }
            }
            if let Some(op) = city {
                if let Some((lang, query)) = op[7..].split_once(':') {
                    let lang = match lang {
                        "1" => "pl",
                        "2" => "fr",
                        _ => "en",
                    };
                    let _ = weather_send.send(Msg::Cities(
                        query.to_string(),
                        crate::desktop::cities(query, lang),
                    ));
                }
            }
            if let Some(op) = forecast {
                let place = &op[9..];
                let value = crate::desktop::forecast(place).unwrap_or_default();
                let _ = weather_send.send(Msg::Weather(place.to_string(), value));
            }
        }
    });
    let (spot_tx, spot_rx) = channel::<i32>();
    let spot_send = a.clone();
    std::thread::spawn(move || {
        let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        while let Ok(first) = spot_rx.recv() {
            let value = latest_spot_command(std::iter::once(first).chain(spot_rx.try_iter()));
            let _ = spot_send.send(Msg::Gain(spot_gain(value)));
        }
    });
    std::thread::spawn(move || unsafe {
        let _ = RoInitialize(RO_INIT_MULTITHREADED);
        let _ = send.send(Msg::Apps(catalog()));
        let gpu = Gpu::init();
        let mut prev = (0, 0);
        let mut events = Events::default();
        let mut flags = 0;
        let mut meter: Option<IAudioMeterInformation> = None;
        let mut track = String::new();
        let mut next = std::time::Instant::now();
        loop {
            if std::time::Instant::now() >= next {
                let reading = sample(&mut prev, &gpu);
                if track != reading.song.title {
                    track = reading.song.title.clone();
                    let _ = send.send(Msg::Cover(cover().unwrap_or_default()));
                }
                if flags & 1 != 0 {
                    events.poll(&send, flags & 2 != 0);
                }
                meter = if flags & 4 != 0 && reading.song.playing {
                    output()
                        .and_then(|d| d.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None))
                        .ok()
                } else {
                    None
                };
                if send.send(Msg::Stats(reading)).is_err() {
                    break;
                }
                next = std::time::Instant::now() + Duration::from_secs(1);
            }
            let wait = next.saturating_duration_since(std::time::Instant::now());
            let (op, v) = match rx.recv_timeout(if meter.is_some() {
                wait.min(Duration::from_millis(40))
            } else {
                wait
            }) {
                Ok(x) => x,
                Err(RecvTimeoutError::Disconnected) => break,
                _ => {
                    if let Some(ref m) = meter {
                        let _ = send.send(Msg::Wave(
                            (m.GetPeakValue().unwrap_or_default() * 100.) as i32,
                        ));
                    }
                    continue;
                }
            };
            if op == "flags" {
                flags = v;
                continue;
            }
            if op.starts_with("forecast:") || op.starts_with("cities:") {
                let request = if let Some(query) = op.strip_prefix("cities:") {
                    format!("cities:{v}:{query}")
                } else {
                    op
                };
                let _ = weather_tx.send(request);
                continue;
            }
            let res = match op.as_str() {
                "tray-list" => {
                    let _ = send.send(Msg::Overflow(crate::overflow::list()));
                    Ok(())
                }
                _ if op.starts_with("tray-icon:") => {
                    if crate::overflow::activate(v.unsigned_abs() as usize - 1, &op[10..], v < 0)
                        || tray_overflow()
                    {
                        Ok(())
                    } else {
                        Err(Error::from_win32())
                    }
                }
                "overflow" => {
                    if tray_overflow() {
                        Ok(())
                    } else {
                        Err(Error::from_win32())
                    }
                }
                "spot" => {
                    let _ = spot_tx.send(v);
                    Ok(())
                }
                "volume" => master(Some(v)).map(|_| ()),
                "prev" | "next" | "play" | "seek" => transport(&op, v).map(|_| ()),
                "refresh" => {
                    let _ = send.send(Msg::Apps(catalog()));
                    Ok(())
                }
                "light" => {
                    let _ = send.send(Msg::Light(light((v >= 0).then_some(v)).unwrap_or(-1)));
                    Ok(())
                }
                "radio" | "wifi-toggle" | "bt-toggle" => radios(match op.as_str() {
                    "wifi-toggle" => Some(RadioKind::WiFi),
                    "bt-toggle" => Some(RadioKind::Bluetooth),
                    _ => None,
                })
                .map(|r| {
                    let _ = send.send(Msg::Radios(r));
                }),
                "wifi" | "bt" => if op == "bt" { bluetooth() } else { Ok(wifi()) }.map(|l| {
                    let _ = send.send(Msg::Rows(
                        op,
                        l.into_iter().map(|s| (String::new(), s)).collect(),
                    ));
                }),
                "speakers" => speakers().map(|list| {
                    let _ = send.send(Msg::Rows(op, list));
                }),
                _ if op.starts_with("speaker:") => speaker(&op[8..]),
                "note-logo" => {
                    let _ = send.send(Msg::NoteLogo(
                        v as u32,
                        note_logo(v as u32).unwrap_or_default(),
                    ));
                    Ok(())
                }
                "notes" => {
                    let _ = send.send(Msg::Notes(notes().ok()));
                    Ok(())
                }
                _ if op.starts_with("dismiss:") => {
                    UserNotificationListener::Current().and_then(|l| {
                        for id in op[8..].split(',').filter_map(|s| s.parse::<u32>().ok()) {
                            l.RemoveNotification(id)?;
                        }
                        Ok(())
                    })
                }
                _ if op.starts_with("mix:") => mixer(&op[4..], Some(v)).map(|_| ()),
                _ => Ok(()),
            };
            if res.is_err() {
                let _ = send.send(Msg::Error("Unavailable on this device".into()));
            }
        }
    });
    (tx, b)
}
fn latest_spot_command(commands: impl IntoIterator<Item = i32>) -> i32 {
    // A refresh must not cancel a pending slider write.
    commands
        .into_iter()
        .fold(-1, |last, next| if next >= 0 { next } else { last })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sources() {
        assert!(music("SpotifyAB.SpotifyMusic"));
        assert!(music("Spotifast.exe"));
        assert!(!music("firefox"));
    }
    #[test]
    fn spot_commands_keep_the_latest_write() {
        assert_eq!(latest_spot_command([-1, 25, 50, -1]), 50);
        assert_eq!(latest_spot_command([-1, -1]), -1);
        assert_eq!(latest_spot_command([0, -1]), 0);
    }
    #[test]
    fn spot_gain_parser_rejects_bad_values() {
        assert_eq!(parse_spot_gain(b"a\tb\tc\td\te\tf\t67\n"), Some(67));
        assert_eq!(parse_spot_gain(b"a\tb\tc\td\te\tf\t101"), None);
        assert_eq!(parse_spot_gain(b"bad"), None);
    }
}
pub unsafe fn speakers() -> Result<Vec<(String, String)>> {
    use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let all = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    let mut list = vec![];
    for i in 0..all.GetCount()? {
        let d = all.Item(i)?;
        let name = d.OpenPropertyStore(STGM_READ)?.GetValue(&PROPERTYKEY {
            fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
            pid: 14,
        })?;
        let p = d.GetId()?;
        let id = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0.cast()));
        list.push((id, name.to_string()));
    }
    Ok(list)
}
pub unsafe fn speaker(id: &str) -> Result<()> {
    // IPolicyConfig::SetDefaultEndpoint for multimedia and console roles.
    let obj: IUnknown = CoCreateInstance(
        &GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9),
        None,
        CLSCTX_ALL,
    )?;
    let mut raw = null_mut();
    obj.query(
        &GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8),
        &mut raw,
    )
    .ok()?;
    let service = IUnknown::from_raw(raw);
    let table = *(service.as_raw() as *const *const usize);
    let set: unsafe extern "system" fn(*mut std::ffi::c_void, *const u16, i32) -> HRESULT =
        std::mem::transmute(*table.add(13));
    for role in [1, 0] {
        set(service.as_raw(), wide(id).as_ptr(), role).ok()?
    }
    Ok(())
}
pub fn lyric_file(song: &Song) -> Vec<(u64, String)> {
    let key = format!("{} - {}", song.artist, song.title)
        .replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_");
    let path = crate::config::old()
        .join("Lyrics")
        .join(format!("{key}.lrc"));
    if song.title.is_empty() || !path.metadata().is_ok_and(|v| v.len() <= 524288) {
        return vec![];
    }
    let mut result = vec![];
    for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
        let Some((times, text)) = line.rsplit_once(']') else {
            continue;
        };
        for stamp in times.split('[') {
            if let Some((minutes, seconds)) = stamp.trim_end_matches(']').split_once(':') {
                if let (Ok(m), Ok(s)) = (minutes.parse::<u32>(), seconds.parse::<f64>()) {
                    if m < 1000 && s.is_finite() && (0.0..60.).contains(&s) {
                        result.push((
                            m as u64 * 60000 + (s * 1000.) as u64,
                            text.trim().to_owned(),
                        ))
                    }
                }
            }
        }
    }
    result.sort_by_key(|item| item.0);
    result
}

// Event state never leaves process memory. System notifications only contribute the app name.
#[derive(Default)]
struct Events {
    toast: Option<u32>,
    mic: Option<bool>,
    output: Option<String>,
    network: Option<(bool, String)>,
    devices: Option<Vec<String>>,
    downloads: Option<Vec<std::path::PathBuf>>,
    ticks: u32,
}
impl Events {
    fn poll(&mut self, send: &Sender<Msg>, enabled: bool) {
        let post = |label: &str, detail: String| {
            let _ = send.send(Msg::Alert(label.to_string(), detail));
        };
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 2 == 1 {
            if let Ok(listener) = UserNotificationListener::Current() {
                if listener
                    .GetAccessStatus()
                    .is_ok_and(|v| v == UserNotificationListenerAccessStatus::Allowed)
                {
                    if let Ok(v) = listener
                        .GetNotificationsAsync(NotificationKinds::Toast)
                        .and_then(|op| op.get())
                    {
                        let mut high = self.toast.unwrap_or_default();
                        let mut app = String::new();
                        for i in 0..v.Size().unwrap_or_default() {
                            if let Ok(item) = v.GetAt(i) {
                                let id = item.Id().unwrap_or_default();
                                if id > high {
                                    high = id;
                                    app = item
                                        .AppInfo()
                                        .and_then(|a| a.DisplayInfo()?.DisplayName())
                                        .unwrap_or_default()
                                        .to_string();
                                }
                            }
                        }
                        if self.toast.is_some() && !app.is_empty() {
                            post("New notification", app)
                        }
                        self.toast = Some(high);
                    }
                }
            }
        }
        if !enabled {
            return;
        }
        unsafe {
            if let Ok(id) = output().and_then(|o| o.GetId()) {
                let value = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0.cast()));
                if self
                    .output
                    .replace(value.clone())
                    .is_some_and(|s| s != value)
                {
                    let label = speakers()
                        .unwrap_or_default()
                        .into_iter()
                        .find(|x| x.0 == value)
                        .map(|x| x.1)
                        .unwrap_or_default();
                    post("Audio output", label)
                }
            }
            if let Ok(devices) =
                CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
            {
                if let Ok(m) = devices
                    .GetDefaultAudioEndpoint(eCapture, eMultimedia)
                    .and_then(|d| {
                        d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?
                            .GetMute()
                    })
                {
                    let v = m.as_bool();
                    if self.mic.replace(v).is_some_and(|x| v != x) {
                        post(
                            if v {
                                "Microphone muted"
                            } else {
                                "Microphone on"
                            },
                            String::new(),
                        )
                    }
                }
            }
        }
        if self.ticks % 4 == 1 {
            let Some(home) = std::env::var_os("USERPROFILE") else {
                return;
            };
            let folder = std::path::PathBuf::from(home).join("Downloads");
            if let Ok(files) = folder.read_dir() {
                let partial = files
                    .flatten()
                    .map(|x| x.path())
                    .filter(|p| {
                        matches!(
                            p.extension().and_then(|s| s.to_str()),
                            Some("crdownload" | "part" | "download" | "opdownload")
                        )
                    })
                    .collect::<Vec<_>>();
                if let Some(old) = self.downloads.take() {
                    for p in old {
                        if !partial.contains(&p) {
                            let done = p.with_extension("");
                            if done.is_file() {
                                post(
                                    "Download complete",
                                    done.file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string(),
                                );
                            }
                        }
                    }
                }
                self.downloads = Some(partial);
            }
        }
        if self.ticks % 12 == 1 {
            use windows::Networking::Connectivity::NetworkInformation;
            if let Ok(profile) = NetworkInformation::GetInternetConnectionProfile() {
                let cable = profile
                    .NetworkAdapter()
                    .and_then(|n| n.IanaInterfaceType())
                    .ok()
                    == Some(
                        windows_sys::Win32::NetworkManagement::IpHelper::IF_TYPE_ETHERNET_CSMACD,
                    );
                let name = if profile.IsWlanConnectionProfile().unwrap_or(false) {
                    profile.ProfileName().unwrap_or_default().to_string()
                } else {
                    String::new()
                };
                if let Some((was_wired, old_name)) = self.network.replace((cable, name.clone())) {
                    if cable && !was_wired {
                        post("Ethernet", String::new());
                    } else if !name.is_empty() && old_name != name {
                        post("Wi-Fi", name);
                    } else if !cable && name.is_empty() && !old_name.is_empty() {
                        post("Wi-Fi disconnected", String::new());
                    }
                }
            }
            if let Ok(selector) = BluetoothDevice::GetDeviceSelectorFromConnectionStatus(
                windows::Devices::Bluetooth::BluetoothConnectionStatus::Connected,
            ) {
                if let Ok(list) =
                    DeviceInformation::FindAllAsyncAqsFilter(&selector).and_then(|op| op.get())
                {
                    let current = (0..list.Size().unwrap_or_default())
                        .filter_map(|i| list.GetAt(i).ok()?.Name().ok().map(|s| s.to_string()))
                        .collect::<Vec<_>>();
                    if let Some(old) = &self.devices {
                        for name in old {
                            if !current.contains(name) {
                                post("Disconnected", name.clone())
                            }
                        }
                        for name in &current {
                            if !old.contains(name) {
                                post("Connected", name.clone())
                            }
                        }
                    }
                    self.devices = Some(current);
                }
            }
        }
    }
}

fn spot_path() -> Option<std::path::PathBuf> {
    // Prefer the executable belonging to the active audio session. This also
    // supports portable installations outside the standard directory.
    unsafe {
        let sessions = (|| -> Result<Option<std::path::PathBuf>> {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let outputs = devices.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            for j in 0..outputs.GetCount()? {
                let Ok(mgr) = outputs
                    .Item(j)?
                    .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
                else {
                    continue;
                };
                let list = mgr.GetSessionEnumerator()?;
                for i in 0..list.GetCount()? {
                    let Ok(session) = list
                        .GetSession(i)
                        .and_then(|s| s.cast::<IAudioSessionControl2>())
                    else {
                        continue;
                    };
                    let Ok(pid) = session.GetProcessId() else {
                        continue;
                    };
                    let path = std::path::PathBuf::from(process(pid));
                    if stem(&path.to_string_lossy()) == "spotifast" && path.is_file() {
                        return Ok(Some(path));
                    }
                }
            }
            Ok(None)
        })();
        if let Ok(Some(path)) = sessions {
            return Some(path);
        }
        use windows_sys::Win32::System::Registry::*;
        let key = wide(r"Software\Microsoft\Windows\CurrentVersion\App Paths\spotifast.exe");
        for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            let mut buf = [0u16; 2048];
            let mut bytes = std::mem::size_of_val(&buf) as u32;
            if RegGetValueW(
                root,
                key.as_ptr(),
                null(),
                RRF_RT_REG_SZ,
                null_mut(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
            ) == 0
            {
                let end = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
                let path = std::path::PathBuf::from(String::from_utf16_lossy(&buf[..end]));
                if path.is_file() {
                    return Some(path);
                }
            }
        }
    }
    let standard = crate::config::local("Programs/Spotifast/spotifast.exe");
    standard.is_file().then_some(standard)
}

fn parse_spot_gain(bytes: &[u8]) -> Option<i32> {
    String::from_utf8_lossy(bytes)
        .trim_end()
        .split('\t')
        .nth(6)?
        .parse::<i32>()
        .ok()
        .filter(|v| (0..=100).contains(v))
}

/// Spotifast's own gain is independent of the Windows endpoint and session gains.
fn spot_gain(change: i32) -> Option<i32> {
    use std::{
        io::Read,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    let path = spot_path()?;
    let mut cmd = Command::new(path);
    if change < 0 {
        cmd.args(["now-playing", "--raw"]);
    } else {
        cmd.args(["volume", &change.clamp(0, 100).to_string()]);
    }
    let mut child = cmd
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(if change < 0 {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let output = child.stdout.take().map(|stdout| {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stdout.take(65536).read_to_end(&mut bytes).map(|_| bytes);
            let _ = tx.send(result);
        });
        rx
    });
    let deadline = std::time::Instant::now() + Duration::from_millis(2500);
    loop {
        if let Some(status) = child.try_wait().ok()? {
            if !status.success() {
                return None;
            }
            break;
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    if change >= 0 {
        return Some(change);
    }
    let bytes = output?
        .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
        .ok()?
        .ok()?;
    parse_spot_gain(&bytes)
}
