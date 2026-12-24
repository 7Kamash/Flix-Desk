//! What Windows itself knows: paired Bluetooth devices that tell it their
//! level, and Xbox controllers. After SystemBatteries.cs of Battery Hub.
use super::hid::{property, text, NAME};
use super::read::Reading;
use super::Kind;
use crate::process::wide;
use std::collections::HashMap;
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::UI::Input::XboxController::*;

const BATTERY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };
const CONNECTED: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29), pid: 15 };
/// All parts of one device have the same.
const CONTAINER: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };
const BLUETOOTH: &str = "{e0cbf06c-cd8b-4647-bb8a-263b43f0f974}";
const SYSTEM: &str = "{4d36e97d-e325-11ce-bfc1-08002be10318}";
const KEYBOARDS: &str = "{4d36e96b-e325-11ce-bfc1-08002be10318}";
const MICE: &str = "{4d36e96f-e325-11ce-bfc1-08002be10318}";

/// The connected devices of a class.
fn instances(class: &str) -> Vec<String> {
    let (class, flags) = (wide(class), CM_GETIDLIST_FILTER_CLASS | CM_GETIDLIST_FILTER_PRESENT);
    let mut length = 0;
    unsafe {
        if CM_Get_Device_ID_List_SizeW(&mut length, class.as_ptr(), flags) != CR_SUCCESS {
            return Vec::new();
        }
        let mut list = vec![0u16; length as usize];
        if CM_Get_Device_ID_ListW(class.as_ptr(), list.as_mut_ptr(), length, flags) != CR_SUCCESS {
            return Vec::new();
        }
        list.split(|c| *c == 0).filter(|i| !i.is_empty()).map(String::from_utf16_lossy).collect()
    }
}

/// The Bluetooth address in a device's instance.
pub fn address(instance: &str) -> Option<String> {
    let low = instance.to_ascii_lowercase();
    let is = |p: &str| p.len() == 12 && p.bytes().all(|b| b.is_ascii_hexdigit()) && p.bytes().any(|b| b != b'0');
    low.split(['\\', '&', '_', '#', ':']).find(|p| is(p)).map(str::to_owned)
}

pub fn guess(name: &str) -> Option<Kind> {
    let name = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    Some(match () {
        _ if has(&["headset", "headphone", "earbud", "buds", "airpods", "beats", "wh-1000", "wf-1000", "jbl", "jabra", "soundcore"]) => Kind::Headset,
        _ if has(&["xbox", "controller", "gamepad", "dualsense", "dualshock", "joy-con", "8bitdo"]) => Kind::Controller,
        _ if has(&["mouse", "mx master", "mx anywhere", "trackball"]) => Kind::Mouse,
        _ if has(&["keyboard", "mx keys", "keychron"]) => Kind::Keyboard,
        _ => return None,
    })
}

pub fn bluetooth() -> Vec<Reading> {
    let devices = instances(BLUETOOTH);
    let level = |i: &str| property(i, &BATTERY, 0).and_then(|v| v.first().copied()).filter(|p| *p <= 100);
    let connected = |i: &str| property(i, &CONNECTED, 0).is_none_or(|v| v.first() != Some(&0));
    let mut found: Vec<(String, u8, bool)> = devices.iter().filter_map(|i| Some((i.clone(), level(i)?, false))).collect();
    // The level of older headsets is with a service of theirs; whether they
    // are connected is with the device.
    for service in instances(SYSTEM).iter().filter(|i| i.to_uppercase().starts_with("BTHENUM\\")) {
        let (Some(percent), Some(address)) = (level(service), address(&service.rsplit('&').next().unwrap_or("").replace("_C", "_"))) else { continue };
        let device = devices.iter().find(|d| d.to_lowercase().starts_with(&format!("bthenum\\dev_{address}")));
        if let Some(device) = device.filter(|d| found.iter().all(|f| f.0 != **d)) {
            found.push((device.clone(), percent, true));
        }
    }
    found.retain(|f| connected(&f.0));
    if found.is_empty() {
        return Vec::new();
    }
    // A keyboard is what has a keyboard and no mouse, and the other way round.
    let mut parts: HashMap<Vec<u8>, u8> = HashMap::new();
    for (class, mark) in [(KEYBOARDS, 1), (MICE, 2)] {
        for container in instances(class).iter().filter_map(|i| property(i, &CONTAINER, 0)) {
            *parts.entry(container).or_default() |= mark;
        }
    }
    found
        .into_iter()
        .map(|(instance, percent, headset)| {
            let name = property(&instance, &NAME, 0).map(|n| text(&n)).unwrap_or_default();
            let part = property(&instance, &CONTAINER, 0).and_then(|c| parts.get(&c).copied());
            let kind = guess(&name).or(match part { Some(1) => Some(Kind::Keyboard), Some(2) => Some(Kind::Mouse), _ => headset.then_some(Kind::Headset) });
            Reading { key: format!("bt:{instance}"), kind: kind.unwrap_or(Kind::Other), name, percent: Some(percent), charging: None, patience: 1 }
        })
        .collect()
}

