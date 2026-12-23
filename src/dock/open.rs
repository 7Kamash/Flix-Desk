//! What a click does: opens things, and brings windows of running programs up.
use super::icons::{expand, scheme, BIN};
use crate::process::{image_path, wide};
use crate::settings::DockItem;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The programs that run: the path of each, in small letters, or only its name
/// if that is all Windows tells.
#[derive(Default)]
pub struct Programs(HashMap<u32, String>);

impl Programs {
    /// Only asks about the ones that are new, and for all the names only when
    /// Windows doesn't tell where one of them is.
    pub fn refresh(&mut self, now: &[u32]) {
        self.0.retain(|pid, _| now.contains(pid));
        let mut names = None;
        for pid in now {
            self.0.entry(*pid).or_insert_with(|| {
                let path = image_path(*pid).or_else(|| names.get_or_insert_with(self::names).remove(pid));
                path.unwrap_or_default().to_lowercase()
            });
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.values().any(|path| path.ends_with(name))
    }
}

fn names() -> HashMap<u32, String> {
    let mut all = HashMap::new();
    unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(list, &mut entry);
        while more != 0 {
            let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            all.insert(entry.th32ProcessID, String::from_utf16_lossy(&entry.szExeFile[..end]));
            more = Process32NextW(list, &mut entry);
        }
        CloseHandle(list);
    }
    all
}

/// Which programs belong to an item.
pub struct Owner {
    /// The item's own path, as it is written there.
    pub path: String,
    /// Its program itself.
    exact: String,
    /// The folder below which its other programs are, if no other item
    /// shares it.
    below: Option<String>,
    /// An app from the Store: both ends of its folder's name.
    package: Option<(String, String)>,
    steam: Option<u32>,
}

fn folder(path: &str) -> &str {
    path.rfind('\\').map_or("", |i| &path[..i + 1])
}

impl Owner {
    pub fn all(items: &[DockItem]) -> Vec<Self> {
        items.iter().filter_map(|item| Self::of(item, items)).collect()
    }

    pub fn of(item: &DockItem, all: &[DockItem]) -> Option<Self> {
        let path = expand(&item.path).to_lowercase();
        let mut owner = Owner { path: item.path.clone(), exact: String::new(), below: None, package: None, steam: None };
        if let Some(id) = path.strip_prefix("steam://rungameid/") {
            owner.steam = id.trim_matches('/').parse().ok();
            return owner.steam.map(|_| owner);
        }
        if let Some((_, app)) = path.rsplit_once('\\').filter(|(_, app)| app.contains('!')) {
            let (name, publisher) = app.split('!').next()?.rsplit_once('_')?;
            owner.package = Some((format!("\\windowsapps\\{name}_"), format!("__{publisher}\\")));
            return Some(owner);
        }
        if !path.ends_with(".exe") || scheme(&path).is_some() {
            return None;
        }
        let own = folder(&path).to_owned();
        let shared = own.matches('\\').count() < 3
            || own.contains("\\steamapps\\")
            || own.starts_with(&expand("%SystemRoot%\\").to_lowercase())
            || all.iter().map(|i| expand(&i.path).to_lowercase()).any(|p| p.starts_with(&own) && p != path);
        owner.below = (!shared).then_some(own);
        owner.exact = path;
        Some(owner)
    }

    fn owns(&self, path: &str) -> bool {
        self.exact == path
            || self.below.as_ref().is_some_and(|below| path.starts_with(below))
            || self.package.as_ref().is_some_and(|(start, end)| path.contains(start) && path.contains(end))
    }

    /// Its own program runs, or another one of its has a window.
    pub fn runs(&self, programs: &Programs, windows: &[Window]) -> bool {
        if let Some(id) = self.steam {
            return steam_runs(id);
        }
        let name = self.exact.rsplit('\\').next().unwrap_or("");
        let own = !name.is_empty() && programs.0.values().any(|path| *path == self.exact || path == name);
        own || windows.iter().any(|w| programs.0.get(&w.pid).is_some_and(|path| self.owns(path)))
    }

    /// From the front to the back.
    pub fn windows(&self) -> Vec<Window> {
        let mut known = HashMap::new();
        let mut list = windows();
        list.retain(|w| self.owns(known.entry(w.pid).or_insert_with(|| image_path(w.pid).unwrap_or_default().to_lowercase())));
        list
    }
}

