//! What the control center lets one choose from: where the sound comes out, the
//! Bluetooth devices and the Wi-Fi networks. It is only read while one of these
//! lists is on the screen.
use crate::battery::system;
use crate::process::wide;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use windows::core::{GUID, PCWSTR, PWSTR};
use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice, BluetoothMajorClass};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{eAll, eCommunications, eConsole, eMultimedia, eRender, ERole, IDeviceTopology, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE, DEVICE_STATEMASK_ALL, DEVICE_STATE_ACTIVE};
use windows::Win32::Media::KernelStreaming::{IKsControl, KSIDENTIFIER, KSPROPERTY_ONESHOT_DISCONNECT, KSPROPERTY_ONESHOT_RECONNECT, KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio};
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::NetworkManagement::WiFi::*;
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// Not in Windows' headers: what its own settings use to choose the output.
#[allow(non_snake_case, clippy::too_many_arguments)]
mod raw {
    use std::ffi::c_void;
    use windows::core::{interface, IUnknown, IUnknown_Vtbl, HRESULT, PCWSTR};

    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    pub unsafe trait IPolicyConfig: IUnknown {
        unsafe fn GetMixFormat(&self, id: PCWSTR, format: *mut *mut c_void) -> HRESULT;
        unsafe fn GetDeviceFormat(&self, id: PCWSTR, usual: i32, format: *mut *mut c_void) -> HRESULT;
        unsafe fn ResetDeviceFormat(&self, id: PCWSTR) -> HRESULT;
        unsafe fn SetDeviceFormat(&self, id: PCWSTR, a: *mut c_void, b: *mut c_void) -> HRESULT;
        unsafe fn GetProcessingPeriod(&self, id: PCWSTR, usual: i32, a: *mut i64, b: *mut i64) -> HRESULT;
        unsafe fn SetProcessingPeriod(&self, id: PCWSTR, period: *mut i64) -> HRESULT;
        unsafe fn GetShareMode(&self, id: PCWSTR, mode: *mut c_void) -> HRESULT;
        unsafe fn SetShareMode(&self, id: PCWSTR, mode: *mut c_void) -> HRESULT;
        unsafe fn GetPropertyValue(&self, id: PCWSTR, store: i32, key: *const c_void, value: *mut c_void) -> HRESULT;
        unsafe fn SetPropertyValue(&self, id: PCWSTR, store: i32, key: *const c_void, value: *mut c_void) -> HRESULT;
        pub unsafe fn SetDefaultEndpoint(&self, id: PCWSTR, role: i32) -> HRESULT;
        unsafe fn SetEndpointVisibility(&self, id: PCWSTR, on: i32) -> HRESULT;
    }
}
const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

pub enum Ask {
    /// "sound", "bluetooth" or "wifi" is on the screen, or none.
    Show(Option<String>),
    /// This one was pressed.
    Pick(String, String),
}

pub fn start(tell: impl Fn(&str, Value) + Send + 'static) -> Sender<Ask> {
    let (ask, asked) = channel();
    crate::process::task("near", move || {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
        let (mut shown, mut kinds): (Option<String>, _) = (None, HashMap::new());
        // After a press the answer is looked for more often.
        let mut soon = Instant::now();
        loop {
            let wait = match &shown {
                None => Duration::from_secs(3600),
                Some(_) if soon > Instant::now() => Duration::from_millis(700),
                Some(_) => Duration::from_millis(2500),
            };
            let first = match asked.recv_timeout(wait) {
                Ok(ask) => Some(ask),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            for ask in first.into_iter().chain(asked.try_iter()) {
                match ask {
                    Ask::Show(what) => {
                        shown = what;
                        if shown.as_deref() == Some("wifi") {
                            // What is near may have changed; they come in within some seconds.
                            if let Some(w) = Wlan::open() {
                                w.scan();
                            }
                            soon = Instant::now() + Duration::from_secs(6);
                        }
                    }
                    Ask::Pick(what, id) => {
                        match what.as_str() {
                            "sound" => drop(choose_output(&id)),
                            "bluetooth" => drop(turn_device(&id)),
                            "wifi" => {
                                let _ = Wlan::open().is_some_and(|w| w.join(&id));
                            }
                            _ => {}
                        }
                        soon = Instant::now() + Duration::from_secs(12);
                    }
                }
            }
            if let Some((name, value)) = shown.as_deref().and_then(|s| read(s, &mut kinds)) {
                tell(name, value);
            }
        }
    });
    ask
}

/// What is in a list, and the name it is told under.
fn read(what: &str, kinds: &mut HashMap<String, &'static str>) -> Option<(&'static str, Value)> {
    Some(match what {
        "sound" => ("outputs", outputs().unwrap_or_default()),
        "bluetooth" => ("devices", devices(kinds)),
        "wifi" => ("networks", networks()),
        _ => return None,
    })
}

// ================= where the sound comes out =================
fn all_sound() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn taken(text: PWSTR) -> String {
    let out = unsafe { text.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(text.0 as _)) };
    out
}

