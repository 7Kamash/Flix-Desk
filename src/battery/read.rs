//! Asks the devices themselves how full they are: Razer over HID, the Sony
//! INZONE H9 over the serial port of its dongle.
use super::hid::{caps, converse, paths, port, ports, File};
use super::Kind;
use std::time::Duration;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_READ, FILE_SHARE_WRITE};

const RAZER: u16 = 0x1532;
/// The length of the feature report that Razer's commands travel in.
const REPORT: usize = 91;

#[derive(Debug, Default, Clone)]
pub struct Reading {
    /// Names the device for as long as it is connected the same way.
    pub key: String,
    pub kind: Kind,
    /// What the maker calls it, where that is known.
    pub name: String,
    pub percent: Option<u8>,
    /// None if the device doesn't say.
    pub charging: Option<bool>,
    /// So many misses in a row until it counts as away.
    pub patience: u32,
}

pub fn all() -> Vec<Reading> {
    let mut out = razer();
    let (percent, charging) = inzone().unwrap_or((None, false));
    out.push(Reading { key: "inzone".into(), kind: Kind::Headset, name: "INZONE H9".into(), percent, charging: Some(charging), patience: 3 });
    out
}

fn razer() -> Vec<Reading> {
    let mut out = Vec::new();
    for path in paths().into_iter().filter(|p| p.to_lowercase().contains("1532")) {
        let Some(device) = File::open(&path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, 0) else { continue };
        let name = unsafe {
            let mut about: HIDD_ATTRIBUTES = std::mem::zeroed();
            about.Size = size_of::<HIDD_ATTRIBUTES>() as u32;
            if !HidD_GetAttributes(device.0, &mut about) || about.VendorID != RAZER {
                continue;
            }
            if caps(device.0).is_none_or(|c| c.FeatureReportByteLength as usize != REPORT) {
                continue;
            }
            let mut name = [0u16; 127];
            HidD_GetProductString(device.0, name.as_mut_ptr().cast(), size_of_val(&name) as u32);
            String::from_utf16_lossy(&name).trim_end_matches('\0').to_owned()
        };
        let keyboard = ["blackwidow", "huntsman", "ornata", "cynosa", "deathstalker", "keyboard", "pro type"];
        let low = name.to_lowercase();
        let kind = if keyboard.iter().any(|k| low.contains(k)) { Kind::Keyboard } else { Kind::Mouse };
        let percent = razer_ask(&device, 0x80).map(|v| (v as f64 * 100.0 / 255.0).round_ties_even() as u8);
        let charging = percent.is_some() && razer_ask(&device, 0x84).is_some_and(|v| v > 0);
        out.push(Reading { key: path, kind, name, percent, charging: Some(charging), patience: 3 });
    }
    out
}

/// Command 0x80 is the battery level (0 to 255), 0x84 says whether it charges.
fn razer_ask(device: &File, command: u8) -> Option<u8> {
    let mut ask = [0u8; REPORT];
    // After the report number: status, device, .., size, class, command.
    (ask[2], ask[6], ask[7], ask[8]) = (0x1f, 2, 7, command);
    ask[89] = ask[3..89].iter().fold(0, |sum, b| sum ^ b);
    for _ in 0..15 {
        if !unsafe { HidD_SetFeature(device.0, ask.as_ptr().cast(), REPORT as u32) } {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        std::thread::sleep(Duration::from_millis(15));
        let mut reply = [0u8; REPORT];
        // Razer's own program talks to the device as well: a reply to it isn't ours.
        if unsafe { HidD_GetFeature(device.0, reply.as_mut_ptr().cast(), REPORT as u32) }
            && (reply[1], reply[7], reply[8]) == (2, 7, command)
        {
            return Some(reply[10]);
        }
    }
    None
}

fn inzone() -> Option<(Option<u8>, bool)> {
    const ASK: [u8; 12] = [0x01, 0x00, 0xFC, 0x08, 0x96, 0xC3, 0x41, 0x04, 0x01, 0x01, 0x00, 0xA0];
    const REPLY: [u8; 4] = [0x96, 0xC3, 0x14, 0x04];
    // A port that isn't connected doesn't open.
    let port = port(&ports("VID_054C&PID_0E53&MI_06"), 460_800, true).ok()?;
    // Four bytes on: 1 while it charges, then the percentage.
    let answer = |got: &[u8]| got.windows(10).find(|w| w[..4] == REPLY).map(|w| ((w[8] <= 100).then_some(w[8]), w[7] == 1));
    answer(&converse(&port, &ASK, Duration::from_millis(1500), |got| answer(got).is_some())?)
}

#[cfg(test)]
mod tests {
    /// Needs the devices: shows what they say.
    #[test]
    #[ignore]
    fn devices() {
        let start = std::time::Instant::now();
        for r in super::all() {
            println!("{:?} {:?} charging {:?} {} {}", r.kind, r.percent, r.charging, r.name, r.key.chars().take(60).collect::<String>());
        }
        println!("{:.1?}", start.elapsed());
    }
}
