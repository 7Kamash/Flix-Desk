//! Notchi: a small black shape in the middle of the screen's upper edge that
//! opens under the pointer. It shows the time or the music while it is small;
//! what is in it when it is open are the pages in `ui/notch`.
use crate::battery::{class_of, covered, pointer, screens, Screen};
use crate::desk::Desk;
use crate::dock::filled;
use crate::over;
use crate::pc::{self, Pc};
use crate::process::wide;
use crate::settings::{self, Settings};
use serde_json::{json, Value};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, VK_CAPITAL, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::Shell::DragQueryFileW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const LABEL: &str = "notch";
/// Who looks, for `Pc`.
const WHO: u8 = 2;
const CHANGED: u32 = WM_APP + 1;
const SHAPED: u32 = WM_APP + 2;
const COPIED: u32 = WM_APP + 3;
const DRAG: u32 = WM_APP + 4;
/// The window's size at 100 %: the open shape fits in, with some room.
const SIZE: (f64, f64) = (620.0, 320.0);
/// Half of the open shape. It stays on the screen, wherever it is dragged.
const HALF: f64 = 280.0;
/// What a combination of keys can do; the names are those in the settings.
const KEYS: [&str; 5] = ["open", "stay", "shelf", "control", "capture"];
const TEXT: u32 = 13;
const FILES: u32 = 15;

struct Shared {
    app: AppHandle,
    pc: Pc,
    settings: Mutex<(settings::Notch, Value)>,
    /// The part of the window that is there: x, y, width and height.
    shape: Mutex<[f64; 4]>,
    thread: AtomicU32,
    ready: AtomicBool,
    open: AtomicBool,
    /// The window the person works in, and whether they type here instead.
    before: AtomicIsize,
    typing: AtomicBool,
    /// The combinations of keys that another program has already.
    taken: Mutex<Vec<&'static str>>,
}

#[derive(Clone)]
pub struct Notch(Arc<Shared>);

/// Also what it shares with the rest: the city, the language, the colors.
fn part(all: &Settings) -> (settings::Notch, Value) {
    let d = &all.desk;
    (all.notch.clone(), json!({
        "notch": all.notch, "lang": all.lang, "accent": all.accent, "text": all.text, "place": d.place, "hour24": d.hour24, "method": d.prayer_method, "source": d.prayer_source, "notify": d.prayer_notify, "tune": d.prayer_tune,
    }))
}

impl Notch {
    pub fn start(app: &AppHandle, pc: &Pc, all: &Settings) -> Self {
        let shared = Arc::new(Shared {
            app: app.clone(),
            pc: pc.clone(),
            settings: Mutex::new(part(all)),
            shape: Mutex::default(),
            thread: AtomicU32::new(0),
            ready: AtomicBool::new(false),
            open: AtomicBool::new(false),
            before: AtomicIsize::new(0),
            typing: AtomicBool::new(false),
            taken: Mutex::default(),
        });
        let own = shared.clone();
        crate::process::task("notchi", move || run(own));
        Self(shared)
    }

    pub fn apply(&self, all: &Settings) {
        let new = part(all);
        let _ = self.0.app.emit("notch", &new.1);
        *self.0.settings.lock().unwrap() = new;
        self.post(CHANGED);
    }

    fn post(&self, message: u32) {
        let thread = self.0.thread.load(Ordering::Acquire);
        if thread != 0 {
            unsafe { PostThreadMessageW(thread, message, 0, 0) };
        }
    }

    pub fn load(&self, desk: &Desk) -> Value {
        let mut all = self.0.settings.lock().unwrap().1.clone();
        all["pc"] = self.0.pc.state();
        let kept = desk.kept();
        all["kept"] = json!({ "notch": kept["notch"], "prayerTable": kept["prayerTable"] });
        all
    }