fn usual(all: &IMMDeviceEnumerator, role: ERole) -> String {
    unsafe { all.GetDefaultAudioEndpoint(eRender, role).and_then(|d| d.GetId()) }.map(taken).unwrap_or_default()
}

/// "Headset (Arctis 7)" is the Arctis 7, and a headset.
pub fn names(full: &str) -> (&str, &str) {
    match full.split_once('(').map(|(what, name)| (name.strip_suffix(')').unwrap_or(name).trim(), what.trim())) {
        Some((name, what)) if !name.is_empty() => (name, what),
        _ => (full, ""),
    }
}

fn outputs() -> windows::core::Result<Value> {
    let all = all_sound()?;
    let now = usual(&all, eMultimedia);
    let mut out = Vec::new();
    unsafe {
        let list = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..list.GetCount()? {
            let read = || -> windows::core::Result<Value> {
                let device = list.Item(i)?;
                let store = device.OpenPropertyStore(STGM_READ)?;
                let about = |group: u128, number: u32| store.GetValue(&PROPERTYKEY { fmtid: GUID::from_u128(group), pid: number });
                let full = about(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14)?.to_string();
                let form = about(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e, 0).and_then(|v| u32::try_from(&v)).unwrap_or(10);
                let id = taken(device.GetId()?);
                let (name, what) = names(&full);
                let kind = match form { 3 | 5 => "headset", 9 => "screen", _ => "speaker" };
                Ok(json!({ "id": id, "name": name, "what": what, "kind": kind, "on": id == now }))
            };
            out.extend(read().ok());
        }
    }
    // Nothing runs away under the pointer: always in the same order.
    out.sort_by_key(|v| (v["name"].as_str().unwrap_or("").to_lowercase(), v["id"].to_string()));
    Ok(Value::Array(out))
}

fn choose_output(id: &str) -> windows::core::Result<()> {
    let all = all_sound()?;
    let (now, calls) = (usual(&all, eMultimedia), usual(&all, eCommunications));
    unsafe {
        let policy: raw::IPolicyConfig = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_ALL)?;
        let id = wide(id);
        for role in [eConsole, eMultimedia] {
            policy.SetDefaultEndpoint(PCWSTR(id.as_ptr()), role.0).ok()?;
        }
        // Calls go along, unless the person has put them somewhere else.
        if calls == now {
            policy.SetDefaultEndpoint(PCWSTR(id.as_ptr()), eCommunications.0).ok()?;
        }
    }
    Ok(())
}

// ================= Bluetooth =================
/// The address at the end of "Bluetooth#Bluetooth00:11:…-aa:bb:cc:dd:ee:ff".
fn address(id: &str) -> Option<String> {
    let end: String = id.rsplit('-').next()?.chars().filter(|c| *c != ':').collect::<String>().to_lowercase();
    (end.len() == 12 && end.bytes().all(|b| b.is_ascii_hexdigit())).then_some(end)
}

/// Each with its address, its id and its name.
fn paired(selector: windows::core::Result<windows::core::HSTRING>) -> Vec<(String, windows::core::HSTRING, String)> {
    let all = selector.and_then(|s| DeviceInformation::FindAllAsyncAqsFilter(&s)).and_then(|a| a.join());
    all.into_iter().flatten().filter_map(|d| {
        let id = d.Id().ok()?;
        Some((address(&id.to_string())?, id, d.Name().ok()?.to_string()))
    }).collect()
}

