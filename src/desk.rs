//! What is on the desktop: the clock, the date, the prayer times, the adhkar
//! the verse and the hadith, below every other window and above the wallpaper
//! and its icons (desk/widgets.rs). While they are arranged, or something is
//! read, a chosen screen has a see-through window with the page `ui/desk`.
mod widgets;
use crate::battery::{screens, Screen};
use crate::icons::{self, Icons, Place};
use crate::process::wide;
use crate::settings;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use windows::core::HSTRING;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper, IShellDispatch4, Shell};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_EXCLUDED_FROM_PEEK};
use windows_sys::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
use windows_sys::Win32::System::Ole::OleInitialize;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const LABEL: &str = "desk-";
const CHANGED: u32 = WM_APP + 1;
/// What `CHANGED` is about, when it isn't the settings.
const FRONT: usize = 1;
const ICONS: usize = 2;
const KEPT: usize = 3;
const SOUND: usize = 4;

/// The wallpaper of one screen, as Windows shows it there.
#[derive(Clone, PartialEq, Default)]
struct Wall {
    path: String,
    /// center, tile, stretch, fit, fill or span, from 0
    position: i32,
    color: u32,
    /// Counts the changes, so that the page asks for the new picture.
    version: u32,
}

struct Shared {
    app: AppHandle,
    /// The desktop's part of them, the language and the dock.
    settings: Mutex<(settings::Desk, String, Value, settings::Text)>,
    /// Favorites, the verse, the adhkar that were said: what isn't a setting.
    kept: Mutex<Value>,
    file: PathBuf,
    shown: Mutex<HashMap<String, Screen>>,
    walls: Mutex<HashMap<String, Wall>>,
    /// The icons of Windows' desktop.
    icons: Mutex<Vec<Place>>,
    /// The mouse goes through a page to one of them.
    through: AtomicBool,
    thread: AtomicU32,
    arranging: AtomicBool,
    /// What is read in a page, and on which screen.
    sheet: Mutex<Option<(String, &'static str)>>,
    /// The pages that have drawn themselves.
    ready: Mutex<HashSet<String>>,
    /// What the sound said, and which one.
    heard: Mutex<Vec<(u32, crate::voice::Heard)>>,
}

#[derive(Clone)]
pub struct Desk(Arc<Shared>);

impl Desk {
    pub fn start(app: &AppHandle, dir: &Path, all: &settings::Settings) -> Self {
        let file = dir.join("desk.json");
        // The favorites and the khatma: a file that can't be read is not
        // written over, and its last good copy takes its place.
        let read = |file: &Path| std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).filter(Value::is_object);
        let good = file.with_extension("good.json");
        let kept = read(&file).inspect(|_| drop(std::fs::copy(&file, &good))).or_else(|| {
            let _ = std::fs::copy(&file, file.with_extension("broken.json"));
            read(&good)
        });
        let shared = Arc::new(Shared {
            app: app.clone(),
            settings: Mutex::new(part(all)),
            kept: Mutex::new(kept.unwrap_or_else(|| json!({}))),
            file,
            shown: Mutex::default(),
            walls: Mutex::default(),
            icons: Mutex::default(),
            through: AtomicBool::new(false),
            thread: AtomicU32::new(0),
            arranging: AtomicBool::new(false),
            sheet: Mutex::default(),
            ready: Mutex::default(),
            heard: Mutex::default(),
        });
        let own = shared.clone();
        crate::process::task("desktop", move || run(own));
        Self(shared)
    }

    /// Only what is kept, for the tests of others.
    #[cfg(test)]
    pub fn still(app: &AppHandle, file: std::path::PathBuf, kept: Value) -> Self {
        Self(Arc::new(Shared { app: app.clone(), settings: Mutex::new(part(&settings::Settings::defaults())), kept: Mutex::new(kept), file, shown: Mutex::default(), walls: Mutex::default(), icons: Mutex::default(), through: AtomicBool::new(false), thread: AtomicU32::new(0), arranging: AtomicBool::new(false), sheet: Mutex::default(), ready: Mutex::default(), heard: Mutex::default() }))
    }

    pub fn apply(&self, all: &settings::Settings) {
        let new = part(all);
        let _ = self.0.app.emit("desk", json!({ "desk": new.0, "lang": new.1, "dock": new.2, "text": new.3 }));
        *self.0.settings.lock().unwrap() = new;
        self.wake();
    }