    /// Where the shape is in its window, and whether it is open.
    pub fn shape(&self, shape: [f64; 4], open: bool) {
        *self.0.shape.lock().unwrap() = shape;
        self.0.ready.store(true, Ordering::Release);
        if self.0.open.swap(open, Ordering::Relaxed) != open {
            self.0.pc.look(WHO, open);
        }
        self.post(SHAPED);
    }

    pub fn drag(&self) {
        self.post(DRAG);
    }

    pub fn taken(&self) -> Vec<&'static str> {
        self.0.taken.lock().unwrap().clone()
    }

    pub fn status(&self) -> &'static str {
        if self.0.ready.load(Ordering::Relaxed) { "on" } else { "starting" }
    }

    /// Something is typed into it: only then it takes the keyboard, and gives
    /// it back when that is over.
    pub fn typing(&self, on: bool) {
        let Some(window) = self.0.app.get_webview_window(LABEL) else { return };
        let Ok(hwnd) = window.hwnd().map(|w| w.0 as HWND) else { return };
        self.0.typing.store(on, Ordering::Relaxed);
        // Tauri's `set_focusable` would write the window's whole style anew,
        // and it would be gone from the screen.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let never = WS_EX_NOACTIVATE as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if on { style & !never } else { style | never });
        }
        // Afterwards `front` gives the keyboard back.
        if on {
            over::take_front(hwnd);
        }
    }
}

/// Opens a file of the shelf, or its folder with it chosen.
pub fn file(path: &str, folder: bool) {
    use std::os::windows::process::CommandExt;
    if !std::path::Path::new(path).exists() {
        return;
    }
    if folder {
        let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{path}\"")).spawn();
    } else {
        crate::pc::open(path);
    }
}

/// "Ctrl+Alt+N" as Windows takes it. One key alone is not enough, unless it is
/// one of the row above the numbers.
fn keys(text: &str) -> Option<(u32, u32)> {
    let (mut with, mut key) = (0, None);
    for part in text.split('+') {
        match part {
            "Ctrl" => with |= MOD_CONTROL,
            "Alt" => with |= MOD_ALT,
            "Shift" => with |= MOD_SHIFT,
            "Win" => with |= MOD_WIN,
            "Space" => key = Some(0x20),
            _ if part.len() == 1 && part.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) => key = Some(part.as_bytes()[0] as u32),
            _ => key = Some(0x6f + part.strip_prefix('F')?.parse::<u32>().ok().filter(|n| (1..=24).contains(n))?),
        }
    }
    let key = key?;
    (with & (MOD_CONTROL | MOD_ALT | MOD_WIN) != 0 || key >= 0x70).then_some((with | MOD_NOREPEAT, key))
}

// ================= what was copied =================
/// The text or the files that were copied just now. Programs that keep
/// passwords mark them, and those are left alone.
fn copied(window: HWND) -> Option<Value> {
    unsafe {
        let format = |name: &str| RegisterClipboardFormatW(wide(name).as_ptr());
        // Whoever copied may still hold it.
        if (0..5).all(|_| OpenClipboard(window) == 0 && { std::thread::sleep(std::time::Duration::from_millis(15)); true }) {
            return None;
        }
        let read = || {
            if IsClipboardFormatAvailable(format("ExcludeClipboardContentFromMonitorProcessing")) != 0 || IsClipboardFormatAvailable(format("Clipboard Viewer Ignore")) != 0 {
                return None;
            }
            let history = GetClipboardData(format("CanIncludeInClipboardHistory"));
            if !history.is_null() {
                let p = GlobalLock(history) as *const u32;
                let no = !p.is_null() && p.read_unaligned() == 0;
                GlobalUnlock(history);
                if no {
                    return None;
                }
            }
            if IsClipboardFormatAvailable(FILES) != 0 {
                let drop = GetClipboardData(FILES);
                let count = DragQueryFileW(drop as _, u32::MAX, std::ptr::null_mut(), 0).min(20);
                let files: Vec<String> = (0..count).map(|i| {
                    let mut name = [0u16; 1024];
                    let n = DragQueryFileW(drop as _, i, name.as_mut_ptr(), 1024);
                    String::from_utf16_lossy(&name[..n as usize])
                }).collect();
                return Some(json!({ "files": files }));
            }
            let text = GetClipboardData(TEXT);
            let p = if text.is_null() { std::ptr::null() } else { GlobalLock(text) as *const u16 };
            if p.is_null() {
                return None;
            }
            let length = (0..20_000).take_while(|i| *p.add(*i) != 0).count();
            let out = String::from_utf16_lossy(std::slice::from_raw_parts(p, length));
            GlobalUnlock(text);
            (!out.trim().is_empty()).then(|| json!({ "text": out }))
        };
        let out = read();
        CloseClipboard();
        out
    }
}