/// Steam notes in the registry which of its games are open.
fn steam_runs(id: u32) -> bool {
    let (mut on, mut size) = (0u32, 4u32);
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(&format!("Software\\Valve\\Steam\\Apps\\{id}")).as_ptr(), wide("Running").as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut on).cast(), &mut size)
    };
    read == ERROR_SUCCESS && on == 1
}

#[derive(Clone)]
pub struct Window {
    pub handle: isize,
    pub pid: u32,
}

impl Window {
    pub fn title(&self) -> String {
        let mut text = [0u16; 200];
        let n = unsafe { GetWindowTextW(self.handle as HWND, text.as_mut_ptr(), text.len() as i32) };
        String::from_utf16_lossy(&text[..n as usize])
    }

    pub fn front(&self) {
        let window = self.handle as HWND;
        unsafe {
            if IsIconic(window) != 0 {
                ShowWindowAsync(window, SW_RESTORE);
            }
            SetForegroundWindow(window);
        }
    }

    pub fn is_front(&self) -> bool {
        unsafe {
            let front = GetForegroundWindow();
            !front.is_null() && IsIconic(self.handle as HWND) == 0 && (front as isize == self.handle || GetAncestor(front, GA_ROOTOWNER) as isize == self.handle)
        }
    }

    pub fn minimise(&self) {
        unsafe { ShowWindowAsync(self.handle as HWND, SW_MINIMIZE) };
    }

    pub fn close(&self) {
        unsafe { PostMessageW(self.handle as HWND, WM_CLOSE, 0, 0) };
    }
}

fn cloaked(window: HWND) -> bool {
    let mut on = 0u32;
    unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&raw mut on).cast(), 4) };
    on != 0
}

/// The windows that Windows' own taskbar would show.
pub fn windows() -> Vec<Window> {
    unsafe extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let shown = IsWindowVisible(window) != 0
            && (style & WS_EX_APPWINDOW != 0 || (GetWindow(window, GW_OWNER).is_null() && style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0))
            && GetWindowTextLengthW(window) > 0;
        if shown && !cloaked(window) {
            let mut pid = 0;
            GetWindowThreadProcessId(window, &mut pid);
            (*(list as *mut Vec<Window>)).push(Window { handle: window as isize, pid });
        }
        1
    }
    let mut list: Vec<Window> = Vec::new();
    unsafe { EnumWindows(Some(add), &raw mut list as LPARAM) };
    list
}

/// The screens, by their handle, that a maximised window fills.
pub fn filled() -> Vec<isize> {
    unsafe extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        if IsZoomed(window) != 0 && IsWindowVisible(window) != 0 && IsIconic(window) == 0 && !cloaked(window) {
            (*(list as *mut Vec<isize>)).push(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) as isize);
        }
        1
    }
    let mut list: Vec<isize> = Vec::new();
    unsafe { EnumWindows(Some(add), &raw mut list as LPARAM) };
    list
}

/// The place of the window the person works in.
pub fn front_rect() -> Option<RECT> {
    unsafe {
        let front = GetForegroundWindow();
        let desktop = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&crate::battery::class_of(front).as_str());
        if front.is_null() || desktop || IsIconic(front) != 0 { None } else { crate::battery::rect_of(front) }
    }
}

/// Runs on a thread of its own: a slow disk or Windows' question about
/// administrator rights would hold the dock up.
pub fn apart(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        f();
        CoUninitialize();
    });
}

pub fn launch(item: &DockItem, extra: Option<String>, admin: bool) {
    let path = expand(&item.path);
    let args = [expand(&item.args), extra.unwrap_or_default()].join(" ").trim().to_owned();
    let dir = match expand(&item.dir) {
        dir if !dir.is_empty() => dir,
        _ if scheme(&path).is_some() || !path.contains(":\\") => String::new(),
        _ => folder(&path).to_owned(),
    };
    apart(move || unsafe {
        let (verb, path, args, dir) = (wide("runas"), wide(&path), wide(&args), wide(&dir));
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC;
        if admin {
            info.lpVerb = verb.as_ptr();
        }
        info.lpFile = path.as_ptr();
        info.lpParameters = args.as_ptr();
        if dir.len() > 1 {
            info.lpDirectory = dir.as_ptr();
        }
        info.nShow = SW_SHOWNORMAL;
        AllowSetForegroundWindow(ASFW_ANY);
        ShellExecuteExW(&mut info);
    });
}

