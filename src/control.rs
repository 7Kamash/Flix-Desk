//! The control center: tiles for the sound, the music, Wi-Fi and the like, in
//! the place of Windows' quick settings. Windows opens and closes its own
//! panel as always, from its button and with Win + A; while it is open it is
//! made clear, and this one is shown where it is. What is on it is in board.rs.
mod board;
#[cfg(test)]
pub use board::LISTS;

use crate::battery::{class_of, rect_of, screens};
use crate::over::{self, Panes};
use crate::pc::Pc;
use crate::plate::Plate;
use crate::process::wide;
use crate::settings::{self, Settings};
use board::{Board, Wish};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Listener};
use windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE;
use windows_numerics::Matrix3x2;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Its program is not started again more often than this.
const AGAIN: Duration = Duration::from_secs(600);

/// Who looks, for `Pc`.
const WHO: u8 = 1;
const CHANGED: u32 = WM_APP + 1;
const OPENED: u32 = WM_APP + 2;
const CLOSED: u32 = WM_APP + 3;
const LEFT: u32 = WM_APP + 4;
const TOLD: u32 = WM_APP + 5;
const FRONT: u32 = WM_APP + 6;
/// How long the tiles take to go, in milliseconds.
const GO: u64 = 130;
const COME: f32 = 0.26;

struct Shared {
    app: AppHandle,
    pc: Pc,
    /// Also the language and the color of the program.
    settings: Mutex<(settings::Control, String, settings::Text)>,
    /// What the computer said, until there is time for it.
    news: Mutex<Vec<Map<String, Value>>>,
    thread: AtomicU32,
    /// The window is there.
    ready: AtomicBool,
    open: AtomicBool,
}

#[derive(Clone)]
pub struct Control(Arc<Shared>);

impl Control {
    pub fn start(app: &AppHandle, pc: &Pc, all: &Settings) -> Self {
        let shared = Arc::new(Shared {
            app: app.clone(),
            pc: pc.clone(),
            settings: Mutex::new(part(all)),
            news: Mutex::default(),
            thread: AtomicU32::new(0),
            ready: AtomicBool::new(false),
            open: AtomicBool::new(false),
        });
        // Who doesn't look at it is not told either.
        let own = shared.clone();
        let _ = app.listen_any("pc", move |e| {
            if own.open.load(Ordering::Relaxed) {
                if let Ok(new) = serde_json::from_str(e.payload()) {
                    own.news.lock().unwrap().push(new);
                    own.post(TOLD);
                }
            }
        });
        let own = shared.clone();
        crate::process::task("control center", move || run(own));
        Self(shared)
    }

    pub fn apply(&self, all: &Settings) {
        *self.0.settings.lock().unwrap() = part(all);
        self.0.post(CHANGED);
    }

    pub fn status(&self) -> &'static str {
        if self.0.ready.load(Ordering::Relaxed) { "on" } else { "starting" }
    }

    /// Windows' panel looks as it always does again.
    pub fn stop(&self) {
        self.0.settings.lock().unwrap().0.on = false;
        unveil(theirs());
        self.0.post(CHANGED);
    }
}

impl Shared {
    fn post(&self, message: u32) {
        let thread = self.thread.load(Ordering::Acquire);
        if thread != 0 {
            unsafe { PostThreadMessageW(thread, message, 0, 0) };
        }
    }
}

fn part(all: &Settings) -> (settings::Control, String, settings::Text) {
    (all.control.clone(), all.lang.clone(), all.text.clone())
}

/// Opens it the way its button on the taskbar does, or closes it.
fn open_or_close() {
    crate::pc::open("ms-actioncenter:controlcenter/&showFooter=true");
}

pub fn open() {
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    open_or_close();
}

// ================= Windows' own panel =================
const THEIRS: &str = "ControlCenterWindow";

fn theirs() -> HWND {
    unsafe { FindWindowW(wide(THEIRS).as_ptr(), std::ptr::null()) }
}

/// It stays open, but can't be seen, and the mouse goes through it.
fn veil(window: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | (WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize);
        SetLayeredWindowAttributes(window, 0, 0, LWA_ALPHA);
    }
}

