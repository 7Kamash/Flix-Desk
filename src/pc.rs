//! What the control center and Notchi show of the computer and change on it:
//! the sound, the music that plays, Wi-Fi, Bluetooth, the hotspot, airplane
//! mode, do not disturb and the brightness. Everything goes through Windows'
//! own interfaces; nothing here needs an administrator.
use crate::near::{self, Ask};
use crate::process::wide;
use serde_json::{json, Map, Value};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use windows::core::{implement, GUID, PCWSTR, PWSTR};
use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Sessions, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Playback,
};
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
use windows::Networking::NetworkOperators::{NetworkOperatorTetheringManager as Hotspot, TetheringOperationalState};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, STGM_READ};
use windows_sys::Win32::Devices::Display::{DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Power::SetSuspendState;
use windows_sys::Win32::System::Shutdown::LockWorkStation;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Parts of Windows that aren't in its headers.
#[allow(non_snake_case)]
mod raw {
    use std::ffi::c_void;
    use windows::core::{interface, IUnknown, IUnknown_Vtbl, HRESULT, PCWSTR, PWSTR};

    /// Windows' own switch for all radios at once.
    #[interface("db3afbfb-08e6-46c6-aa70-bf9a34c30ab7")]
    pub unsafe trait IRadioManager: IUnknown {
        pub unsafe fn IsRMSupported(&self, state: *mut u32) -> HRESULT;
        pub unsafe fn GetUIRadioInstances(&self, all: *mut *mut c_void) -> HRESULT;
        pub unsafe fn GetSystemRadioState(&self, on: *mut i32, other: *mut i32, reason: *mut u32) -> HRESULT;
        pub unsafe fn SetSystemRadioState(&self, on: i32) -> HRESULT;
    }

    /// What the bell in the notification center switches.
    #[interface("6bff4732-81ec-4ffb-ae67-b6c1bc29631f")]
    pub unsafe trait IQuietHours: IUnknown {
        pub unsafe fn GetProfile(&self, id: *mut PWSTR) -> HRESULT;
        pub unsafe fn SetProfile(&self, id: PCWSTR) -> HRESULT;
    }
}
use raw::{IQuietHours, IRadioManager};

enum Todo {
    /// Who looks at it now, or no more.
    Look(u8, bool),
    /// The music is followed all the time.
    Follow(bool),
    /// What is followed besides, as the numbers below.
    Watch(u8),
    /// A player said that something is new.
    Media,
    /// The sound is louder, softer or muted.
    Sound,
    Do(String, Value),
}

/// What someone wants to hear of without looking.
pub const SOUND: u8 = 1;
pub const OUTPUT: u8 = 2;
pub const NET: u8 = 4;
pub const POWER: u8 = 8;
pub const LOAD: u8 = 16;
pub const LIGHT: u8 = 32;

struct Shared {
    app: AppHandle,
    state: Mutex<Map<String, Value>>,
    /// The cover of what plays, and which one it is.
    cover: Mutex<(u32, Vec<u8>)>,
}

#[derive(Clone)]
pub struct Pc {
    shared: Arc<Shared>,
    todo: Sender<Todo>,
    near: Sender<Ask>,
}

impl Pc {
    pub fn start(app: &AppHandle) -> Self {
        let shared = Arc::new(Shared { app: app.clone(), state: Mutex::default(), cover: Mutex::default() });
        let (todo, list) = channel();
        let (own, back, all) = (shared.clone(), todo.clone(), shared.clone());
        let near = near::start(move |name, value| all.tell(name, value));
        crate::process::task("computer", move || run(own, list, back));
        Self { shared, todo, near }
    }

    pub fn state(&self) -> Value {
        Value::Object(self.shared.state.lock().unwrap().clone())
    }

    pub fn cover(&self) -> Vec<u8> {
        self.shared.cover.lock().unwrap().1.clone()
    }

    pub fn look(&self, who: u8, on: bool) {
        let _ = self.todo.send(Todo::Look(who, on));
    }

    pub fn follow(&self, on: bool) {
        let _ = self.todo.send(Todo::Follow(on));
    }

    pub fn watch(&self, what: u8) {
        let _ = self.todo.send(Todo::Watch(what));
    }

    /// Which list is on the screen, if any (src/near.rs).
    pub fn list(&self, what: Option<&str>) {
        let _ = self.near.send(Ask::Show(what.map(str::to_owned)));
    }

    pub fn act(&self, what: String, value: Value) {
        match what.as_str() {
            "list" => return self.list(value.as_str()),
            "pick" => {
                if let (Some(what), Some(id)) = (value[0].as_str(), value[1].as_str()) {
                    let _ = self.near.send(Ask::Pick(what.into(), id.into()));
                }
                return;
            }
            _ => {}
        }
        let _ = self.todo.send(Todo::Do(what, value));
    }
}

impl Shared {
    /// Tells the pages only what is different.
    fn tell(&self, name: &str, value: Value) {
        let mut state = self.state.lock().unwrap();
        if state.get(name) != Some(&value) {
            state.insert(name.into(), value.clone());
            let _ = self.app.emit("pc", json!({ name: value }));
        }
    }
}

// ================= the sound =================
fn speaker() -> windows::core::Result<IMMDevice> {
    unsafe {
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        all.GetDefaultAudioEndpoint(eRender, eMultimedia)
    }
}

fn endpoint() -> windows::core::Result<IAudioEndpointVolume> {
    unsafe { speaker()?.Activate(CLSCTX_ALL, None) }
}

#[implement(IAudioEndpointVolumeCallback)]
struct Heard(Sender<Todo>);

impl IAudioEndpointVolumeCallback_Impl for Heard_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        let _ = self.0.send(Todo::Sound);
        Ok(())
    }
}

