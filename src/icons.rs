//! The icons on Windows' desktop, for what lies over them: where an icon is
//! below a widget, the icon has the mouse, and is seen through the glass.
use crate::process::wide;
use windows::core::Interface;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, IServiceProvider, CLSCTX_ALL};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{IFolderView2, IShellBrowser, IShellWindows, SID_STopLevelBrowser, ShellWindows, FOLDERVIEWMODE, SVGIO_ALLVIEW, SWC_DESKTOP, SWFO_NEEDDISPATCH};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Left, top, right and bottom on the screen: the icon with its name.
pub type Place = [i32; 4];

/// The list that Explorer keeps them in.
#[derive(Default)]
pub struct Icons {
    view: Option<(IFolderView2, HWND)>,
    read: u32,
}

impl Icons {
    /// Asks only while somebody can be moving them: with the desktop in
    /// front, and after the mouse or the keyboard was used.
    pub fn stirred(&self) -> bool {
        let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe {
            let mut class = [0u16; 16];
            let n = GetClassNameW(GetForegroundWindow(), class.as_mut_ptr(), class.len() as i32);
            let class = String::from_utf16_lossy(&class[..n as usize]);
            // A second more: the icon gets there after the button is let go.
            (class == "Progman" || class == "WorkerW") && GetLastInputInfo(&mut last) != 0 && last.dwTime.wrapping_sub(self.read).wrapping_add(1000) as i32 > 0
        }
    }

    /// `None` while Explorer has no desktop, as when it is restarted.
    pub fn places(&mut self) -> Option<Vec<Place>> {
        self.read = unsafe { GetTickCount() };
        if self.view.as_ref().is_none_or(|(_, list)| unsafe { IsWindow(*list) } == 0) {
            self.view = unsafe { open() };
        }
        let (view, list) = self.view.as_ref()?;
        let places = unsafe { places(view, *list) };
        if places.is_none() {
            self.view = None;
        }
        places
    }
}

unsafe fn open() -> Option<(IFolderView2, HWND)> {
    let shells: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
    let mut window = 0;
    let desktop = shells.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut window, SWFO_NEEDDISPATCH).ok()?;
    let browser: IShellBrowser = desktop.cast::<IServiceProvider>().ok()?.QueryService(&SID_STopLevelBrowser).ok()?;
    let view = browser.QueryActiveShellView().ok()?;
    let list = FindWindowExW(view.GetWindow().ok()?.0 as HWND, std::ptr::null_mut(), wide("SysListView32").as_ptr(), std::ptr::null());
    (!list.is_null()).then_some((view.cast().ok()?, list))
}

unsafe fn places(view: &IFolderView2, list: HWND) -> Option<Vec<Place>> {
    // "Show desktop icons" is off.
    if IsWindowVisible(list) == 0 {
        return Some(Vec::new());
    }
    let (mut room, mut mode, mut size) = (POINT::default(), FOLDERVIEWMODE(0), 0);
    view.GetSpacing(&mut room).ok()?;
    view.GetViewModeAndIconSize(&mut mode, &mut size).ok()?;
    let mut zero = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
    ClientToScreen(list, &mut zero);
    let mut places = Vec::new();
    for i in 0..view.ItemCount(SVGIO_ALLVIEW).ok()? {
        // One was deleted a moment ago.
        let Ok(item) = view.Item(i) else { continue };
        let at = view.GetItemPosition(item);
        CoTaskMemFree(Some(item as _));
        let Ok(at) = at else { continue };
        // It says where the picture is, in the middle of the icon's room.
        let (left, top) = (zero.x + at.x - (room.x - size) / 2, zero.y + at.y);
        places.push([left, top, left + room.x, top + room.y]);
    }
    Some(places)
}

pub fn holds(place: &Place, x: i32, y: i32) -> bool {
    x >= place[0] && x < place[2] && y >= place[1] && y < place[3]
}

/// The mouse goes through `window` to what is below it, for as long as `here`
/// says so of the pointer, and while a button is held: then something is
/// dragged. Says whether that was so.
pub fn let_through(window: HWND, here: impl Fn(i32, i32) -> bool) -> bool {
    let style = |through: bool| unsafe {
        let now = GetWindowLongPtrW(window, GWL_EXSTYLE);
        // Layered stays: only with it the other one counts for the mouse.
        let new = (now | WS_EX_LAYERED as isize) & !(WS_EX_TRANSPARENT as isize) | if through { WS_EX_TRANSPARENT as isize } else { 0 };
        SetWindowLongPtrW(window, GWL_EXSTYLE, new);
    };
    style(true);
    let (mut dragged, mut still, mut was) = (false, 0u64, (i32::MIN, 0));
    loop {
        // Less often while the mouse rests.
        std::thread::sleep(std::time::Duration::from_millis(12 + (still * 4).min(48)));
        let mut p = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        let (held, known) = unsafe { ([VK_LBUTTON, VK_RBUTTON].iter().any(|k| GetAsyncKeyState(*k as i32) < 0), GetCursorPos(&mut p) != 0) };
        still = if (p.x, p.y) == was { still + 1 } else { 0 };
        dragged |= held && still == 0 && was.0 != i32::MIN;
        was = (p.x, p.y);
        if unsafe { IsWindow(window) } == 0 || !held && !(known && here(p.x, p.y)) {
            break;
        }
    }
    style(false);
    dragged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_has_its_edges() {
        let place = [10, 20, 85, 99];
        assert!(holds(&place, 10, 20) && holds(&place, 84, 98));
        assert!(!holds(&place, 9, 20) && !holds(&place, 85, 20) && !holds(&place, 10, 99));
    }

    /// Needs a desktop, and nobody who holds a mouse button.
    #[test]
    #[ignore]
    fn the_mouse_goes_through_and_comes_back() {
        use std::sync::atomic::{AtomicU32, Ordering};
        let class = wide("STATIC");
        // Above everything, in the corner, for a moment. "STATIC" itself lets the mouse through without SS_NOTIFY.
        let make = || unsafe { CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), std::ptr::null(), WS_POPUP | WS_VISIBLE | 0x100, 300, 300, 40, 40, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null()) };
        let (below, above) = (make(), make());
        let hit = || unsafe { WindowFromPoint(windows_sys::Win32::Foundation::POINT { x: 320, y: 320 }) };
        assert_eq!(hit(), above);
        let turns = AtomicU32::new(0);
        let dragged = let_through(above, |_, _| {
            assert_eq!(hit(), below);
            turns.fetch_add(1, Ordering::Relaxed) < 5
        });
        assert_eq!((turns.load(Ordering::Relaxed), dragged, hit()), (6, false, above));
        unsafe { DestroyWindow(above); DestroyWindow(below) };
    }

    /// Needs a desktop. Shows where the icons are, not which.
    #[test]
    #[ignore]
    fn the_desktop_tells() {
        unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED).unwrap() };
        let mut icons = Icons::default();
        let first = icons.places().unwrap();
        assert!(first.iter().all(|p| p[2] > p[0] && p[3] > p[1]));
        assert_eq!(first, icons.places().unwrap());
        println!("{first:?}");
    }
}