unsafe extern "system" fn hear(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_CLIPBOARDUPDATE {
        PostThreadMessageW(GetCurrentThreadId(), COPIED, 0, 0);
        return 0;
    }
    DefWindowProcW(window, message, w, l)
}

/// A window that nobody sees, only to be told of the clipboard.
fn ear() -> HWND {
    unsafe {
        let class = wide("GlassBarEar");
        let mut c: WNDCLASSW = std::mem::zeroed();
        c.lpfnWndProc = Some(hear);
        (c.lpszClassName, c.hInstance) = (class.as_ptr(), GetModuleHandleW(std::ptr::null()));
        RegisterClassW(&c);
        CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), c.hInstance, std::ptr::null())
    }
}

// ================= the window =================
struct Keeper {
    shared: Arc<Shared>,
    window: Option<(WebviewWindow, HWND)>,
    screen: Option<Screen>,
    scale: u32,
    ear: HWND,
    hidden: bool,
    /// A game or a film fills a screen.
    rest: bool,
    /// Since when, and whether the pages know it.
    game: Option<(Instant, bool)>,
    /// Where it looks, in steps.
    gaze: Cell<(i32, i32)>,
    /// Its middle, as a share of the screen's width.
    x: f64,
    /// While it is dragged: how far right of its middle it was taken.
    held: Option<i32>,
    keys: [String; 5],
    /// A maximised window fills its screen.
    filled: bool,
    caps: Option<bool>,
    /// What is asked for again and again: thin, away from full screens, Caps Lock.
    looks: (bool, bool, bool),
}

/// Where the window belongs, for a middle at this share of the screen.
fn place(screen: &Screen, scale: u32, x: f64) -> RECT {
    let k = scale as f64 / 100.0 * over::scale(screen);
    let (w, h) = ((SIZE.0 * k) as i32, (SIZE.1 * k) as i32);
    let wide = (screen.rect.right - screen.rect.left) as f64;
    let half = (HALF * k).min(wide / 2.0);
    let left = screen.rect.left + (wide * x).clamp(half, wide - half) as i32 - w / 2;
    RECT { left, top: screen.rect.top, right: left + w, bottom: screen.rect.top + h }
}

