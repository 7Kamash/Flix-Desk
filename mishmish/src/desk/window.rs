//! Its two windows. One shows it and lets every click through; the other has
//! nothing in it, is as large as its body, and feels the pointer. Neither
//! takes the focus or is on the taskbar, and none is larger than it needs.
use crate::geom::{v, V2};
use std::cell::RefCell;
use std::sync::Once;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreatePolygonRgn, DeleteObject, SetWindowRgn, HRGN, RGN_OR, WINDING};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Something is in the inbox.
pub const ORDERS: u32 = WM_APP + 1;
/// The eyes have seen something, which is in `wParam`.
pub const SEEN: u32 = WM_APP + 2;
/// The pointer has left the window; the headers have this among the controls.
const WM_MOUSELEAVE: u32 = 0x02A3;

/// What the windows were told. They only write it down: whoever runs the
/// messages looks at it afterwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Move,
    Press,
    Release,
    Leave,
    Menu,
    Orders,
    Seen(usize),
    /// Other screens, or another taskbar.
    Screens,
    /// Windows is about to end.
    Save,
}

thread_local! {
    static INPUTS: RefCell<Vec<Input>> = const { RefCell::new(Vec::new()) };
}

pub fn inputs() -> Vec<Input> {
    INPUTS.take()
}

/// Where the pointer is. None while nobody can see the desktop, as when it is
/// locked.
pub fn pointer() -> Option<V2> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) }.ok().map(|_| v(p.x as f32, p.y as f32))
}

/// Whether the button is down that one takes things with. Asked only while a
/// hand has it that began in the window with its bed: its own windows are told.
pub fn pressed() -> bool {
    let left = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } == 0;
    unsafe { GetAsyncKeyState(if left { VK_LBUTTON } else { VK_RBUTTON }.0 as i32) < 0 }
}

fn write(input: Input) {
    INPUTS.with_borrow_mut(|all| {
        // Many moves are one.
        if all.last() != Some(&input) {
            all.push(input);
        }
    });
}

unsafe extern "system" fn told(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_MOUSEMOVE => {
            let mut leave = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut leave);
            write(Input::Move);
        }
        WM_LBUTTONDOWN => {
            SetCapture(window);
            write(Input::Press);
        }
        WM_LBUTTONUP => {
            let _ = ReleaseCapture();
        }
        // Also when something else takes the pointer away.
        WM_CAPTURECHANGED => write(Input::Release),
        WM_MOUSELEAVE => write(Input::Leave),
        WM_RBUTTONUP => write(Input::Menu),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            if let Ok(hand) = LoadCursorW(None, IDC_HAND) {
                SetCursor(Some(hand));
            }
            return LRESULT(1);
        }
        ORDERS => write(Input::Orders),
        SEEN => write(Input::Seen(w.0)),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => write(Input::Screens),
        WM_QUERYENDSESSION => {
            write(Input::Save);
            return LRESULT(1);
        }
        // It has the size it wants on every screen.
        WM_DPICHANGED | WM_ERASEBKGND => {}
        _ => return DefWindowProcW(window, message, w, l),
    }
    LRESULT(0)
}

unsafe extern "system" fn shown(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_DPICHANGED | WM_ERASEBKGND => LRESULT(0),
        _ => DefWindowProcW(window, message, w, l),
    }
}

/// Where a window is, in whole pixels: left, top, wide, high.
pub type Box4 = (i32, i32, i32, i32);

pub struct Windows {
    pub show: HWND,
    pub feel: HWND,
    pub at: Box4,
    visible: bool,
    /// The lines around it that feel the pointer, from the corner of the
    /// window.
    body: Vec<Vec<POINT>>,
}

impl Windows {
    pub fn new() -> Result<Windows> {
        static ONCE: Once = Once::new();
        const SHOW: PCWSTR = w!("Mishmish");
        const FEEL: PCWSTR = w!("Mishmish.Touch");
        unsafe {
            let here = GetModuleHandleW(None)?.into();
            ONCE.call_once(|| {
                for (name, procedure) in [(SHOW, shown as unsafe extern "system" fn(_, _, _, _) -> _), (FEEL, told)] {
                    RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(procedure), hInstance: here, lpszClassName: name, ..Default::default() });
                }
            });
            let aside = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
            let make = |style, name| CreateWindowExW(style, name, PCWSTR::null(), WS_POPUP, 0, 0, 1, 1, None, None, Some(here), None);
            let show = make(aside | WS_EX_LAYERED | WS_EX_TRANSPARENT, SHOW)?;
            SetLayeredWindowAttributes(show, COLORREF(0), 255, LWA_ALPHA)?;
            let feel = make(aside, FEEL)?;
            Ok(Windows { show, feel, at: (0, 0, 1, 1), visible: false, body: Vec::new() })
        }
    }

    /// Both at once, so that nobody sees one without the other.
    pub fn place(&mut self, at: Box4) {
        if at == self.at && self.visible {
            return;
        }
        let mut how = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOREDRAW | SWP_NOCOPYBITS;
        if (at.2, at.3) == (self.at.2, self.at.3) {
            how |= SWP_NOSIZE;
        }
        if !self.visible {
            how = (how & !SWP_NOZORDER) | SWP_SHOWWINDOW;
        }
        (self.at, self.visible) = (at, true);
        let (x, y, wide, high) = at;
        unsafe {
            let both = BeginDeferWindowPos(2)
                .and_then(|all| DeferWindowPos(all, self.show, Some(HWND_TOPMOST), x, y, wide, high, how))
                .and_then(|all| DeferWindowPos(all, self.feel, Some(self.show), x, y, wide, high, how))
                .and_then(|all| EndDeferWindowPos(all));
            if both.is_err() {
                for window in [self.show, self.feel] {
                    let _ = SetWindowPos(window, Some(HWND_TOPMOST), x, y, wide, high, how);
                }
            }
        }
    }

    /// In front of everything again, as the taskbar wants to be, too.
    pub fn raise(&self) {
        if self.visible {
            for window in [self.feel, self.show] {
                let _ = unsafe { SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOREDRAW) };
            }
        }
    }

    pub fn hide(&mut self) {
        if std::mem::take(&mut self.visible) {
            for window in [self.feel, self.show] {
                let _ = unsafe { ShowWindow(window, SW_HIDE) };
            }
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Without lines all of it would feel the pointer.
    pub fn has_shape(&self) -> bool {
        !self.body.is_empty()
    }

    /// Only within these lines it feels the pointer.
    pub fn shape(&mut self, lines: Vec<Vec<POINT>>) {
        let off = |a: &Vec<Vec<POINT>>, b: &Vec<Vec<POINT>>| a.iter().flatten().zip(b.iter().flatten()).any(|(a, b)| (a.x - b.x).abs() > 3 || (a.y - b.y).abs() > 3);
        if lines.is_empty() || lines.len() == self.body.len() && !off(&lines, &self.body) {
            return;
        }
        unsafe {
            let mut all: Option<HRGN> = None;
            for line in &lines {
                let one = CreatePolygonRgn(line, WINDING);
                if one.is_invalid() {
                    continue;
                }
                match all {
                    Some(all) => {
                        CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
                        let _ = DeleteObject(one.into());
                    }
                    None => all = Some(one),
                }
            }
            // It belongs to the window from now on.
            if all.is_none() || SetWindowRgn(self.feel, all, false) == 0 {
                return;
            }
        }
        self.body = lines;
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        for window in [self.feel, self.show] {
            let _ = unsafe { DestroyWindow(window) };
        }
        INPUTS.take();
    }
}
