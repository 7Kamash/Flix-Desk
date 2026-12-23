//! The size of the program's own window. Everything in it is drawn for one
//! size, and larger or smaller all together: also while someone drags a corner.
//!
//! The page is slower than the pointer. Until the corner is let go, Windows shows
//! a live picture of the window, which is as large as it is to be at each step.
//! The window itself is out of sight, and wide enough for the page to be drawn
//! in three places. The page is drawn again and again in the size it has just been
//! given, each time in the next place. The picture is made of all of them, one
//! upon the other, and only one of them is not empty. So the page changes in one
//! moment from one size to the next, and is sharp in each. Two places would not
//! do: the page says that it is drawn a little before that is seen, and what it
//! has left may still be on the screen.
use crate::process::wide;
use std::cell::{Cell, RefCell};
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use tauri::WebviewWindow;
use windows::Win32::Foundation::RECT as Bounds;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The window's size when everything in it is drawn as it was designed.
pub const PANEL: (f64, f64) = (1220.0, 840.0);
/// In percent of what suits the screen.
pub const SIZES: (u32, u32) = (60, 250);
const PLACES: usize = 3;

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

    /// How large the window is drawn here when nobody asks for more or less:
    /// about two thirds of an HD screen, more of a smaller one so that it can
    /// still be read, and larger only where it would get lost.
    fn suits(self) -> f64 {
        let least = (0.95 / self.scale).clamp(0.62, 0.72);
        (self.w * 0.62 / PANEL.0).min(self.h * 0.72 / PANEL.1).clamp(least, 1.0).max((self.h * 0.5 / PANEL.1).min(1.5))
    }

    fn zoom(self, size: u32) -> f64 {
        (self.suits() * size as f64 / 100.0).min(self.w * 0.96 / PANEL.0).min(self.h * 0.94 / PANEL.1)
    }

    fn size(self, zoom: f64) -> u32 {
        ((zoom / self.suits() * 100.0).round() as u32).clamp(SIZES.0, SIZES.1)
    }

    /// The width of the window in pixels of this screen.
    fn width(self, size: u32) -> i32 {
        (PANEL.0 * self.zoom(size) * self.scale).round() as i32
    }

    /// The size in percent of a window that is as wide as this.
    fn of_width(self, r: RECT) -> u32 {
        self.size((r.right - r.left) as f64 / PANEL.0 / self.scale)
    }

    fn widths(self) -> (i32, i32) {
        (self.width(SIZES.0), self.width(SIZES.1))
    }
}

fn height(width: i32) -> i32 {
    (width as f64 * PANEL.1 / PANEL.0).round() as i32
}

/// What the window becomes while this edge or corner of it is dragged: of the
/// same shape, and all of it on the screen. A corner leaves the opposite one
/// where it was; an edge lets the window grow to both sides of its middle. It
/// rests for a moment at the size that suits the screen.
fn dragged(r: RECT, edge: u32, from: RECT, (least, most): (i32, i32), rest: i32, area: RECT) -> RECT {
    let (w, h) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64);
    let (left, top) = ([WMSZ_LEFT, WMSZ_TOPLEFT, WMSZ_BOTTOMLEFT].contains(&edge), [WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT].contains(&edge));
    let mut most = most;
    let width = match edge {
        WMSZ_LEFT | WMSZ_RIGHT => w,
        WMSZ_TOP | WMSZ_BOTTOM => h * PANEL.0 / PANEL.1,
        _ => {
            // Up or down to the end of the screen, unless it was over it before.
            let free = if top { from.bottom - area.top } else { area.bottom - from.top };
            most = most.min(((free as f64 * PANEL.0 / PANEL.1) as i32).max(from.right - from.left));
            // The nearest place to the pointer on the way of the corner.
            (w * PANEL.0 + h * PANEL.1) / (PANEL.0 * PANEL.0 + PANEL.1 * PANEL.1) * PANEL.0
        }
    };
    let width = if (width - rest as f64).abs() < rest as f64 * 0.012 { rest } else { width.round() as i32 }.min(most).max(least);
    let middle = around(from, width, area);
    let mut r = from;
    if left { r.left = r.right - width } else { r.right = r.left + width }
    if top { r.top = r.bottom - height(width) } else { r.bottom = r.top + height(width) }
    match edge {
        WMSZ_LEFT | WMSZ_RIGHT => (r.top, r.bottom) = (middle.top, middle.bottom),
        WMSZ_TOP | WMSZ_BOTTOM => (r.left, r.right) = (middle.left, middle.right),
        _ => {}
    }
    r
}