/// Where the sound comes out, and who tells when it changes.
#[derive(Default)]
struct Output {
    id: String,
    heard: Option<(IAudioEndpointVolume, IAudioEndpointVolumeCallback)>,
}

impl Output {
    /// Looks whether it is another one now, and listens to that.
    fn follow(&mut self, shared: &Shared, todo: &Sender<Todo>) {
        let read = || -> windows::core::Result<(String, IMMDevice)> {
            let device = speaker()?;
            unsafe {
                let id = device.GetId()?;
                let text = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0 as _));
                Ok((text, device))
            }
        };
        let Ok((id, device)) = read() else {
            self.end();
            return shared.tell("output", Value::Null);
        };
        if id == self.id {
            return;
        }
        self.end();
        self.id = id;
        let listen = || -> windows::core::Result<_> {
            let volume: IAudioEndpointVolume = unsafe { device.Activate(CLSCTX_ALL, None)? };
            let ear: IAudioEndpointVolumeCallback = Heard(todo.clone()).into();
            unsafe { volume.RegisterControlChangeNotify(&ear)? };
            Ok((volume, ear))
        };
        self.heard = listen().ok();
        // Its name, and its form: headphones are 3, a headset is 5.
        let about = |group: u128, number: u32| unsafe { device.OpenPropertyStore(STGM_READ)?.GetValue(&PROPERTYKEY { fmtid: GUID::from_u128(group), pid: number }) };
        let name = about(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14).map(|v| v.to_string()).unwrap_or_default();
        let form = about(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e, 0).and_then(|v| u32::try_from(&v)).unwrap_or(0);
        // "Headset (Arctis 7)" is the Arctis 7.
        let short = name.split_once('(').map(|(_, n)| n.trim_end_matches(')').trim()).filter(|n| !n.is_empty()).unwrap_or(&name);
        shared.tell("output", json!({ "name": short, "head": form == 3 || form == 5 }));
        shared.tell("sound", sound());
    }

    fn end(&mut self) {
        if let Some((volume, ear)) = self.heard.take() {
            let _ = unsafe { volume.UnregisterControlChangeNotify(&ear) };
        }
        self.id.clear();
    }
}

fn sound() -> Value {
    let read = || -> windows::core::Result<Value> {
        let e = endpoint()?;
        unsafe { Ok(json!({ "level": (e.GetMasterVolumeLevelScalar()? * 100.0).round() as i32, "muted": e.GetMute()?.as_bool() })) }
    };
    read().unwrap_or(Value::Null)
}

fn set_sound(what: &str, value: &Value) -> windows::core::Result<()> {
    let e = endpoint()?;
    unsafe {
        match what {
            "mute" => e.SetMute(value.as_bool().unwrap_or(false), std::ptr::null()),
            _ => {
                let level = (value.as_f64().unwrap_or(0.0) / 100.0).clamp(0.0, 1.0) as f32;
                e.SetMasterVolumeLevelScalar(level, std::ptr::null())?;
                // Moving it is asking for sound.
                if level > 0.0 { e.SetMute(false, std::ptr::null()) } else { Ok(()) }
            }
        }
    }
}