impl Keeper {
    fn update(&mut self) {
        let conf = self.shared.settings.lock().unwrap().0.clone();
        if !conf.on {
            self.shared.ready.store(false, Ordering::Relaxed);
            if let Some((window, _)) = self.window.take() {
                let _ = window.destroy();
                self.shared.pc.follow(false);
                self.shared.pc.watch(0);
                self.hear_keys(Default::default());
                self.shared.pc.look(WHO, false);
                self.shared.open.store(false, Ordering::Relaxed);
            }
            if !self.ear.is_null() {
                unsafe { DestroyWindow(std::mem::replace(&mut self.ear, std::ptr::null_mut())) };
            }
            return;
        }
        if self.window.as_ref().is_some_and(|(_, hwnd)| unsafe { IsWindow(*hwnd) } == 0) {
            self.window = None;
        }
        let all = screens();
        let Some(screen) = all.iter().find(|s| s.name == conf.monitor).or_else(|| all.iter().find(|s| s.primary)).or(all.first()).cloned() else { return };
        let x = conf.number("place", "x");
        let place = place(&screen, conf.scale, x);
        if let Some((_, hwnd)) = &self.window {
            if self.held.is_none() && (self.screen.as_ref() != Some(&screen) || self.scale != conf.scale || self.x != x) {
                unsafe { SetWindowPos(*hwnd, HWND_TOPMOST, place.left, place.top, place.right - place.left, place.bottom - place.top, SWP_NOACTIVATE) };
            }
        } else {
            self.window = over::create(&self.shared.app, LABEL, "notch/index.html", place);
            (self.hidden, self.rest) = (false, false);
            self.filled = false;
            self.shared.pc.follow(true);
        }
        (self.screen, self.scale, self.x) = (Some(screen), conf.scale, x);
        self.looks = (conf.flag("place", "thin"), conf.word("place", "full") != "stay", conf.flag("notice", "caps"));
        let shown = ["left", "middle", "right"].map(|side| conf.word("small", side).to_owned());
        let used = |name: &str| shown.iter().any(|s| s == name);
        self.shared.pc.watch([
            (pc::SOUND, conf.flag("notice", "sound")),
            (pc::LIGHT, conf.flag("notice", "light")),
            (pc::OUTPUT, conf.flag("notice", "headset") || conf.flag("music", "pause")),
            (pc::NET, conf.flag("notice", "net")),
            (pc::POWER, conf.flag("notice", "power") || used("battery")),
            (pc::LOAD, used("cpu") || used("ram")),
        ].into_iter().filter(|w| w.1).map(|w| w.0).sum());
        self.hear_keys(KEYS.map(|k| conf.word("keys", k).to_owned()));
        let shelf = !conf.hidden.iter().any(|p| p == "shelf") && (conf.flag("shelf", "texts") || conf.flag("shelf", "files"));
        unsafe {
            if shelf && self.ear.is_null() {
                self.ear = ear();
                AddClipboardFormatListener(self.ear);
            } else if !shelf && !self.ear.is_null() {
                DestroyWindow(std::mem::replace(&mut self.ear, std::ptr::null_mut()));
            }
        }
    }

    /// Only this thread hears of them.
    fn hear_keys(&mut self, new: [String; 5]) {
        if new == self.keys {
            return;
        }
        let mut taken = Vec::new();
        for (i, text) in new.iter().enumerate() {
            unsafe {
                UnregisterHotKey(std::ptr::null_mut(), i as i32 + 1);
                if let Some((with, key)) = keys(text) {
                    if RegisterHotKey(std::ptr::null_mut(), i as i32 + 1, with, key) == 0 {
                        taken.push(KEYS[i]);
                    }
                }
            }
        }
        self.keys = new;
        *self.shared.taken.lock().unwrap() = taken;
    }

    fn pressed(&self, number: usize) {
        match KEYS.get(number.wrapping_sub(1)) {
            Some(&"capture") => self.shared.pc.act("capture".into(), Value::Null),
            Some(name) => drop(self.shared.app.emit_to(LABEL, "notch-key", name)),
            None => {}
        }
    }