    fn wake(&self) {
        self.0.post(0);
    }

    /// The pointer is over an icon below the page: the icon has the mouse
    /// until the pointer is somewhere else, or over one of the `buttons`.
    pub fn let_through(&self, window: &WebviewWindow, buttons: Vec<Piece>) {
        let_through(&self.0, window, buttons);
    }

    /// What the page in a window starts from.
    pub fn load(&self, label: &str) -> Value {
        let s = self.0.settings.lock().unwrap().clone();
        let shown = self.0.shown.lock().unwrap();
        json!({
            "desk": s.0,
            "lang": s.1,
            "dock": s.2,
            "text": s.3,
            "kept": *self.0.kept.lock().unwrap(),
            "screen": shown.get(label),
            "here": self.0.arranging.load(Ordering::Relaxed) && of_desk(&s.0).contains_key(label),
            // Another verse, and what a prayer's time brings, is up to the widgets.
            "lead": false,
            "sheet": self.0.sheet.lock().unwrap().as_ref().filter(|s| s.0 == label).map(|s| s.1),
            "wall": wall_json(&self.0, label, shown.get(label)),
            "arranging": self.0.arranging.load(Ordering::Relaxed),
            "icons": shown.get(label).map(|s| icons_json(&self.0, label, s)),
        })
    }

    /// The wallpaper below one of the pages.
    pub fn lies(&self, label: &str) -> Option<crate::wall::Lies> {
        let screen = self.0.shown.lock().unwrap().get(label)?.clone();
        let wall = self.0.walls.lock().unwrap().get(label).cloned().unwrap_or_default();
        Some(crate::wall::Lies { path: wall.path, position: wall.position, color: wall.color, screen: (screen.width, screen.height), offset: (screen.offset[0], screen.offset[1]) })
    }

    pub fn wall_file(&self, label: &str) -> Option<Vec<u8>> {
        let path = self.0.walls.lock().unwrap().get(label)?.path.clone();
        std::fs::read(path).ok()
    }

    /// Whether something is on a screen now.
    pub fn shown(&self) -> bool {
        !self.0.shown.lock().unwrap().is_empty()
    }

    pub fn kept(&self) -> Value {
        self.0.kept.lock().unwrap().clone()
    }

    /// Changes only what `patch` names; every page hears of it.
    pub fn keep(&self, patch: Map<String, Value>) -> Result<(), String> {
        self.0.keep(patch)
    }

    /// A page has drawn itself: it can take the place of the widgets.
    pub fn ready(&self, label: &str) {
        self.0.ready.lock().unwrap().insert(label.to_owned());
        self.wake();
    }

    /// The person has read enough.
    pub fn close_sheet(&self) {
        *self.0.sheet.lock().unwrap() = None;
        self.wake();
    }

    /// The desktop comes up with everything on it ready to be dragged, and
    /// goes back when that is over.
    pub fn arrange(&self, on: bool) {
        if self.0.arranging.swap(on, Ordering::Relaxed) == on {
            return;
        }
        *self.0.sheet.lock().unwrap() = None;
        self.wake();
        let _ = self.0.app.emit("desk-arrange", on);
        let own = self.0.clone();
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if let Ok(shell) = CoCreateInstance::<_, IShellDispatch4>(&Shell, None, CLSCTX_ALL) {
                let _ = if on { shell.MinimizeAll() } else { shell.UndoMinimizeALL() };
            }
            if on {
                // The page has the keyboard for Ctrl+Z and Escape until something else is clicked.
                std::thread::sleep(std::time::Duration::from_millis(700));
                for _ in 0..50 {
                    if !own.ready.lock().unwrap().is_empty() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                let first = own.shown.lock().unwrap().keys().min().cloned();
                if let Some(window) = first.filter(|_| own.arranging.load(Ordering::Relaxed)).and_then(|l| own.app.get_webview_window(&l)) {
                    let _ = window.set_focus();
                }
            }
        });
    }
}

impl Shared {
    fn post(&self, about: usize) {
        let thread = self.thread.load(Ordering::Acquire);
        if thread != 0 {
            unsafe { PostThreadMessageW(thread, CHANGED, about, 0) };
        }
    }