// ================= the music =================
#[derive(Default)]
struct Media {
    all: Option<Sessions>,
    now: Option<Session>,
    /// What the cover belongs to.
    of: String,
}

impl Media {
    fn listen(&mut self, todo: &Sender<Todo>) {
        if self.all.is_none() {
            let Ok(all) = Sessions::RequestAsync().and_then(|a| a.join()) else { return };
            let to = todo.clone();
            let _ = all.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
                let _ = to.send(Todo::Media);
                Ok(())
            }));
            self.all = Some(all);
        }
        let now = self.all.as_ref().and_then(|a| a.GetCurrentSession().ok());
        if now == self.now {
            return;
        }
        if let Some(s) = &now {
            let (a, b, c) = (todo.clone(), todo.clone(), todo.clone());
            let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = a.send(Todo::Media);
                Ok(())
            }));
            let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                let _ = b.send(Todo::Media);
                Ok(())
            }));
            let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                let _ = c.send(Todo::Media);
                Ok(())
            }));
        }
        self.now = now;
    }

    fn read(&mut self, shared: &Shared) -> Value {
        let Some(s) = self.now.clone() else { return Value::Null };
        let mut go = || -> windows::core::Result<Value> {
            let info = s.GetPlaybackInfo()?;
            let can = info.Controls()?;
            let about = s.TryGetMediaPropertiesAsync()?.join()?;
            let time = s.GetTimelineProperties()?;
            let (title, artist, app) = (about.Title()?.to_string(), about.Artist()?.to_string(), s.SourceAppUserModelId()?.to_string());
            if title.is_empty() && artist.is_empty() {
                return Ok(Value::Null);
            }
            let of = format!("{app}|{title}|{artist}");
            let old = shared.cover.lock().unwrap().0;
            let mut cover = old;
            if of != self.of || shared.cover.lock().unwrap().1.is_empty() {
                let picture = about.Thumbnail().and_then(|t| picture(&t)).unwrap_or_default();
                if of != self.of || !picture.is_empty() {
                    cover = old + 1;
                    *shared.cover.lock().unwrap() = (cover, picture);
                }
                self.of = of;
            }
            let has = !shared.cover.lock().unwrap().1.is_empty();
            let ms = |t: windows::Foundation::TimeSpan| t.Duration / 10_000;
            // From 1601 in steps of 100 ns, to 1970 in milliseconds.
            let at = time.LastUpdatedTime()?.UniversalTime / 10_000 - 11_644_473_600_000;
            Ok(json!({
                "title": title,
                "artist": artist,
                "app": app_name(&app),
                "playing": info.PlaybackStatus()? == Playback::Playing,
                "position": ms(time.Position()?),
                "length": ms(time.EndTime()?) - ms(time.StartTime()?),
                "at": at.max(0),
                "prev": can.IsPreviousEnabled()?,
                "next": can.IsNextEnabled()?,
                "seek": can.IsPlaybackPositionEnabled()?,
                "cover": if has { cover } else { 0 },
            }))
        };
        go().unwrap_or(Value::Null)
    }

    fn act(&self, what: &str, value: &Value) {
        let Some(s) = &self.now else { return };
        let _ = match what {
            "next" => s.TrySkipNextAsync(),
            "prev" => s.TrySkipPreviousAsync(),
            "seek" => s.TryChangePlaybackPositionAsync(value.as_i64().unwrap_or(0) * 10_000),
            "pause" => s.TryPauseAsync(),
            _ => s.TryTogglePlayPauseAsync(),
        }
        .and_then(|a| a.join());
    }
}