/// Only what `veil` did is taken back.
fn unveil(window: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE);
        if !window.is_null() && style as u32 & WS_EX_LAYERED != 0 {
            SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA);
            SetWindowLongPtrW(window, GWL_EXSTYLE, style & !((WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize));
        }
    }
}

unsafe extern "system" fn event(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW || child != 0 {
        return;
    }
    let own = class_of(window) == THEIRS;
    let message = match event {
        EVENT_OBJECT_SHOW if own => OPENED,
        EVENT_OBJECT_HIDE if own => CLOSED,
        EVENT_SYSTEM_FOREGROUND => if own { FRONT } else { LEFT },
        _ => return,
    };
    PostThreadMessageW(GetCurrentThreadId(), message, window as WPARAM, 0);
}

// ================= the window =================
/// A key that was pressed for the tiles.
const KEY: u32 = WM_APP + 7;
const NAMES: [&str; 7] = ["back", "tab", "left", "right", "up", "down", "press"];

/// Windows' panel has the keyboard, and would switch things that nobody sees:
/// the keys that move and press go to the tiles instead.
unsafe extern "system" fn keys(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = &*(l as *const KBDLLHOOKSTRUCT);
        let held = |k: u16| GetAsyncKeyState(k as i32) < 0;
        let which = match key.vkCode as u16 {
            VK_TAB if held(VK_SHIFT) => 0,
            VK_TAB => 1,
            VK_LEFT => 2,
            VK_RIGHT => 3,
            VK_UP => 4,
            VK_DOWN => 5,
            VK_RETURN | VK_SPACE => 6,
            _ => usize::MAX,
        };
        if which < NAMES.len() && !held(VK_LWIN) && !held(VK_RWIN) && !held(VK_MENU) && !held(VK_CONTROL) {
            if w as u32 == WM_KEYDOWN {
                // The hook is called on the thread that the tiles are on.
                PostThreadMessageW(GetCurrentThreadId(), KEY, which, 0);
            }
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, w, l)
}

thread_local! {
    /// What the mouse did, until the loop has time for it.
    static MOUSE: RefCell<Vec<(u32, WPARAM, LPARAM)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_ARROW));
            return 1;
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | WM_CAPTURECHANGED => {
            MOUSE.with_borrow_mut(|m| m.push((message, w, l)));
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, w, l)
}

fn window() -> HWND {
    let class = wide("FlixDeskControl");
    unsafe {
        let own = GetModuleHandleW(std::ptr::null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        (c.lpszClassName, c.hInstance, c.lpfnWndProc) = (class.as_ptr(), own, Some(procedure as _));
        // The second time it is there already.
        RegisterClassW(&c);
        CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), wide("Flix Desk").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null())
    }
}

struct Keeper {
    shared: Arc<Shared>,
    window: HWND,
    board: Board,
    /// It as it was drawn last, and its glass.
    plate: Option<Plate>,
    laid: Vec<[f32; 5]>,
    /// Since when it comes, or goes.
    since: Instant,
    inside: bool,
    panes: Option<Panes>,
    hooks: Vec<HWINEVENTHOOK>,
    keys: HHOOK,
    /// The part of the screen that it can use.
    work: RECT,
    /// The left upper corner of the window.
    corner: (i32, i32),
    /// A tile is in the hand: the corner stays where it is until it is let
    /// go, and glides to its place then, from so far away.
    holds: bool,
    slips: Option<(f32, Instant)>,
    /// How much larger things are on that screen.
    dpi: f32,
    /// Windows' panel is at the left.
    left: bool,
    /// It is going, and this ends it.
    timer: usize,
    /// Windows' panel has the keyboard, or `check` looks if it will.
    front: bool,
    check: usize,
    /// It was asked to close and has this long to do it; and when its program
    /// was last ended because it didn't.
    asked: bool,
    ended: Option<Instant>,
    /// Who gets the keyboard back once Windows' panel had it for a moment.
    back: HWND,
}

