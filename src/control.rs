//! The control center: tiles for the sound, the music, Wi-Fi and the like, in
//! the place of Windows' quick settings. Windows opens and closes its own
//! panel as always, from its button and with Win + A; while it is open it is
//! made clear, and this one is shown where it is. The page is `ui/control`.
use crate::battery::{class_of, rect_of, screens};
use crate::over::{self, Panes};
use crate::pc::Pc;
use crate::process::wide;
use crate::settings::{self, Settings};
use serde::Deserialize;
use serde_json::{json, Value};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const LABEL: &str = "control";
/// Who looks, for `Pc`.
const WHO: u8 = 1;
const CHANGED: u32 = WM_APP + 1;
const OPENED: u32 = WM_APP + 2;
const CLOSED: u32 = WM_APP + 3;
const LEFT: u32 = WM_APP + 4;
const LAID: u32 = WM_APP + 5;
const FRONT: u32 = WM_APP + 6;
/// How long the tiles take to go, in milliseconds. The page knows it too.
const GO: u64 = 130;
/// The window's width at 100 %. It is as high as the screen, for however many
/// tiles there are, and only they are cut out of it.
const WIDTH: f64 = 424.0;

/// A tile in the page: x, y, width, height and the radius of its corners.
#[derive(Deserialize, Clone, Copy)]
pub struct Tile(f64, f64, f64, f64, f64);

struct Shared {
    app: AppHandle,
    pc: Pc,
    /// Also the language and the color of the program.
    settings: Mutex<(settings::Control, String, String)>,
    tiles: Mutex<Vec<Tile>>,
    thread: AtomicU32,
    /// The page is there and has said where its tiles are.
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
            tiles: Mutex::default(),
            thread: AtomicU32::new(0),
            ready: AtomicBool::new(false),
            open: AtomicBool::new(false),
        });
        let own = shared.clone();
        std::thread::spawn(move || run(own));
        Self(shared)
    }

    pub fn apply(&self, all: &Settings) {
        let new = part(all);
        let _ = self.0.app.emit("control", json!({ "control": new.0, "lang": new.1, "accent": new.2 }));
        *self.0.settings.lock().unwrap() = new;
        self.post(CHANGED);
    }

    fn post(&self, message: u32) {
        let thread = self.0.thread.load(Ordering::Acquire);
        if thread != 0 {
            unsafe { PostThreadMessageW(thread, message, 0, 0) };
        }
    }

    /// What the page starts from.
    pub fn load(&self) -> Value {
        let s = self.0.settings.lock().unwrap().clone();
        json!({ "control": s.0, "lang": s.1, "accent": s.2, "open": self.0.open.load(Ordering::Relaxed), "pc": self.0.pc.state() })
    }

    pub fn lay(&self, tiles: Vec<Tile>) {
        *self.0.tiles.lock().unwrap() = tiles;
        self.0.ready.store(true, Ordering::Release);
        self.post(LAID);
    }

    pub fn status(&self) -> &'static str {
        if self.0.ready.load(Ordering::Relaxed) { "on" } else { "starting" }
    }

    /// Windows' panel looks as it always does again.
    pub fn stop(&self) {
        self.0.settings.lock().unwrap().0.on = false;
        unveil(theirs());
        self.post(CHANGED);
    }
}

fn part(all: &Settings) -> (settings::Control, String, String) {
    (all.control.clone(), all.lang.clone(), all.accent.clone())
}

/// Opens it the way its button on the taskbar does, or closes it.
fn open_or_close() {
    crate::pc::open("ms-actioncenter:controlcenter/&showFooter=true");
}

pub fn open() {
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    open_or_close();
}