    fn keep(&self, patch: Map<String, Value>) -> Result<(), String> {
        {
            let mut kept = self.kept.lock().unwrap();
            for (key, value) in patch.iter() {
                kept[key] = value.clone();
            }
            let part = self.file.with_extension("part");
            std::fs::write(&part, kept.to_string()).and_then(|_| std::fs::rename(&part, &self.file)).map_err(|e| e.to_string())?;
        }
        let _ = self.app.emit("desk-kept", patch);
        self.post(KEPT);
        Ok(())
    }

    /// The tafsir, the whole surah, the adhkar or what a hadith means.
    fn open_sheet(&self, label: &str, what: &'static str) {
        let was = self.sheet.lock().unwrap().replace((label.to_owned(), what));
        if was.is_some_and(|w| w.0 == label) {
            let _ = self.app.emit_to(label, "desk-sheet", what);
        }
        self.post(0);
    }
}

/// What was dragged may be another icon's place now.
fn settled(shared: &Shared, dragged: bool) {
    if dragged {
        // Explorer needs a moment to put it down.
        for wait in [120, 500] {
            std::thread::sleep(std::time::Duration::from_millis(wait));
            shared.post(ICONS);
        }
    }
}

/// Where the icons on this screen are in its page: left, top, width, height.
fn icons_json(shared: &Shared, label: &str, screen: &Screen) -> Value {
    let scale = shared.app.get_webview_window(label).and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
    let r = screen.work;
    let here = |p: &&Place| p[0] < r.right && p[2] > r.left && p[1] < r.bottom && p[3] > r.top;
    shared.icons.lock().unwrap().iter().filter(here).map(|p| json!([p[0] - r.left, p[1] - r.top, p[2] - p[0], p[3] - p[1]].map(|n| n as f64 / scale))).collect()
}

fn let_through(shared: &Arc<Shared>, window: &WebviewWindow, buttons: Vec<Piece>) {
    let (Ok(hwnd), scale) = (window.hwnd(), window.scale_factor().unwrap_or(1.0)) else { return };
    if shared.arranging.load(Ordering::Relaxed) || shared.through.swap(true, Ordering::AcqRel) {
        return;
    }
    let (shared, hwnd) = (shared.clone(), hwnd.0 as usize);
    std::thread::spawn(move || {
        let hwnd = hwnd as HWND;
        let mut r = unsafe { std::mem::zeroed() };
        unsafe { GetWindowRect(hwnd, &mut r) };
        let buttons: Vec<Place> = buttons.iter().map(|Piece(x, y, w, h)| [r.left + (x * scale) as i32, r.top + (y * scale) as i32, r.left + ((x + w) * scale) as i32, r.top + ((y + h) * scale) as i32]).collect();
        let on = |places: &[Place], x, y| places.iter().any(|p| icons::holds(p, x, y));
        let dragged = icons::let_through(hwnd, |x, y| on(&shared.icons.lock().unwrap(), x, y) && !on(&buttons, x, y));
        shared.through.store(false, Ordering::Release);
        settled(&shared, dragged);
    });
}

/// How the dock looks and where it is, without what is in it.
fn dock(all: &settings::Settings) -> Value {
    let mut dock = serde_json::to_value(&all.dock).unwrap_or_default();
    if let Some(d) = dock.as_object_mut() {
        d.remove("items");
        d.insert("height".into(), all.dock.height().into());
        d.insert("thick".into(), all.dock.thick().into());
        d.insert("tone".into(), format!("#{:06x}", crate::dock::accent(all) & 0xFF_FFFF).into());
    }
    dock
}

fn part(all: &settings::Settings) -> (settings::Desk, String, Value, settings::Text) {
    (all.desk.clone(), all.lang.clone(), dock(all), all.text.clone())
}

fn wall_json(shared: &Shared, label: &str, screen: Option<&Screen>) -> Value {
    let w = shared.walls.lock().unwrap().get(label).cloned().unwrap_or_default();
    json!({
        "url": if w.path.is_empty() { String::new() } else { format!("http://wall.localhost/{label}?{}", w.version) },
        "position": w.position,
        "color": format!("#{:02x}{:02x}{:02x}", w.color & 255, w.color >> 8 & 255, w.color >> 16 & 255),
        "screen": screen,
    })
}

/// A piece of the page that is there to be seen and clicked. Everything else
/// in the window lets the desktop below have the mouse.
#[derive(Deserialize)]
pub struct Piece(f64, f64, f64, f64);