fn kind(id: &windows::core::HSTRING, name: &str) -> &'static str {
    let class = || -> windows::core::Result<(BluetoothMajorClass, i32)> {
        let c = BluetoothDevice::FromIdAsync(id)?.join()?.ClassOfDevice()?;
        Ok((c.MajorClass()?, c.MinorClass()?.0))
    };
    let look = || -> windows::core::Result<(u16, u16)> {
        let a = BluetoothLEDevice::FromIdAsync(id)?.join()?.Appearance()?;
        Ok((a.Category()?, a.SubCategory()?))
    };
    let known = if id.to_string().starts_with("BluetoothLE") {
        match look() {
            Ok((1, _)) => Some("phone"),
            Ok((2, _)) => Some("screen"),
            Ok((15, 1)) => Some("keyboard"),
            Ok((15, 2)) => Some("mouse"),
            Ok((15, 3 | 4)) => Some("controller"),
            _ => None,
        }
    } else {
        match class() {
            Ok((BluetoothMajorClass::Phone, _)) => Some("phone"),
            Ok((BluetoothMajorClass::Computer, _)) => Some("screen"),
            Ok((BluetoothMajorClass::AudioVideo, _)) => Some("headset"),
            Ok((BluetoothMajorClass::Peripheral, 1 | 2)) => Some("controller"),
            Ok((BluetoothMajorClass::Peripheral, m)) if m & 16 != 0 => Some("keyboard"),
            Ok((BluetoothMajorClass::Peripheral, m)) if m & 32 != 0 => Some("mouse"),
            _ => None,
        }
    };
    known.or_else(|| system::guess(name).map(|k| k.name())).unwrap_or("other")
}

fn devices(kinds: &mut HashMap<String, &'static str>) -> Value {
    let connected = [paired(BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)), paired(BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected))].concat();
    let levels: Vec<(String, Option<u8>)> = system::bluetooth().into_iter().filter_map(|r| Some((system::address(&r.key)?, r.percent))).collect();
    let sound: Vec<String> = sound_parts().into_iter().map(|(id, _)| id).collect();
    let mut out: Vec<Value> = Vec::new();
    for (address, id, name) in [paired(BluetoothDevice::GetDeviceSelectorFromPairingState(true)), paired(BluetoothLEDevice::GetDeviceSelectorFromPairingState(true))].concat() {
        // Some have both kinds of Bluetooth, and are one device all the same.
        if name.is_empty() || out.iter().any(|d| d["id"] == address) {
            continue;
        }
        let kind = *kinds.entry(address.clone()).or_insert_with(|| kind(&id, &name));
        out.push(json!({
            "name": name, "kind": kind,
            "on": connected.iter().any(|c| c.0 == address),
            "percent": levels.iter().find(|l| l.0 == address).and_then(|l| l.1),
            // Only what plays sound can be called from here; the others come by themselves.
            "calls": sound.iter().any(|s| s.contains(&address)),
            "id": address,
        }));
    }
    out.sort_by_key(|d| (d["on"] != true, d["name"].as_str().unwrap_or("").to_lowercase()));
    Value::Array(out)
}

/// The Bluetooth end of every sound device that has one, connected or not.
fn sound_parts() -> Vec<(String, IMMDevice)> {
    let read = || -> windows::core::Result<Vec<(String, IMMDevice)>> {
        let all = all_sound()?;
        let mut out: Vec<(String, IMMDevice)> = Vec::new();
        unsafe {
            let list = all.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATEMASK_ALL))?;
            for i in 0..list.GetCount()? {
                let end = || -> windows::core::Result<(String, IMMDevice)> {
                    let id = taken(list.Item(i)?.Activate::<IDeviceTopology>(CLSCTX_ALL, None)?.GetConnector(0)?.GetDeviceIdConnectedTo()?);
                    let device = all.GetDevice(PCWSTR(wide(&id).as_ptr()))?;
                    Ok((id.to_lowercase(), device))
                };
                if let Ok((id, device)) = end() {
                    if (id.contains("bthenum") || id.contains("bthhfenum")) && out.iter().all(|o| o.0 != id) {
                        out.push((id, device));
                    }
                }
            }
        }
        Ok(out)
    };
    read().unwrap_or_default()
}