pub fn picture(from: &IRandomAccessStreamReference) -> windows::core::Result<Vec<u8>> {
    let stream = from.OpenReadAsync()?.join()?;
    let size = stream.Size()?.min(8 << 20) as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0; reader.UnconsumedBufferLength()? as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

/// "Spotify.exe" and "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify" are Spotify.
fn app_name(id: &str) -> String {
    let id = id.rsplit(['!', '\\']).next().unwrap_or(id);
    let id = id.strip_suffix(".exe").unwrap_or(id);
    let id = id.split('.').next().unwrap_or(id);
    let mut all = id.chars();
    all.next().map(|c| c.to_uppercase().chain(all).collect()).unwrap_or_default()
}

// ================= what sends and receives =================
fn radio(kind: RadioKind) -> Option<Radio> {
    let all = Radio::GetRadiosAsync().and_then(|a| a.join()).ok()?;
    all.into_iter().find(|r| r.Kind() == Ok(kind))
}

fn radio_json(kind: RadioKind, name: impl FnOnce() -> Option<String>) -> Value {
    let Some(r) = radio(kind) else { return Value::Null };
    let on = r.State() == Ok(RadioState::On);
    json!({ "on": on, "name": if on { name() } else { None } })
}

/// The name of the network Wi-Fi is connected to.
fn network() -> Option<String> {
    let all = NetworkInformation::GetConnectionProfiles().ok()?;
    let wifi = all.into_iter().find(|p| p.IsWlanConnectionProfile() == Ok(true) && p.GetNetworkConnectivityLevel().is_ok_and(|l| l != NetworkConnectivityLevel::None))?;
    wifi.ProfileName().ok().map(|n| n.to_string())
}

/// The first Bluetooth device that is connected.
fn device() -> Option<String> {
    let of = |selector: windows::core::Result<windows::core::HSTRING>| {
        let all = DeviceInformation::FindAllAsyncAqsFilter(&selector.ok()?).and_then(|a| a.join()).ok()?;
        all.into_iter().filter_map(|d| d.Name().ok()).map(|n| n.to_string()).find(|n| !n.is_empty())
    };
    of(BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected))
        .or_else(|| of(BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)))
}

fn hotspot() -> Option<Hotspot> {
    let net = NetworkInformation::GetInternetConnectionProfile().ok()?;
    Hotspot::CreateFromConnectionProfile(&net).ok()
}

fn hotspot_json() -> Value {
    match hotspot().and_then(|h| h.TetheringOperationalState().ok()) {
        Some(state) => json!({ "on": state == TetheringOperationalState::On }),
        None => Value::Null,
    }
}

const RADIO_MANAGER: GUID = GUID::from_u128(0x581333f6_28db_41be_bc7a_ff201f12f3f6);

fn radios() -> windows::core::Result<IRadioManager> {
    unsafe { CoCreateInstance(&RADIO_MANAGER, None, CLSCTX_ALL) }
}

fn airplane() -> Value {
    let (mut on, mut other, mut reason) = (1, 0, 0);
    match radios().and_then(|r| unsafe { r.GetSystemRadioState(&mut on, &mut other, &mut reason) }.ok()) {
        Ok(()) => json!({ "on": on == 0 }),
        Err(_) => Value::Null,
    }
}

/// Whether there is a way into the internet, and through which network.
fn net() -> Value {
    let Some(p) = NetworkInformation::GetInternetConnectionProfile().ok() else { return json!({ "on": false }) };
    let on = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
    json!({ "on": on, "name": p.ProfileName().ok().filter(|_| on).map(|n| n.to_string()) })
}

/// The battery of a laptop.
fn power() -> Value {
    crate::battery::laptop_level().map_or(Value::Null, |(percent, charging)| json!({ "percent": percent, "charging": charging }))
}

/// How busy the processor was since the last look, and how full the memory is.
fn load(before: &mut (u64, u64)) -> Value {
    let whole = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    let mut memory = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..unsafe { std::mem::zeroed() } };
    let (mut idle, mut kernel, mut user) = unsafe { std::mem::zeroed() };
    unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
        GlobalMemoryStatusEx(&mut memory);
    }
    // The kernel's time counts the idle time too.
    let now = (whole(idle), whole(kernel) + whole(user));
    let (rest, all) = (now.0 - before.0, (now.1 - before.1).max(1));
    let first = std::mem::replace(before, now) == (0, 0);
    json!({ "cpu": if first { 0 } else { 100 - (rest * 100 / all).min(100) }, "ram": memory.dwMemoryLoad })
}

// ================= do not disturb =================
const QUIET_HOURS: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
const LOUD: &str = "Microsoft.QuietHoursProfile.Unrestricted";
const QUIET: &str = "Microsoft.QuietHoursProfile.PriorityOnly";