pub fn set_region(window: &WebviewWindow, pieces: Option<Vec<Piece>>) {
    let Ok(hwnd) = window.hwnd() else { return };
    let scale = window.scale_factor().unwrap_or(1.0);
    unsafe {
        let Some(pieces) = pieces else {
            SetWindowRgn(hwnd.0 as HWND, std::ptr::null_mut(), 1);
            return;
        };
        let all = CreateRectRgn(0, 0, 0, 0);
        for Piece(x, y, w, h) in pieces {
            let part = CreateRectRgn((x * scale) as i32, (y * scale) as i32, ((x + w) * scale).ceil() as i32, ((y + h) * scale).ceil() as i32);
            CombineRgn(all, all, part, RGN_OR);
            DeleteObject(part);
        }
        // The region is the window's from here on.
        SetWindowRgn(hwnd.0 as HWND, all, 1);
    }
}

/// What the themes send for the parts of the old frame; not in the headers.
const DRAW_CAPTION: u32 = 0xAE;
const DRAW_FRAME: u32 = 0xAF;

/// The page is a part of the desktop: a click on it doesn't take the keyboard
/// from the program in use, and nothing but `order` moves it up or down.
unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    match message {
        WM_WINDOWPOSCHANGING => {
            (*(l as *mut WINDOWPOS)).flags |= SWP_NOZORDER;
            DefSubclassProc(window, message, w, l)
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        // A window with a region gets Windows' old title bar drawn, even
        // without having one: it would shine through at the top of the screen.
        WM_NCPAINT | DRAW_CAPTION | DRAW_FRAME => 0,
        WM_NCACTIVATE => DefSubclassProc(window, message, w, -1),
        _ => DefSubclassProc(window, message, w, l),
    }
}

fn class_is(window: HWND, name: &str) -> bool {
    let mut text = [0u16; 32];
    let n = unsafe { GetClassNameW(window, text.as_mut_ptr(), text.len() as i32) };
    String::from_utf16_lossy(&text[..n as usize]) == name
}

/// The window that the icons are in.
fn desktop() -> HWND {
    let icons = wide("SHELLDLL_DefView");
    let holds = |w: HWND| unsafe { !FindWindowExW(w, std::ptr::null_mut(), icons.as_ptr(), std::ptr::null()).is_null() };
    unsafe {
        let main = FindWindowW(wide("Progman").as_ptr(), std::ptr::null());
        if main.is_null() || holds(main) {
            return main;
        }
        let (class, mut w) = (wide("WorkerW"), std::ptr::null_mut());
        loop {
            w = FindWindowExW(std::ptr::null_mut(), w, class.as_ptr(), std::ptr::null());
            if w.is_null() {
                return main;
            }
            if holds(w) {
                return w;
            }
        }
    }
}

/// One of Flix Desk's windows that lie on the desktop: the pages and the dock.
fn on_desktop(window: HWND) -> bool {
    let mut process = 0;
    unsafe {
        GetWindowThreadProcessId(window, &mut process);
        let marks = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        process == GetCurrentProcessId() && GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & marks == marks
    }
}