/// Shows a file in its folder.
pub fn reveal(item: &DockItem) {
    let path = expand(&item.path);
    apart(move || unsafe {
        let args = wide(&format!("/select,\"{path}\""));
        ShellExecuteW(std::ptr::null_mut(), std::ptr::null(), wide("explorer.exe").as_ptr(), args.as_ptr(), std::ptr::null(), SW_SHOWNORMAL);
    });
}

pub fn is_file(item: &DockItem) -> bool {
    let path = expand(&item.path);
    path.get(1..3) == Some(":\\") && std::path::Path::new(&path).exists()
}

pub fn is_program(item: &DockItem) -> bool {
    let path = expand(&item.path).to_lowercase();
    path.ends_with(".exe") || path.ends_with(".bat") || path.ends_with(".cmd")
}

/// Files can be dropped on it: it opens them, or it is the Recycle Bin.
pub fn takes_files(item: &DockItem) -> bool {
    is_program(item) || item.path == BIN
}

pub fn bin_full() -> bool {
    // The person's own folder of the bin on each drive changes when something
    // comes in or goes out. Asking Windows itself takes a hundred times as long.
    static LAST: Mutex<(Vec<Option<SystemTime>>, bool)> = Mutex::new((Vec::new(), false));
    static WHO: LazyLock<Option<String>> = LazyLock::new(crate::early::person);
    let drives = unsafe { GetLogicalDrives() };
    let mut now = Vec::new();
    for letter in (0..26u8).filter(|n| drives >> n & 1 != 0).map(|n| (b'A' + n) as char) {
        if unsafe { GetDriveTypeW(wide(&format!("{letter}:\\")).as_ptr()) } == DRIVE_FIXED {
            let own = WHO.as_ref().map(|who| format!("{letter}:\\$Recycle.Bin\\{who}"));
            now.push(own.and_then(|path| std::fs::metadata(path).ok()?.modified().ok()));
        }
    }
    let mut last = LAST.lock().unwrap();
    if last.0 != now || !now.iter().any(Option::is_some) {
        *last = (now, ask_bin());
    }
    last.1
}

fn ask_bin() -> bool {
    let mut info: SHQUERYRBINFO = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHQUERYRBINFO>() as u32;
    unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) >= 0 && info.i64NumItems > 0 }
}

/// Windows asks first, as it always does.
pub fn empty_bin() {
    apart(|| unsafe {
        SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), 0);
    });
}

/// Moves files to the Recycle Bin. Windows warns about what can't be kept there.
pub fn throw_away(files: Vec<String>) {
    apart(move || unsafe {
        let list: Vec<u16> = files.iter().flat_map(|f| wide(f)).chain([0]).collect();
        let mut todo: SHFILEOPSTRUCTW = std::mem::zeroed();
        todo.wFunc = FO_DELETE;
        todo.pFrom = list.as_ptr();
        todo.fFlags = (FOF_ALLOWUNDO | FOF_WANTNUKEWARNING) as u16;
        SHFileOperationW(&mut todo);
    });
}

#[cfg(test)]
mod speed {
    use super::*;

    /// By hand: how long each look at the computer takes.
    #[test]
    #[ignore]
    fn looks_are_quick() {
        let items = crate::settings::Settings::load(&crate::setup::dir().join("settings.json")).dock.items;
        let time = |name: &str, f: &mut dyn FnMut()| {
            let since = std::time::Instant::now();
            (0..5).for_each(|_| f());
            println!("{name}: {:.2} ms", since.elapsed().as_secs_f64() * 200.0);
        };
        let mut programs = Programs::default();
        programs.refresh(&crate::process::pids());
        let (mut list, mut owners) = (Vec::new(), Vec::new());
        time("numbers", &mut || drop(crate::process::pids()));
        time("programs, all new", &mut || { programs = Programs::default(); programs.refresh(&crate::process::pids()) });
        time("programs", &mut || programs.refresh(&crate::process::pids()));
        assert_eq!(bin_full(), ask_bin());
        time("bin, asked", &mut || drop(ask_bin()));
        time("bin", &mut || drop(bin_full()));
        time("screens", &mut || drop(crate::battery::screens()));
        time("covered", &mut || drop(crate::battery::covered()));
        time("windows", &mut || list = windows());
        time("owners", &mut || owners = Owner::all(&items));
        time("runs", &mut || drop(owners.iter().filter(|o| o.runs(&programs, &list)).count()));
        println!("{} items, {} programs, {} windows", items.len(), programs.0.len(), list.len());
    }
}
