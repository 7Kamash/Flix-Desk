//! An icon that is dragged off the dock can become a shortcut where it was let
//! go: on the desktop, or in the folder of a window of the Explorer.
use super::icons::{expand, scheme, split};
use crate::battery::class_of;
use crate::process::wide;
use crate::settings::DockItem;
use std::path::{Path, PathBuf};
use windows::core::{Interface, HSTRING};
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, IPersistFile, IServiceProvider, CLSCTX_ALL, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;
use windows_sys::Win32::Foundation::POINT as Point;
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_CREATE, SHCNF_PATHW};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, IsWindowVisible, WindowFromPoint, GA_ROOT};

/// A name for a file, out of the item's.
fn name_of(item: &DockItem) -> String {
    let name: String = item.name.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { ' ' } else { c }).collect();
    let name = name.trim().trim_end_matches('.').trim_end();
    if name.is_empty() { "Flix Desk".into() } else { name.chars().take(120).collect() }
}

/// Nothing that is there already is written over.
fn free(folder: &Path, name: &str, end: &str) -> PathBuf {
    (1..).map(|n| folder.join(if n == 1 { format!("{name}.{end}") } else { format!("{name} ({n}).{end}") })).find(|p| !p.exists()).unwrap()
}

fn write(item: &DockItem, folder: &Path) -> Option<PathBuf> {
    let (path, name) = (expand(&item.path), name_of(item));
    let lower = path.to_lowercase();
    // A shortcut that leads to nothing Flix Desk knows is still a file.
    if let Some(end) = ["lnk", "url"].into_iter().find(|e| lower.ends_with(&format!(".{e}"))) {
        let to = free(folder, &name, end);
        return std::fs::copy(&path, &to).ok().map(|_| to);
    }
    let icon = expand(&item.icon);
    let (file, number) = split(&icon);
    // A picture can be on the dock, but not on a shortcut.
    let icon = [".ico", ".exe", ".dll", ".icl", ".mun"].iter().any(|e| file.to_lowercase().ends_with(e)).then_some((file, number));
    if scheme(&path).is_some() {
        let to = free(folder, &name, "url");
        let icon = icon.map(|(file, n)| format!("IconFile={file}\r\nIconIndex={n}\r\n")).unwrap_or_default();
        return std::fs::write(&to, format!("[InternetShortcut]\r\nURL={path}\r\n{icon}")).ok().map(|_| to);
    }
    let to = free(folder, &name, "lnk");
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        if path.get(1..3) == Some(":\\") || path.starts_with("\\\\") {
            link.SetPath(&HSTRING::from(&path)).ok()?;
            let own = Path::new(&path).parent().filter(|_| lower.ends_with(".exe")).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            let dir = expand(&item.dir);
            let _ = link.SetWorkingDirectory(&HSTRING::from(if dir.is_empty() { own } else { dir }));
        } else {
            let mut list: *mut ITEMIDLIST = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(&path), None, &mut list, 0, None).ok()?;
            let set = link.SetIDList(list);
            CoTaskMemFree(Some(list as _));
            set.ok()?;
        }
        if !item.args.is_empty() {
            let _ = link.SetArguments(&HSTRING::from(expand(&item.args)));
        }
        if let Some((file, number)) = icon {
            let _ = link.SetIconLocation(&HSTRING::from(file), number);
        }
        link.cast::<IPersistFile>().ok()?.Save(&HSTRING::from(to.as_os_str()), true).ok()?;
    }
    to.exists().then_some(to)
}

fn view_of(source: &impl Interface) -> Option<IShellView> {
    unsafe { source.cast::<IServiceProvider>().ok()?.QueryService::<IShellBrowser>(&SID_STopLevelBrowser).ok()?.QueryActiveShellView().ok() }
}

/// The folder a window of the Explorer shows, in the tab that is in front.
fn folder_of(window: isize) -> Option<PathBuf> {
    unsafe {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
        for i in 0..all.Count().ok()? {
            let Ok(browser) = all.Item(&VARIANT::from(i)).and_then(|w| w.cast::<IWebBrowser2>()) else { continue };
            if browser.HWND().map(|h| h.0) != Ok(window) {
                continue;
            }
            let Some(view) = view_of(&browser) else { continue };
            if view.GetWindow().map_or(true, |w| IsWindowVisible(w.0) == 0) {
                continue;
            }
            let folder = view.cast::<IFolderView>().ok()?.GetFolder::<IPersistFolder2>().ok()?;
            let list = folder.GetCurFolder().ok()?;
            let mut path = [0u16; 1024];
            let known = SHGetPathFromIDListEx(list, &mut path, GPFIDL_DEFAULT).as_bool();
            CoTaskMemFree(Some(list as _));
            let path = String::from_utf16_lossy(&path[..path.iter().position(|c| *c == 0).unwrap_or(0)]);
            return (known && !path.is_empty()).then(|| path.into());
        }
        None
    }
}