/// Puts the dock below every program's window, over the pages. `windows` go
/// from the upper to the lower one.
pub fn lay_down(windows: &[HWND]) {
    let desktop = desktop();
    if desktop.is_null() || windows.is_empty() {
        return;
    }
    unsafe {
        // Up from the desktop to the first window that isn't Flix Desk's.
        let (mut w, mut row) = (desktop, Vec::new());
        loop {
            w = GetWindow(w, GW_HWNDPREV);
            if w.is_null() || IsWindowVisible(w) != 0 && !on_desktop(w) && !class_is(w, "WorkerW") {
                break;
            }
            if IsWindowVisible(w) != 0 && on_desktop(w) {
                row.push(w);
            }
        }
        if row.iter().rev().take(windows.len()).eq(windows) {
            return;
        }
        let mut above = if w.is_null() || GetWindowLongPtrW(w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0 { HWND_TOP } else { w };
        for window in windows {
            let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING | SWP_NOOWNERZORDER;
            if GetWindowLongPtrW(*window, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0 {
                SetWindowPos(*window, HWND_NOTOPMOST, 0, 0, 0, 0, how);
            }
            SetWindowPos(*window, above, 0, 0, 0, 0, how);
            above = *window;
        }
    }
}

/// Keeps the windows right above the desktop, also while "show desktop" has
/// lifted it over everything else.
fn order(windows: &[HWND]) {
    let desktop = desktop();
    if desktop.is_null() || windows.is_empty() {
        return;
    }
    unsafe {
        let mut found = 0;
        let mut w = desktop;
        while found < windows.len() {
            w = GetWindow(w, GW_HWNDPREV);
            if w.is_null() || !windows.contains(&w) && IsWindowVisible(w) != 0 && !on_desktop(w) && !class_is(w, "WorkerW") {
                break;
            }
            found += windows.contains(&w) as usize;
        }
        if found == windows.len() {
            return;
        }
        for window in windows {
            let mut above = GetWindow(desktop, GW_HWNDPREV);
            if above == *window {
                continue;
            }
            if above.is_null() || GetWindowLongPtrW(above, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0 {
                above = HWND_TOP;
            }
            // Without WM_WINDOWPOSCHANGING, which would keep it where it is.
            SetWindowPos(*window, above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING | SWP_NOOWNERZORDER);
        }
    }
}

/// The screens that should have a window, by the window's name. While things
/// are arranged these are the screens of the dock too.
fn wanted(desk: &settings::Desk, dock: Option<&Value>) -> HashMap<String, Screen> {
    let mut all = if desk.on { of_desk(desk) } else { HashMap::new() };
    if let Some(dock) = dock {
        if dock["on"] == true {
            let monitor = dock["monitor"].as_str().unwrap_or_default().to_owned();
            all.extend(of_desk(&settings::Desk { monitor, ..desk.clone() }));
        }
        if all.is_empty() {
            all = of_desk(desk);
        }
    }
    all
}

/// The screens that the things on the desktop are on, if they are.
fn of_desk(desk: &settings::Desk) -> HashMap<String, Screen> {
    let all = screens();
    let mut list: Vec<Screen> = all.iter().filter(|s| desk.monitor == "all" || desk.monitor == s.name || desk.monitor == "primary" && s.primary).cloned().collect();
    // The chosen screen is unplugged.
    if list.is_empty() {
        list.extend(all.into_iter().find(|s| s.primary));
    }
    list.into_iter().map(|s| (format!("{LABEL}{}", s.name.chars().filter(char::is_ascii_alphanumeric).collect::<String>()), s)).collect()
}

fn create(shared: &Arc<Shared>, label: &str, screen: &Screen) -> Option<HWND> {
    let window = WebviewWindowBuilder::new(&shared.app, label, WebviewUrl::App("desk/index.html".into()))
        .additional_browser_args(crate::over::BROWSER)
        .title("Flix Desk")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()
        .ok()?;
    let hwnd = window.hwnd().ok()?.0 as HWND;
    let as_number = hwnd as usize;
    // Only the thread that owns the window can do this. It has to be done
    // before the window is drawn for the first time.
    let (done, ready) = std::sync::mpsc::channel();
    let _ = window.run_on_main_thread(move || unsafe {
        SetWindowSubclass(as_number as HWND, Some(procedure), 1, 0);
        let _ = done.send(());
    });
    let _ = ready.recv_timeout(std::time::Duration::from_secs(5));
    // A file that is dragged over the page is on its way to the desktop.
    let (page, own) = (window.clone(), shared.clone());
    window.on_window_event(move |event| {
        if let WindowEvent::DragDrop(DragDropEvent::Enter { .. } | DragDropEvent::Over { .. }) = event {
            let_through(&own, &page, Vec::new());
        }
    });
    unsafe {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & !(WS_EX_APPWINDOW as isize) | (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & !(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style | WS_POPUP) as i32 as isize);
        let yes = 1i32;
        DwmSetWindowAttribute(hwnd, DWMWA_EXCLUDED_FROM_PEEK as u32, (&raw const yes).cast(), 4);
        // Until the page says where its pieces are.
        SetWindowRgn(hwnd, CreateRectRgn(0, 0, 0, 0), 0);
        place(hwnd, screen);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Some(hwnd)
}

fn place(window: HWND, screen: &Screen) {
    let r = screen.work;
    // A window as large as the screen would pass for a game.
    let height = (r.bottom - r.top).min(screen.height - 1);
    unsafe { SetWindowPos(window, std::ptr::null_mut(), r.left, r.top, r.right - r.left, height, SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED) };
}

struct Keeper {
    shared: Arc<Shared>,
    widgets: widgets::Widgets,
    /// The pages, and whether they are there to arrange things.
    windows: HashMap<String, (HWND, bool)>,
    wallpaper: Option<IDesktopWallpaper>,
    icons: Icons,
}

impl Keeper {
    /// `about` the settings, or only to look whether Windows changed something.
    fn update(&mut self, about: bool) {
        let (desk, _, dock, _) = self.shared.settings.lock().unwrap().clone();
        let arranging = self.shared.arranging.load(Ordering::Relaxed);
        let mut wanted = wanted(&desk, arranging.then_some(&dock));
        let was = std::mem::replace(&mut *self.shared.shown.lock().unwrap(), wanted.clone());
        let new = self.walls(&wanted);
        if about || new || was != wanted {
            self.widgets.set(&if desk.on { of_desk(&desk) } else { HashMap::new() });
            if about {
                self.widgets.turn();
            }
        }
        // The widgets are back before the page goes.
        let there = wanted.keys().all(|l| self.shared.ready.lock().unwrap().contains(l));
        self.widgets.hide(arranging && there);
        if !arranging {
            let sheet = self.shared.sheet.lock().unwrap().clone();
            wanted.retain(|label, _| sheet.as_ref().is_some_and(|s| s.0 == *label));
        }
        let (app, ready) = (self.shared.app.clone(), &self.shared.ready);
        self.windows.retain(|label, (hwnd, how)| {
            let keep = wanted.contains_key(label) && *how == arranging && unsafe { IsWindow(*hwnd) } != 0;
            if !keep {
                ready.lock().unwrap().remove(label);
                if let Some(w) = app.get_webview_window(label) {
                    let _ = w.destroy();
                }
                // Its name is free again a moment later.
                for _ in 0..100 {
                    if app.get_webview_window(label).is_none() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
            keep
        });
        for (label, screen) in &wanted {
            match self.windows.get(label) {
                Some((hwnd, _)) if was.get(label) != Some(screen) => {
                    place(*hwnd, screen);
                    let _ = app.emit_to(label.as_str(), "desk-wall", wall_json(&self.shared, label, Some(screen)));
                    let _ = app.emit_to(label.as_str(), "desk-icons", icons_json(&self.shared, label, screen));
                }
                Some(_) => {}
                None => {
                    if let Some(hwnd) = create(&self.shared, label, screen) {
                        self.windows.insert(label.clone(), (hwnd, arranging));
                    }
                }
            }
        }
        self.order();
    }

    fn order(&self) {
        // The pages are over the widgets.
        order(&self.windows.values().map(|w| w.0).chain(self.widgets.windows()).collect::<Vec<_>>());
    }

    /// Asks Explorer where its icons are, and tells the pages when that is new.
    fn icons(&mut self) {
        if self.shared.shown.lock().unwrap().is_empty() {
            return;
        }
        let new = self.icons.places().unwrap_or_default();
        if std::mem::replace(&mut *self.shared.icons.lock().unwrap(), new.clone()) == new {
            return;
        }
        self.widgets.stale = true;
        for (label, screen) in self.shared.shown.lock().unwrap().clone() {
            let _ = self.shared.app.emit_to(label.as_str(), "desk-icons", icons_json(&self.shared, &label, &screen));
        }
    }

    /// Asks Windows for the wallpapers, and tells the pages of a new one. Says
    /// whether there is one.
    fn walls(&mut self, wanted: &HashMap<String, Screen>) -> bool {
        if wanted.is_empty() {
            return false;
        }
        let mut changed = false;
        let new = self.read_walls(wanted);
        if new.is_none() {
            // Explorer was restarted: it is asked anew next time.
            self.wallpaper = None;
        }
        for (label, mut wall) in new.unwrap_or_default() {
            {
                let mut walls = self.shared.walls.lock().unwrap();
                let old = walls.entry(label.clone()).or_default();
                wall.version = old.version;
                if *old == wall {
                    continue;
                }
                wall.version += 1;
                *old = wall;
                changed = true;
            }
            let _ = self.shared.app.emit_to(label.as_str(), "desk-wall", wall_json(&self.shared, &label, wanted.get(&label)));
        }
        changed
    }

    fn read_walls(&mut self, wanted: &HashMap<String, Screen>) -> Option<Vec<(String, Wall)>> {
        unsafe {
            if self.wallpaper.is_none() {
                self.wallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ok();
            }
            let source = self.wallpaper.as_ref()?;
            let (position, color) = (source.GetPosition().ok()?.0, source.GetBackgroundColor().ok()?.0);
            let mut out = Vec::new();
            for i in 0..source.GetMonitorDevicePathCount().ok()? {
                let Ok(id) = source.GetMonitorDevicePathAt(i) else { continue };
                let name = HSTRING::from(id.to_string().unwrap_or_default());
                windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
                // The ones that aren't connected have no place.
                let Ok(r) = source.GetMonitorRECT(&name) else { continue };
                let Some((label, _)) = wanted.iter().find(|(_, s)| (s.rect.left, s.rect.top) == (r.left, r.top)) else { continue };
                let mut path = String::new();
                if let Ok(p) = source.GetWallpaper(&name) {
                    path = p.to_string().unwrap_or_default();
                    windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as _));
                }
                out.push((label.clone(), Wall { path, position, color, version: 0 }));
            }
            Some(out)
        }
    }
}

/// Another window came to the front: maybe it is the desktop.
unsafe extern "system" fn foreground(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    PostThreadMessageW(GetCurrentThreadId(), CHANGED, FRONT, 0);
}

fn run(shared: Arc<Shared>) {
    unsafe {
        // Files that are dragged over the widgets need more than COM.
        OleInitialize(std::ptr::null());
        let mut message: MSG = std::mem::zeroed();
        // Gives the thread its queue before anyone writes to it.
        PeekMessageW(&mut message, std::ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        shared.thread.store(GetCurrentThreadId(), Ordering::Release);
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, std::ptr::null_mut(), Some(foreground), 0, 0, WINEVENT_OUTOFCONTEXT);
        let mut keeper = Keeper { widgets: widgets::Widgets::new(shared.clone()), shared, windows: HashMap::new(), wallpaper: None, icons: Icons::default() };
        keeper.icons();
        keeper.update(true);
        keeper.icons();
        let (mut turn, timer) = (0u32, SetTimer(std::ptr::null_mut(), 0, 1000, None));
        let (mut soon, mut due) = (0, None);
        loop {
            // Drawn when nothing else waits, so that nothing is drawn twice.
            if keeper.widgets.stale && PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) == 0 {
                keeper.widgets.refresh();
            }
            if due != keeper.widgets.due() {
                due = keeper.widgets.due();
                soon = match due {
                    Some(at) => SetTimer(std::ptr::null_mut(), soon, at.saturating_duration_since(std::time::Instant::now()).as_millis().clamp(10, 60_000) as u32, None),
                    None => {
                        KillTimer(std::ptr::null_mut(), soon);
                        0
                    }
                };
            }
            if GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) <= 0 {
                break;
            }
            match message.message {
                CHANGED if message.wParam == FRONT => keeper.order(),
                CHANGED if message.wParam == ICONS => keeper.icons(),
                CHANGED if message.wParam == KEPT => keeper.widgets.kept_changed(),
                CHANGED if message.wParam == SOUND => keeper.widgets.sounded(),
                CHANGED => {
                    keeper.update(true);
                    keeper.icons();
                }
                WM_TIMER if message.wParam == timer => {
                    turn += 1;
                    if turn % 5 == 0 { keeper.update(false) } else { keeper.order() }
                    keeper.widgets.tick();
                    // Programs put files there as well.
                    if keeper.icons.stirred() || turn % 60 == 0 {
                        keeper.icons();
                    }
                }
                WM_TIMER if message.wParam == soon => {
                    keeper.widgets.on_time();
                    // The timer goes on: the next one may be at another time.
                    due = None;
                    if keeper.widgets.due().is_none() {
                        KillTimer(std::ptr::null_mut(), soon);
                        soon = 0;
                    }
                }
                _ => {
                    DispatchMessageW(&message);
                    keeper.widgets.mouse();
                }
            }
        }
    }
}

/// The verse as it is recited: kept once it was heard, so that it plays
/// again without a connection.
pub fn recitation(dir: &Path, url: &str) -> Result<Vec<u8>, String> {
    let rest = ["https://cdn.islamic.network/quran/audio/", "https://everyayah.com/data/"].iter().find_map(|host| url.strip_prefix(host));
    let rest = rest.filter(|r| r.ends_with(".mp3") && !r.contains("..") && r.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)));
    let name = rest.ok_or("not a recitation")?.replace('/', "~");
    let folder = dir.join("audio");
    let file = folder.join(name);
    if !file.exists() {
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let part = file.with_extension("part");
        crate::process::download(url, &part)?;
        std::fs::rename(&part, &file).map_err(|e| e.to_string())?;
        tidy(&folder, 400);
    }
    std::fs::read(&file).map_err(|e| e.to_string())
}