/// The largest window of the right shape in a size that Windows wants for it,
/// as when it is put to one half of the screen.
fn shaped((w, h): (i32, i32), (least, most): (i32, i32)) -> (i32, i32) {
    if (height(w) - h).abs() <= 1 {
        return (w, h);
    }
    let width = w.min((h as f64 * PANEL.0 / PANEL.1) as i32).clamp(least, most);
    (width, height(width))
}

/// Larger or smaller around its middle, and all of it on the screen.
fn around(r: RECT, width: i32, area: RECT) -> RECT {
    let (w, h) = (width, height(width));
    let x = ((r.left + r.right - w) / 2).min(area.right - w).max(area.left);
    let y = ((r.top + r.bottom - h) / 2).min(area.bottom - h).max(area.top);
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

/// Between two places: fast at first, and slowly into the last one.
fn between(a: RECT, b: RECT, part: f64) -> RECT {
    let part = 1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3);
    let at = |a: i32, b: i32| (a as f64 + (b - a) as f64 * part).round() as i32;
    RECT { left: at(a.left, b.left), top: at(a.top, b.top), right: at(a.right, b.right), bottom: at(a.bottom, b.bottom) }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// It follows the pointer, or is on its way.
    Follow,
    /// It has its size, and the page goes out of the first place.
    Last,
    /// The page gets its new zoom, which puts it into the first place.
    Zoom,
    /// The window is where its picture is, and about to be seen.
    Rest,
}

/// The live picture. Its own window is there for all screens, is never moved,
/// and lets the mouse through.
struct Ghost {
    window: HWND,
    host: HWND,
    pictures: [isize; PLACES],
    /// Which of them show something. A picture that has not been told which part
    /// of the window it is of would show all of it.
    open: [Cell<bool>; PLACES],
    /// How many places there are: fewer on a screen so large that no window can be as wide.
    places: usize,
    origin: (i32, i32),
    /// The size of one place: as large as the window can become.
    most: (i32, i32),
    room: Room,
    area: RECT,
    stage: Cell<Stage>,
    /// Where it is seen.
    at: Cell<RECT>,
    /// The place the page is in and the one before, and the width it is drawn with.
    place: Cell<usize>,
    left: Cell<usize>,
    width: Cell<i32>,
    /// The page has been told to draw, and has not said yet that it has.
    waiting: Cell<bool>,
    turn: Cell<u32>,
}