/// Moves the new icon of the desktop to where the hand was.
fn place(file: &Path, at: (i32, i32)) -> Option<()> {
    unsafe {
        let all: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
        let mut window = 0;
        let desktop = all.FindWindowSW(&VARIANT::from(0), &VARIANT::default(), SWC_DESKTOP, &mut window, SWFO_NEEDDISPATCH).ok()?;
        let view = view_of(&desktop)?;
        let mut p = Point { x: at.0, y: at.1 };
        ScreenToClient(view.GetWindow().ok()?.0, &mut p);
        let folder: IFolderView = view.cast().ok()?;
        let mut list: *mut ITEMIDLIST = std::ptr::null_mut();
        SHParseDisplayName(&HSTRING::from(file.as_os_str()), None, &mut list, 0, None).ok()?;
        let item = ILFindLastID(list) as *const ITEMIDLIST;
        // The Explorer learns of the file a moment later.
        let mut done = None;
        for _ in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(120));
            // Half an icon to the left and up: the hand held its middle.
            if folder.SelectAndPositionItems(1, &item, Some(&POINT { x: p.x - 37, y: p.y - 30 }), (SVSI_SELECT.0 | SVSI_DESELECTOTHERS.0 | SVSI_POSITIONITEM.0) as u32).is_ok() {
                done = Some(());
                break;
            }
        }
        CoTaskMemFree(Some(list as _));
        done
    }
}

/// Makes the shortcut. False when there is none, and the item should stay.
pub fn put(item: &DockItem, at: (i32, i32)) -> bool {
    let root = unsafe { GetAncestor(WindowFromPoint(Point { x: at.0, y: at.1 }), GA_ROOT) };
    let class = class_of(root);
    let shown = (class == "CabinetWClass").then(|| folder_of(root as isize)).flatten();
    let desktop = || unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as _));
        text.map(PathBuf::from)
    };
    // Where nothing can be written, such as "This PC", it goes to the desktop.
    let file = shown.as_deref().and_then(|folder| write(item, folder)).or_else(|| write(item, &desktop()?));
    let Some(file) = file else { return false };
    let on_desktop = file.parent() == desktop().as_deref();
    super::open::apart(move || {
        let path = wide(&file.to_string_lossy());
        unsafe { SHChangeNotify(SHCNE_CREATE as i32, SHCNF_PATHW, path.as_ptr().cast(), std::ptr::null()) };
        if on_desktop {
            place(&file, at);
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind of item becomes a file that leads back to it.
    #[test]
    fn an_item_becomes_a_shortcut() {
        unsafe { windows_sys::Win32::System::Com::CoInitializeEx(std::ptr::null(), 2) };
        let folder = std::env::temp_dir().join(format!("flix-desk-out-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let of = |name: &str, path: &str, args: &str, icon: &str| DockItem { name: name.into(), path: path.into(), args: args.into(), icon: icon.into(), ..Default::default() };
        for item in [
            of("Notes: \"a/b\"", "%SystemRoot%\\System32\\notepad.exe", "readme.txt", "%SystemRoot%\\System32\\shell32.dll,3"),
            of("Page", "https://example.com/a?b=1", "", ""),
            of("Bin", "shell:RecycleBinFolder", "", ""),
            of("Folder", "C:\\Windows", "", "C:\\a\\picture.png"),
        ] {
            let file = write(&item, &folder).expect(&item.name);
            assert!(write(&item, &folder).unwrap() != file, "nothing is written over");
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            let back = super::super::drop::from_file(&file.to_string_lossy(), &name);
            println!("{name}: {} {} {}", back.path, back.args, back.icon);
            assert_eq!((back.args.as_str(), back.icon.is_empty()), (item.args.as_str(), !item.icon.contains(".dll")));
            assert!(back.path.eq_ignore_ascii_case(&expand(&item.path)) || back.path.starts_with("shell:"));
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// By hand, with free desktop at that place:
    /// GB_AT=300,800 cargo test lands_on_the_desktop -- --ignored
    #[test]
    #[ignore]
    fn it_lands_on_the_desktop() {
        unsafe { windows_sys::Win32::System::Com::CoInitializeEx(std::ptr::null(), 2) };
        unsafe { windows_sys::Win32::UI::HiDpi::SetThreadDpiAwarenessContext(windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let at = std::env::var("GB_AT").unwrap();
        let (x, y) = at.split_once(',').unwrap();
        let item = DockItem { name: "Flix Desk test".into(), path: "%SystemRoot%\\System32\\notepad.exe".into(), ..Default::default() };
        assert!(put(&item, (x.parse().unwrap(), y.parse().unwrap())));
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}
