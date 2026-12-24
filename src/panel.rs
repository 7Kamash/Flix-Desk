//! The program's own window. Its size and the size of what is in it are two
//! things: dragged at an edge, the window has more or less room and the page
//! fits itself into it, while its words stay as large as they are.
//!
//! The page is a little slower than the edge, and until it has been drawn again
//! Windows shows the last picture of it from the left. In Arabic the menu is on
//! the right and would tremble. So there the inside of the window is as wide as
//! the widest screen, ends at the right edge and reaches out of sight on the
//! left: its size stays the same, and the page is told how much of it is seen.
use std::cell::Cell;
use std::sync::mpsc::{channel, Sender};
use tauri::WebviewWindow;
use windows::Win32::Foundation::RECT as Bounds;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::{ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The window's size as it was designed, and the least that the page fits into:
/// in the page's own pixels, as all sizes that are kept.
pub const PANEL: (u32, u32) = (1220, 840);
pub const LEAST: (u32, u32) = (980, 640);
/// How large the words are, in percent of what suits the screen.
pub const SIZES: (u32, u32) = (80, 150);

/// A screen without its taskbar, at 100 %, and its scaling.
#[derive(Clone, Copy)]
struct Room {
    w: f64,
    h: f64,
    scale: f64,
}

impl Room {
    fn of(window: HWND) -> Option<(Self, RECT)> {
        let mut about = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..unsafe { std::mem::zeroed() } };
        if unsafe { GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut about) } == 0 {
            return None;
        }
        let (r, scale) = (about.rcWork, unsafe { GetDpiForWindow(window) }.max(96) as f64 / 96.0);
        Some((Self { w: (r.right - r.left) as f64 / scale, h: (r.bottom - r.top) as f64 / scale, scale }, r))
    }

    /// How large everything is drawn here when nobody asks for more or less:
    /// about two thirds of an HD screen, more of a smaller one so that it can
    /// still be read, and larger only where it would get lost.
    fn suits(self) -> f64 {
        let (w, h) = (PANEL.0 as f64, PANEL.1 as f64);
        let least = (0.95 / self.scale).clamp(0.62, 0.72);
        (self.w * 0.62 / w).min(self.h * 0.72 / h).clamp(least, 1.0).max((self.h * 0.5 / h).min(1.5))
    }

    /// The same for words of this size, as long as the smallest window has room.
    fn zoom(self, size: u32) -> f64 {
        (self.suits() * size as f64 / 100.0).min(self.w / LEAST.0 as f64).min(self.h / LEAST.1 as f64)
    }

    /// A size of the page in pixels of this screen, and no larger than the screen.
    fn pixels(self, (w, h): (u32, u32), zoom: f64) -> (i32, i32) {
        let side = |n: u32, least: u32, most: f64| ((n as f64 * zoom).min(most).max(least as f64 * zoom) * self.scale).round() as i32;
        (side(w, LEAST.0, self.w * 0.96), side(h, LEAST.1, self.h * 0.94))
    }
}