impl Keeper {
    fn new(shared: Arc<Shared>) -> Self {
        Self { shared, window: std::ptr::null_mut(), board: Board::new(), plate: None, laid: Vec::new(), since: Instant::now(), inside: false, panes: None, hooks: Vec::new(), keys: std::ptr::null_mut(), work: RECT { left: 0, top: 0, right: 0, bottom: 0 }, corner: (0, 0), holds: false, slips: None, dpi: 1.0, left: false, timer: 0, front: false, check: 0, asked: false, ended: None, back: std::ptr::null_mut() }
    }

    /// There while it is on.
    fn update(&mut self) {
        let (settings, lang, text) = self.shared.settings.lock().unwrap().clone();
        let on = settings.on;
        self.board.set(settings, &lang, &text);
        if !on {
            self.close(true);
            for hook in self.hooks.drain(..) {
                unsafe { UnhookWinEvent(hook) };
            }
            self.shared.ready.store(false, Ordering::Relaxed);
            (self.panes, self.plate) = (None, None);
            if !self.window.is_null() {
                unsafe { DestroyWindow(std::mem::replace(&mut self.window, std::ptr::null_mut())) };
            }
            return unveil(theirs());
        }
        if self.window.is_null() {
            // A Flix Desk that ended in the middle of it left it clear.
            unveil(theirs());
            self.window = window();
            self.panes = Panes::new();
            self.shared.ready.store(!self.window.is_null(), Ordering::Release);
            self.watch(600);
        }
        if self.hooks.is_empty() {
            for (from, to) in [(EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE), (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND)] {
                self.hooks.push(unsafe { SetWinEventHook(from, to, std::ptr::null_mut(), Some(event), 0, 0, WINEVENT_OUTOFCONTEXT) });
            }
        }
    }

    /// The corner of the screen that Windows' panel is in.
    fn corner(&mut self, theirs: HWND) {
        let all = screens();
        let r = rect_of(theirs).filter(|r| r.right > r.left);
        let middle = r.map(|r| ((r.left + r.right) / 2, (r.top + r.bottom) / 2));
        let on = |s: &&crate::battery::Screen| middle.is_some_and(|(x, y)| x >= s.rect.left && x < s.rect.right && y >= s.rect.top && y < s.rect.bottom);
        let Some(screen) = all.iter().find(on).or_else(|| all.iter().find(|s| s.primary)).or(all.first()) else { return };
        self.work = screen.work;
        self.dpi = over::scale(screen) as f32;
        self.left = middle.is_some_and(|(x, _)| x < (screen.work.left + screen.work.right) / 2);
    }