fn hours() -> windows::core::Result<IQuietHours> {
    unsafe { CoCreateInstance(&QUIET_HOURS, None, CLSCTX_LOCAL_SERVER | CLSCTX_INPROC_SERVER) }
}

/// What Windows does now; it can also be quiet by itself, for a game.
fn quiet_now() -> Option<bool> {
    #[link(name = "ntdll")]
    extern "system" {
        fn NtQueryWnfStateData(name: *const u64, kind: *const u8, scope: *const u8, stamp: *mut u32, data: *mut u32, size: *mut u32) -> i32;
    }
    // WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED
    let (name, mut stamp, mut value, mut size) = (0x0d83_063e_a3bf_1c75u64, 0, 0u32, 4);
    let result = unsafe { NtQueryWnfStateData(&name, std::ptr::null(), std::ptr::null(), &mut stamp, &mut value, &mut size) };
    (result >= 0 && size == 4).then_some(value != 0)
}

fn quiet() -> Value {
    if let Some(on) = quiet_now() {
        return json!({ "on": on });
    }
    let read = || -> windows::core::Result<bool> {
        let mut id = PWSTR::null();
        unsafe {
            hours()?.GetProfile(&mut id).ok()?;
            let now = id.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id.0 as _));
            Ok(now != LOUD)
        }
    };
    read().map_or(Value::Null, |on| json!({ "on": on }))
}

fn set_quiet(on: bool) -> windows::core::Result<()> {
    let id = wide(if on { QUIET } else { LOUD });
    unsafe { hours()?.SetProfile(PCWSTR(id.as_ptr())).ok() }
}

// ================= the brightness =================
const PANEL_SUPPORTED: u32 = 0x23_0494;
const PANEL_QUERY: u32 = 0x23_0498;
const PANEL_SET: u32 = 0x23_049c;

/// The panel of a laptop, through its driver.
struct Panel(HANDLE);

