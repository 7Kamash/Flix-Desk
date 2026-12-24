//! Other processes: finding them, putting a DLL in one, and asking it things.
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{FILETIME, CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Com::Urlmon::URLDownloadToFileW;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalUnlock, VirtualAllocEx, VirtualFreeEx, GMEM_MOVEABLE, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows_sys::Win32::System::ProcessStatus::{
    EnumProcessModulesEx, EnumProcesses, GetModuleFileNameExW, LIST_MODULES_64BIT,
};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn download(url: &str, to: &Path) -> Result<(), String> {
    let hr = unsafe { URLDownloadToFileW(std::ptr::null_mut(), wide(url).as_ptr(), wide(&to.to_string_lossy()).as_ptr(), 0, std::ptr::null_mut()) };
    if hr >= 0 {
        return Ok(());
    }
    let _ = std::fs::remove_file(to);
    Err(format!("{}: download {hr:08X}", url.rsplit('/').next().unwrap_or(url)))
}

/// Opens a page in the person's browser.
pub fn open_page(url: &str) {
    unsafe { ShellExecuteW(std::ptr::null_mut(), wide("open").as_ptr(), wide(url).as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

/// Puts text on the clipboard.
pub fn copy(text: &str) -> Result<(), String> {
    const UNICODE_TEXT: u32 = 13;
    let text = wide(text);
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return Err("the clipboard is in use".into());
        }
        EmptyClipboard();
        let memory = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2);
        std::ptr::copy_nonoverlapping(text.as_ptr(), GlobalLock(memory).cast(), text.len());
        GlobalUnlock(memory);
        // The memory is the clipboard's from here on.
        let set = SetClipboardData(UNICODE_TEXT, memory);
        CloseClipboard();
        if set.is_null() { Err("the clipboard refused it".into()) } else { Ok(()) }
    }
}

pub fn pids() -> Vec<u32> {
    let mut list = vec![0u32; 2048];
    loop {
        let mut used = 0;
        let size = (list.len() * 4) as u32;
        if unsafe { EnumProcesses(list.as_mut_ptr(), size, &mut used) } == 0 {
            return Vec::new();
        }
        if used < size {
            list.truncate(used as usize / 4);
            return list;
        }
        list.resize(list.len() * 2, 0);
    }
}

/// A thread that can be told apart from the others when something is slow.
pub fn task(name: &str, work: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(name.into()).spawn(work);
}

/// The names of the programs that run.
pub fn names() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        let mut one: PROCESSENTRY32W = std::mem::zeroed();
        one.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(all, &mut one);
        while more != 0 {
            let end = one.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            out.push(String::from_utf16_lossy(&one.szExeFile[..end]));
            more = Process32NextW(all, &mut one);
        }
        CloseHandle(all);
    }
    out
}

/// The full path of a process's program, asked with the least rights.
pub fn image_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(h);
        (ok != 0).then(|| String::from_utf16_lossy(&path[..length as usize]))
    }
}

pub struct Module {
    pub base: usize,
    pub path: String,
}

struct RemoteCall {
    thread: HANDLE,
    text: *mut c_void,
    since: Instant,
}

/// An open process. The handle also keeps its number from being given away.
pub struct Process {
    pub pid: u32,
    handle: HANDLE,
    calls: Vec<RemoteCall>,
}

// The handle is only a number; one thread uses it at a time.
unsafe impl Send for Process {}

impl Process {
    pub fn open(pid: u32) -> Option<Self> {
        let rights = PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_READ
            | PROCESS_VM_WRITE | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
        let handle = unsafe { OpenProcess(rights, 0, pid) };
        (!handle.is_null()).then_some(Self { pid, handle, calls: Vec::new() })
    }