fn xbox() -> Vec<Reading> {
    let mut out = Vec::new();
    for slot in 0..XUSER_MAX_COUNT {
        let mut about: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
        let there = unsafe { XInputGetBatteryInformation(slot, BATTERY_DEVTYPE_GAMEPAD, &mut about) } == 0;
        if there && [BATTERY_TYPE_ALKALINE, BATTERY_TYPE_NIMH].contains(&about.BatteryType) {
            // Windows only says empty, low, medium or full.
            let percent = [5, 35, 65, 100][about.BatteryLevel.min(3) as usize];
            out.push(Reading { key: format!("xbox:{slot}"), kind: Kind::Controller, name: format!("Xbox {}", slot + 1), percent: Some(percent), charging: Some(false), patience: 1 });
        }
    }
    out
}

/// The battery of a laptop, and whether it is plugged in.
pub fn laptop() -> Option<(u8, bool)> {
    let mut p: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    (unsafe { GetSystemPowerStatus(&mut p) } != 0).then_some(p).and_then(|p| level(&p))
}

fn level(p: &SYSTEM_POWER_STATUS) -> Option<(u8, bool)> {
    // 128 is no battery, 255 is not known.
    (p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100).then_some((p.BatteryLifePercent, p.ACLineStatus == 1))
}

pub fn read() -> Vec<Reading> {
    let mut out = bluetooth();
    // Over Bluetooth a controller tells its level exactly.
    let exact = out.iter().filter(|r| r.kind == Kind::Controller && r.name.to_lowercase().contains("xbox")).count();
    out.extend(xbox().into_iter().skip(exact));
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_laptops_battery() {
        let of = |line, flag, percent| super::level(&super::SYSTEM_POWER_STATUS { ACLineStatus: line, BatteryFlag: flag, BatteryLifePercent: percent, ..unsafe { std::mem::zeroed() } });
        assert_eq!((of(0, 1, 77), of(1, 8, 42), of(1, 9, 100)), (Some((77, false)), Some((42, true)), Some((100, true))));
        // A computer without one, and one that doesn't know.
        assert_eq!((of(1, 128, 255), of(255, 255, 255), of(0, 0, 255)), (None, None, None));
    }

    #[test]
    fn addresses() {
        assert_eq!(super::address("BTHENUM\\DEV_0C8CDC112233\\7&1&0&BLUETOOTHDEVICE").as_deref(), Some("0c8cdc112233"));
        assert_eq!(super::address("BTHLE\\DEV_D1A2B3C4E5F6\\8&2&0&D1A2B3C4E5F6").as_deref(), Some("d1a2b3c4e5f6"));
        assert_eq!(super::address("0C8CDC112233_00000000").as_deref(), Some("0c8cdc112233"));
        assert_eq!(super::address("1356:3302:0c8cdc112233").as_deref(), Some("0c8cdc112233"));
        assert_eq!(super::address("BTHENUM\\{0000111E-0000-1000-8000-00805F9B34FB}_LOCALMFG&0000\\7&1&0&000000000000_00000000"), None);
    }
}