/// As large as this around its middle, and all of it on the screen.
fn around(r: RECT, (w, h): (i32, i32), area: RECT) -> RECT {
    let x = ((r.left + r.right - w) / 2).min(area.right - w).max(area.left);
    let y = ((r.top + r.bottom - h) / 2).min(area.bottom - h).max(area.top);
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

struct Frame {
    /// Gives the page its size and its zoom at once.
    draw: Box<dyn Fn(i32, i32, f64)>,
    /// Tells the page how wide it is, in its own pixels.
    tell: Box<dyn Fn(f64)>,
    /// The page begins on the right.
    right: Cell<bool>,
    seen: Cell<i32>,
    /// Someone has given the window another size, in the page's pixels.
    told: Sender<(u32, u32)>,
    size: Cell<u32>,
    zoom: Cell<f64>,
    before: Cell<(i32, i32)>,
}

impl Frame {
    fn scaled(&self, window: HWND) -> f64 {
        self.zoom.get() * unsafe { GetDpiForWindow(window) }.max(96) as f64 / 96.0
    }

    fn measure(&self, window: HWND) {
        if let Some((room, _)) = Room::of(window) {
            self.zoom.set(room.zoom(self.size.get()));
        }
    }

    fn draw(&self, window: HWND) {
        let mut r: RECT = unsafe { std::mem::zeroed() };
        unsafe { GetClientRect(window, &mut r) };
        if r.right > 0 && r.bottom > 0 {
            (self.draw)(r.right, r.bottom, self.zoom.get());
            (self.tell)(seen(window) as f64 / self.scaled(window));
        }
    }
}

/// As wide as the widest screen.
fn widest() -> i32 {
    unsafe extern "system" fn one(monitor: HMONITOR, _: HDC, r: *mut RECT, most: LPARAM) -> BOOL {
        let (r, most, _) = (&*r, &mut *(most as *mut i32), monitor);
        *most = (*most).max(r.right - r.left);
        1
    }
    let mut most = 0i32;
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(one), &raw mut most as LPARAM) };
    most
}

/// How much of the inside is seen: from the left edge of the frame that Windows drew.
fn seen(window: HWND) -> i32 {
    let (mut r, mut all): (RECT, RECT) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
    unsafe {
        GetClientRect(window, &mut r);
        DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut all).cast(), size_of::<RECT>() as u32);
    }
    let mut corner = POINT { x: r.right, y: 0 };
    unsafe { ClientToScreen(window, &mut corner) };
    (corner.x - all.left).min(r.right)
}

fn place(window: HWND) -> RECT {
    let mut r = unsafe { std::mem::zeroed() };
    unsafe { GetWindowRect(window, &mut r) };
    r
}