impl Ghost {
    fn new(window: HWND, at: RECT, room: Room, area: RECT) -> Option<Self> {
        static CLASS: std::sync::Once = std::sync::Once::new();
        let class = wide("FlixDeskGhost");
        unsafe {
            CLASS.call_once(|| {
                let mut c: WNDCLASSW = std::mem::zeroed();
                (c.lpszClassName, c.hInstance) = (class.as_ptr(), GetModuleHandleW(std::ptr::null()));
                c.lpfnWndProc = Some(DefWindowProcW);
                RegisterClassW(&c);
            });
            let [x, y, w, h] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|n| GetSystemMetrics(n));
            // Larger than the screens by as much as the picture can grow: Windows
            // cuts off what would lie outside if its distance grew with it.
            let most = room.widths().1;
            let grows = (most as f64 / (at.right - at.left).max(1) as f64).max(1.0);
            let [w, h] = [w, h].map(|n| (n as f64 * grows).ceil().min(32000.0) as i32);
            let style = WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            // Not owned by the window: what belongs to a cloaked window is cloaked with it.
            let host = CreateWindowExW(style, class.as_ptr(), std::ptr::null(), WS_POPUP, x, y, w, h, std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null());
            if host.is_null() {
                return None;
            }
            SetLayeredWindowAttributes(host, 0, 255, LWA_ALPHA);
            // As large as a screen, and still no game: the taskbar stays.
            SetPropW(host, wide("NonRudeHWND").as_ptr(), 1 as _);
            let mut pictures = [0; PLACES];
            if pictures.iter_mut().any(|p| DwmRegisterThumbnail(host, window, p) < 0) {
                DestroyWindow(host);
                return None;
            }
            let width = at.right - at.left;
            let ghost = Self {
                window, host, pictures, open: Default::default(), places: if most * PLACES as i32 > 16000 { 2 } else { PLACES }, origin: (x, y), most: (most, height(most)), room, area,
                stage: Cell::new(Stage::Follow), at: Cell::new(at), place: Cell::new(0), left: Cell::new(0), width: Cell::new(width), waiting: Cell::new(false), turn: Cell::new(0),
            };
            ghost.show(0, Some(width));
            // In front, as the window is that someone has just taken hold of.
            ShowWindow(host, SW_SHOWNOACTIVATE);
            // Not before the picture is on the screen.
            (DwmFlush(), DwmFlush());
            ghost.cloak(true);
            Some(ghost)
        }
    }

    /// The part of the picture that shows this place, for a page of this width.
    fn show(&self, place: usize, width: Option<i32>) {
        let ((x, y), r, left) = (self.origin, self.at.get(), place as i32 * self.most.0);
        let mut about = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT { left: r.left - x, top: r.top - y, right: r.right - x, bottom: r.bottom - y },
            opacity: 255,
            fVisible: 1,
            ..unsafe { std::mem::zeroed() }
        };
        if let Some(width) = width {
            self.open[place].set(true);
            about.dwFlags |= DWM_TNP_RECTSOURCE;
            about.rcSource = RECT { left, top: 0, right: left + width, bottom: height(width) };
        }
        unsafe { DwmUpdateThumbnailProperties(self.pictures[place], &about) };
    }

    fn put(&self, r: RECT) {
        self.at.set(r);
        (0..PLACES).filter(|p| self.open[*p].get()).for_each(|p| self.show(p, None));
    }

    fn hide(&self, place: usize) {
        self.open[place].set(false);
        let about = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_VISIBLE, ..unsafe { std::mem::zeroed() } };
        unsafe { DwmUpdateThumbnailProperties(self.pictures[place], &about) };
    }

    /// The window that nobody sees: with room for all places, and most of it
    /// on its own screen, whose scaling it has to keep.
    fn spread(&self) -> RECT {
        let w = self.most.0 * self.places as i32;
        self.spread_at((self.area.left + self.area.right - w) / 2, self.area.top)
    }

    fn spread_at(&self, left: i32, top: i32) -> RECT {
        RECT { left, top, right: left + self.most.0 * self.places as i32, bottom: top + self.most.1 }
    }

    /// The same window with the first place where the picture is. Not if most of
    /// it would then be on a screen with another scaling.
    fn below(&self, r: RECT) -> Option<RECT> {
        let (all, mut dpi, mut same) = (self.spread_at(r.left, r.top), 0, 0);
        unsafe { GetDpiForMonitor(MonitorFromRect(&all, MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dpi, &mut same) };
        (dpi == unsafe { GetDpiForWindow(self.window) }).then_some(all)
    }

    fn cloak(&self, on: bool) {
        let on = on as i32;
        unsafe { DwmSetWindowAttribute(self.window, DWMWA_CLOAK as u32, (&raw const on).cast(), 4) };
    }
}

impl Drop for Ghost {
    fn drop(&mut self) {
        self.cloak(false);
        unsafe {
            // Both at once for a moment, rather than none.
            (DwmFlush(), DwmFlush());
            for picture in self.pictures {
                DwmUnregisterThumbnail(picture);
            }
            DestroyWindow(self.host);
        }
    }
}