/// Calls a headset, or lets it go.
fn turn_device(address: &str) -> windows::core::Result<()> {
    let on = paired(BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)).iter().any(|d| d.0 == address);
    let what = if on { KSPROPERTY_ONESHOT_DISCONNECT } else { KSPROPERTY_ONESHOT_RECONNECT };
    let mut ask = KSIDENTIFIER::default();
    ask.Anonymous.Anonymous.Set = KSPROPSETID_BtAudio;
    ask.Anonymous.Anonymous.Id = what.0 as u32;
    ask.Anonymous.Anonymous.Flags = KSPROPERTY_TYPE_GET;
    for (_, device) in sound_parts().into_iter().filter(|(id, _)| id.contains(address)) {
        let mut size = 0;
        // Music and calls are two parts; one that refuses doesn't stop the other.
        let _ = unsafe { device.Activate::<IKsControl>(CLSCTX_ALL, None).and_then(|k| k.KsProperty(&ask, size_of_val(&ask) as u32, std::ptr::null_mut(), 0, &mut size)) };
    }
    Ok(())
}

// ================= Wi-Fi =================
struct Wlan {
    handle: HANDLE,
    card: windows_sys::core::GUID,
}

impl Drop for Wlan {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.handle, std::ptr::null()) };
    }
}

struct Network {
    /// Its name in bytes, which needn't be text.
    ssid: Vec<u8>,
    profile: [u16; 256],
    locked: bool,
    signal: u32,
    on: bool,
    kind: DOT11_BSS_TYPE,
}

impl Network {
    fn known(&self) -> bool {
        self.profile[0] != 0
    }