    /// Draws it, and puts it where it belongs.
    fn draw(&mut self) {
        if self.window.is_null() || !self.shared.open.load(Ordering::Relaxed) {
            self.board.fresh = false;
            return;
        }
        // All of it has room, also when it got long or is being changed.
        let work = self.work;
        let (w, h) = self.board.size();
        let room = ((work.bottom - work.top) as f32 / (h + 2.0 * board::EDGE)).min((work.right - work.left) as f32 / (w + 2.0 * board::EDGE));
        let holds = self.board.holds() && self.plate.is_some();
        let k = if holds { self.board.k } else { (self.board.c.scale as f32 / 100.0 * self.dpi).min(room) };
        self.board.k = k;
        let pc = self.shared.pc.clone();
        let drawn = self.board.draw(|| pc.cover());
        let (pw, mut ph) = ((drawn.w * k).ceil() as i32, (drawn.h * k).ceil() as i32);
        // A window that gets shorter keeps its pixels until that is over.
        if let Some(plate) = self.plate.as_ref().filter(|p| p.width == pw && (holds || self.board.moves())) {
            ph = ph.max(plate.height);
        }
        if self.plate.as_ref().is_none_or(|p| (p.width, p.height) != (pw, ph)) {
            self.plate = Plate::new(pw, ph);
        }
        let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 };
        if let Some(plate) = &self.plate {
            let _ = plate.draw(|d| {
                unsafe {
                    d.SetTransform(&to);
                    d.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                }
                drawn.layer.run(d, &to)
            });
        }
        let edge = (board::EDGE * k) as i32;
        let mut corner = (if self.left { work.left + edge } else { work.right - edge - pw }, work.bottom - edge - (drawn.low * k).ceil() as i32);
        if holds {
            corner.1 = self.corner.1;
        } else if std::mem::take(&mut self.holds) && corner.1 != self.corner.1 {
            self.slips = Some(((self.corner.1 - corner.1) as f32, Instant::now()));
        }
        self.holds = holds;
        self.slips = self.slips.filter(|s| s.1.elapsed().as_secs_f32() < board::GLIDES);
        if let Some((by, since)) = self.slips {
            corner.1 += (by * (1.0 - since.elapsed().as_secs_f32() / board::GLIDES).max(0.0).powi(3)).round() as i32;
        }
        let glass: Vec<[f32; 5]> = drawn.panes.iter().map(|p| p.map(|v| v * k)).collect();
        if corner != self.corner || glass != self.laid {
            (self.corner, self.laid) = (corner, glass);
            let place = self.place();
            if let Some(panes) = &mut self.panes {
                let _ = panes.set(&self.laid, self.board.c.blur as f32);
                panes.place(self.window, place);
            }
        }
        self.show();
    }

    fn place(&self) -> RECT {
        let (w, h) = self.plate.as_ref().map_or((1, 1), |p| (p.width, p.height));
        RECT { left: self.corner.0, top: self.corner.1, right: self.corner.0 + w, bottom: self.corner.1 + h }
    }

    /// Is it still on its way up or down?
    fn moves(&self) -> bool {
        let long = if self.shared.open.load(Ordering::Relaxed) { COME } else { GO as f32 / 1000.0 };
        self.since.elapsed().as_secs_f32() < long + 0.02
    }

    /// It rises a little while it comes, and sinks when it goes.
    fn show(&self) {
        let Some(plate) = &self.plate else { return };
        let t = self.since.elapsed().as_secs_f32();
        let (alpha, up) = if self.shared.open.load(Ordering::Relaxed) {
            ((t / 0.16).min(1.0), 1.0 - (1.0 - (t / COME).min(1.0)).powi(4))
        } else {
            let gone = (t * 1000.0 / GO as f32).min(1.0);
            (1.0 - gone, 1.0 - gone * gone)
        };
        plate.show(self.window, (self.corner.0, self.corner.1 + (16.0 * self.board.k * (1.0 - up)) as i32), alpha);
    }

    /// Will the next picture be another one, or is something new?
    fn lively(&self) -> bool {
        self.board.fresh || self.plate.is_some() && (self.moves() || self.slips.is_some() || self.board.moves())
    }

    /// Shows what is new, one picture for each of the screen while something
    /// moves. The mouse sends more than that, so nothing waits for its end.
    fn paint(&mut self) {
        if !self.lively() {
            return;
        }
        // The last picture is the one where everything is there.
        let moves = self.plate.is_some() && (self.moves() || self.slips.is_some() || self.board.moves());
        let begun = Instant::now();
        if self.board.fresh || self.board.moves() || self.slips.is_some() {
            self.draw();
        } else {
            self.show();
        }
        if self.plate.is_some() && (moves || self.board.follows()) {
            unsafe { DwmFlush() };
            // It comes back at once when no screen is on.
            if begun.elapsed() < Duration::from_millis(1) {
                std::thread::sleep(Duration::from_millis(4));
            }
        }
    }

    /// Does what the tiles want of the computer and of the program.
    fn wishes(&mut self) {
        for wish in std::mem::take(&mut self.board.wishes) {
            match wish {
                Wish::Pc(what, value) => self.shared.pc.act(what.into(), value),
                Wish::Set(patch) => {
                    let app = self.shared.app.clone();
                    let _ = self.shared.app.run_on_main_thread(move || {
                        let _ = crate::control_set(app, patch);
                    });
                }
                Wish::Hold => {
                    unsafe { SetCapture(self.window) };
                }
            }
        }
    }

    fn mouse(&mut self) {
        for (message, w, l) in MOUSE.with_borrow_mut(std::mem::take) {
            if !self.shared.open.load(Ordering::Relaxed) {
                continue;
            }
            let k = self.board.k;
            let (mut x, mut y) = (l as i16 as f32, (l >> 16) as i16 as f32);
            if message == WM_MOUSEWHEEL {
                // Only this one tells the place on the screen.
                (x, y) = (x - self.corner.0 as f32, y - self.corner.1 as f32);
            }
            let p = (x / k, y / k);
            match message {
                WM_MOUSEMOVE => {
                    if !self.inside {
                        self.inside = true;
                        let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.window, dwHoverTime: 0 };
                        unsafe { TrackMouseEvent(&mut track) };
                    }
                    self.board.moved(p);
                }
                WM_MOUSELEAVE => {
                    self.inside = false;
                    self.board.left();
                }
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => self.board.down(p),
                WM_LBUTTONUP => {
                    // First, or it would count as taken away.
                    self.board.up(p);
                    unsafe { ReleaseCapture() };
                }
                WM_RBUTTONUP => self.board.other(p),
                WM_MOUSEWHEEL => self.board.wheel(p, (w >> 16) as i16 as f32 / 120.0),
                _ => self.board.lost(),
            }
        }
    }

    fn open(&mut self, theirs: HWND) {
        // Without a window Windows' own panel stays.
        if self.window.is_null() {
            return;
        }
        veil(theirs);
        if self.shared.open.swap(true, Ordering::Relaxed) {
            self.corner(theirs);
            self.board.fresh = true;
            return;
        }
        self.end_timer();
        self.back = std::ptr::null_mut();
        self.front = unsafe { GetForegroundWindow() } == theirs;
        self.watch(120);
        self.shared.pc.look(WHO, true);
        self.keys = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keys), GetModuleHandleW(std::ptr::null()), 0) };
        self.corner(theirs);
        self.board.open(self.shared.pc.state());
        self.since = Instant::now();
        self.laid.clear();
        self.draw();
        unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
        if let Some(panes) = &self.panes {
            panes.fade(true, self.window, self.place(), 160);
        }
    }

    fn close(&mut self, now: bool) {
        if self.shared.open.swap(false, Ordering::Relaxed) {
            unsafe { UnhookWindowsHookEx(self.keys) };
            self.shared.pc.look(WHO, false);
            self.shared.pc.list(None);
            self.board.close();
            self.wishes();
            self.since = Instant::now();
            if let Some(panes) = &self.panes {
                panes.fade(false, self.window, self.place(), GO);
            }
            self.timer = unsafe { SetTimer(std::ptr::null_mut(), 0, GO as u32 + 30, None) };
        }
        if now {
            self.gone();
        }
    }

    fn watch(&mut self, ms: u32) {
        unsafe {
            if self.check != 0 {
                KillTimer(std::ptr::null_mut(), self.check);
            }
            self.check = SetTimer(std::ptr::null_mut(), 0, ms, None);
        }
    }

    /// Something else came to the front. A press on the tiles does that for a
    /// moment too, and then the keyboard goes back to Windows' panel, which
    /// would stay there unseen without it: it closes when it loses it.
    fn checked(&mut self) {
        unsafe { KillTimer(std::ptr::null_mut(), std::mem::take(&mut self.check)) };
        let theirs = theirs();
        let (there, front) = unsafe { (IsWindowVisible(theirs) != 0, GetForegroundWindow()) };
        let own = self.window == front;
        if !there || front == theirs || self.shared.open.load(Ordering::Relaxed) {
            self.asked = false;
        }
        match self.shared.open.load(Ordering::Relaxed) {
            true if !there => {
                self.close(false);
                unveil(theirs);
            }
            _ if !there => self.back = std::ptr::null_mut(),
            true if front == theirs => self.front = true,
            false if front == theirs && !self.back.is_null() => {
                over::take_front(self.back);
                self.watch(400);
            }
            // It was only made clear, and is still in use.
            false if front == theirs => self.open(theirs),
            true if own || !self.front => {
                over::take_front(theirs);
                self.front = true;
                self.watch(150);
            }
            true if front.is_null() => self.watch(60),
            true => {
                self.close(false);
                self.watch(400);
            }
            // It was left without having closed, and the next press of its
            // button would only do that. It closes when it loses the keyboard,
            // so it gets it for a moment.
            false if std::mem::take(&mut self.asked) => self.again(theirs),
            false if self.back.is_null() => {
                self.back = if front.is_null() { unsafe { GetShellWindow() } } else { front };
                over::take_front(theirs);
                self.watch(60);
            }
            false => {
                self.back = std::ptr::null_mut();
                open_or_close();
                self.asked = true;
                self.watch(1500);
            }
        }
    }

    /// Windows' panel says that it is open, but doesn't come when its button is
    /// pressed and doesn't go: its program hangs, and nothing of it would ever
    /// open again. It is ended, and Windows starts it anew at once.
    fn again(&mut self, theirs: HWND) {
        if self.ended.is_some_and(|at| at.elapsed() < AGAIN) {
            return;
        }
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(theirs, &mut pid) };
        let its = crate::process::image_path(pid).is_some_and(|path| path.to_lowercase().ends_with("\\shellhost.exe"));
        if let Some(program) = Some(pid).filter(|_| its).and_then(crate::process::Process::open) {
            self.ended = Some(Instant::now());
            program.terminate();
        }
    }

    fn end_timer(&mut self) {
        if self.timer != 0 {
            unsafe { KillTimer(std::ptr::null_mut(), std::mem::take(&mut self.timer)) };
        }
    }

    /// The tiles have gone.
    fn gone(&mut self) {
        self.end_timer();
        if let Some(panes) = &self.panes {
            panes.hide();
        }
        if !self.window.is_null() {
            unsafe { ShowWindow(self.window, SW_HIDE) };
        }
        // Nobody looks at it: its picture and the glass's need no room.
        self.plate = None;
        (self.inside, self.holds, self.slips) = (false, false, None);
    }
}