    /// Goes along with the pointer, and stays where it is let go.
    fn follow(&mut self) {
        let (Some((_, hwnd)), Some(screen), Some(off)) = (&self.window, &self.screen, self.held) else { return };
        let r = screen.rect;
        let wide = (r.right - r.left) as f64;
        let mut x = (pointer().x - off - r.left) as f64 / wide;
        // The middle holds it a little.
        if (x - 0.5).abs() * wide < 16.0 * over::scale(screen) {
            x = 0.5;
        }
        let x = (x.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0;
        let to = place(screen, self.scale, x);
        unsafe { SetWindowPos(*hwnd, HWND_TOPMOST, to.left, to.top, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE) };
        let button = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { VK_RBUTTON } else { VK_LBUTTON };
        if unsafe { GetAsyncKeyState(button as i32) } >= 0 {
            self.held = None;
            self.x = x;
            let app = self.shared.app.clone();
            std::thread::spawn(move || {
                let _ = app.emit_to(LABEL, "notch-placed", ());
                let _ = crate::notch_set(app, json!({ "place": { "x": x } }));
            });
        }
    }

    fn cut(&self) {
        let Some((window, hwnd)) = &self.window else { return };
        let k = window.scale_factor().unwrap_or(1.0);
        let [x, y, w, h] = *self.shared.shape.lock().unwrap();
        over::cut(*hwnd, [[(x * k).floor() as i32, (y * k).floor() as i32, (w * k).ceil() as i32 + 1, (h * k).ceil() as i32 + 1]]);
    }

    /// A game keeps the computer for itself. Not at once: a video can be large
    /// for a moment.
    fn spare(&mut self, game: bool) {
        let since = game.then(|| self.game.map_or_else(Instant::now, |(at, _)| at));
        let spare = since.is_some_and(|at| at.elapsed().as_secs() >= 8);
        if spare != self.game.is_some_and(|(_, spare)| spare) {
            over::spare(&self.shared.app, spare);
        }
        self.game = since.map(|at| (at, spare));
    }

    /// Out of the way of a game or a film.
    fn aside(&mut self) {
        let game = covered();
        self.spare(game.is_some());
        let Some((_, hwnd)) = &self.window else { return };
        let (thin, away, _) = self.looks;
        let middle = self.screen.as_ref().map_or(POINT { x: 0, y: 0 }, |s| POINT { x: (s.rect.left + s.rect.right) / 2, y: (s.rect.top + s.rect.bottom) / 2 });
        // A line over a large window, and over a game or a film it may stay in.
        let here = game.as_ref().is_some_and(|name| self.screen.as_ref().is_some_and(|s| s.name == *name));
        let full = here && !away || thin && filled().contains(&(unsafe { MonitorFromPoint(middle, MONITOR_DEFAULTTONEAREST) } as isize));
        if full != self.filled {
            self.filled = full;
            let _ = self.shared.app.emit_to(LABEL, "notch-filled", full);
        }
        // While someone plays, on whatever screen, nothing here moves.
        if game.is_some() != self.rest {
            self.rest = game.is_some();
            let _ = self.shared.app.emit_to(LABEL, "notch-rest", self.rest);
        }
        let hide = away && here;
        if hide != self.hidden {
            self.hidden = hide;
            unsafe { ShowWindow(*hwnd, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
            let _ = self.shared.app.emit_to(LABEL, "notch-hidden", hide);
        }
        // Another program's window may have come over it.
        if !hide && unsafe { class_of(GetForegroundWindow()) } != "XamlExplorerHostIslandWindow" {
            unsafe { SetWindowPos(*hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
        }
    }

    /// A press on the page takes the keyboard from the program in use, which
    /// gets it back unless something is typed here.
    fn front(&self) {
        let Some((_, own)) = &self.window else { return };
        let front = unsafe { GetForegroundWindow() };
        if front != *own {
            if !front.is_null() {
                self.shared.before.store(front as isize, Ordering::Relaxed);
            }
        } else if !self.shared.typing.load(Ordering::Relaxed) {
            let before = self.shared.before.load(Ordering::Relaxed) as HWND;
            unsafe { SetForegroundWindow(if IsWindow(before) != 0 { before } else { GetShellWindow() }) };
        }
    }

    /// Whether Caps Lock is on, when that is new.
    fn caps(&mut self) {
        if !self.looks.2 || self.window.is_none() {
            self.caps = None;
            return;
        }
        let on = unsafe { GetKeyState(VK_CAPITAL as i32) } & 1 != 0;
        if self.caps.replace(on).is_some_and(|was| was != on) {
            let _ = self.shared.app.emit_to(LABEL, "notch-caps", on);
        }
    }

    /// Tells the page where the pointer is from it, only when that is new.
    fn gaze(&self) {
        let Some(screen) = self.screen.as_ref().filter(|_| self.window.is_some() && !self.hidden && !self.rest) else { return };
        let p = pointer();
        // A line has no eyes, until the pointer is there.
        if self.filled && p.y > screen.rect.top + (400.0 * over::scale(screen)) as i32 {
            return;
        }
        let step = |v: i32, by: f64| ((v as f64 / by).tanh() * 6.0).round() as i32;
        let new = (step(p.x - screen.rect.left - ((screen.rect.right - screen.rect.left) as f64 * self.x) as i32, 700.0), step(p.y - screen.rect.top, 500.0));
        if self.gaze.replace(new) != new {
            let _ = self.shared.app.emit_to(LABEL, "notch-gaze", json!([new.0 as f64 / 6.0, new.1 as f64 / 6.0]));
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
        let mut keeper = Keeper { shared, window: None, screen: None, scale: 0, ear: std::ptr::null_mut(), hidden: false, rest: false, game: None, gaze: Cell::default(), x: 0.5, held: None, keys: Default::default(), filled: false, caps: None, looks: (false, true, false) };
        keeper.update();
        let (eyes, slow) = (SetTimer(std::ptr::null_mut(), 0, 110, None), SetTimer(std::ptr::null_mut(), 0, 700, None));
        let (mut turn, mut drag) = (0u32, 0);
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            let own = message.hwnd.is_null();
            match message.message {
                CHANGED if own => {
                    keeper.update();
                    keeper.cut();
                }
                SHAPED if own => keeper.cut(),
                COPIED if own => {
                    if let Some(new) = copied(keeper.ear) {
                        let _ = keeper.shared.app.emit_to(LABEL, "notch-copied", new);
                    }
                }
                WM_HOTKEY => keeper.pressed(message.wParam),
                DRAG if own && keeper.held.is_none() => {
                    if let Some((_, hwnd)) = &keeper.window {
                        let mut r: RECT = std::mem::zeroed();
                        GetWindowRect(*hwnd, &mut r);
                        keeper.held = Some(pointer().x - (r.left + r.right) / 2);
                        drag = SetTimer(std::ptr::null_mut(), 0, 12, None);
                    }
                }
                WM_TIMER if own && drag != 0 && message.wParam == drag => {
                    keeper.follow();
                    if keeper.held.is_none() {
                        KillTimer(std::ptr::null_mut(), std::mem::take(&mut drag));
                    }
                }
                WM_TIMER if own && message.wParam == eyes => {
                    keeper.caps();
                    keeper.front();
                    keeper.gaze();
                }
                WM_TIMER if own && message.wParam == slow => {
                    turn += 1;
                    keeper.aside();
                    // Screens come and go.
                    if turn % 6 == 0 && keeper.window.is_some() {
                        keeper.update();
                    }
                }
                _ => {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations_of_keys() {
        assert_eq!(keys("Ctrl+Alt+N"), Some((MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x4e)));
        assert_eq!(keys("Win+Shift+5"), Some((MOD_WIN | MOD_SHIFT | MOD_NOREPEAT, 0x35)));
        assert_eq!((keys("F9"), keys("Ctrl+Space")), (Some((MOD_NOREPEAT, 0x78)), Some((MOD_CONTROL | MOD_NOREPEAT, 0x20))));
        for no in ["", "N", "Shift+N", "Ctrl+", "Ctrl+Alt", "Ctrl+Tab", "F25"] {
            assert_eq!(keys(no), None, "{no}");
        }
    }

    #[test]
    fn it_stays_on_its_screen() {
        let mut screen = screens().into_iter().next().unwrap();
        screen.rect = RECT { left: -1920, top: 40, right: 0, bottom: 1120 };
        let k = over::scale(&screen);
        for x in [0.0, 0.5, 1.0] {
            let r = place(&screen, 100, x);
            let middle = (r.left + r.right) / 2;
            assert!(middle - (HALF * k) as i32 >= -1921 && middle + (HALF * k) as i32 <= 1 && r.top == 40);
        }
        assert!(((place(&screen, 100, 0.5).left + place(&screen, 100, 0.5).right) / 2 + 960).abs() <= 1);
    }
}
