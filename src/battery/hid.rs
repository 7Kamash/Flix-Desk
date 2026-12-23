//! HID devices and serial ports, for the readers in hub/: they expect what
//! node-hid gives them, down to the report numbers.
use crate::process::wide;
use serde::Serialize;
use std::time::{Duration, Instant};
use windows_sys::Win32::Devices::Communication::*;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};
use windows_sys::Win32::System::IO::{CancelIoEx, DeviceIoControl, GetOverlappedResult, OVERLAPPED};

// hidclass.h: what HidD_GetFeature and its like ask for. They wait forever, this doesn't.
const GET_FEATURE: u32 = 0xB0192;
const SET_FEATURE: u32 = 0xB0191;
const GET_INPUT: u32 = 0xB01A2;
const SET_OUTPUT: u32 = 0xB0195;
/// A device that doesn't answer Windows itself in this time is stuck.
const STUCK: u32 = 3000;

pub struct File(pub HANDLE);

impl File {
    pub fn open(path: &str, access: u32, share: u32, flags: u32) -> Option<Self> {
        let handle = unsafe {
            CreateFileW(wide(path).as_ptr(), access, share, std::ptr::null(), OPEN_EXISTING, flags, std::ptr::null_mut())
        };
        (handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
    }
}

impl Drop for File {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// The paths of all connected HID devices. One device has several.
pub fn paths() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut class = std::mem::zeroed();
        HidD_GetHidGuid(&mut class);
        let set = SetupDiGetClassDevsW(&class, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        if set == INVALID_HANDLE_VALUE as HDEVINFO {
            return out;
        }
        for index in 0.. {
            let mut item: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            item.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &class, index, &mut item) == 0 {
                break;
            }
            // The path follows the structure's size field.
            let mut buffer = [0u32; 512];
            let detail = buffer.as_mut_ptr().cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
            (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
            let size = size_of_val(&buffer) as u32;
            if SetupDiGetDeviceInterfaceDetailW(set, &item, detail, size, std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                continue;
            }
            let text = std::slice::from_raw_parts(buffer.as_ptr().cast::<u16>().add(2), buffer.len() * 2 - 2);
            let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
            out.push(String::from_utf16_lossy(&text[..end]));
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

pub fn caps(handle: HANDLE) -> Option<HIDP_CAPS> {
    unsafe {
        let mut data = std::mem::zeroed();
        if !HidD_GetPreparsedData(handle, &mut data) {
            return None;
        }
        let mut caps: HIDP_CAPS = std::mem::zeroed();
        let known = HidP_GetCaps(data, &mut caps) == HIDP_STATUS_SUCCESS;
        HidD_FreePreparsedData(data);
        known.then_some(caps)
    }
}

/// The path without its class: HID\VID_1234&PID_5678&MI_02&COL01\8&2A3B4C5D&0&0000
pub fn instance(path: &str) -> Option<String> {
    let mut parts = path.split('#');
    let start = parts.next()?;
    let (device, number) = (parts.next()?, parts.next()?);
    start.to_ascii_lowercase().ends_with("hid").then(|| format!("HID\\{device}\\{number}").to_uppercase())
}

/// A property of a device, or of the one `up` steps above it.
pub fn property(instance: &str, key: &DEVPROPKEY, up: u32) -> Option<Vec<u8>> {
    unsafe {
        let mut node = 0;
        if CM_Locate_DevNodeW(&mut node, wide(instance).as_ptr(), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return None;
        }
        for _ in 0..up {
            let below = node;
            if CM_Get_Parent(&mut node, below, 0) != CR_SUCCESS {
                return None;
            }
        }
        let (mut kind, mut size) = (0, 1024);
        let mut value = vec![0u8; size as usize];
        if CM_Get_DevNode_PropertyW(node, key, &mut kind, value.as_mut_ptr(), &mut size, 0) != CR_SUCCESS {
            return None;
        }
        value.truncate(size as usize);
        Some(value)
    }
}

pub fn text(bytes: &[u8]) -> String {
    let wide: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&wide)
}

pub const NAME: DEVPROPKEY = DEVPROPKEY { fmtid: windows_sys::core::GUID::from_u128(0xb725f130_47ef_101a_a5f1_02608c9eebac), pid: 10 };

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    path: String,
    vendor_id: u16,
    product_id: u16,
    product: String,
    manufacturer: String,
    serial_number: String,
    interface: i32,
    usage_page: u16,
    usage: u16,
}

/// What a path leads to. Asking for names wakes some devices up: once each is enough.
pub fn look(path: &str) -> Option<Found> {
    let device = File::open(path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, 0)?;
    let mut about: HIDD_ATTRIBUTES = unsafe { std::mem::zeroed() };
    about.Size = size_of::<HIDD_ATTRIBUTES>() as u32;
    if !unsafe { HidD_GetAttributes(device.0, &mut about) } {
        return None;
    }
    let caps = caps(device.0)?;
    let say = |ask: unsafe extern "system" fn(HANDLE, *mut core::ffi::c_void, u32) -> bool| {
        let mut name = [0u16; 126];
        let end = |n: &[u16]| n.iter().position(|c| *c == 0).unwrap_or(n.len());
        if unsafe { ask(device.0, name.as_mut_ptr().cast(), size_of_val(&name) as u32) } { String::from_utf16_lossy(&name[..end(&name)]) } else { String::new() }
    };
    let low = path.to_ascii_lowercase();
    let mut found = Found {
        vendor_id: about.VendorID,
        product_id: about.ProductID,
        product: say(HidD_GetProductString),
        manufacturer: say(HidD_GetManufacturerString),
        serial_number: say(HidD_GetSerialNumberString),
        interface: low.find("&mi_").and_then(|at| i32::from_str_radix(low.get(at + 4..at + 6)?, 16).ok()).unwrap_or(-1),
        usage_page: caps.UsagePage,
        usage: caps.Usage,
        path: path.to_owned(),
    };
    // Bluetooth LE: the names are with the device above, the address is in the path.
    if low.contains("{00001812-") {
        if found.product.is_empty() {
            found.product = instance(path).and_then(|i| property(&i, &NAME, 2)).map(|n| text(&n)).unwrap_or_default();
        }
        if found.serial_number.is_empty() {
            let address = low.split(['&', '#', '_']).find(|p| p.len() == 12 && p.bytes().all(|b| b.is_ascii_hexdigit()));
            found.serial_number = address.unwrap_or_default().to_owned();
        }
    }
    Some(found)
}

enum Done {
    Bytes(usize),
    Late,
    Failed,
}

/// An open device. Whatever is asked of it ends in time.
pub struct Device {
    file: File,
    event: HANDLE,
    input: usize,
    output: usize,
    feature: usize,
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.event) };
    }
}

