//! Corsair's wireless devices, as iCUE sees them, through Corsair's iCUE SDK
//! (https://corsairofficial.github.io/cue-sdk). Its licence doesn't let
//! anyone pass the DLL on: each person gets it from Corsair, with a click.
use super::read::Reading;
use super::Kind;
use crate::process;
use std::ffi::{c_char, c_void};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const DLL: &str = "iCUESDK.x64_2019.dll";
const FROM: &str = "https://github.com/CorsairOfficial/cue-sdk/releases/download/v4.0.84/iCUESDK_4.0.84.zip";
const SIZE: u64 = 347_521;

const CONNECTED: i32 = 6;
const BATTERY_LEVEL: i32 = 9;
const INT32: i32 = 1;

#[repr(C)]
struct DeviceInfo {
    kind: i32,
    id: [c_char; 128],
    serial: [c_char; 128],
    model: [c_char; 128],
    leds: i32,
    channels: i32,
}

/// A value of up to 16 bytes, by its type.
#[repr(C)]
struct Property {
    kind: i32,
    value: [i64; 2],
}

type Changed = unsafe extern "C" fn(*mut c_void, *const i32);

#[derive(Clone, Copy)]
struct Sdk {
    connect: unsafe extern "C" fn(Changed, *mut c_void) -> i32,
    disconnect: unsafe extern "C" fn() -> i32,
    devices: unsafe extern "C" fn(*const i32, i32, *mut DeviceInfo, *mut i32) -> i32,
    read: unsafe extern "C" fn(*const c_char, i32, u32, *mut Property) -> i32,
    free: unsafe extern "C" fn(*mut Property) -> i32,
}

/// The session's state, as the SDK tells it on a thread of its own.
static STATE: AtomicI32 = AtomicI32::new(0);

unsafe extern "C" fn changed(_: *mut c_void, state: *const i32) {
    STATE.store(*state, Ordering::Release);
}

fn folder() -> PathBuf {
    crate::setup::dir().join("icue")
}

impl Sdk {
    fn load(file: &Path) -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(process::wide(&file.to_string_lossy()).as_ptr());
            if module.is_null() {
                return None;
            }
            macro_rules! get {
                ($name:literal) => {
                    std::mem::transmute(GetProcAddress(module, concat!($name, "\0").as_ptr())?)
                };
            }
            Some(Self {
                connect: get!("CorsairConnect"),
                disconnect: get!("CorsairDisconnect"),
                devices: get!("CorsairGetDevices"),
                read: get!("CorsairReadDeviceProperty"),
                free: get!("CorsairFreeProperty"),
            })
        }
    }

    fn all(&self) -> Vec<Reading> {
        unsafe {
            let every = -1;
            let mut list: Vec<DeviceInfo> = (0..64).map(|_| std::mem::zeroed()).collect();
            let mut count = 0;
            if (self.devices)(&every, list.len() as i32, list.as_mut_ptr(), &mut count) != 0 {
                return Vec::new();
            }
            let text = |t: &[c_char; 128]| String::from_utf8_lossy(&t.iter().take_while(|c| **c != 0).map(|c| *c as u8).collect::<Vec<_>>()).into_owned();
            let mut out = Vec::new();
            for device in list.iter().take(count.max(0) as usize) {
                let mut level: Property = std::mem::zeroed();
                // Only wireless devices have it.
                if (self.read)(device.id.as_ptr(), BATTERY_LEVEL, 0, &mut level) != 0 {
                    continue;
                }
                let percent = (level.kind == INT32).then_some(level.value[0] as i32);
                (self.free)(&mut level);
                let kind = match device.kind {
                    1 => Kind::Keyboard,
                    2 => Kind::Mouse,
                    8 => Kind::Headset,
                    0x1000 => Kind::Controller,
                    _ => Kind::Other,
                };
                let percent = percent.and_then(|p| u8::try_from(p).ok()).filter(|p| *p <= 100);
                out.push(Reading { key: format!("icue:{}", text(&device.id)), kind, name: text(&device.model), percent, charging: None, patience: 2 });
            }
            out
        }
    }
}

#[derive(Default)]
pub struct Icue {
    sdk: Option<Sdk>,
    open: bool,
}

impl Icue {
    /// The state in the words of app.js, and the devices.
    pub fn read(&mut self) -> (&'static str, Vec<Reading>) {
        if !process::names().iter().any(|n| n.eq_ignore_ascii_case("iCUE.exe")) {
            self.close();
            return ("", Vec::new());
        }
        if self.sdk.is_none() {
            let file = folder().join(DLL);
            if file.exists() {
                self.sdk = Sdk::load(&file);
            }
        }
        self.ask()
    }

    fn ask(&mut self) -> (&'static str, Vec<Reading>) {
        let Some(sdk) = self.sdk else { return ("missing", Vec::new()) };
        // iCUE was closed in the meantime, or said no.
        if self.open && STATE.load(Ordering::Acquire) != CONNECTED {
            self.close();
        }
        if !self.open {
            STATE.store(0, Ordering::Release);
            self.open = unsafe { (sdk.connect)(changed, std::ptr::null_mut()) } == 0;
            let start = Instant::now();
            while self.open && STATE.load(Ordering::Acquire) != CONNECTED && start.elapsed() < Duration::from_secs(4) {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        if STATE.load(Ordering::Acquire) != CONNECTED {
            return ("refused", Vec::new());
        }
        ("on", sdk.all())
    }

    fn close(&mut self) {
        if let (true, Some(sdk)) = (std::mem::take(&mut self.open), self.sdk) {
            unsafe { (sdk.disconnect)() };
        }
    }
}

/// Gets the DLL from Corsair.
pub fn fetch() -> Result<(), String> {
    let say = |e: std::io::Error| e.to_string();
    let folder = folder();
    let work = folder.join("new");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(say)?;
    let result = (|| {
        let zip = work.join("sdk.zip");
        process::download(FROM, &zip)?;
        if std::fs::metadata(&zip).map_err(say)?.len() != SIZE {
            return Err("the file from Corsair isn't the expected one".into());
        }
        // Windows' own tar reads zip files.
        let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\tar.exe");
        let done = std::process::Command::new(tar).arg("-xf").arg(&zip).arg("-C").arg(&work).creation_flags(CREATE_NO_WINDOW).status().map_err(say)?;
        let found = find(&work, DLL).filter(|_| done.success()).ok_or("the SDK's DLL isn't in Corsair's file")?;
        std::fs::rename(found, folder.join(DLL)).map_err(say)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

fn find(folder: &Path, name: &str) -> Option<PathBuf> {
    let entries: Vec<PathBuf> = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).collect();
    let here = entries.iter().find(|p| p.is_file() && p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name))).cloned();
    here.or_else(|| entries.iter().filter(|p| p.is_dir()).find_map(|p| find(p, name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GB_ICUE is a DLL that plays the SDK, with a mouse and a headset, one
    /// device without a battery, and a session that is lost after a while.
    #[test]
    #[ignore]
    fn the_sdk_is_asked() {
        let mut icue = Icue { sdk: Sdk::load(Path::new(&std::env::var("GB_ICUE").unwrap())), open: false };
        for turn in 0..4 {
            let (state, devices) = icue.ask();
            println!("{turn} {state}");
            devices.iter().for_each(|d| println!("  {:?} {:?} {} {}", d.kind, d.percent, d.name, d.key));
        }
        icue.close();
    }
}