struct Frame {
    /// Gives the page its size and its zoom at once, so that nothing in it moves.
    draw: Box<dyn Fn(i32, i32, f64)>,
    /// Has the page do something (ui/app.js).
    run: Box<dyn Fn(&str)>,
    /// Someone gives the window another size, in percent, and has let go of it.
    told: Sender<(u32, bool)>,
    size: Cell<u32>,
    zoom: Cell<f64>,
    before: Cell<RECT>,
    to: Cell<RECT>,
    /// Since when it has been on its way from `before` to `to` by itself.
    way: Cell<Option<Instant>>,
    /// The window is as large as all places, and only this file moves it.
    spread: Cell<bool>,
    mine: Cell<bool>,
    ghost: RefCell<Option<Ghost>>,
}

impl Frame {
    fn tell(&self, size: u32, done: bool) {
        if self.size.replace(size) != size || done {
            let _ = self.told.send((size, done));
        }
    }

    /// Puts the picture in the place of the window.
    fn begin(&self, window: HWND, at: RECT, room: Room, area: RECT) -> bool {
        if self.ghost.borrow().is_some() {
            return true;
        }
        let Some(ghost) = Ghost::new(window, at, room, area) else { return false };
        let r = ghost.spread();
        *self.ghost.borrow_mut() = Some(ghost);
        self.spread.set(true);
        self.moved(window, r);
        true
    }