impl Device {
    pub fn open(path: &str) -> Option<Self> {
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
        // Windows keeps mice and keyboards to itself; their features can be asked for all the same.
        Self::from(File::open(path, GENERIC_READ | GENERIC_WRITE, share, FILE_FLAG_OVERLAPPED).or_else(|| File::open(path, 0, share, FILE_FLAG_OVERLAPPED))?)
    }

    /// Only to listen, while another program keeps the device from being written to.
    pub fn listen(path: &str) -> Option<Self> {
        Self::from(File::open(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, FILE_FLAG_OVERLAPPED)?)
    }

    fn from(file: File) -> Option<Self> {
        let caps = caps(file.0)?;
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        let [input, output, feature] = [caps.InputReportByteLength, caps.OutputReportByteLength, caps.FeatureReportByteLength].map(usize::from);
        Some(Self { file, event, input, output, feature })
    }

    fn run(&self, wait: u32, start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> BOOL) -> Done {
        unsafe {
            let mut state: OVERLAPPED = std::mem::zeroed();
            state.hEvent = self.event;
            ResetEvent(self.event);
            let mut count = 0;
            let mut late = false;
            if start(self.file.0, &mut state) == 0 {
                if GetLastError() != ERROR_IO_PENDING {
                    return Done::Failed;
                }
                if WaitForSingleObject(self.event, wait) != WAIT_OBJECT_0 {
                    late = true;
                    CancelIoEx(self.file.0, &state);
                }
            }
            // It may have come at the last moment.
            match GetOverlappedResult(self.file.0, &state, &mut count, 1) {
                0 if late => Done::Late,
                0 => Done::Failed,
                _ => Done::Bytes(count as usize),
            }
        }
    }

    /// The next report, or nothing in it if none came in time. `whole` keeps
    /// the report number even where the device has none.
    pub fn read(&self, wait: u32, whole: bool) -> Option<Vec<u8>> {
        let mut report = vec![0u8; self.input.max(1)];
        match self.run(wait, |h, o| unsafe { ReadFile(h, report.as_mut_ptr(), report.len() as u32, std::ptr::null_mut(), o) }) {
            Done::Failed => None,
            Done::Late | Done::Bytes(0) => Some(Vec::new()),
            Done::Bytes(n) => {
                report.truncate(n);
                if !whole && report[0] == 0 {
                    report.remove(0);
                }
                Some(report)
            }
        }
    }

    pub fn write(&self, mut report: Vec<u8>) -> bool {
        report.resize(report.len().max(self.output), 0);
        matches!(self.run(1000, |h, o| unsafe { WriteFile(h, report.as_ptr(), report.len() as u32, std::ptr::null_mut(), o) }), Done::Bytes(_))
    }

    fn ask(&self, what: u32, number: u8, length: usize) -> Option<Vec<u8>> {
        let mut report = vec![0u8; length.max(1)];
        report[0] = number;
        let (at, size) = (report.as_mut_ptr(), report.len() as u32);
        match self.run(STUCK, |h, o| unsafe { DeviceIoControl(h, what, at.cast(), size, at.cast(), size, std::ptr::null_mut(), o) }) {
            Done::Bytes(n) => {
                // Without report numbers the first byte isn't counted.
                report.truncate(if report[0] == 0 { n + 1 } else { n });
                Some(report)
            }
            _ => None,
        }
    }