fn run(shared: Arc<Shared>) {
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut message: MSG = std::mem::zeroed();
        // Gives the thread its queue before anyone writes to it.
        PeekMessageW(&mut message, std::ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        shared.thread.store(GetCurrentThreadId(), Ordering::Release);
        let mut keeper = Keeper::new(shared);
        keeper.update();
        let (mut soon, mut due) = (0, None);
        loop {
            let next = keeper.board.due().filter(|_| keeper.shared.open.load(Ordering::Relaxed));
            if due != next {
                due = next;
                match due {
                    Some(at) => soon = SetTimer(std::ptr::null_mut(), soon, at.saturating_duration_since(Instant::now()).as_millis().clamp(10, 60_000) as u32, None),
                    None => {
                        KillTimer(std::ptr::null_mut(), std::mem::take(&mut soon));
                    }
                }
            }
            // All that waits is done before the next picture.
            let lively = keeper.lively();
            if !lively && GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) <= 0 {
                break;
            }
            if lively && PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) == 0 {
                keeper.paint();
                continue;
            }
            match message.message {
                WM_QUIT => break,
                CHANGED if message.hwnd.is_null() => {
                    keeper.update();
                    // The glass has another softness, perhaps.
                    keeper.laid.clear();
                    if keeper.shared.open.load(Ordering::Relaxed) {
                        keeper.corner(theirs());
                    }
                }
                OPENED if message.hwnd.is_null() => keeper.open(message.wParam as HWND),
                CLOSED if message.hwnd.is_null() => {
                    keeper.close(false);
                    unveil(message.wParam as HWND);
                }
                // It may have been refused the keyboard all the same.
                FRONT if message.hwnd.is_null() => keeper.front |= GetForegroundWindow() == message.wParam as HWND,
                LEFT if message.hwnd.is_null() && keeper.shared.open.load(Ordering::Relaxed) && keeper.front => keeper.checked(),
                // It should have gone with the keyboard.
                LEFT if message.hwnd.is_null() => {
                    if keeper.check == 0 && !keeper.shared.open.load(Ordering::Relaxed) && IsWindowVisible(theirs()) != 0 {
                        keeper.watch(600);
                    }
                }
                WM_TIMER if message.wParam == keeper.check && message.hwnd.is_null() => keeper.checked(),
                TOLD if message.hwnd.is_null() => {
                    for news in std::mem::take(&mut *keeper.shared.news.lock().unwrap()) {
                        keeper.board.told(news);
                    }
                }
                KEY if message.hwnd.is_null() => keeper.board.key(NAMES[message.wParam.min(6)]),
                WM_TIMER if message.wParam == soon && message.hwnd.is_null() => {
                    keeper.board.tick();
                    // It may be too early by a moment, and then it is set again.
                    due = None;
                }
                WM_TIMER if message.wParam == keeper.timer && message.hwnd.is_null() => keeper.gone(),
                _ => {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            keeper.mouse();
            keeper.wishes();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::costs;
    use board::Act;

    /// The window on the real screen, beside the one that is there: nothing of
    /// the computer is switched, and Windows' own panel is not touched. Needs
    /// GB_REAL; the messages of the mouse go to its own window only.
    #[test]
    #[ignore]
    fn it_opens_on_the_screen() {
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        let app = tauri::Builder::default().any_thread().build(tauri::generate_context!()).unwrap();
        let handle = app.handle().clone();
        let mut all = Settings::defaults();
        all.control.on = true;
        let shared = Arc::new(Shared { app: handle.clone(), pc: Pc::start(&handle), settings: Mutex::new(part(&all)), news: Mutex::default(), thread: AtomicU32::new(0), ready: AtomicBool::new(false), open: AtomicBool::new(false) });
        let mut k = Keeper::new(shared.clone());
        let on = std::env::var("GB_MONITOR").unwrap_or_default();
        let screen = screens().into_iter().find(|s| s.name == on || on.is_empty() && s.primary).unwrap();
        (k.work, k.dpi) = (screen.work, over::scale(&screen) as f32);
        k.board.set(all.control.clone(), "ar", &all.text);
        (k.window, k.panes) = (window(), Panes::new());
        assert!(!k.window.is_null() && k.panes.is_some());
        println!("before {:?}", costs());
        let state = serde_json::json!({ "wifi": { "on": true, "name": "Home" }, "sound": { "level": 40, "muted": false }, "networks": { "seen": true, "list": (0..14).map(|i| serde_json::json!({ "id": format!("{i}"), "name": format!("Network {i}"), "bars": 3, "on": i == 0 })).collect::<Vec<_>>() } });
        // What it wants of the computer is only looked at.
        let turn = |k: &mut Keeper, ms: u64| {
            let end = Instant::now() + Duration::from_millis(ms);
            let mut asked = Vec::new();
            while Instant::now() < end {
                k.paint();
                k.board.tick();
                let mut message = unsafe { std::mem::zeroed() };
                while unsafe { PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
                    unsafe { DispatchMessageW(&message) };
                }
                k.mouse();
                asked.extend(std::mem::take(&mut k.board.wishes).into_iter().filter_map(|w| if let Wish::Pc(what, _) = w { Some(what) } else { None }));
                std::thread::sleep(Duration::from_millis(4));
            }
            asked
        };
        for round in 0..2 {
            shared.open.store(true, Ordering::Relaxed);
            k.board.open(state.clone());
            k.since = Instant::now();
            k.laid.clear();
            let (a, begun) = (costs(), Instant::now());
            k.draw();
            println!("first picture {:.1} ms", begun.elapsed().as_secs_f64() * 1000.0);
            unsafe { SetWindowPos(k.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW) };
            k.panes.as_ref().unwrap().fade(true, k.window, k.place(), 160);
            turn(&mut k, 600);
            let r = rect_of(k.window).unwrap();
            println!("open {:?} {:?} worked {:.0} ms", (r.left, r.top, r.right, r.bottom), costs(), costs().2 - a.2);
            assert!(r.right <= screen.work.right && r.bottom <= screen.work.bottom && r.right - r.left > 300);
            if round == 1 {
                break;
            }
            let click = |k: &mut Keeper, message: u32, act: &Act| {
                let at = k.board.spots.iter().rfind(|s| s.act == *act).unwrap_or_else(|| panic!("{act:?}")).at;
                let to = |a: f32, b: f32| ((a + b) / 2.0 * k.board.k) as i32;
                let l = (to(at[1], at[3]) << 16 | to(at[0], at[2]) & 0xffff) as LPARAM;
                for m in [WM_MOUSEMOVE, message, message + 1] {
                    unsafe { PostMessageW(k.window, if message == WM_RBUTTONDOWN && m == message { WM_NULL } else { m }, 0, l) };
                }
                turn(k, 700)
            };
            assert_eq!(click(&mut k, WM_LBUTTONDOWN, &Act::Flip("wifi")), ["wifi"]);
            assert_eq!(click(&mut k, WM_RBUTTONDOWN, &Act::Flip("wifi")), ["list"]);
            println!("the list {:?}", costs());
            let high = rect_of(k.window).unwrap();
            assert_eq!(click(&mut k, WM_LBUTTONDOWN, &Act::Go("")), ["list"]);
            click(&mut k, WM_LBUTTONDOWN, &Act::Go("edit"));
            assert!(rect_of(k.window).unwrap().top < high.top);
            // A tile that is taken around, one that gets larger, and a slider:
            // what a picture costs, and how even they come.
            for (what, act, far) in [("taken", Act::Move("lock"), (-110.0, 110.0)), ("larger", Act::Grip("lock"), (190.0, 95.0)), ("rows", Act::Grip("media"), (0.0, -95.0))] {
                let at = k.board.spots.iter().rfind(|s| s.act == act).unwrap().at;
                let from = ((at[0] + at[2]) / 2.0, (at[1] + at[3]) / 2.0);
                k.board.down(from);
                k.board.moved((from.0 + 6.0, from.1));
                k.draw();
                let (top, begun) = (k.corner.1, Instant::now());
                let (mut all, mut last, mut late) = (Vec::new(), Instant::now(), 0);
                while begun.elapsed().as_secs_f32() < 1.2 {
                    let a = (1.0 - (begun.elapsed().as_secs_f32() / 1.2 * std::f32::consts::TAU).cos()) / 2.0;
                    k.board.moved((from.0 + far.0 * a, from.1 + far.1 * a));
                    let one = Instant::now();
                    k.draw();
                    all.push(one.elapsed().as_secs_f64() * 1000.0);
                    unsafe { DwmFlush() };
                    late += (last.elapsed().as_secs_f64() > 0.0063) as u32;
                    last = Instant::now();
                    assert_eq!(k.corner.1, top, "it stays below the hand");
                }
                let many = all.len();
                k.board.up((from.0 + far.0 * 0.6, from.1 + far.1 * 0.6));
                turn(&mut k, 300);
                all.sort_by(f64::total_cmp);
                println!("{what}: {:.2} ms for a picture, 1 of 20 needs {:.2}, {:.0} pictures a second, {late} came late", all[many / 2], all[many * 19 / 20], many as f64 / 1.2);
            }
            click(&mut k, WM_LBUTTONDOWN, &Act::Go(""));
            // Nothing works while nothing is new.
            let (a, begun) = (costs(), Instant::now());
            turn(&mut k, 2000);
            println!("at rest {:.2} % of a core, and this test looks 250 times a second", (costs().2 - a.2) / begun.elapsed().as_millis() as f64 * 100.0);
            shared.open.store(false, Ordering::Relaxed);
            k.board.close();
            k.since = Instant::now();
            k.panes.as_ref().unwrap().fade(false, k.window, k.place(), GO);
            turn(&mut k, 250);
            k.gone();
            turn(&mut k, 300);
            println!("closed {:?}, seen {}", costs(), unsafe { IsWindowVisible(k.window) });
            assert!(unsafe { IsWindowVisible(k.window) } == 0);
        }
        unsafe { DestroyWindow(k.window) };
    }
}