    pub fn alive(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle, 0) != WAIT_OBJECT_0 }
    }

    /// What it ended with; from 0xC0000000 on it is an error of Windows' own.
    pub fn ended(&self) -> u32 {
        let mut code = 0;
        unsafe { GetExitCodeProcess(self.handle, &mut code) };
        code
    }

    pub fn started(&self) -> Option<FILETIME> {
        let [mut start, mut a, mut b, mut c] = [FILETIME::default(); 4];
        unsafe { (GetProcessTimes(self.handle, &mut start, &mut a, &mut b, &mut c) != 0).then_some(start) }
    }

    pub fn terminate(&self) {
        unsafe { TerminateProcess(self.handle, 1) };
    }

    /// None while the process is still too young to be asked.
    pub fn modules(&self) -> Option<Vec<Module>> {
        let mut list = vec![std::ptr::null_mut(); 1024];
        loop {
            let mut used = 0;
            let size = (list.len() * size_of::<*mut c_void>()) as u32;
            if unsafe { EnumProcessModulesEx(self.handle, list.as_mut_ptr(), size, &mut used, LIST_MODULES_64BIT) } == 0 {
                return None;
            }
            let count = used as usize / size_of::<*mut c_void>();
            if count <= list.len() {
                list.truncate(count);
                break;
            }
            list.resize(count + 64, std::ptr::null_mut());
        }
        let mut out = Vec::with_capacity(list.len());
        for module in list {
            let mut path = [0u16; 1024];
            let n = unsafe { GetModuleFileNameExW(self.handle, module, path.as_mut_ptr(), path.len() as u32) };
            out.push(Module { base: module as usize, path: String::from_utf16_lossy(&path[..n as usize]) });
        }
        Some(out)
    }

    pub fn read_i32(&self, address: usize) -> Option<i32> {
        let mut value = 0i32;
        let ok = unsafe { ReadProcessMemory(self.handle, address as _, (&raw mut value).cast(), 4, std::ptr::null_mut()) };
        (ok != 0).then_some(value)
    }

    fn start(&mut self, address: usize, argument: usize, text: *mut c_void) -> bool {
        let entry = unsafe { std::mem::transmute::<usize, LPTHREAD_START_ROUTINE>(address) };
        let thread = unsafe { CreateRemoteThread(self.handle, std::ptr::null(), 0, entry, argument as _, 0, std::ptr::null_mut()) };
        if !thread.is_null() {
            self.calls.push(RemoteCall { thread, text, since: Instant::now() });
        }
        !thread.is_null()
    }

    pub fn call(&mut self, address: usize, argument: usize) -> bool {
        self.start(address, argument, std::ptr::null_mut())
    }

    pub fn load(&mut self, dll: &Path) -> bool {
        self.with_path("LoadLibraryW", dll)
    }

    /// Makes this the folder where the process looks for files without a path.
    pub fn enter(&mut self, dir: &Path) {
        if self.with_path("SetCurrentDirectoryW", dir) {
            if let Some(call) = self.calls.last() {
                unsafe { WaitForSingleObject(call.thread, 1000) };
            }
        }
    }

    /// Calls a function of KERNEL32 that takes only a path.
    fn with_path(&mut self, function: &str, path: &Path) -> bool {
        let path = wide(&path.to_string_lossy());
        let size = path.len() * 2;
        unsafe {
            // KERNEL32 sits at the same address in every process of a boot.
            let kernel = GetModuleHandleW(wide("kernel32.dll").as_ptr());
            let name = format!("{function}\0");
            let Some(function) = GetProcAddress(kernel, name.as_ptr()) else { return false };
            let text = VirtualAllocEx(self.handle, std::ptr::null(), size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
            if text.is_null() {
                return false;
            }
            let written = WriteProcessMemory(self.handle, text, path.as_ptr().cast(), size, std::ptr::null_mut()) != 0;
            if written && self.start(function as usize, text as usize, text) {
                return true;
            }
            VirtualFreeEx(self.handle, text, 0, MEM_RELEASE);
            false
        }
    }

    /// Cleans up after finished calls; true if none is still running. A
    /// process that Windows has frozen runs its calls when it wakes up.
    pub fn idle(&mut self) -> bool {
        let handle = self.handle;
        self.calls.retain(|call| unsafe {
            if WaitForSingleObject(call.thread, 0) != WAIT_OBJECT_0 {
                return true;
            }
            CloseHandle(call.thread);
            if !call.text.is_null() {
                VirtualFreeEx(handle, call.text, 0, MEM_RELEASE);
            }
            false
        });
        self.calls.is_empty()
    }

    /// A call has been waiting for so long that Windows must have frozen the
    /// process: it does that to apps nobody looks at.
    pub fn frozen(&self) -> bool {
        self.calls.iter().any(|call| call.since.elapsed() > Duration::from_secs(3))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.idle();
        self.calls.iter().for_each(|call| unsafe { CloseHandle(call.thread); });
        unsafe { CloseHandle(self.handle) };
    }
}

/// The offsets of a DLL's exported names, read from its bytes.
pub fn exports(dll: &[u8]) -> HashMap<String, usize> {
    let u32_at = |at: usize| u32::from_le_bytes(dll[at..at + 4].try_into().unwrap()) as usize;
    let u16_at = |at: usize| u16::from_le_bytes(dll[at..at + 2].try_into().unwrap()) as usize;
    let nt = u32_at(0x3c);
    let table = nt + 24 + u16_at(nt + 20);
    let raw = |rva: usize| {
        (0..u16_at(nt + 6))
            .map(|i| table + i * 40)
            .find(|s| rva >= u32_at(s + 12) && rva < u32_at(s + 12) + u32_at(s + 16))
            .map(|s| rva - u32_at(s + 12) + u32_at(s + 20))
            .expect("export section")
    };
    let e = raw(u32_at(nt + 24 + 112));
    let (functions, names, ordinals) = (raw(u32_at(e + 28)), raw(u32_at(e + 32)), raw(u32_at(e + 36)));
    (0..u32_at(e + 24))
        .map(|i| {
            let name = raw(u32_at(names + i * 4));
            let name = dll[name..].split(|b| *b == 0).next().unwrap();
            (String::from_utf8_lossy(name).into_owned(), u32_at(functions + u16_at(ordinals + i * 2) * 4))
        })
        .collect()
}

/// Its own memory and the part in use, in KB, and the time it worked, in ms.
#[cfg(test)]
pub fn costs() -> (usize, usize, f64) {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    unsafe {
        let mut m: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
        let mut t = [std::mem::zeroed::<FILETIME>(); 4];
        let [a, b, c, d] = &mut t;
        GetProcessTimes(GetCurrentProcess(), a, b, c, d);
        let of = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 10_000.0;
        (m.PrivateUsage / 1024, m.WorkingSetSize / 1024, of(t[2]) + of(t[3]))
    }
}