/// The page begins on the right, or on the left.
const SIDE: u32 = WM_APP + 0xF13;
/// How wide the page is, in thousandths of its pixels.
const WIDE: u32 = SIDE + 1;
/// Words of this size, in percent.
const FIT: u32 = WM_APP + 0xF11;
/// The window's own size, in the page's pixels: before it is shown.
const OPEN: u32 = FIT + 1;

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, frame: usize) -> LRESULT {
    let own = frame as *mut Frame;
    let frame = &*own;
    match message {
        // While the Start menu is kept open (src/hold.rs).
        WM_MOUSEACTIVATE if GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE != 0 => return MA_NOACTIVATE as LRESULT,
        WM_GETMINMAXINFO => {
            let done = DefSubclassProc(window, message, w, l);
            let (least, by) = (&mut (*(l as *mut MINMAXINFO)).ptMinTrackSize, frame.scaled(window));
            (least.x, least.y) = ((LEAST.0 as f64 * by).round() as i32, (LEAST.1 as f64 * by).round() as i32);
            return done;
        }
        WIDE => return (seen(window) as f64 / frame.scaled(window) * 1000.0) as LRESULT,
        WM_ENTERSIZEMOVE => {
            let r = place(window);
            frame.before.set((r.right - r.left, r.bottom - r.top));
        }
        WM_EXITSIZEMOVE => {
            let (r, by) = (place(window), frame.scaled(window));
            let now = (r.right - r.left, r.bottom - r.top);
            // Pushed to the side or the top of the screen, it keeps the size it had for the next time.
            if now != frame.before.get() && IsZoomed(window) == 0 && IsWindowArranged(window) == 0 {
                let _ = frame.told.send(((now.0 as f64 / by).round() as u32, (now.1 as f64 / by).round() as u32));
            }
        }
        FIT => {
            frame.size.set(w as u32);
            frame.measure(window);
            frame.draw(window);
            // Larger words need a larger window at least.
            let (r, by) = (place(window), frame.scaled(window));
            let (cx, cy) = ((r.right - r.left).max((LEAST.0 as f64 * by).round() as i32), (r.bottom - r.top).max((LEAST.1 as f64 * by).round() as i32));
            if let (true, Some((_, area))) = ((cx, cy) != (r.right - r.left, r.bottom - r.top) && IsIconic(window) == 0 && IsZoomed(window) == 0, Room::of(window)) {
                let r = around(r, (cx, cy), area);
                SetWindowPos(window, std::ptr::null_mut(), r.left, r.top, cx, cy, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            return 0;
        }
        OPEN => {
            if let Some((room, area)) = Room::of(window) {
                let r = around(area, room.pixels((w as u32, l as u32), frame.zoom.get()), area);
                SetWindowPos(window, std::ptr::null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            return 0;
        }
        SIDE => {
            if frame.right.replace(w != 0) != (w != 0) {
                SetWindowPos(window, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            }
            return 0;
        }
        WM_NCCALCSIZE if frame.right.get() && IsIconic(window) == 0 => {
            let done = DefSubclassProc(window, message, w, l);
            // The first rectangle, in both forms of this message.
            let inside = &mut *(l as *mut RECT);
            inside.left = inside.left.min(inside.right - widest());
            return done;
        }
        WM_WINDOWPOSCHANGED if IsIconic(window) == 0 => {
            let done = DefSubclassProc(window, message, w, l);
            let now = seen(window);
            if frame.seen.replace(now) != now {
                (frame.tell)(now as f64 / frame.scaled(window));
            }
            return done;
        }
        WM_SIZE if w as u32 != SIZE_MINIMIZED => frame.draw(window),
        WM_DPICHANGED => {
            let done = DefSubclassProc(window, message, w, l);
            frame.measure(window);
            frame.draw(window);
            return done;
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(window, Some(procedure), 1);
            drop(Box::from_raw(own));
        }
        _ => {}
    }
    DefSubclassProc(window, message, w, l)
}

/// Looks after the window's size. Before it is shown. `heard` gets the size
/// that someone has given it: not on the window's thread, which has to go on
/// drawing.
pub fn watch(window: &WebviewWindow, size: u32, right: bool, heard: impl Fn(u32, u32) + Send + 'static) {
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return };
    let (told, news) = channel();
    std::thread::spawn(move || news.iter().for_each(|(w, h)| heard(w, h)));
    // On the thread of the window, which alone can do this.
    let _ = window.with_webview(move |page| unsafe {
        let (hwnd, page) = (hwnd as HWND, page.controller());
        let view = page.CoreWebView2().ok();
        let tell = move |wide: f64| {
            if let Some(view) = &view {
                let _ = view.ExecuteScript(&windows::core::HSTRING::from(format!("window.wide?.({wide})")), None);
            }
        };
        let draw = move |right, bottom, zoom| { let _ = page.SetBoundsAndZoomFactor(Bounds { left: 0, top: 0, right, bottom }, zoom); };
        let frame = Box::new(Frame { draw: Box::new(draw), tell: Box::new(tell), right: Cell::new(false), seen: Cell::new(0), told, size: Cell::new(size), zoom: Cell::new(1.0), before: Cell::new((0, 0)) });
        frame.measure(hwnd);
        SetWindowSubclass(hwnd, Some(procedure), 1, Box::into_raw(frame) as usize);
        SendMessageW(hwnd, SIDE, right as usize, 0);
        let round = DWMWCP_ROUND;
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast(), 4);
    });
}

fn ask(window: &WebviewWindow, message: u32, w: u32, l: u32) {
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return };
    let _ = window.run_on_main_thread(move || unsafe {
        SendMessageW(hwnd as HWND, message, w as usize, l as isize);
    });
}

/// Words of another size.
pub fn fit(window: &WebviewWindow, size: u32) {
    ask(window, FIT, size, 0);
}

/// The page's language begins on the right, or on the left.
pub fn side(window: &WebviewWindow, right: bool) {
    ask(window, SIDE, right as u32, 0);
}

/// How wide the page is that is seen, in its own pixels.
pub fn wide(window: &WebviewWindow) -> f64 {
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return 0.0 };
    let (told, heard) = channel();
    let _ = window.run_on_main_thread(move || { let _ = told.send(unsafe { SendMessageW(hwnd as HWND, WIDE, 0, 0) }); });
    heard.recv().unwrap_or(0) as f64 / 1000.0
}

/// In the middle of the screen, as large as it was left.
pub fn open(window: &WebviewWindow, (w, h): (u32, u32)) {
    ask(window, OPEN, w, h);
}

/// The color of the window's edge, and of what the page has not drawn yet.
pub fn color(window: &WebviewWindow, light: bool) {
    let (edge, back) = if light { (0x00D6_C9C2u32, (0xF3, 0xF4, 0xF7)) } else { (0x0050_4337, (0x0B, 0x0D, 0x12)) };
    let _ = window.set_background_color(Some(tauri::window::Color(back.0, back.1, back.2, 255)));
    if let Ok(hwnd) = window.hwnd() {
        unsafe { DwmSetWindowAttribute(hwnd.0 as HWND, DWMWA_BORDER_COLOR as u32, (&raw const edge).cast(), 4) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screens people have: width and height, scaling.
    const SCREENS: [(u32, u32, f64); 11] = [(1366, 768, 1.0), (1366, 768, 1.25), (1920, 1080, 1.0), (1920, 1080, 1.25), (1920, 1080, 1.5), (2560, 1440, 1.0), (2560, 1440, 1.25), (3840, 2160, 1.0), (3840, 2160, 1.5), (3840, 2160, 2.0), (5120, 1440, 1.0)];

    fn room((w, h, scale): (u32, u32, f64)) -> Room {
        Room { w: w as f64 / scale, h: h as f64 / scale - 48.0, scale }
    }

    #[test]
    fn the_window_suits_the_screen() {
        for s in SCREENS {
            let (r, (w, h, scale)) = (room(s), s);
            let (z, (pw, ph)) = (r.zoom(100), r.pixels(PANEL, r.zoom(100)));
            println!("{w}x{h} at {scale}: zoom {z:.2}, {pw}x{ph}");
            assert!((pw as f64) < 0.9 * w as f64 && (ph as f64) < 0.92 * h as f64 && z * scale >= 0.7);
        }
        assert_eq!(Room { w: 5120.0, h: 1404.0, scale: 1.0 }.zoom(100), 1.0);
    }

    #[test]
    fn the_smallest_window_fits_with_words_of_any_size() {
        for s in SCREENS {
            for size in SIZES.0..=SIZES.1 {
                let (r, z) = (room(s), room(s).zoom(size));
                let (w, h) = r.pixels((10, 10), z);
                assert!(w as f64 <= r.w * r.scale + 1.0 && h as f64 <= r.h * r.scale + 1.0, "{s:?} at {size}: {w}x{h}");
                assert!((w as f64 / z / r.scale - LEAST.0 as f64).abs() < 1.5);
            }
        }
    }

    #[test]
    fn it_opens_as_it_was_left_and_on_the_screen() {
        let r = Room { w: 5120.0, h: 1392.0, scale: 1.0 };
        assert_eq!(r.pixels((1700, 1000), 1.0), (1700, 1000));
        assert_eq!(r.pixels((9000, 9000), 1.0), (4915, 1308));
        let area = RECT { left: 0, top: 0, right: 2560, bottom: 1392 };
        for (x, y) in [(-300, -200), (0, 0), (2000, 1200)] {
            let r = around(RECT { left: x, top: y, right: x + 1220, bottom: y + 840 }, (1464, 1008), area);
            assert!(r.left >= 0 && r.top >= 0 && r.right <= area.right && r.bottom <= area.bottom && r.right - r.left == 1464, "from {x},{y}");
        }
    }
}