    fn tell(&self, what: u32, report: &[u8]) -> bool {
        matches!(self.run(STUCK, |h, o| unsafe { DeviceIoControl(h, what, report.as_ptr().cast(), report.len() as u32, std::ptr::null_mut(), 0, std::ptr::null_mut(), o) }), Done::Bytes(_))
    }

    pub fn get_feature(&self, number: u8, length: usize) -> Option<Vec<u8>> {
        self.ask(GET_FEATURE, number, length)
    }

    pub fn set_feature(&self, mut report: Vec<u8>) -> bool {
        report.resize(report.len().max(self.feature), 0);
        self.tell(SET_FEATURE, &report)
    }

    pub fn get_input(&self, number: u8, length: usize) -> Option<Vec<u8>> {
        let mut report = self.ask(GET_INPUT, number, length)?;
        report.resize(length, 0);
        Some(report)
    }

    pub fn set_output(&self, report: &[u8]) -> bool {
        self.tell(SET_OUTPUT, report)
    }
}

pub fn reg_string(path: &str, name: &str) -> Option<String> {
    let mut text = [0u16; 64];
    let mut size = size_of_val(&text) as u32;
    let code = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, wide(path).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), text.as_mut_ptr().cast(), &mut size)
    };
    let end = text.iter().position(|c| *c == 0)?;
    (code == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..end]))
}

fn reg_keys(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut key = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, wide(path).as_ptr(), 0, KEY_READ, &mut key) != ERROR_SUCCESS {
            return out;
        }
        for index in 0.. {
            let mut name = [0u16; 256];
            let mut length = name.len() as u32;
            if RegEnumKeyExW(key, index, name.as_mut_ptr(), &mut length, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != ERROR_SUCCESS {
                break;
            }
            out.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        RegCloseKey(key);
    }
    out
}

/// The serial ports of the USB devices whose name starts like this (as in
/// VID_054C&PID_0E53), connected or not.
pub fn ports(device: &str) -> Vec<String> {
    const USB: &str = "SYSTEM\\CurrentControlSet\\Enum\\USB";
    let start = device.to_uppercase();
    let devices = reg_keys(USB).into_iter().filter(|d| d.to_uppercase().starts_with(&start));
    devices
        .flat_map(|d| reg_keys(&format!("{USB}\\{d}")).into_iter().map(move |i| format!("{USB}\\{d}\\{i}\\Device Parameters")))
        .filter_map(|p| reg_string(&p, "PortName"))
        .collect()
}

/// Opens a serial port for reading what is there without waiting. The error
/// says whether another program has it.
pub fn port(names: &[String], baud: u32, ready: bool) -> Result<File, bool> {
    let mut busy = false;
    for name in names {
        let Some(port) = File::open(&format!("\\\\.\\{name}"), GENERIC_READ | GENERIC_WRITE, 0, 0) else {
            busy |= unsafe { GetLastError() } == ERROR_ACCESS_DENIED;
            continue;
        };
        unsafe {
            let mut line: DCB = std::mem::zeroed();
            line.DCBlength = size_of::<DCB>() as u32;
            if GetCommState(port.0, &mut line) == 0 {
                return Err(false);
            }
            line.BaudRate = baud;
            // Binary; DTR and RTS tell the device that someone is there.
            line._bitfield = if ready { 1 | 1 << 4 | 1 << 12 } else { 1 };
            (line.ByteSize, line.Parity, line.StopBits) = (8, NOPARITY, ONESTOPBIT);
            let times = COMMTIMEOUTS { ReadIntervalTimeout: u32::MAX, WriteTotalTimeoutConstant: 500, ..std::mem::zeroed() };
            if SetCommState(port.0, &line) == 0 || SetCommTimeouts(port.0, &times) == 0 {
                return Err(false);
            }
        }
        return Ok(port);
    }
    Err(busy)
}

/// Sends `ask` and collects what comes back until `done` likes it.
pub fn converse(port: &File, ask: &[u8], wait: Duration, done: impl Fn(&[u8]) -> bool) -> Option<Vec<u8>> {
    let mut got = Vec::new();
    unsafe {
        PurgeComm(port.0, PURGE_RXCLEAR);
        let mut count = 0;
        if WriteFile(port.0, ask.as_ptr(), ask.len() as u32, &mut count, std::ptr::null_mut()) == 0 {
            return None;
        }
        let start = Instant::now();
        while start.elapsed() < wait && !done(&got) {
            std::thread::sleep(Duration::from_millis(20));
            let mut part = [0u8; 512];
            if ReadFile(port.0, part.as_mut_ptr(), part.len() as u32, &mut count, std::ptr::null_mut()) != 0 {
                got.extend_from_slice(&part[..count as usize]);
            }
        }
    }
    Some(got)
}