    fn moved(&self, window: HWND, r: RECT) {
        self.mine.set(true);
        unsafe { SetWindowPos(window, std::ptr::null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
        self.mine.set(false);
    }

    /// The next step of the picture.
    fn follow(&self, r: RECT) {
        if let Some(ghost) = &*self.ghost.borrow() {
            ghost.put(r);
            if !ghost.waiting.get() && ghost.width.get() != r.right - r.left {
                self.turn(ghost, (ghost.place.get() + 1) % ghost.places);
            }
        }
    }

    /// The page is drawn in this place, as large as the picture is now.
    fn turn(&self, ghost: &Ghost, place: usize) {
        let r = ghost.at.get();
        let width = r.right - r.left;
        ghost.left.set(ghost.place.replace(place));
        ghost.width.set(width);
        ghost.show(place, Some(width));
        self.ask(ghost, &format!("{}, {}", place as i32 * ghost.most.0, width as f64 / PANEL.0));
    }

    fn ask(&self, ghost: &Ghost, what: &str) {
        ghost.waiting.set(true);
        ghost.turn.set(ghost.turn.get() + 1);
        (self.run)(&format!("window.placed?.({}, {what})", ghost.turn.get()));
        unsafe { SetTimer(ghost.window, LATE, 500, None) };
    }

    /// The page has been drawn as it was asked to the last time.
    fn drew(&self, window: HWND, turn: u32) {
        let next = {
            let ghost = self.ghost.borrow();
            let Some(ghost) = ghost.as_ref().filter(|g| g.turn.get() == turn && g.waiting.get()) else { return };
            unsafe { KillTimer(window, LATE) };
            ghost.waiting.set(false);
            (ghost.stage.get(), ghost.at.get())
        };
        match next {
            (Stage::Follow, at) => self.follow(at),
            (Stage::Last, _) => self.last(window),
            (Stage::Zoom, _) => self.rest(window, true),
            (Stage::Rest, _) => {}
        }
    }

    /// The window gets the size of its picture, which goes a little later.
    fn arrive(&self, window: HWND, r: RECT) {
        self.way.set(None);
        self.to.set(r);
        let free = match &*self.ghost.borrow() {
            Some(ghost) => {
                ghost.put(r);
                ghost.stage.set(Stage::Last);
                !ghost.waiting.get()
            }
            None => return self.moved(window, r),
        };
        if free {
            self.last(window);
        }
    }

    /// Out of the first place, and long enough that it is free for the page as it is to stay.
    fn last(&self, window: HWND) {
        let ghost = self.ghost.borrow();
        let Some(ghost) = &*ghost else { return };
        let now = ghost.place.get();
        if now == 0 || ghost.left.get() == 0 {
            return self.turn(ghost, (now + 1).min(ghost.places - 1));
        }
        let r = ghost.at.get();
        let width = r.right - r.left;
        ghost.stage.set(Stage::Zoom);
        ghost.show(0, Some(width));
        self.zoom.set(width as f64 / PANEL.0 / ghost.room.scale);
        let all = place(window);
        (self.draw)(all.right - all.left, all.bottom - all.top, self.zoom.get());
        self.ask(ghost, &format!("null, {}", width as f64 / PANEL.0));
    }

    /// Once the page is `drawn` as it is to stay, the window goes below its picture
    /// as large as it is: for a moment, Windows shows nothing of a window that
    /// has just been given another size.
    fn rest(&self, window: HWND, drawn: bool) {
        let mut below = None;
        if let Some(ghost) = &*self.ghost.borrow() {
            ghost.stage.set(Stage::Rest);
            below = ghost.below(self.to.get()).filter(|_| drawn);
            if below.is_none() {
                (1..PLACES).for_each(|p| ghost.hide(p));
            }
        }
        self.spread.set(below.is_some());
        self.moved(window, below.unwrap_or(self.to.get()));
        (self.run)("window.placed?.()");
        unsafe { SetTimer(window, DRAWN, 60, None) };
    }

    /// The window itself again, and no picture: at once.
    fn end(&self, window: HWND) {
        self.way.set(None);
        if self.ghost.borrow().as_ref().is_some_and(|g| g.stage.get() != Stage::Rest) {
            self.rest(window, false);
        }
        unsafe { (KillTimer(window, DRAWN), KillTimer(window, LATE)) };
        let ghost = self.ghost.borrow_mut().take();
        drop(ghost);
        // What it is too large by is empty.
        if self.spread.replace(false) {
            self.moved(window, self.to.get());
        }
    }
}

fn place(window: HWND) -> RECT {
    let mut r = unsafe { std::mem::zeroed() };
    unsafe { GetWindowRect(window, &mut r) };
    r
}

/// The page has been given its size: the picture goes when it has been drawn.
const DRAWN: usize = 0xF11;
/// The page has not answered.
const LATE: usize = 0xF12;
/// Asks the window for a size in percent.
const FIT: u32 = WM_APP + 0xF11;
/// The next picture of a window that is on its way.
const STEP: u32 = FIT + 1;
/// The page says that it has been drawn.
const DREW: u32 = FIT + 2;
const WAY: Duration = Duration::from_millis(190);

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, frame: usize) -> LRESULT {
    let own = frame as *mut Frame;
    let frame = &*own;
    match message {
        WM_ENTERSIZEMOVE => {
            // It may be moved now, and the picture would stay.
            frame.end(window);
            frame.before.set(place(window));
            frame.to.set(frame.before.get());
        }
        WM_SIZING => {
            let r = &mut *(l as *mut RECT);
            let known = frame.ghost.borrow().as_ref().map(|g| (g.room, g.area)).or_else(|| Room::of(window));
            if let Some((room, area)) = known {
                let to = dragged(*r, w as u32, frame.before.get(), room.widths(), room.width(100), area);
                // Only pressed so far: there is nothing to show.
                if frame.ghost.borrow().is_none() && to.right - to.left == frame.before.get().right - frame.before.get().left {
                    *r = frame.before.get();
                    return 1;
                }
                frame.to.set(to);
                frame.tell(room.of_width(to), false);
                if !frame.begin(window, frame.before.get(), room, area) {
                    *r = to;
                    return 1;
                }
                frame.follow(to);
            }
            // The window itself waits.
            *r = frame.before.get();
            return 1;
        }
        WM_EXITSIZEMOVE => {
            let (before, to) = (frame.before.get(), frame.to.get());
            let picture = frame.ghost.borrow().is_some();
            let r = if picture && GetAsyncKeyState(VK_ESCAPE as i32) < 0 { before } else { to };
            if picture {
                frame.arrive(window, r);
            }
            if let (true, Some((room, _))) = (picture || r.right - r.left != before.right - before.left, Room::of(window)) {
                frame.tell(room.of_width(r), true);
            }
        }
        FIT => {
            if frame.way.get().is_none() {
                frame.end(window);
            }
            let known = frame.ghost.borrow().as_ref().map(|g| (g.room, g.area)).or_else(|| Room::of(window));
            let Some((room, area)) = known else { return 0 };
            let width = room.width(w as u32);
            if IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
                frame.moved(window, around(area, width, area));
                return 0;
            }
            // From where it is seen now, should it be on its way already.
            let on = frame.way.get();
            let now = on.map_or_else(|| place(window), |since| between(frame.before.get(), frame.to.get(), since.elapsed().as_secs_f64() / WAY.as_secs_f64()));
            let to = around(now, width, area);
            if room.of_width(to) != w as u32 {
                // As large as the screen allows, and no larger.
                frame.tell(room.of_width(to), true);
            }
            if on.is_none() && to.right - to.left == now.right - now.left {
                return 0;
            }
            if !frame.begin(window, now, room, area) {
                frame.moved(window, to);
                return 0;
            }
            (frame.before.set(now), frame.to.set(to), frame.way.set(Some(Instant::now())));
            if on.is_none() {
                // One step for each picture that the screen shows.
                let window = window as usize;
                std::thread::spawn(move || while DwmFlush() >= 0 && SendMessageW(window as HWND, STEP, 0, 0) == 1 {});
            }
            return 0;
        }
        STEP => {
            let Some(since) = frame.way.get() else { return 0 };
            let part = since.elapsed().as_secs_f64() / WAY.as_secs_f64();
            if part >= 1.0 {
                frame.arrive(window, frame.to.get());
                return 0;
            }
            frame.follow(between(frame.before.get(), frame.to.get(), part));
            return 1;
        }
        DREW => {
            frame.drew(window, w as u32);
            return 0;
        }
        WM_TIMER if w == DRAWN => {
            frame.end(window);
            return 0;
        }
        WM_TIMER if w == LATE => {
            KillTimer(window, LATE);
            // While it is dragged, the picture alone grows until the page is back.
            let stage = frame.ghost.borrow().as_ref().map(|g| g.stage.get());
            if matches!(stage, Some(Stage::Last | Stage::Zoom)) {
                frame.rest(window, false);
            }
            return 0;
        }
        WM_WINDOWPOSCHANGING => {
            let to = &mut *(l as *mut WINDOWPOS);
            if frame.spread.get() {
                // Windows wants to give it the size it had when it was taken hold of.
                if !frame.mine.get() {
                    to.flags |= SWP_NOSIZE | SWP_NOMOVE;
                }
            // Windows puts a minimised window far away, as a small one.
            } else if to.flags & SWP_NOSIZE == 0 && IsIconic(window) == 0 && to.x > -32000 {
                if let Some((room, _)) = Room::of(window) {
                    (to.cx, to.cy) = shaped((to.cx, to.cy), room.widths());
                }
            }
        }
        WM_SIZE if w as u32 != SIZE_MINIMIZED => {
            let (cx, cy) = ((l & 0xFFFF) as i32, (l >> 16 & 0xFFFF) as i32);
            if !frame.spread.get() {
                frame.zoom.set(cx as f64 / PANEL.0 / (GetDpiForWindow(window).max(96) as f64 / 96.0));
            }
            (frame.draw)(cx, cy, frame.zoom.get());
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(window, Some(procedure), 1);
            drop(Box::from_raw(own));
        }
        _ => {}
    }
    DefSubclassProc(window, message, w, l)
}

