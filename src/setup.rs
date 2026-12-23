//! Where Flix Desk keeps its files, starting with Windows, and one Flix Desk at
//! a time. Putting it on the computer is the installer's work.
use crate::process::wide;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::{CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE, INFINITE};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SendNotifyMessageW, HWND_BROADCAST, WM_SETTINGCHANGE};

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const NAME: &str = "GlassBar";

/// A build that is tried out next to the installed programs: GLASSBAR_DIR
/// names its folder.
pub fn trial() -> bool {
    std::env::var_os("GLASSBAR_DIR").is_some()
}

/// The folder of the settings and the engine.
pub fn dir() -> PathBuf {
    std::env::var_os("GLASSBAR_DIR").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(NAME)
    })
}

fn event(name: &str) -> HANDLE {
    unsafe { CreateEventW(std::ptr::null(), 0, 0, wide(&format!("Local\\GlassBar.{name}")).as_ptr()) }
}

/// Tells the installer that waits for it that this new version runs.
pub fn ready() {
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, wide("Local\\GlassBar.Ready").as_ptr());
        if !event.is_null() {
            SetEvent(event);
            CloseHandle(event);
        }
    }
}

#[derive(Clone, Copy)]
pub enum Signal {
    Show,
    /// A newer Flix Desk takes over: end, and leave the look on.
    Quit,
    /// Flix Desk is being removed: give Windows its own look back, then end.
    Stop,
}

const SIGNALS: [(&str, Signal); 3] = [("Show", Signal::Show), ("Quit", Signal::Quit), ("Stop", Signal::Stop)];

/// Calls back when the installer or another FlixDesk.exe wants something.
pub fn listen(f: impl Fn(Signal) + Send + 'static) {
    std::thread::spawn(move || {
        let events = SIGNALS.map(|(name, _)| event(name));
        loop {
            let n = unsafe { WaitForMultipleObjects(events.len() as u32, events.as_ptr(), 0, INFINITE) }.wrapping_sub(WAIT_OBJECT_0);
            match SIGNALS.get(n as usize) {
                Some((_, signal)) => f(*signal),
                None => return,
            }
        }
    });
}

/// True for the first Flix Desk, which stays the one until it ends. A second
/// one only brings the first one's window up.
pub fn enter(tray: bool) -> bool {
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 0, wide("Local\\GlassBar").as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        CloseHandle(mutex);
        if !tray {
            let show = event("Show");
            SetEvent(show);
            CloseHandle(show);
        }
    }
    false
}

pub fn autostart() -> bool {
    let mut size = 0;
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide(NAME).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut size)
            == ERROR_SUCCESS
    }
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    let code = unsafe {
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let value = wide(&format!("\"{}\" --tray", exe.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide(NAME).as_ptr(), REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32)
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide(NAME).as_ptr())
        }
    };
    crate::early::keep();
    if code == ERROR_SUCCESS || !on && !autostart() { Ok(()) } else { Err(format!("registry error {code}")) }
}

/// At sign-in Flix Desk can be there before the taskbar is.
pub fn await_taskbar() {
    for _ in 0..600 {
        if unsafe { !FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()).is_null() } {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Has Windows put Start in the corner while the programs are in the middle by
/// themselves. How it was before is kept in `dir` and comes back after.
pub fn corner(dir: &Path, on: bool) {
    let (key, name) = (wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"), wide("TaskbarAl"));
    let set = |value: Option<u32>| unsafe {
        match value {
            Some(v) => RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_DWORD, (&raw const v).cast(), 4),
            None => RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()),
        };
        SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, wide("TraySettings").as_ptr() as isize);
    };
    let before = dir.join("taskbar-align.txt");
    if on {
        let (mut now, mut size) = (0u32, 4u32);
        let there = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut now).cast(), &mut size) } == ERROR_SUCCESS;
        if there && now == 0 || !before.exists() && std::fs::write(&before, if there { now.to_string() } else { String::new() }).is_err() {
            return;
        }
        set(Some(0));
    } else if let Ok(value) = std::fs::read_to_string(&before) {
        set(value.parse().ok());
        let _ = std::fs::remove_file(before);
    }
}

/// The installer leaves it next to FlixDesk.exe.
fn uninstaller() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.with_file_name("Uninstall Flix Desk.exe");
    path.is_file().then_some(path)
}

pub fn installed() -> bool {
    uninstaller().is_some()
}

pub fn uninstall() -> Result<(), String> {
    let path = uninstaller().ok_or("no uninstaller")?;
    Command::new(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}