/// Only the newest files stay, and the adhkar.
fn tidy(folder: &Path, most: usize) {
    let mut files: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter(|f| !f.file_name().to_string_lossy().starts_with("adhkar-")).filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    if files.len() > most {
        files.sort();
        files[..files.len() - most].iter().for_each(|(_, path)| drop(std::fs::remove_file(path)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_recitations_are_fetched() {
        let dir = std::env::temp_dir();
        for url in ["https://example.com/a.mp3", "https://everyayah.com/data/../x.mp3", "https://everyayah.com/data/a.exe", "https://everyayah.com/data/a.mp3?x", "file:///c:/a.mp3"] {
            assert_eq!(recitation(&dir, url), Err("not a recitation".into()), "{url}");
        }
    }

    /// The widgets where they are at home: behind everything on the desktop,
    /// for some seconds. It says what they cost.
    #[test]
    #[ignore]
    fn on_the_real_desktop() {
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;
        use windows_sys::Win32::Foundation::RECT;
        use crate::process::costs;
        fn mine() -> Vec<(HWND, RECT, bool)> {
            unsafe {
                let (mut all, mut w) = (Vec::new(), std::ptr::null_mut());
                loop {
                    w = FindWindowExW(std::ptr::null_mut(), w, wide("FlixDeskWidget").as_ptr(), std::ptr::null());
                    if w.is_null() {
                        return all;
                    }
                    let (mut of, mut r) = (0, std::mem::zeroed());
                    windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(w, &mut of);
                    GetWindowRect(w, &mut r);
                    if of == GetCurrentProcessId() {
                        all.push((w, r, IsWindowVisible(w) != 0));
                    }
                }
            }
        }
        let app = tauri::Builder::default().any_thread().build(tauri::generate_context!()).unwrap();
        println!("before: {:?}", costs());
        let mut all = serde_json::to_value(settings::Settings::defaults()).unwrap();
        all["desk"]["on"] = true.into();
        all["desk"]["prayer_notify"] = false.into();
        let mut all: settings::Settings = serde_json::from_value(all).unwrap();
        let dir = std::env::temp_dir().join("flix-desk-real");
        std::fs::create_dir_all(&dir).unwrap();
        let desk = Desk::start(app.handle(), &dir, &all);
        std::thread::sleep(std::time::Duration::from_secs(5));
        let there = mine();
        for (w, r, seen) in &there {
            let front = unsafe { GetForegroundWindow() };
            println!("{w:?} {} {} {}x{} {seen}", r.left, r.top, r.right - r.left, r.bottom - r.top);
            assert_ne!(front, *w);
        }
        assert!(there.iter().filter(|w| w.2).count() >= 4);
        let first = costs();
        std::thread::sleep(std::time::Duration::from_secs(20));
        let then = costs();
        println!("at rest: {then:?}, {:.3} % of one core", (then.2 - first.2) / 200.0);
        assert!(then.2 - first.2 < 200.0);
        all.desk.on = false;
        desk.apply(&all);
        std::thread::sleep(std::time::Duration::from_secs(2));
        assert!(mine().iter().all(|w| !w.2));
        println!("off: {:?}", costs());
    }

    /// Needs the internet.
    #[test]
    #[ignore]
    fn recitations_arrive() {
        let dir = std::env::temp_dir().join("flix-desk-test");
        for url in ["https://cdn.islamic.network/quran/audio/128/ar.alafasy/167.mp3", "https://everyayah.com/data/Yasser_Ad-Dussary_128kbps/002160.mp3"] {
            let first = recitation(&dir, url).unwrap();
            assert!(first.len() > 20_000, "{}", first.len());
            assert!(first.starts_with(b"ID3") || first[0] == 0xff);
            assert_eq!(first, recitation(&dir, url).unwrap());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