/// The page has been drawn in the size it was asked for the last time.
pub fn drawn(window: &WebviewWindow, turn: u32) {
    if let Ok(hwnd) = window.hwnd() {
        unsafe { PostMessageW(hwnd.0 as HWND, DREW, turn as usize, 0) };
    }
}

/// Lets the window's corners be dragged. Before it is shown. `heard` gets the
/// size in percent, and whether it is to stay: not on the window's thread,
/// which has to go on drawing.
pub fn watch(window: &WebviewWindow, heard: impl Fn(u32, bool) + Send + 'static) {
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return };
    let (told, news) = channel();
    std::thread::spawn(move || news.iter().for_each(|(size, done)| heard(size, done)));
    // On the thread of the window, which alone can do this.
    let _ = window.with_webview(move |page| unsafe {
        let (hwnd, page) = (hwnd as HWND, page.controller());
        let view = page.CoreWebView2().ok();
        let draw = move |right, bottom, zoom| drop(page.SetBoundsAndZoomFactor(Bounds { left: 0, top: 0, right, bottom }, zoom));
        let run = move |code: &str| {
            if let Some(view) = &view {
                let _ = view.ExecuteScript(&windows::core::HSTRING::from(code), None);
            }
        };
        let frame = Box::new(Frame { draw: Box::new(draw), run: Box::new(run), told, size: Cell::new(0), zoom: Cell::new(1.0), before: Cell::new(std::mem::zeroed()), to: Cell::new(std::mem::zeroed()), way: Cell::new(None), spread: Cell::new(false), mine: Cell::new(false), ghost: RefCell::new(None) });
        SetWindowSubclass(hwnd, Some(procedure), 1, Box::into_raw(frame) as usize);
        // Tauri's own frame, which can be dragged at the edges too. The corners are in the page.
        let edges = FindWindowExW(hwnd, std::ptr::null_mut(), wide("TAURI_DRAG_RESIZE_BORDERS").as_ptr(), std::ptr::null());
        if !edges.is_null() {
            DestroyWindow(edges);
        }
        // Windows draws an edge and corners around what can be resized; the page has its own.
        let (square, none) = (1u32, 0xFFFF_FFFEu32);
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const square).cast(), 4);
        DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR as u32, (&raw const none).cast(), 4);
    });
}