/// Windows lets only the program in use hand the keyboard on; an empty
/// movement of the mouse makes this one count as that.
fn take_front(window: HWND) {
    unsafe {
        let mut nothing: INPUT = std::mem::zeroed();
        nothing.r#type = INPUT_MOUSE;
        SendInput(1, &nothing, std::mem::size_of::<INPUT>() as i32);
        SetForegroundWindow(window);
    }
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

// ================= the keyboard =================
thread_local! {
    /// The thread's own, so that the hook can reach the page.
    static PAGE: Cell<Option<&'static AppHandle>> = const { Cell::new(None) };
}

/// Windows' panel has the keyboard, and would switch things that nobody sees:
/// the keys that move and press go to the page instead.
unsafe extern "system" fn keys(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = &*(l as *const KBDLLHOOKSTRUCT);
        let held = |k: u16| GetAsyncKeyState(k as i32) < 0;
        let name = match key.vkCode as u16 {
            VK_TAB if held(VK_SHIFT) => "back",
            VK_TAB => "tab",
            VK_LEFT => "left",
            VK_RIGHT => "right",
            VK_UP => "up",
            VK_DOWN => "down",
            VK_RETURN | VK_SPACE => "press",
            _ => "",
        };
        if !name.is_empty() && !held(VK_LWIN) && !held(VK_RWIN) && !held(VK_MENU) && !held(VK_CONTROL) {
            if let (WM_KEYDOWN, Some(app)) = (w as u32, PAGE.get()) {
                let _ = app.emit_to(LABEL, "control-key", name);
            }
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, w, l)
}

struct Keeper {
    shared: Arc<Shared>,
    window: Option<(WebviewWindow, HWND)>,
    panes: Option<Panes>,
    hooks: Vec<HWINEVENTHOOK>,
    keys: HHOOK,
    place: RECT,
    /// "left" or "right", where Windows' panel is.
    side: &'static str,
    /// It is going, and this ends it.
    timer: usize,
    /// Windows' panel has the keyboard, or `check` looks if it will.
    front: bool,
    check: usize,
    /// Who gets the keyboard back once Windows' panel had it for a moment.
    back: HWND,
}

impl Keeper {
    /// There while it is on.
    fn update(&mut self) {
        let settings = self.shared.settings.lock().unwrap().0.clone();
        if !settings.on {
            self.close(true);
            for hook in self.hooks.drain(..) {
                unsafe { UnhookWinEvent(hook) };
            }
            self.shared.ready.store(false, Ordering::Relaxed);
            self.panes = None;
            if let Some((window, _)) = self.window.take() {
                let _ = window.destroy();
            }
            return unveil(theirs());
        }
        if self.window.as_ref().is_some_and(|(_, hwnd)| unsafe { IsWindow(*hwnd) } == 0) {
            self.window = None;
        }
        if self.window.is_none() {
            // A GlassBar that ended in the middle of it left it clear.
            unveil(theirs());
            self.corner(theirs());
            self.window = over::create(&self.shared.app, LABEL, "control/index.html", self.place);
            self.panes = Panes::new();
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
        let work = screen.work;
        let scale = self.shared.settings.lock().unwrap().0.scale as f64 / 100.0 * over::scale(screen);
        let (w, h) = ((WIDTH * scale) as i32, work.bottom - work.top);
        self.side = if middle.is_some_and(|(x, _)| x < (work.left + work.right) / 2) { "left" } else { "right" };
        let left = if self.side == "left" { work.left } else { work.right - w };
        self.place = RECT { left, top: work.bottom - h, right: left + w, bottom: work.bottom };
    }

    /// Cuts the window and its glass to the tiles.
    fn lay(&mut self) {
        let Some((window, hwnd)) = &self.window else { return };
        let scale = window.scale_factor().unwrap_or(1.0);
        let tiles = self.shared.tiles.lock().unwrap().clone();
        let shown = self.shared.open.load(Ordering::Relaxed) || self.timer != 0;
        over::cut(*hwnd, tiles.iter().filter(|_| shown).map(|t| [(t.0 * scale) as i32 - 1, (t.1 * scale) as i32 - 1, (t.2 * scale).ceil() as i32 + 2, (t.3 * scale).ceil() as i32 + 2]));
        let blur = self.shared.settings.lock().unwrap().0.blur as f32;
        if let Some(panes) = &mut self.panes {
            let all: Vec<_> = tiles.iter().map(|t| [t.0, t.1, t.2, t.3, t.4].map(|v| (v * scale) as f32)).collect();
            let _ = panes.set(&all, blur);
        }
    }

    /// Puts the window where it belongs, in the size that is chosen now.
    fn seat(&mut self, theirs: HWND) {
        self.corner(theirs);
        let Some(hwnd) = self.window.as_ref().map(|w| w.1) else { return };
        let r = self.place;
        unsafe { SetWindowPos(hwnd, HWND_TOPMOST, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
        if let Some(panes) = self.panes.as_ref().filter(|_| self.shared.open.load(Ordering::Relaxed)) {
            panes.place(hwnd, r);
        }
        self.lay();
    }

    fn open(&mut self, theirs: HWND) {
        // Without the page Windows' own panel stays.
        if !self.shared.ready.load(Ordering::Acquire) || self.window.is_none() {
            return;
        }
        veil(theirs);
        if self.shared.open.swap(true, Ordering::Relaxed) {
            return self.seat(theirs);
        }
        self.end_timer();
        self.back = std::ptr::null_mut();
        self.front = unsafe { GetForegroundWindow() } == theirs;
        self.watch(120);
        self.shared.pc.look(WHO, true);
        self.keys = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keys), GetModuleHandleW(std::ptr::null()), 0) };
        self.seat(theirs);
        let Some(hwnd) = self.window.as_ref().map(|w| w.1) else { return };
        let _ = self.shared.app.emit_to(LABEL, "control-open", json!({ "open": true, "side": self.side }));
        if let Some(panes) = &self.panes {
            panes.fade(true, hwnd, self.place, 160);
        }
    }

    fn close(&mut self, now: bool) {
        if self.shared.open.swap(false, Ordering::Relaxed) {
            unsafe { UnhookWindowsHookEx(self.keys) };
            self.shared.pc.look(WHO, false);
            let _ = self.shared.app.emit_to(LABEL, "control-open", json!({ "open": false }));
            if let (Some(panes), Some((_, hwnd))) = (&self.panes, &self.window) {
                panes.fade(false, *hwnd, self.place, GO);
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
        let own = self.window.as_ref().is_some_and(|w| w.1 == front);
        match self.shared.open.load(Ordering::Relaxed) {
            true if !there => {
                self.close(false);
                unveil(theirs);
            }
            _ if !there => self.back = std::ptr::null_mut(),
            true if front == theirs => self.front = true,
            false if front == theirs && !self.back.is_null() => {
                take_front(self.back);
                self.watch(400);
            }
            // It was only made clear, and is still in use.
            false if front == theirs => self.open(theirs),
            true if own || !self.front => {
                take_front(theirs);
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
            false if self.back.is_null() => {
                self.back = if front.is_null() { unsafe { GetShellWindow() } } else { front };
                take_front(theirs);
                self.watch(60);
            }
            false => {
                self.back = std::ptr::null_mut();
                open_or_close();
            }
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
        if let Some((_, hwnd)) = &self.window {
            over::cut(*hwnd, []);
        }
    }
}

fn run(shared: Arc<Shared>) {
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut message: MSG = std::mem::zeroed();
        // Gives the thread its queue before anyone writes to it.
        PeekMessageW(&mut message, std::ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        shared.thread.store(GetCurrentThreadId(), Ordering::Release);
        PAGE.set(Some(Box::leak(Box::new(shared.app.clone()))));
        let mut keeper = Keeper { shared, window: None, panes: None, hooks: Vec::new(), keys: std::ptr::null_mut(), place: RECT { left: 0, top: 0, right: 0, bottom: 0 }, side: "right", timer: 0, front: false, check: 0, back: std::ptr::null_mut() };
        keeper.update();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            match message.message {
                CHANGED if message.hwnd.is_null() => {
                    keeper.update();
                    if keeper.window.is_some() {
                        keeper.seat(theirs());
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
                LEFT if message.hwnd.is_null() => {}
                WM_TIMER if message.wParam == keeper.check && message.hwnd.is_null() => keeper.checked(),
                LAID if message.hwnd.is_null() => keeper.lay(),
                WM_TIMER if message.wParam == keeper.timer && message.hwnd.is_null() => keeper.gone(),
                _ => {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}
