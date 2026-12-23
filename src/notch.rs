//! Notchi: a small black shape in the middle of the screen's upper edge that
//! opens under the pointer. It shows the time or the music while it is small;
//! what is in it when it is open are the pages in `ui/notch`.
use crate::battery::{class_of, covered, pointer, screens, Screen};
use crate::desk::Desk;
use crate::over;
use crate::pc::Pc;
use crate::process::wide;
use crate::settings::{self, Settings};
use serde_json::{json, Value};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::DragQueryFileW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const LABEL: &str = "notch";
/// Who looks, for `Pc`.
const WHO: u8 = 2;
const CHANGED: u32 = WM_APP + 1;
const SHAPED: u32 = WM_APP + 2;
const COPIED: u32 = WM_APP + 3;
/// The window's size at 100 %: the open shape fits in, with some room.
const SIZE: (f64, f64) = (620.0, 320.0);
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
}

#[derive(Clone)]
pub struct Notch(Arc<Shared>);

/// Also what it shares with the rest: the city, the language, the colors.
fn part(all: &Settings) -> (settings::Notch, Value) {
    let d = &all.desk;
    (all.notch.clone(), json!({
        "notch": all.notch, "lang": all.lang, "accent": all.accent, "place": d.place, "hour24": d.hour24, "method": d.prayer_method, "source": d.prayer_source, "notify": d.prayer_notify,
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
        });
        let own = shared.clone();
        std::thread::spawn(move || run(own));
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
    /// Where it looks, in steps.
    gaze: Cell<(i32, i32)>,
}

impl Keeper {
    fn update(&mut self) {
        let conf = self.shared.settings.lock().unwrap().0.clone();
        if !conf.on {
            self.shared.ready.store(false, Ordering::Relaxed);
            if let Some((window, _)) = self.window.take() {
                let _ = window.destroy();
                self.shared.pc.follow(false);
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
        let place = {
            let k = conf.scale as f64 / 100.0 * over::scale(&screen);
            let (w, h) = ((SIZE.0 * k) as i32, (SIZE.1 * k) as i32);
            let left = (screen.rect.left + screen.rect.right - w) / 2;
            RECT { left, top: screen.rect.top, right: left + w, bottom: screen.rect.top + h }
        };
        if let Some((_, hwnd)) = &self.window {
            if self.screen.as_ref() != Some(&screen) || self.scale != conf.scale {
                unsafe { SetWindowPos(*hwnd, HWND_TOPMOST, place.left, place.top, place.right - place.left, place.bottom - place.top, SWP_NOACTIVATE) };
            }
        } else {
            self.window = over::create(&self.shared.app, LABEL, "notch/index.html", place);
            self.hidden = false;
            self.shared.pc.follow(true);
        }
        (self.screen, self.scale) = (Some(screen), conf.scale);
        let shelf = !conf.hidden.iter().any(|p| p == "shelf");
        unsafe {
            if shelf && self.ear.is_null() {
                self.ear = ear();
                AddClipboardFormatListener(self.ear);
            } else if !shelf && !self.ear.is_null() {
                DestroyWindow(std::mem::replace(&mut self.ear, std::ptr::null_mut()));
            }
        }
    }

    fn cut(&self) {
        let Some((window, hwnd)) = &self.window else { return };
        let k = window.scale_factor().unwrap_or(1.0);
        let [x, y, w, h] = *self.shared.shape.lock().unwrap();
        over::cut(*hwnd, [[(x * k).floor() as i32, (y * k).floor() as i32, (w * k).ceil() as i32 + 1, (h * k).ceil() as i32 + 1]]);
    }

    /// Out of the way of a game or a film.
    fn aside(&mut self) {
        let Some((_, hwnd)) = &self.window else { return };
        let hide = covered().is_some_and(|name| self.screen.as_ref().is_some_and(|s| s.name == name));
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

    /// Tells the page where the pointer is from it, only when that is new.
    fn gaze(&self) {
        let Some(screen) = self.screen.as_ref().filter(|_| self.window.is_some() && !self.hidden) else { return };
        let p = pointer();
        let step = |v: i32, by: f64| ((v as f64 / by).tanh() * 6.0).round() as i32;
        let new = (step(p.x - (screen.rect.left + screen.rect.right) / 2, 700.0), step(p.y - screen.rect.top, 500.0));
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
        let mut keeper = Keeper { shared, window: None, screen: None, scale: 0, ear: std::ptr::null_mut(), hidden: false, gaze: Cell::default() };
        keeper.update();
        let (eyes, slow) = (SetTimer(std::ptr::null_mut(), 0, 110, None), SetTimer(std::ptr::null_mut(), 0, 700, None));
        let mut turn = 0u32;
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
                WM_TIMER if own && message.wParam == eyes => {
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