/// Gives the window this size: around its middle, or in the middle of the
/// screen before it is shown.
pub fn fit(window: &WebviewWindow, size: u32) {
    let Ok(hwnd) = window.hwnd().map(|h| h.0 as usize) else { return };
    let _ = window.run_on_main_thread(move || unsafe {
        SendMessageW(hwnd as HWND, FIT, size as usize, 0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screens people have: width and height, scaling.
    const SCREENS: [(u32, u32, f64); 10] = [(1366, 768, 1.0), (1920, 1080, 1.0), (1920, 1080, 1.25), (1920, 1080, 1.5), (2560, 1440, 1.0), (2560, 1440, 1.25), (3840, 2160, 1.0), (3840, 2160, 1.5), (3840, 2160, 2.0), (5120, 1440, 1.0)];

    fn room((w, h, scale): (u32, u32, f64)) -> Room {
        Room { w: w as f64 / scale, h: h as f64 / scale - 48.0, scale }
    }

    #[test]
    fn the_panel_suits_the_screen() {
        for s in SCREENS {
            let (r, (w, h, scale)) = (room(s), s);
            let z = r.zoom(100);
            let (pw, ph) = (PANEL.0 * z / r.w, PANEL.1 * z / r.h);
            println!("{w}x{h} at {scale}: zoom {z:.2}, {:.0} % x {:.0} % of the screen, {:?} px", pw * 100.0, ph * 100.0, r.widths());
            assert!(pw < 0.7 && ph < 0.85 && z * scale >= 0.7);
            assert!(r.zoom(SIZES.1) * PANEL.1 <= r.h && r.zoom(SIZES.1) * PANEL.0 <= r.w);
        }
        assert_eq!(Room { w: 5120.0, h: 1404.0, scale: 1.0 }.zoom(100), 1.0);
    }

    #[test]
    fn a_dragged_edge_keeps_the_shape() {
        let (from, limits) = (RECT { left: 700, top: 300, right: 1920, bottom: 1140 }, (700, 1900));
        let area = RECT { left: 0, top: 0, right: 2560, bottom: 1392 };
        for edge in WMSZ_LEFT..=WMSZ_BOTTOMRIGHT {
            for by in [-2000, -333, -1, 0, 1, 77, 5000] {
                let mut r = from;
                let (left, top) = ([WMSZ_LEFT, WMSZ_TOPLEFT, WMSZ_BOTTOMLEFT].contains(&edge), [WMSZ_TOP, WMSZ_TOPLEFT, WMSZ_TOPRIGHT].contains(&edge));
                if left { r.left -= by } else if ![WMSZ_TOP, WMSZ_BOTTOM].contains(&edge) { r.right += by }
                if top { r.top -= by } else if ![WMSZ_LEFT, WMSZ_RIGHT].contains(&edge) { r.bottom += by }
                let to = dragged(r, edge, from, limits, 1300, area);
                let (w, h) = (to.right - to.left, to.bottom - to.top);
                assert!(h == height(w) && (700..=1900).contains(&w), "{edge} by {by}: {w}x{h}");
                // The side that nobody holds stays where it is; to both sides of an edge it grows alike.
                assert!(if [WMSZ_TOP, WMSZ_BOTTOM].contains(&edge) { by > 77 || (to.left + to.right - from.left - from.right).abs() <= 1 } else if left { to.right == from.right } else { to.left == from.left }, "{edge} by {by}");
                assert!(if [WMSZ_LEFT, WMSZ_RIGHT].contains(&edge) { by > 77 || (to.top + to.bottom - from.top - from.bottom).abs() <= 1 } else if top { to.bottom == from.bottom } else { to.top == from.top }, "{edge} by {by}");
                // And none of it leaves the screen above or below.
                assert!([WMSZ_TOP, WMSZ_BOTTOM].contains(&edge) || to.top >= -1 && to.bottom <= area.bottom + 1, "{edge} by {by}: {} to {}", to.top, to.bottom);
            }
        }
    }

    #[test]
    fn a_corner_follows_the_pointer_and_rests_at_the_usual_size() {
        let (from, area) = (RECT { left: 0, top: 0, right: 1220, bottom: 840 }, RECT { left: 0, top: 0, right: 2560, bottom: 1392 });
        let drag = |right: i32, bottom: i32| { let r = dragged(RECT { left: 0, top: 0, right, bottom }, WMSZ_BOTTOMRIGHT, from, (700, 1900), 1220, area); r.right - r.left };
        assert_eq!((drag(1220, 840), drag(1230, 848), drag(1211, 832)), (1220, 1220, 1220));
        assert!(drag(1420, 840) > 1300 && drag(1420, 840) < 1420);
        // A window that already reached below the screen does not jump.
        let low = RECT { left: 0, top: 900, right: 1220, bottom: 1740 };
        assert_eq!(dragged(low, WMSZ_BOTTOMRIGHT, low, (700, 1900), 1300, area).right, 1220);
        // Pulled in on one side alone, it still becomes smaller.
        assert!(drag(1000, 840) < 1100 && drag(1220, 600) < 1150);
    }

    #[test]
    fn a_chosen_size_grows_around_the_middle_and_stays_on_the_screen() {
        let area = RECT { left: 0, top: 0, right: 2560, bottom: 1392 };
        let at = |x: i32, y: i32| around(RECT { left: x, top: y, right: x + 1220, bottom: y + 840 }, 1464, area);
        let r = at(600, 200);
        assert_eq!((r.left, r.top, r.right - r.left, r.bottom - r.top), (478, 116, 1464, 1008));
        for (x, y) in [(-300, -200), (0, 0), (2000, 1200)] {
            let r = at(x, y);
            assert!(r.left >= 0 && r.top >= 0 && r.right <= area.right && r.bottom <= area.bottom, "from {x},{y}");
        }
        let (a, b) = (RECT { left: 600, top: 200, right: 1820, bottom: 1040 }, r);
        assert_eq!((between(a, b, 0.0).left, between(a, b, 1.0).left, between(a, b, 7.0).right), (a.left, b.left, b.right));
    }

    #[test]
    fn half_a_screen_keeps_the_shape() {
        let limits = (732, 1910);
        assert_eq!(shaped((1220, 840), limits), (1220, 840));
        for asked in [(2560, 1394), (960, 1040), (5120, 1394), (683, 720), (10, 10)] {
            let (w, h) = shaped(asked, limits);
            assert!(h == height(w) && (732..=1910).contains(&w) && (w <= asked.0.max(732)), "{asked:?}: {w}x{h}");
        }
    }

    #[test]
    fn a_dragged_size_is_the_same_the_next_time() {
        for s in SCREENS {
            let r = room(s);
            for width in (r.widths().0..=r.widths().1).step_by(7) {
                let again = r.width(r.size(width as f64 / PANEL.0 / r.scale));
                assert!((again - width).abs() as f64 <= 0.006 * PANEL.0 * r.suits() * r.scale + 1.0, "{s:?}: {width} becomes {again}");
            }
        }
    }
}