impl Panel {
    fn open() -> Option<Self> {
        let handle = unsafe { CreateFileW(wide("\\\\.\\LCD").as_ptr(), 0, 3, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
        (handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
    }

    fn levels(&self) -> Vec<u8> {
        let (mut list, mut got) = ([0u8; 256], 0);
        let ok = unsafe { DeviceIoControl(self.0, PANEL_SUPPORTED, std::ptr::null(), 0, list.as_mut_ptr().cast(), 256, &mut got, std::ptr::null_mut()) };
        if ok != 0 { list[..got as usize].to_vec() } else { Vec::new() }
    }

    fn get(&self) -> Option<i32> {
        let (mut now, mut got) = ([0u8; 3], 0);
        let ok = unsafe { DeviceIoControl(self.0, PANEL_QUERY, std::ptr::null(), 0, now.as_mut_ptr().cast(), 3, &mut got, std::ptr::null_mut()) };
        // Plugged in, or on battery.
        (ok != 0 && got == 3).then(|| if now[0] == 2 { now[2] } else { now[1] } as i32)
    }

    fn set(&self, level: i32) {
        let Some(level) = self.levels().into_iter().min_by_key(|l| (*l as i32 - level).abs()) else { return };
        let (new, mut got) = ([3u8, level, level], 0);
        unsafe { DeviceIoControl(self.0, PANEL_SET, new.as_ptr().cast(), 3, std::ptr::null_mut(), 0, &mut got, std::ptr::null_mut()) };
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// Runs `f` for every screen that understands it over its cable.
fn monitors(mut f: impl FnMut(HANDLE)) {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> i32 {
        (*(list as *mut Vec<HMONITOR>)).push(monitor);
        1
    }
    let mut list: Vec<HMONITOR> = Vec::new();
    unsafe {
        EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(add), &raw mut list as LPARAM);
        for monitor in list {
            let mut count = 0;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count) == 0 || count == 0 {
                continue;
            }
            let mut all: Vec<PHYSICAL_MONITOR> = vec![std::mem::zeroed(); count as usize];
            if GetPhysicalMonitorsFromHMONITOR(monitor, count, all.as_mut_ptr()) != 0 {
                all.iter().for_each(|m| f(m.hPhysicalMonitor));
                DestroyPhysicalMonitors(count, all.as_ptr());
            }
        }
    }
}

fn light() -> Value {
    if let Some(level) = Panel::open().and_then(|p| p.get()) {
        return json!({ "level": level });
    }
    let mut level = None;
    monitors(|m| {
        let (mut low, mut now, mut high) = (0, 0, 0);
        if level.is_none() && unsafe { GetMonitorBrightness(m, &mut low, &mut now, &mut high) } != 0 && high > low {
            level = Some((now.saturating_sub(low) * 100 / (high - low)) as i32);
        }
    });
    level.map_or(Value::Null, |level| json!({ "level": level }))
}

fn set_light(level: i32) {
    let level = level.clamp(0, 100);
    if let Some(panel) = Panel::open().filter(|p| p.get().is_some()) {
        return panel.set(level);
    }
    monitors(|m| {
        let (mut low, mut now, mut high) = (0, 0, 0);
        unsafe {
            if GetMonitorBrightness(m, &mut low, &mut now, &mut high) != 0 && high > low {
                SetMonitorBrightness(m, low + (high - low) * level as u32 / 100);
            }
        }
    });
}

/// A screen takes its time to answer: this has a thread of its own, and of
/// many wishes only the last one counts.
fn lamp(shared: Arc<Shared>) -> Sender<Option<i32>> {
    let (send, list) = channel::<Option<i32>>();
    std::thread::spawn(move || {
        while let Ok(mut wish) = list.recv() {
            while let Ok(newer) = list.try_recv() {
                wish = newer.or(wish);
            }
            match wish {
                Some(level) => {
                    set_light(level);
                    shared.tell("light", json!({ "level": level }));
                }
                None => shared.tell("light", light()),
            }
        }
    });
    send
}

// ================= Windows itself =================
/// Opens an address such as ms-settings:.
pub fn open(address: &str) {
    unsafe { ShellExecuteW(std::ptr::null_mut(), std::ptr::null(), wide(address).as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

fn shutdown(how: &str) {
    use std::os::windows::process::CommandExt;
    let tool = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()) + "\\System32\\shutdown.exe";
    // Without a window of its own.
    let _ = std::process::Command::new(tool).args([how, "/t", "0"]).creation_flags(0x0800_0000).spawn();
}

fn run(shared: Arc<Shared>, list: Receiver<Todo>, todo: Sender<Todo>) {
    unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
    let lamp = lamp(shared.clone());
    let (mut media, mut looking, mut following) = (Media::default(), 0u8, false);
    let (mut watching, mut output, mut busy, mut turn) = (0u8, Output::default(), (0, 0), 0u32);
    // Asking Windows about these takes longer.
    let mut slow = Instant::now();
    let mut watched = Instant::now();
    loop {
        let wait = if looking != 0 { Duration::from_millis(600) } else if watching != 0 { Duration::from_secs(1) } else { Duration::from_secs(3600) };
        let first = match list.recv_timeout(wait) {
            Ok(todo) => Some(todo),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let mut all: Vec<Todo> = first.into_iter().chain(list.try_iter()).collect();
        // Of many steps of a slider only the last one counts.
        let mut seen = false;
        all.reverse();
        all.retain(|t| !matches!(t, Todo::Do(what, _) if what == "sound" && std::mem::replace(&mut seen, true)));
        all.reverse();
        let (mut music, mut radios, mut heard) = (false, false, false);
        for todo in all {
            match todo {
                Todo::Look(who, on) => {
                    if on && looking == 0 {
                        (music, radios) = (true, true);
                        let _ = lamp.send(None);
                    }
                    looking = if on { looking | who } else { looking & !who };
                }
                Todo::Follow(on) => {
                    following = on;
                    music |= on;
                }
                Todo::Watch(what) => {
                    if what & (SOUND | OUTPUT) == 0 {
                        output.end();
                    }
                    (watching, turn) = (what, 0);
                }
                Todo::Media => music = true,
                // Many of them come from one turn of the wheel.
                Todo::Sound => heard = true,
                Todo::Do(what, value) => {
                    let on = value.as_bool().unwrap_or(false);
                    match what.as_str() {
                        "sound" | "mute" => drop(set_sound(&what, &value)),
                        "light" => drop(lamp.send(Some(value.as_i64().unwrap_or(50) as i32))),
                        "play" | "pause" | "next" | "prev" | "seek" => {
                            media.act(&what, &value);
                            music = true;
                        }
                        "wifi" | "bluetooth" => {
                            if let Some(r) = radio(if what == "wifi" { RadioKind::WiFi } else { RadioKind::Bluetooth }) {
                                let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).and_then(|a| a.join());
                            }
                            radios = true;
                        }
                        "hotspot" => {
                            if let Some(h) = hotspot() {
                                let _ = if on { h.StartTetheringAsync() } else { h.StopTetheringAsync() }.and_then(|a| a.join());
                            }
                            radios = true;
                        }
                        "airplane" => {
                            let _ = self::radios().and_then(|r| unsafe { r.SetSystemRadioState(!on as i32) }.ok());
                            radios = true;
                        }
                        "quiet" => {
                            let _ = set_quiet(on);
                            radios = true;
                        }
                        "lock" => drop(unsafe { LockWorkStation() }),
                        "sleep" => drop(unsafe { SetSuspendState(false, false, false) }),
                        "restart" => shutdown("/r"),
                        "shutdown" => shutdown("/s"),
                        "capture" => open("ms-screenclip:"),
                        "settings" => open("ms-settings:"),
                        "open" => {
                            // Only pages of Windows' settings.
                            if let Some(page) = value.as_str().filter(|p| p.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')) {
                                open(&format!("ms-settings:{page}"));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let looking = looking != 0;
        if looking || heard {
            shared.tell("sound", sound());
        }
        if watching != 0 && (turn == 0 || watched.elapsed() >= Duration::from_millis(900)) {
            watched = Instant::now();
            let on = |what: u8, every: u32| watching & what != 0 && turn % every == 0;
            if on(SOUND | OUTPUT, 1) {
                output.follow(&shared, &todo);
            }
            if on(LIGHT, 1) {
                // Only a laptop's own panel tells without being bothered.
                if let Some(level) = Panel::open().and_then(|p| p.get()) {
                    shared.tell("light", json!({ "level": level }));
                }
            }
            if on(LOAD, 2) {
                shared.tell("load", load(&mut busy));
            }
            if on(POWER, 2) {
                shared.tell("power", power());
            }
            if on(NET, 3) {
                shared.tell("net", net());
            }
            turn = turn.wrapping_add(1);
        }
        if (looking || following) && (music || looking && media.now.is_none()) {
            media.listen(&todo);
            let now = media.read(&shared);
            shared.tell("media", now);
        }
        if radios || looking && slow.elapsed() > Duration::from_secs(4) {
            shared.tell("wifi", radio_json(RadioKind::WiFi, network));
            shared.tell("quiet", quiet());
            shared.tell("airplane", airplane());
            shared.tell("bluetooth", radio_json(RadioKind::Bluetooth, device));
            shared.tell("hotspot", hotspot_json());
            slow = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_have_names() {
        for (id, name) in [("Spotify.exe", "Spotify"), ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"), ("C:\\a\\vlc.exe", "Vlc"), ("Brave", "Brave"), ("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "Microsoft")] {
            assert_eq!(app_name(id), name);
        }
    }

    /// By hand: only reads, and changes nothing.
    #[test]
    #[ignore]
    fn the_computer_answers() {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
        let time = |name: &str, f: &dyn Fn() -> Value| {
            let since = Instant::now();
            let v = f();
            println!("{name}: {v} ({} ms)", since.elapsed().as_millis());
        };
        time("sound", &sound);
        time("wifi", &|| radio_json(RadioKind::WiFi, || network().map(|n| format!("{} letters", n.len()))));
        time("bluetooth", &|| radio_json(RadioKind::Bluetooth, device));
        time("hotspot", &hotspot_json);
        time("airplane", &airplane);
        time("quiet", &quiet);
        time("light", &light);
        time("net", &|| json!(net()["on"]));
        time("power", &power);
        let busy = std::cell::Cell::new((0, 0));
        for _ in 0..3 {
            time("load", &|| { let mut b = busy.get(); let v = load(&mut b); busy.set(b); v });
            std::thread::sleep(Duration::from_millis(400));
        }
        let (name, form) = unsafe {
            let store = speaker().unwrap().OpenPropertyStore(STGM_READ).unwrap();
            let get = |group: u128, pid| store.GetValue(&PROPERTYKEY { fmtid: GUID::from_u128(group), pid }).unwrap();
            (get(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14).to_string(), u32::try_from(&get(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e, 0)))
        };
        println!("output: {name} {form:?}");
    }
}