    fn id(&self) -> String {
        self.ssid.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl Wlan {
    fn open() -> Option<Self> {
        unsafe {
            let (mut version, mut handle) = (0, std::ptr::null_mut());
            if WlanOpenHandle(2, std::ptr::null(), &mut version, &mut handle) != 0 {
                return None;
            }
            let mut wlan = Self { handle, card: std::mem::zeroed() };
            let mut list: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
            if WlanEnumInterfaces(handle, std::ptr::null(), &mut list) != 0 {
                return None;
            }
            let cards = std::slice::from_raw_parts((*list).InterfaceInfo.as_ptr(), (*list).dwNumberOfItems as usize);
            // With two of them, the one that is connected.
            let card = cards.iter().find(|c| c.isState == wlan_interface_state_connected).or(cards.first()).map(|c| c.InterfaceGuid);
            WlanFreeMemory(list.cast());
            wlan.card = card?;
            Some(wlan)
        }
    }

    fn scan(&self) {
        unsafe { WlanScan(self.handle, &self.card, std::ptr::null(), std::ptr::null(), std::ptr::null()) };
    }

    /// None if Windows doesn't let programs see them.
    fn all(&self) -> Option<Vec<Network>> {
        let mut out: Vec<Network> = Vec::new();
        unsafe {
            let mut list: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
            if WlanGetAvailableNetworkList(self.handle, &self.card, 0, std::ptr::null(), &mut list) != 0 {
                return None;
            }
            for n in std::slice::from_raw_parts((*list).Network.as_ptr(), (*list).dwNumberOfItems as usize) {
                let ssid = n.dot11Ssid.ucSSID[..(n.dot11Ssid.uSSIDLength as usize).min(32)].to_vec();
                if ssid.is_empty() {
                    continue;
                }
                let new = Network { ssid, profile: n.strProfileName, locked: n.bSecurityEnabled != 0, signal: n.wlanSignalQuality, on: n.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED != 0, kind: n.dot11BssType };
                // One that is known comes twice: once as such, and once as anyone sees it.
                match out.iter_mut().find(|o| o.ssid == new.ssid) {
                    Some(old) if (new.on, new.known()) > (old.on, old.known()) => *old = new,
                    Some(_) => {}
                    None => out.push(new),
                }
            }
            WlanFreeMemory(list.cast());
        }
        out.sort_by_cached_key(|n| (!n.on, !n.known(), std::cmp::Reverse(bars(n.signal)), String::from_utf8_lossy(&n.ssid).to_lowercase()));
        Some(out)
    }

    /// Only to one whose password Windows has.
    fn join(&self, id: &str) -> bool {
        let Some(n) = self.all().unwrap_or_default().into_iter().find(|n| n.known() && !n.on && n.id() == id) else { return false };
        let how = WLAN_CONNECTION_PARAMETERS { wlanConnectionMode: wlan_connection_mode_profile, strProfile: n.profile.as_ptr(), pDot11Ssid: std::ptr::null_mut(), pDesiredBssidList: std::ptr::null_mut(), dot11BssType: n.kind, dwFlags: 0 };
        unsafe { WlanConnect(self.handle, &self.card, &how, std::ptr::null()) == 0 }
    }
}

/// How many of the three arcs are full.
fn bars(signal: u32) -> u32 {
    match signal { 67.. => 3, 34.. => 2, _ => 1 }
}

fn networks() -> Value {
    let Some(wlan) = Wlan::open() else { return Value::Null };
    match wlan.all() {
        Some(all) => json!({ "seen": true, "list": all.iter().map(|n| json!({ "id": n.id(), "name": String::from_utf8_lossy(&n.ssid), "known": n.known(), "locked": n.locked, "bars": bars(n.signal), "on": n.on })).collect::<Vec<_>>() }),
        None => json!({ "seen": false, "list": [] }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_outputs() {
        assert_eq!(names("Headset (Arctis 7)"), ("Arctis 7", "Headset"));
        assert_eq!(names("Speakers (Realtek(R) Audio)"), ("Realtek(R) Audio", "Speakers"));
        assert_eq!(names("Speakers"), ("Speakers", ""));
        assert_eq!(names("Odd ()"), ("Odd ()", ""));
    }

    #[test]
    fn addresses_of_devices() {
        assert_eq!(address("Bluetooth#Bluetooth00:1a:7d:da:71:13-0c:8c:dc:11:22:33").as_deref(), Some("0c8cdc112233"));
        assert_eq!(address("BluetoothLE#BluetoothLE00:1a:7d:da:71:13-D1:A2:B3:C4:E5:F6").as_deref(), Some("d1a2b3c4e5f6"));
        assert_eq!(address("something-else"), None);
    }

    /// Each list of the control center gets its answer, under the name it looks for.
    #[test]
    fn every_list_is_answered() {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
        for (what, under) in crate::control::LISTS {
            assert_eq!(read(what, &mut HashMap::new()).map(|r| r.0), Some(under), "{what}");
        }
    }

    #[test]
    fn arcs() {
        assert_eq!([0, 33, 34, 66, 67, 100].map(bars), [1, 1, 2, 2, 3, 3]);
    }

    /// By hand: only reads. It says how many there are, and not their names.
    #[test]
    #[ignore]
    fn what_is_near() {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
        let since = Instant::now();
        let out = outputs().unwrap();
        println!("outputs ({} ms): {}", since.elapsed().as_millis(), out.as_array().unwrap().iter().map(|o| format!("{}{}", o["kind"], if o["on"] == true { " ←" } else { "" })).collect::<Vec<_>>().join(", "));
        let since = Instant::now();
        let all = devices(&mut HashMap::new());
        println!("devices ({} ms): {}, sound parts: {}", since.elapsed().as_millis(), all.as_array().unwrap().len(), sound_parts().len());
        let since = Instant::now();
        let n = networks();
        let list = n["list"].as_array().cloned().unwrap_or_default();
        println!("networks ({} ms): seen {}, {} in all, known {}, connected {}, arcs {:?}", since.elapsed().as_millis(), n["seen"], list.len(), list.iter().filter(|n| n["known"] == true).count(), list.iter().filter(|n| n["on"] == true).count(), list.iter().map(|n| n["bars"].as_u64().unwrap()).collect::<Vec<_>>());
    }

    /// By hand: chooses the output that is chosen already, so nothing changes.
    #[test]
    #[ignore]
    fn the_same_output_again() {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_MULTITHREADED as u32) };
        let all = all_sound().unwrap();
        let before = [eConsole, eMultimedia, eCommunications].map(|r| usual(&all, r));
        choose_output(&before[1]).unwrap();
        assert!(before == [eConsole, eMultimedia, eCommunications].map(|r| usual(&all, r)));
    }
}
