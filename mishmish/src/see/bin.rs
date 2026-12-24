//! Where the recycle bin and the folders lie on the desktop: only that. The
//! desktop is asked as any program may, by its own interface (`IFolderView`);
//! what is in them, and how they are called, is nobody's business.
use crate::world::{rect, Bins, Rect};
use windows::core::{Interface, Result};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IServiceProvider, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_STREAM};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, STRRET};
use windows::Win32::UI::Shell::{IFolderView2, IShellBrowser, IShellFolder, IShellWindows, SID_STopLevelBrowser, ShellWindows, StrRetToBufW, SHGDN_FORPARSING, SVGIO_ALLVIEW, SWC_DESKTOP, SWFO_NEEDDISPATCH};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, IsWindowVisible};

/// The name of the bin, on every computer and in every language.
const BIN: &str = "645FF040-5081-101B-9F08-00AA002F954E";
/// Nobody needs more folders than that.
const MOST: usize = 60;

/// Tells where they are, in pixels of the desktop. Another program answers
/// that, so nobody waits for it here.
pub fn find(tell: impl FnOnce(Bins) + Send + 'static) {
    let look = || unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let begun = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok();
        let found = look();
        if begun {
            CoUninitialize();
        }
        tell(found.unwrap_or_default());
    };
    let _ = std::thread::Builder::new().name("mishmish-bin".into()).stack_size(256 << 10).spawn(look);
}

fn look() -> Result<Bins> {
    let mut found = Bins::default();
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let mut window = 0;
        let desktop = windows.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut window, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let shown = browser.QueryActiveShellView()?;
        // Somebody may have hidden all of them.
        let list = FindWindowExW(Some(shown.GetWindow()?), None, windows::core::w!("SysListView32"), None)?;
        if !IsWindowVisible(list).as_bool() {
            return Ok(found);
        }
        let view: IFolderView2 = shown.cast()?;
        let folder: IShellFolder = view.GetFolder()?;
        for i in 0..view.ItemCount(SVGIO_ALLVIEW)? {
            let item = view.Item(i)?;
            // One that has just gone is no reason to miss the others.
            if let Ok(what) = kind(&folder, item) {
                let at = view.GetItemPosition(item).and_then(|at| place(&view, list, at));
                match (what, at) {
                    (Kind::Bin, Ok(at)) => found.bin = Some(at),
                    (Kind::Folder, Ok(at)) if found.folders.len() < MOST => found.folders.push(at),
                    _ => {}
                }
            }
            CoTaskMemFree(Some(item as *const _));
        }
    }
    Ok(found)
}

enum Kind {
    Bin,
    Folder,
    Other,
}

unsafe fn kind(folder: &IShellFolder, item: *const ITEMIDLIST) -> Result<Kind> {
    let mut is = (SFGAO_FOLDER | SFGAO_FILESYSTEM | SFGAO_STREAM).0;
    folder.GetAttributesOf(&[item], &mut is)?;
    let has = |what: u32| is & what != 0;
    if !has(SFGAO_FOLDER.0) {
        return Ok(Kind::Other);
    }
    // An archive says it is a folder too.
    if has(SFGAO_FILESYSTEM.0) {
        return Ok(if has(SFGAO_STREAM.0) { Kind::Other } else { Kind::Folder });
    }
    let mut name = STRRET::default();
    folder.GetDisplayNameOf(item, SHGDN_FORPARSING, &mut name)?;
    let mut text = [0u16; 300];
    StrRetToBufW(&mut name, Some(item), &mut text)?;
    let long = text.iter().position(|c| *c == 0).unwrap_or(text.len());
    Ok(if String::from_utf16_lossy(&text[..long]).to_uppercase().contains(BIN) { Kind::Bin } else { Kind::Other })
}

unsafe fn place(view: &IFolderView2, list: HWND, at: POINT) -> Result<Rect> {
    let (mut mode, mut size) = (Default::default(), 48);
    let _ = view.GetViewModeAndIconSize(&mut mode, &mut size);
    on_screen(list, at, size.clamp(16, 256) * GetDpiForWindow(list).max(96) as i32 / 96)
}

/// Where one reads from the right, a window counts from there too, and what
/// was its left corner is the right one.
unsafe fn on_screen(window: HWND, at: POINT, wide: i32) -> Result<Rect> {
    let (mut a, mut b) = (at, POINT { x: at.x + wide, y: at.y + wide });
    ClientToScreen(window, &mut a).ok()?;
    ClientToScreen(window, &mut b).ok()?;
    Ok(rect(a.x.min(b.x) as f32, a.y.min(b.y) as f32, a.x.max(b.x) as f32, a.y.max(b.y) as f32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_EX_LAYOUTRTL, WS_POPUP};

    /// As the desktop is in Arabic. Nobody gets to see these windows.
    #[test]
    fn a_desktop_that_begins_on_the_right_is_understood() {
        let there = |style: WINDOW_EX_STYLE| unsafe {
            let window = CreateWindowExW(style, windows::core::w!("STATIC"), None, WS_POPUP, 100, 100, 400, 300, None, None, None, None).unwrap();
            let at = on_screen(window, POINT { x: 10, y: 20 }, 48).unwrap();
            DestroyWindow(window).unwrap();
            at
        };
        assert_eq!(there(WINDOW_EX_STYLE(0)), rect(110.0, 120.0, 158.0, 168.0));
        let right = there(WS_EX_LAYOUTRTL);
        assert!((right.right - 490.0).abs() <= 1.0 && (right.left - 442.0).abs() <= 1.0, "{right:?}");
        assert_eq!((right.top, right.bottom), (120.0, 168.0));
    }

    /// Whoever has hidden them gets nothing, and that is right too.
    #[test]
    #[ignore = "asks the real desktop"]
    fn they_are_found_on_this_desktop() {
        let (tell, told) = std::sync::mpsc::channel();
        let begun = std::time::Instant::now();
        super::find(move |bins| tell.send(bins).unwrap());
        let bins = told.recv_timeout(std::time::Duration::from_secs(5)).expect("an answer");
        println!("the bin at {:?} and {} folders after {:?}", bins.bin, bins.folders.len(), begun.elapsed());
        bins.folders.iter().for_each(|at| println!("  {at:?}"));
    }
}
