//! Notchi: a small black shape at the screen's upper edge that opens under
//! the pointer. It shows the time or the music while it is small. This is its
//! window: what it says and does is in mind.rs, what is on its pages in
//! pages.rs, and its shape and eyes in shape.rs.
mod mind;
pub use mind::accents;
mod pages;
mod room;
mod shape;

use crate::battery::{class_of, covered, pointer, screens, Screen};
use crate::calendar;
use crate::desk::Desk;
use crate::dock::filled;
use crate::ink::{self, Color, Ink, Layer, TEXT, WHITE};
use crate::lay::{self, Laid, Node, Spot, Where};
use crate::over;
use crate::pc::{self, Pc};
use crate::plate::Plate;
use crate::process::wide;
use crate::settings::{self, Settings};
use crate::sky::{self, Sky, Weather};
use crate::snow;
use mind::{Act, Mind, News, Said, Slide, Slot, Small, Wish};
use serde_json::{json, Map, Value};
use shape::{eyes, Body, Eyes, How, Over, Rim, Shape};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Listener, Manager};
use windows::core::{implement, Ref};
use windows::Win32::Foundation::POINTL;
use windows::Win32::Graphics::Direct2D::D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, RegisterDragDrop, RevokeDragDrop, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows_numerics::Matrix3x2;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::{CreateFontW, CreateSolidBrush, DeleteObject, MonitorFromPoint, ScreenToClient, SetBkColor, SetTextColor, CLEARTYPE_QUALITY, DEFAULT_CHARSET, HBRUSH, HDC, HFONT, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Ole::OleInitialize;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Controls::{EM_SETLIMITTEXT, WM_MOUSELEAVE};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::DragQueryFileW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Someone to lie in the bed of the tests.
#[cfg(test)]
fn room_guest() -> Option<ink::Photo> {
    unsafe { OleInitialize(std::ptr::null()) };
    let one = mishmish::asleep(&Default::default(), room::HIGH.ceil() as u32 * 2, 2).ok()?.pop()?;
    ink::Photo::new(one.width, one.height, one.pixels)
}

/// Who looks, for `Pc`.
const WHO: u8 = 2;
const CHANGED: u32 = WM_APP + 1;
const TOLD: u32 = WM_APP + 2;
const COPIED: u32 = WM_APP + 3;
const DROP: u32 = WM_APP + 4;
const TYPING: u32 = WM_APP + 5;
/// Half of the open shape. It stays on the screen, wherever it is dragged.
const HALF: f64 = 300.0;
/// What a combination of keys can do; the names are those in the settings.
const KEYS: [&str; 5] = ["open", "stay", "shelf", "control", "capture"];
const WORDS: u32 = 13;
const FILES: u32 = 15;

pub struct Shared {
    app: AppHandle,
    pc: Pc,
    desk: Desk,
    settings: Mutex<(settings::Notch, Value, settings::Desk)>,
    thread: AtomicU32,
    ready: AtomicBool,
    open: AtomicBool,
    news: Mutex<Vec<News>>,
    /// Files are held over it, and those that were let go.
    dragged: AtomicBool,
    files: Mutex<Vec<String>>,
    /// The combinations of keys that another program has already.
    taken: Mutex<Vec<&'static str>>,
    sky: Mutex<Outside>,
}

/// The weather: where and when it was asked for, and what came.
#[derive(Default)]
struct Outside {
    of: Option<(f64, f64)>,
    next: Option<Instant>,
    sky: Option<Sky>,
}

/// What `mind` asks of the rest of the program. What takes long is on a
/// thread of its own, and its answer comes as news.
impl Shared {
    fn post(&self, message: u32) {
        let thread = self.thread.load(Ordering::Acquire);
        if thread != 0 {
            unsafe { PostThreadMessageW(thread, message, 0, 0) };
        }
    }

    fn news(&self, news: News) {
        self.news.lock().unwrap().push(news);
        self.post(TOLD);
    }

    fn kept(&self) -> Value {
        self.desk.kept()
    }

    fn keep(&self, patch: Value) {
        if let Value::Object(patch) = patch {
            let _ = self.desk.keep(patch);
        }
    }

    /// Changes Notchi's settings, one after the other.
    fn set(&self, patch: Value) {
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || drop(crate::notch_set(app, patch)));
    }

    fn act(&self, what: &str, value: Value) {
        self.pc.act(what.into(), value);
    }

    fn settings(&self, page: &str) {
        crate::show(&self.app, page);
    }

    fn notify(&self, title: String, text: String, stay: bool) {
        crate::tell(&self.app, title, text, stay);
    }

    fn ask(self: &Arc<Self>, how: impl FnOnce(&Arc<Self>) -> News + Send + 'static) {
        let own = self.clone();
        std::thread::spawn(move || {
            let news = how(&own);
            own.news(news);
        });
    }

    fn devices(self: &Arc<Self>) {
        self.ask(|own| News::Devices(own.app.try_state::<crate::App>().and_then(|a| serde_json::to_value(a.battery.status().1).ok()).unwrap_or(Value::Null)));
    }

    fn asleep(self: &Arc<Self>) {
        let high = self.screens_k() * room::HIGH;
        self.ask(move |_| News::Asleep(crate::friend::asleep(high.ceil() as u32)));
    }

    /// How large it is on the largest screen, at its own scale.
    fn screens_k(&self) -> f32 {
        let scale = self.settings.lock().unwrap().0.scale as f32 / 100.0;
        screens().iter().map(|s| over::scale(s) as f32).fold(1.0, f32::max) * scale
    }

    fn notes(self: &Arc<Self>, ask: bool) {
        self.ask(move |_| News::Notes(crate::notes::list(ask)));
    }

    fn weather(self: &Arc<Self>, (lat, lng): (f64, f64)) {
        self.ask(move |_| {
            let all = fetch(&format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lng:.2}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day&hourly=temperature_2m,weather_code,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&timeformat=unixtime&forecast_days=6"));
            News::Weather((lat, lng), all.filter(|a| !a["current"].is_null()))
        });
    }

    /// The words of a song with their times, from LRCLIB.
    fn lyrics(self: &Arc<Self>, of: String, title: String, artist: String, length: f64) {
        self.ask(move |_| {
            let about = format!("track_name={}&artist_name={}", percent(&title), percent(&artist));
            let words = |x: &Value| x["syncedLyrics"].as_str().filter(|w| !w.is_empty()).map(str::to_owned);
            let one = if length > 0.0 { fetch(&format!("https://lrclib.net/api/get?{about}&duration={}", length.round())) } else { None };
            let found = one.as_ref().and_then(words).or_else(|| {
                let all = fetch(&format!("https://lrclib.net/api/search?{about}"))?;
                all.as_array()?.iter().filter(|x| length <= 0.0 || (x["duration"].as_f64().unwrap_or(0.0) - length).abs() < 4.0).find_map(words)
            });
            News::Lyrics(of, found.map_or(Vec::new(), |w| timed(&w)))
        });
    }
}

/// `[01:02.50] words`, as a time in milliseconds and the words.
fn timed(all: &str) -> Vec<(f64, String)> {
    all.lines().filter_map(|line| {
        let (at, words) = line.strip_prefix('[')?.split_once(']')?;
        let (m, s) = at.split_once(':')?;
        Some(((m.parse::<f64>().ok()? * 60.0 + s.parse::<f64>().ok()?) * 1000.0, words.trim().to_owned()))
    }).collect()
}

fn percent(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn fetch(address: &str) -> Option<Value> {
    let mut all = Vec::new();
    crate::net::get(address, |piece| {
        all.extend_from_slice(piece);
        if all.len() < 4 << 20 { Ok(()) } else { Err("too long".into()) }
    })
    .ok()?;
    serde_json::from_slice(&all).ok()
}

#[derive(Clone)]
pub struct Notch(Arc<Shared>);

/// Also what it shares with the rest: the city, the language, the colors.
fn part(all: &Settings) -> (settings::Notch, Value, settings::Desk) {
    let d = &all.desk;
    (all.notch.clone(), json!({ "lang": all.lang, "accent": all.accent, "text": all.text, "place": d.place, "hour24": d.hour24, "notify": d.prayer_notify, "friend": crate::friend::name(all) }), d.clone())
}

impl Notch {
    pub fn start(app: &AppHandle, pc: &Pc, desk: &Desk, all: &Settings) -> Self {
        let shared = Arc::new(Shared {
            app: app.clone(),
            pc: pc.clone(),
            desk: desk.clone(),
            settings: Mutex::new(part(all)),
            thread: AtomicU32::new(0),
            ready: AtomicBool::new(false),
            open: AtomicBool::new(false),
            news: Mutex::default(),
            dragged: AtomicBool::new(false),
            files: Mutex::default(),
            taken: Mutex::default(),
            sky: Mutex::default(),
        });
        // Who doesn't look at it is not told either.
        let own = shared.clone();
        let _ = app.listen_any("pc", move |e| {
            if let Ok(new) = serde_json::from_str::<Map<String, Value>>(e.payload()).map(News::Pc) {
                if own.ready.load(Ordering::Acquire) {
                    own.news(new);
                }
            }
        });
        let own = shared.clone();
        let _ = app.listen_any("desk-kept", move |e| {
            if own.ready.load(Ordering::Acquire) && e.payload().contains("\"prayerTable\"") {
                if let Ok(new) = serde_json::from_str(e.payload()) {
                    own.news(News::Kept(new));
                }
            }
        });
        let own = shared.clone();
        crate::process::task("notchi", move || run(own));
        Self(shared)
    }

    pub fn apply(&self, all: &Settings) {
        *self.0.settings.lock().unwrap() = part(all);
        self.0.post(CHANGED);
    }

    /// Opens it on this page, or does what a combination of keys does.
    pub fn open(&self, page: &str) {
        self.0.news(News::Key(page.into()));
    }

    /// Shows and plays what happens at a prayer.
    pub fn prayer(&self) {
        self.0.news(News::Prayer);
    }

    pub fn taken(&self) -> Vec<&'static str> {
        self.0.taken.lock().unwrap().clone()
    }

    pub fn status(&self) -> &'static str {
        if self.0.ready.load(Ordering::Relaxed) { "on" } else { "starting" }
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
/// The files of a list of Windows.
unsafe fn paths(list: *mut core::ffi::c_void) -> Vec<String> {
    let count = DragQueryFileW(list, u32::MAX, std::ptr::null_mut(), 0).min(20);
    (0..count).map(|i| {
        let mut name = [0u16; 1024];
        let n = DragQueryFileW(list, i, name.as_mut_ptr(), 1024);
        String::from_utf16_lossy(&name[..n as usize])
    }).collect()
}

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
                return Some(json!({ "files": paths(GetClipboardData(FILES)) }));
            }
            let text = GetClipboardData(WORDS);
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

// ================= what is on it =================
/// The open one is so large, without and with the icons.
const OPEN: (f32, f32, f32) = (560.0, 215.0, 256.0);
/// Where a page begins on it, and where it ends below.
const LEFT: f32 = 74.0;
const TOP: f32 = 46.0;
const END: f32 = TOP + 139.0;
/// How long it takes to become larger or smaller.
const GROWS: f32 = 0.46;
const QUICK: f32 = 0.2;

/// Fast at first, and then it settles.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
}

/// Something on its way from one number to another.
#[derive(Clone, Copy)]
struct Way {
    from: f32,
    to: f32,
    since: Instant,
    long: f32,
}

impl Way {
    fn rest(at: f32) -> Self {
        Way { from: at, to: at, since: Instant::now(), long: 0.0 }
    }

    fn now(&self) -> f32 {
        self.from + (self.to - self.from) * ease(self.part())
    }

    fn part(&self) -> f32 {
        if self.long <= 0.0 { 1.0 } else { (self.since.elapsed().as_secs_f32() / self.long).min(1.0) }
    }

    fn go(&mut self, to: f32, long: f32) {
        if to != self.to {
            *self = Way { from: self.now(), to, since: Instant::now(), long };
        }
    }

    fn moves(&self) -> bool {
        self.from != self.to && self.part() < 1.0
    }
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
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | WM_CAPTURECHANGED => {
            MOUSE.with_borrow_mut(|m| m.push((message, w, l)));
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, w, l)
}

/// Files that are dragged to it go to its shelf.
#[implement(IDropTarget)]
struct Takes {
    shared: Arc<Shared>,
}

fn dropped(from: Ref<IDataObject>) -> Option<Vec<String>> {
    use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    unsafe {
        let how = FORMATETC { cfFormat: FILES as u16, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
        let mut got = from.as_ref()?.GetData(&how).ok()?;
        let all = paths(got.u.hGlobal.0);
        windows::Win32::System::Ole::ReleaseStgMedium(&mut got);
        Some(all).filter(|a| !a.is_empty())
    }
}

impl IDropTarget_Impl for Takes_Impl {
    fn DragEnter(&self, from: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let files = dropped(from).is_some();
        self.shared.dragged.store(files, Ordering::Relaxed);
        if files {
            self.shared.post(DROP);
        }
        unsafe { *effect = if files { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        unsafe { *effect = if self.shared.dragged.load(Ordering::Relaxed) { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        if self.shared.dragged.swap(false, Ordering::Relaxed) {
            self.shared.post(DROP);
        }
        Ok(())
    }

    fn Drop(&self, from: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
        self.shared.dragged.store(false, Ordering::Relaxed);
        *self.shared.files.lock().unwrap() = dropped(from).unwrap_or_default();
        self.shared.post(DROP);
        unsafe { *effect = DROPEFFECT_COPY };
        Ok(())
    }
}

fn window(shared: &Arc<Shared>) -> HWND {
    let class = wide("FlixDeskNotchi");
    unsafe {
        let own = GetModuleHandleW(std::ptr::null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        (c.lpszClassName, c.hInstance, c.lpfnWndProc) = (class.as_ptr(), own, Some(procedure as _));
        // The second time it is there already.
        RegisterClassW(&c);
        let w = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), wide("Notchi").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null());
        let target: IDropTarget = Takes { shared: shared.clone() }.into();
        let _ = RegisterDragDrop(windows::Win32::Foundation::HWND(w), &target);
        w
    }
}

// ================= typing =================
/// Windows' own field for a line of text: it knows every language, every
/// keyboard and the clipboard. It lies over the place that is drawn for it.
struct Field {
    window: HWND,
    edit: HWND,
    font: HFONT,
    brush: HBRUSH,
    before: HWND,
}

thread_local! {
    static INKS: Cell<(u32, u32, HBRUSH)> = const { Cell::new((0, 0, std::ptr::null_mut())) };
    static TYPED: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn typed(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_CTLCOLOREDIT {
        let (ink, back, brush) = INKS.get();
        SetTextColor(w as HDC, ink);
        SetBkColor(w as HDC, back);
        return brush as LRESULT;
    }
    if message == WM_ACTIVATE && w as u32 & 0xffff == WA_INACTIVE {
        PostThreadMessageW(GetCurrentThreadId(), TYPING, window as WPARAM, 0);
    }
    DefWindowProcW(window, message, w, l)
}

impl Field {
    fn new([l, t, r, b]: [i32; 4], size: i32, font: &str, rtl: bool, ink: Color, back: Color) -> Self {
        let turn = |c: Color| (c.0 & 255) << 16 | c.0 & 0xff00 | c.0 >> 16;
        unsafe {
            let class = wide("FlixDeskField");
            let own = GetModuleHandleW(std::ptr::null());
            let brush = CreateSolidBrush(turn(back));
            let mut c: WNDCLASSW = std::mem::zeroed();
            (c.lpszClassName, c.hInstance, c.lpfnWndProc) = (class.as_ptr(), own, Some(typed as _));
            RegisterClassW(&c);
            INKS.set((turn(ink), turn(back), brush));
            let before = GetForegroundWindow();
            let window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, class.as_ptr(), wide("Notchi").as_ptr(), WS_POPUP, l, t, r - l, b - t, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null());
            let how = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32 | if rtl { ES_RIGHT as u32 } else { 0 };
            let edit = CreateWindowExW(if rtl { WS_EX_RTLREADING } else { 0 }, wide("EDIT").as_ptr(), std::ptr::null(), how, 0, 0, r - l, b - t, window, std::ptr::null_mut(), own, std::ptr::null());
            let font = CreateFontW(-size, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, wide(if font.is_empty() { "Segoe UI" } else { font }).as_ptr());
            SendMessageW(edit, WM_SETFONT, font as WPARAM, 0);
            SendMessageW(edit, EM_SETLIMITTEXT, 200, 0);
            ShowWindow(window, if cfg!(test) { SW_SHOWNOACTIVATE } else { SW_SHOW });
            // A test leaves the keyboard to the person.
            #[cfg(not(test))]
            {
                over::take_front(window);
                SetFocus(edit);
            }
            Self { window, edit, font, brush, before }
        }
    }

    fn text(&self) -> String {
        TYPED.with_borrow_mut(|t| unsafe {
            t.resize(256, 0);
            let n = GetWindowTextW(self.edit, t.as_mut_ptr(), 256);
            String::from_utf16_lossy(&t[..n as usize])
        })
    }

    fn clear(&self) {
        unsafe { SetWindowTextW(self.edit, wide("").as_ptr()) };
    }
}

impl Drop for Field {
    fn drop(&mut self) {
        unsafe {
            // The keyboard goes back to the program that had it.
            if GetForegroundWindow() == self.window && IsWindow(self.before) != 0 {
                SetForegroundWindow(self.before);
            }
            DestroyWindow(self.window);
            DeleteObject(self.font);
            DeleteObject(self.brush);
        }
    }
}

// ================= the window =================
/// What is pressed, until it is let go.
struct Held {
    at: (f32, f32),
    act: Option<Act>,
    place: [f32; 4],
    since: Instant,
    /// It may be moved along the edge by a long press.
    free: bool,
    /// It opened with this press, or a list was rolled.
    done: bool,
}

struct Keeper {
    shared: Arc<Shared>,
    mind: Mind,
    window: HWND,
    screen: Option<Screen>,
    scale: u32,
    ear: HWND,
    /// A game or a film fills a screen.
    rest: bool,
    /// Since when, and whether the pages of the other windows know it.
    game: Option<(Instant, bool)>,
    /// Its middle, as a share of the screen's width.
    x: f64,
    /// While it is dragged: how far right of its middle it was taken.
    held: Option<i32>,
    keys: [String; 5],
    caps: Option<bool>,
    /// What is asked for again and again: thin, away from full screens, Caps Lock.
    looks: (bool, bool, bool),
    weather: Weather,
    /// Whether the weather is seen on Notchi, and whether it snows on the screen.
    snows: (bool, bool),
    /// The weather by chance: every so many minutes, and the one there is now.
    chance: Option<u32>,
    rolled: Option<(Sky, Instant)>,
    /// The city, if its weather is to be seen, or the one that was chosen.
    city: Option<(f64, f64)>,
    chosen: Option<Sky>,
    /// The timer of the next picture of it.
    falls: usize,

    // how it looks now
    w: Way,
    h: Way,
    /// How much of the open one is there, and how far the dots are icons.
    opens: Way,
    icons: Way,
    /// The page comes from a side.
    comes: Way,
    side: i32,
    /// Everything on the small one, and on the open one around the page.
    tip: Option<Plate>,
    inner: Option<Plate>,
    paged: Option<Plate>,
    plate: Option<Plate>,
    /// What can be pressed: around the page, and on it.
    dots: Vec<Spot<Act>>,
    laid: Option<Laid<Act>>,
    warmth: Vec<bool>,
    least: [f32; 3],
    of: String,
    small: f32,
    pointer: Option<(f32, f32)>,
    unfolds: Option<(Instant, bool)>,
    /// The icon in the hand, its place, and the order meanwhile.
    sorts: Option<(&'static str, f32, Vec<&'static str>)>,
    press: Option<Held>,
    coming: Option<Instant>,
    turned: Instant,
    field: Option<Field>,
    tipped: Option<(Instant, String, [f32; 4])>,
    label: HWND,
    gaze: (f32, f32),
    goal: (f32, f32),
    looking: Option<Instant>,
    beat: Option<Instant>,
    lid: f32,
    blinks: Option<(usize, Instant)>,
    blinked: Instant,
    lit: Option<Instant>,
    lit_next: Instant,
    /// Something on it is different; or only its place or its edge.
    dirty: bool,
    turns: bool,
    /// The next picture of the room, while it is looked at.
    lives: Option<Instant>,
    stirs: bool,
    /// Where he can be let go to sleep, as he knows it.
    bed: Option<[i32; 4]>,
    /// How far the icons were there when they were drawn.
    unfolded: f32,
    seconds: Instant,
    /// What the picture on the screen was made of, and when it was sent.
    made: Option<(Made, Instant)>,
    /// What stays of the shape's pixels while it keeps its size.
    lasting: Body,
    #[cfg(test)]
    film: Vec<Plate>,
}

/// The same shape, at the same place, with the same pictures on it, makes the
/// same picture: then the one that is shown stays.
#[derive(PartialEq)]
struct Made {
    window: isize,
    body: Shape,
    k: u32,
    at: (i32, i32),
    layers: Vec<((i32, i32), u32, [i32; 4], (i32, i32), u64)>,
}

/// So long the picture on the screen is taken to be there still. Windows may
/// have moved the window, as when a screen goes off, or not have shown it.
const TRUST: Duration = Duration::from_secs(10);

/// Is this what is on the screen already?
fn stays(last: Option<&(Made, Instant)>, made: &Made, now: Instant) -> bool {
    last.is_some_and(|(m, at)| m == made && now.duration_since(*at) < TRUST)
}

/// Tells pictures apart (FNV-1a over whole pixels).
fn sum(pixels: &[[u8; 4]]) -> u64 {
    pixels.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, p| (h ^ u32::from_le_bytes(*p) as u64).wrapping_mul(0x100_0000_01b3))
}

/// Where its upper edge is, for a middle at this share of the screen.
fn middle(screen: &Screen, scale: u32, x: f64) -> i32 {
    let k = scale as f64 / 100.0 * over::scale(screen);
    let wide = (screen.rect.right - screen.rect.left) as f64;
    let half = (HALF * k).min(wide / 2.0);
    screen.rect.left + (wide * x).clamp(half, wide - half) as i32
}

/// The next moment that is a whole number of these after some other one: so
/// one picture does for all that moves.
fn beat_in(ms: u64) -> Instant {
    static FIRST: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let first = *FIRST.get_or_init(Instant::now);
    let gone = first.elapsed().as_millis() as u64;
    first + Duration::from_millis((gone / ms + 1) * ms)
}

impl Keeper {
    fn new(shared: Arc<Shared>) -> Self {
        let mind = Mind::new(shared.clone());
        let now = Instant::now();
        Self {
            shared, mind, window: std::ptr::null_mut(), screen: None, scale: 100, ear: std::ptr::null_mut(), rest: false, game: None, x: 0.5, held: None, keys: Default::default(), caps: None, looks: (false, true, false), weather: Weather::new(), city: None, chosen: None, snows: (false, false), chance: None, rolled: None, falls: 0,
            w: Way::rest(100.0), h: Way::rest(34.0), opens: Way::rest(0.0), icons: Way::rest(0.0), comes: Way::rest(1.0), side: 0, tip: None, inner: None, paged: None, plate: None, dots: Vec::new(), laid: None, warmth: Vec::new(), least: [0.0; 3], of: String::new(), small: 150.0, pointer: None, unfolds: None, sorts: None, press: None, coming: None, turned: now, field: None, tipped: None, label: std::ptr::null_mut(),
            gaze: (0.0, 0.0), goal: (0.0, 0.0), looking: None, beat: None, lid: 1.0, blinks: None, blinked: now, lit: None, lit_next: now, dirty: true, turns: false, lives: None, stirs: false, bed: None, unfolded: -1.0, seconds: now, made: None, lasting: Body::default(),
            #[cfg(test)]
            film: Vec::new(),
        }
    }

    /// Pixels of the screen for one of a page.
    fn k(&self) -> f32 {
        self.screen.as_ref().map_or(1.0, over::scale) as f32 * self.scale as f32 / 100.0
    }

    fn update(&mut self) {
        let (conf, others, desk) = self.shared.settings.lock().unwrap().clone();
        if !conf.on {
            self.shared.ready.store(false, Ordering::Relaxed);
            (self.city, self.chosen, self.chance) = (None, None, None);
            self.weather.end();
            snow::end();
            if !self.window.is_null() {
                self.untip();
                self.field = None;
                unsafe {
                    let _ = RevokeDragDrop(windows::Win32::Foundation::HWND(self.window));
                    DestroyWindow(std::mem::replace(&mut self.window, std::ptr::null_mut()));
                }
                self.shared.pc.follow(false);
                self.shared.pc.watch(0);
                self.shared.pc.look(WHO, false);
                self.hear_keys(Default::default());
                self.mind = Mind::new(self.shared.clone());
                (self.tip, self.inner, self.paged, self.plate, self.laid) = (None, None, None, None, None);
            }
            if !self.ear.is_null() {
                unsafe { DestroyWindow(std::mem::replace(&mut self.ear, std::ptr::null_mut())) };
            }
            return;
        }
        let all = screens();
        let Some(screen) = all.iter().find(|s| s.name == conf.monitor).or_else(|| all.iter().find(|s| s.primary)).or(all.first()).cloned() else { return };
        let x = conf.number("place", "x");
        if self.held.is_none() && (self.screen.as_ref() != Some(&screen) || self.scale != conf.scale || self.x != x) {
            (self.screen, self.scale, self.x, self.dirty) = (Some(screen), conf.scale, x, true);
            self.mind.fresh = true;
        }
        let c = serde_json::to_value(&conf).unwrap_or_default();
        if self.mind.c != c || self.mind.a != others {
            self.mind.set(c, others, desk);
            self.of.clear();
            if !self.mind.flag("place", "stay") {
                self.mind.left();
            }
        }
        if self.window.is_null() {
            self.window = window(&self.shared);
            self.rest = false;
            self.shared.pc.follow(true);
            let kept = self.shared.kept();
            let pc = self.shared.pc.state().as_object().cloned().unwrap_or_default();
            self.mind.begin(&kept, pc);
            self.shared.ready.store(true, Ordering::Release);
        }
        self.looks = (conf.flag("place", "thin"), conf.word("place", "full") != "stay", conf.flag("notice", "caps"));
        self.snows = (conf.flag("weather", "effect"), conf.flag("weather", "snow"));
        let sky = (self.snows.0 || self.snows.1).then(|| conf.word("weather", "sky").to_owned());
        self.chosen = sky.as_deref().and_then(Sky::named);
        let chance = (sky.as_deref() == Some("random")).then(|| conf.number("weather", "every") as u32);
        if chance != self.chance {
            (self.chance, self.rolled) = (chance, None);
        }
        self.city = if sky.is_some() && self.chosen.is_none() && chance.is_none() { sky::place(&self.mind.a["place"]) } else { None };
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

    fn pressed(&mut self, number: usize) {
        match KEYS.get(number.wrapping_sub(1)) {
            Some(&"capture") => self.shared.pc.act("capture".into(), Value::Null),
            Some(name) => self.mind.hear(News::Key(name.to_string())),
            None => {}
        }
    }

    // ================= drawing it =================
    fn sing(&self) -> bool {
        self.mind.now("media")["playing"] == true
    }

    fn eyes(&self) -> Eyes {
        let playing = self.sing();
        let hour = calendar::day(None, calendar::Kind::Common, calendar::now()).hour;
        let hop = if playing && !self.quiet() {
            let at = calendar::now() % 1e6 / 1000.0;
            [0.0, 0.08].map(|late| (0.075 * (1.0 - ((at - late) / 0.5 * std::f64::consts::PI).cos())) as f32)
        } else {
            [0.0; 2]
        };
        Eyes { gaze: self.gaze, lid: self.lid, hop, glad: playing, tired: !playing && !(5..23).contains(&hour), wide: self.mind.wide.is_some_and(|w| w > Instant::now()) }
    }

    /// Nothing on it moves now.
    fn quiet(&self) -> bool {
        self.mind.hidden || self.mind.gaming || self.mind.filled && !self.mind.inside
    }

    fn eye_kind(&self) -> &'static str {
        let own = self.mind.word("look", "eyes");
        ["pill", "dots", "round", "shiny", "smile", "cat", "robot", "one"].into_iter().find(|k| *k == own).unwrap_or("pill")
    }

    fn eye_color(&self) -> Option<(Color, Color)> {
        match self.mind.word("look", "eyesColor") {
            "app" => Some((self.mind.look.a, self.mind.look.a2)),
            own if own.starts_with('#') && own.len() == 7 => Some((Color::read(own), Color::read(own).mix(0.62, WHITE))),
            _ => None,
        }
    }

    fn eye_node(&self, em: f32) -> Node<Act> {
        if self.mind.c["eyes"] != true {
            return lay::row(0.0, vec![]);
        }
        let (kind, own, look, state) = (self.eye_kind(), self.eye_color(), self.mind.look, self.eyes());
        lay::own(move |to: &mut Layer, at, faint| eyes(to, kind, ((at[0] + at[2]) / 2.0, (at[1] + at[3]) / 2.0), em, &state, &look, own, faint)).wide(shape::width(kind) * em).high(18.0)
    }

    fn waves(&self) -> Node<Act> {
        let (a, a2, on) = (self.mind.look.a, self.mind.look.a2, !self.quiet());
        let at_ = calendar::now() % 1e6 / 1000.0;
        lay::own(move |to: &mut Layer, at, faint| {
            for (n, every) in [0.9, 0.62, 0.78, 0.55].into_iter().enumerate() {
                let swing = if on { (1.0 - (at_ / every * std::f64::consts::PI).cos()) as f32 / 2.0 } else { 0.0 };
                let (x, half) = (at[0] + n as f32 * 5.5, 8.0 * (0.25 + 0.75 * swing));
                let y = (at[1] + at[3]) / 2.0;
                to.area([x, y - half, x + 3.0, y + half], 1.5, Ink::Down(vec![(0.0, a2.fade(faint)), (1.0, a.fade(faint))]));
            }
        })
        .wide(19.5)
        .high(16.0)
    }

    fn slot(&self, slot: Option<Slot>) -> Node<Act> {
        let Some(s) = slot else { return lay::row(0.0, vec![]) };
        if s.eyes {
            return self.eye_node(10.0);
        }
        let l = &self.mind.look;
        let mut kids = Vec::new();
        if let Some((part, color)) = s.ring {
            let bed = l.ink.fade(0.21);
            kids.push(lay::own(move |to: &mut Layer, at, faint| {
                let (x, y) = ((at[0] + at[2]) / 2.0, (at[1] + at[3]) / 2.0);
                pages::arc(to, (x, y), 7.0, 1.0, 2.9, bed.fade(faint));
                if part > 0.005 {
                    pages::arc(to, (x, y), 7.0, part.min(1.0), 2.9, color.fade(faint));
                }
            }).wide(17.0).high(17.0));
        }
        if !s.pic.is_empty() {
            kids.push(lay::sign(s.pic, 17.0, l.ink));
        }
        if !s.word.is_empty() {
            kids.push(lay::text(s.word, 10.5, 600, l.soft()));
        }
        kids.push(lay::text(s.text, 13.0, 700, l.ink));
        lay::row(5.5, kids).ltr()
    }

    fn cover(&self, size: f32, round: f32) -> Node<Act> {
        let (photo, card, soft) = (self.mind.photo.clone(), self.mind.look.ink.fade(0.09), self.mind.look.ink);
        lay::own(move |to: &mut Layer, at, faint| match &photo {
            Some((p, _)) => to.photo(p, at, round, faint),
            None => {
                to.area(at, round, card.fade(faint));
                let i = size * 0.75;
                lay::signs(to, "note", [at[0] + (size - i) / 2.0, at[1] + (size - i) / 2.0, i], 0.0, soft.fade(faint));
            }
        })
        .wide(size)
        .high(size)
    }

    /// The small shape: what is on it, how wide and how high it is.
    fn small(&mut self) -> (Node<Act>, f32, f32) {
        let thick = self.mind.num("look", "thick") as f32;
        let small = self.mind.small();
        let l = self.mind.look;
        let words = |t: &str| lay::text(t, 13.0, 700, l.ink);
        let around = |a: Node<Act>, b: Node<Act>, c: Node<Act>| lay::row(13.0, vec![a, b.grow(), c]).pad(15.0, 0.0).ltr();
        match small {
            Small::Said(s) => {
                let first = if s.art { self.cover(32.0, 9.0) } else if !s.logo.is_null() { self.mind.logo(&s.logo, 24.0) } else { lay::sign(s.icon, 18.0, l.a2) };
                let last = if s.art { self.waves() } else if let Some(n) = s.level { words(&format!("{n:.0}%")) } else { self.eye_node(10.0) };
                let middle = if let Some(n) = s.level {
                    let (fg, bed) = (l.ink, l.ink.fade(0.21));
                    lay::own(move |to: &mut Layer, at, faint| {
                        to.area(at, 3.5, bed.fade(faint));
                        to.area([at[0], at[1], at[0] + (at[2] - at[0]) * n as f32 / 100.0, at[3]], 3.5, fg.fade(faint));
                    }).high(7.0)
                } else {
                    let long = s.dhikr && s.title.chars().count() > 40;
                    let title = if long { lay::text(s.title, 11.4, 700, l.ink).font(TEXT, 1.3).rows() } else { lay::text(s.title, 13.0, 700, l.ink).font(TEXT, 1.25).cut() };
                    let mut all = vec![title];
                    if !s.text.is_empty() {
                        all.push(lay::text(s.text, 11.5, 600, l.soft()).font(TEXT, 1.25).cut());
                    }
                    lay::mid(0.0, all)
                };
                (around(first, middle, last), 380.0, thick.max(46.0))
            }
            Small::Line(line) => {
                let node = around(self.cover(22.0, 6.0), lay::mid(0.0, vec![words(&line).cut()]), self.waves());
                (node, 340.0, thick)
            }
            other => {
                let (parts, key): ([Node<Act>; 3], String) = match other {
                    Small::Busy { icon, middle, words: run } => {
                        let first = if icon.is_empty() { self.cover(22.0, 6.0) } else { lay::sign(icon, 18.0, l.a2) };
                        let key = format!("{icon}{}", run.is_some());
                        let last = match run { Some(t) => words(&t), None => self.waves() };
                        ([first, self.slot(middle), last], key)
                    }
                    Small::Calm(all) => (all.map(|s| self.slot(s)), "calm".into()),
                    _ => unreachable!(),
                };
                // As wide as what is in it, and the middle stays in the middle.
                if self.of != key {
                    (self.of, self.least) = (key, [0.0; 3]);
                }
                let mut n = [0.0; 3];
                for (i, p) in parts.iter().enumerate() {
                    let w = lay::size(p, &self.mind.taste).0;
                    if self.least[i] > w + 15.0 || w > self.least[i] {
                        self.least[i] = w;
                    }
                    n[i] = self.least[i];
                }
                let [a, b, c] = n;
                let all = if b > 0.0 { b + if a > 0.0 || c > 0.0 { 2.0 * a.max(c) + 24.0 } else { 0.0 } } else { a + c + if a > 0.0 && c > 0.0 { 24.0 } else { 0.0 } };
                let few = b > 0.0 && a == 0.0 && c == 0.0 || b == 0.0 && !(a > 0.0 && c > 0.0);
                self.small = (((all + 30.0) / 5.0).ceil() * 5.0).max(if few { 100.0 } else { 150.0 }).min(460.0);
                let [first, middle, last] = parts;
                let half = |node: Node<Act>, end: bool| lay::row(0.0, vec![node]).main(if end { Where::End } else { Where::Start }).grow();
                let node = if a == 0.0 && c == 0.0 { lay::mid(0.0, vec![middle]) } else { lay::row(if b > 0.0 { 12.0 } else { 0.0 }, vec![half(first, false), middle, half(last, true)]).pad(15.0, 0.0).ltr() };
                (node, self.small, thick)
            }
        }
    }

    /// The part of the open one that every page has.
    fn around(&mut self) {
        let t = self.icons.now();
        self.unfolded = t;
        let (l, rtl) = (self.mind.look, !self.mind.english);
        let now = calendar::now();
        let stay = self.mind.flag("place", "stay");
        let near = self.mind.inside || stay;
        let pin = lay::mid(0.0, if near { vec![lay::sign("pin", 14.0, if stay { WHITE } else { l.soft() })] } else { Vec::new() }).wide(22.0).high(22.0).round(11.0);
        let pin = if stay { pin.fill(l.a) } else { pin.near(l.key()) };
        let words = |k| self.mind.t(k);
        let day = calendar::say(self.mind.english, calendar::Kind::Common, "EEEEdMMMMy", None, now);
        let title = lay::row(9.0, vec![self.eye_node(10.0), lay::text(self.mind.title(), 14.0, 700, l.ink), pin.tip(words(if stay { "unpin" } else { "pin" })).act(Act::Pin), lay::text(day, 11.5, 500, l.soft()).push(), lay::text(self.mind.clock(now, None), 13.5, 700, l.ink).ltr()]);
        let mut laid = lay::lay(&title, [24.0, 13.0, OPEN.0 - 24.0, 35.0], rtl, &self.mind.taste, self.pointer);
        let shown = self.sorts.as_ref().map_or_else(|| self.mind.shown(), |s| s.2.clone());
        let mut spots = Vec::new();
        if shown.len() > 1 {
            for (by, right) in [(-1, rtl), (1, !rtl)] {
                let x = if right { OPEN.0 - 51.0 } else { 23.0 };
                let y = (TOP + END) / 2.0;
                let at = [x, y - 14.0, x + 28.0, y + 14.0];
                let over = self.pointer.is_some_and(|p| lay::within(at, p));
                if over {
                    laid.layer.area(at, 14.0, l.key());
                }
                laid.layer.turned("M15 5l-7 7 7 7", 24.0, [x + 6.5, y - 7.5, 15.0], if right { 180.0 } else { 0.0 }, Some((if over { l.ink } else { l.soft() }, 1.8)), None);
                spots.push(Spot { at: [x - 10.0, y - 50.0, x + 38.0, y + 50.0], act: Some(Act::Turn(by)), tip: None });
            }
        }
        // The dots become icons under the pointer.
        let to = &mut laid.layer;
        let mixed = |a: f32, b: f32| a + (b - a) * t;
        let y = mixed(200.0, 220.5);
        let (one, gap) = (mixed(6.0, 33.5), mixed(5.0, 1.5));
        let widths: Vec<f32> = shown.iter().map(|p| if *p == self.mind.page { mixed(20.0, 33.5) } else { one }).collect();
        let all = widths.iter().sum::<f32>() + gap * shown.len() as f32 + mixed(0.0, 1.5 + 10.0 + 33.5 + if self.mind.lives.there { 35.0 } else { 0.0 });
        if t > 0.0 {
            let half = (all + 10.0) / 2.0;
            to.area([OPEN.0 / 2.0 - half, y - 20.5, OPEN.0 / 2.0 + half, y + 20.5], 19.0, l.ink.fade(0.05 * t));
            to.frame([OPEN.0 / 2.0 - half, y - 20.5, OPEN.0 / 2.0 + half, y + 20.5], 19.0, 1.0, l.ink.fade(0.06 * t));
        }
        let mut along = 0.0;
        let place = |along: f32, w: f32| if rtl { [(OPEN.0 + all) / 2.0 - along - w, y, (OPEN.0 + all) / 2.0 - along] } else { [(OPEN.0 - all) / 2.0 + along, y, (OPEN.0 - all) / 2.0 + along + w] };
        let mut held = None;
        for (page, w) in shown.iter().zip(&widths) {
            let [mut x0, _, mut x1] = place(along, *w);
            along += w + gap;
            let on = *page == self.mind.page;
            let pic = pages::PAGES.iter().find(|p| p.0 == *page).map_or("home", |p| p.1);
            let taken = self.sorts.as_ref().is_some_and(|s| s.0 == *page);
            if taken {
                let x = self.sorts.as_ref().map_or(0.0, |s| s.1);
                (x0, x1) = (x - 16.75, x + 16.75);
                held = Some((x0, x1, pic));
                continue;
            }
            let half = mixed(3.0, 16.75);
            let at = [x0, y - half, x1, y + half];
            let over = t > 0.5 && self.sorts.is_none() && self.pointer.is_some_and(|p| lay::within(at, p));
            if on {
                to.area(at, mixed(3.0, 15.0), Ink::Along(vec![(0.0, l.a.fade(1.0 - t)), (1.0, l.a2.fade(1.0 - t))]));
                to.area(at, 15.0, Ink::Down(vec![(0.0, l.a.fade(0.34 * t)), (1.0, l.a.fade(0.16 * t))]));
                to.frame(at, 15.0, 1.0, l.a.fade(0.42 * t));
            } else {
                to.area(at, mixed(3.0, 15.0), if over { l.key() } else { l.ink.fade(0.22 * (1.0 - t)) });
            }
            if t > 0.05 {
                let size = 19.0 * (0.3 + 0.7 * t);
                let c = if on { if l.light { l.a.mix(0.78, Color(0, 1.0)) } else { l.a2 } } else if over { l.ink } else { l.soft() };
                lay::signs(to, pic, [(x0 + x1 - size) / 2.0, y - size / 2.0, size], 0.0, c.fade(t));
            }
            spots.push(Spot { at: if t > 0.5 { at } else { [x0 - 2.5, y - 9.0, x1 + 2.5, y + 9.0] }, act: Some(Act::Go(page)), tip: Some(self.mind.t(page).into()).filter(|_| t > 0.5) });
        }
        if t > 0.05 {
            let [a, _, b] = place(along + 4.5, 1.0);
            to.area([a, y - 10.0, b, y + 10.0], 0.5, l.ink.fade(0.16 * t));
            // His bed is always there, beside the settings, as long as he is.
            let last = [("bed", Act::Go("room"), "room"), ("settings", Act::Settings, "settings")];
            for (i, (pic, act, tip)) in last.into_iter().skip(!self.mind.lives.there as usize).enumerate() {
                let [x0, _, x1] = place(along + 11.5 + i as f32 * 35.0, 33.5);
                let at = [x0, y - 16.75, x1, y + 16.75];
                let over = t > 0.5 && self.sorts.is_none() && self.pointer.is_some_and(|p| lay::within(at, p));
                let on = pic == "bed" && self.mind.page == "room";
                if on || over {
                    to.area(at, 15.0, if on { l.a.fade(0.25 * t) } else { l.key() });
                }
                let color = if on { l.a2 } else if over { l.ink } else { l.soft() };
                if pic == "bed" {
                    let from = [(x0 + x1) / 2.0 - 9.5, y - 9.5, 19.0];
                    to.sign("M3 5v14M3 16h18v3M21 16v-2.500a3.500 3.500 0 0 0-3.500-3.500H11v5M3 11h1", 24.0, from, Some((color.fade(t), 1.8)), None);
                    to.sign("M7.500 10.500m-1.800 0a1.800 1.800 0 1 0 3.600 0a1.800 1.800 0 1 0-3.600 0z", 24.0, from, Some((color.fade(t), 1.8)), None);
                } else {
                    lay::signs(to, pic, [(x0 + x1) / 2.0 - 9.5, y - 9.5, 19.0], 0.0, color.fade(t));
                }
                if t > 0.5 {
                    spots.push(Spot { at, act: Some(act), tip: Some(self.mind.tip(tip)) });
                }
            }
        }
        if let Some((x0, x1, pic)) = held {
            let at = [x0, y - 16.75, x1, y + 16.75];
            to.area(at, 15.0, l.back);
            to.area(at, 15.0, l.key());
            to.frame(at, 15.0, 1.0, l.a);
            lay::signs(to, pic, [(x0 + x1) / 2.0 - 9.5, y - 9.5, 19.0], 0.0, l.ink);
        }
        spots.append(&mut laid.spots);
        self.dots = spots;
        let k = self.k();
        paint(&mut self.inner, OPEN.0, OPEN.2, k, &laid.layer);
    }

    /// Draws what is new.
    fn draw(&mut self) {
        let k = self.k();
        let (rim, quick) = (self.rim(), self.mind.flag("look", "quick"));
        let long = if quick { QUICK } else { GROWS };
        let thin = self.mind.filled && !self.mind.inside && !self.mind.open && self.mind.said.is_none();
        let fresh = std::mem::take(&mut self.mind.fresh);
        let dirty = std::mem::take(&mut self.dirty) || fresh;
        self.turns = false;
        self.icons.go(if !self.mind.open { 0.0 } else if self.mind.flag("place", "icons") { 1.0 } else { self.icons.to }, 0.24);
        // The small one is drawn when it can be seen.
        if dirty && (!self.mind.open || self.opens.moves()) {
            let (node, w, h) = self.small();
            let (w, h) = if thin { (120.0, 7.0) } else { (w, h) };
            if !self.mind.open {
                self.w.go(w, long);
                self.h.go(h, long);
            }
            let laid = lay::lay(&node, [0.0, 0.0, w, h], false, &self.mind.taste, None);
            if thin { self.tip = None } else { paint(&mut self.tip, w, h, k, &laid.layer) }
        }
        if self.mind.open {
            self.w.go(OPEN.0, long);
            self.h.go(if self.icons.to > 0.5 { OPEN.2 } else { OPEN.1 }, long);
            for wish in std::mem::take(&mut self.mind.wish) {
                match wish {
                    Wish::Paged(side) => {
                        (self.side, self.comes) = (side, Way { from: 0.0, to: 1.0, since: Instant::now(), long: 0.24 });
                        self.laid = None;
                    }
                    Wish::Type(which) => self.type_in(which),
                }
            }
            if self.mind.typing.is_none() && self.field.is_some() {
                self.field = None;
            }
            if fresh || std::mem::take(&mut self.stirs) || self.laid.is_none() {
                let taste = self.mind.taste.clone();
                let p = self.pointer.map(|p| (p.0 - LEFT, p.1 - TOP)).filter(|_| self.sorts.is_none());
                let mut laid = lay::lay(&self.mind.page(), [0.0, 0.0, 412.0, 139.0], !self.mind.english, &taste, p);
                if self.mind.page == "room" {
                    let him = if self.mind.lives.in_bed { "bed.him" } else { "bed.empty" };
                    laid.spots = [(room::BED, Act::Bed, him), (room::LAMP, Act::Lamp, "lamp"), (room::CURTAINS, Act::Curtains, "curtains"), (room::BALL, Act::Ball, "ball")].into_iter().map(|(at, act, tip)| Spot { at, act: Some(act), tip: Some(self.mind.tip(tip)) }).collect();
                }
                self.warmth = laid.warmth(p);
                paint(&mut self.paged, 412.0, 139.0, k, &laid.layer);
                self.laid = Some(laid);
            }
            if dirty || self.unfolded != self.icons.now() || self.inner.is_none() {
                self.around();
            }
        } else if self.opens.to == 0.0 && !self.opens.moves() {
            // Closed it needs none of that.
            (self.inner, self.paged, self.laid) = (None, None, None);
            self.dots.clear();
        }
        self.opens.go(if self.mind.open { 1.0 } else { 0.0 }, if self.mind.open { 0.3 } else { 0.18 });
        self.frame(k, rim, thin);
        let open = self.mind.open;
        if self.shared.open.swap(open, Ordering::Relaxed) != open {
            self.shared.pc.look(WHO, open);
        }
    }

    fn frame(&mut self, k: f32, rim: Option<Rim>, thin: bool) {
        let Some(screen) = &self.screen else { return };
        let (w, h) = (self.w.now(), self.h.now());
        let float = self.mind.word("look", "shape") == "float";
        let body = Shape { w, h, round: (h / 2.0).min(if self.mind.open { 30.0 } else { 23.0 }), float, thin: thin && !self.w.moves(), fill: self.mind.num("look", "fill") as f32 / 100.0, gloss: self.mind.flag("look", "gloss"), look: self.mind.look, rim, drop: self.shared.dragged.load(Ordering::Relaxed) };
        let (pw, ph) = body.size(k);
        if self.plate.as_ref().is_none_or(|p| (p.width, p.height) != (pw, ph)) {
            self.plate = Plate::new(pw, ph);
        }
        let Some(plate) = &mut self.plate else { return };
        let (ox, oy) = body.from();
        let (left, top) = ((ox * k).round() as i32, (oy * k).round() as i32);
        let whole = [left, top, left + (w * k) as i32, top + (h * k) as i32];
        let open = self.opens.now();
        let mut all = Vec::new();
        if let Some(tip) = self.tip.as_mut().filter(|_| open < 1.0) {
            let at = (left + ((w * k) as i32 - tip.width) / 2, top + ((h * k) as i32 - tip.height) / 2);
            all.push(Over { plate: tip, at, alpha: (1.0 - open * 2.0).max(0.0), clip: whole });
        }
        // The pages keep their own size, and the shape only uncovers them.
        let (px, py) = (left + ((w - OPEN.0) / 2.0 * k).round() as i32, top - ((1.0 - open) * 12.0 * k).round() as i32);
        if let Some(inner) = &mut self.inner {
            all.push(Over { plate: inner, at: (px, py), alpha: open, clip: whole });
        }
        if let Some(page) = &mut self.paged {
            let come = self.comes.now();
            let at = (px + ((LEFT + (1.0 - come) * 16.0 * self.side as f32) * k).round() as i32, py + (TOP * k).round() as i32);
            all.push(Over { plate: page, at, alpha: open * come, clip: whole });
        }
        let x = middle(screen, self.scale, self.x);
        let at = (x - (pw as f32 / 2.0).round() as i32, screen.rect.top);
        #[cfg(not(test))]
        {
            let layers = all.iter_mut().map(|o| (o.at, o.alpha.to_bits(), o.clip, (o.plate.width, o.plate.height), sum(o.plate.pixels()))).collect();
            let made = Made { window: self.window as isize, body: body.clone(), k: k.to_bits(), at, layers };
            let now = Instant::now();
            if stays(self.made.as_ref(), &made, now) {
                if !self.mind.hidden && unsafe { IsWindowVisible(self.window) } == 0 {
                    unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
                }
                return;
            }
            self.made = Some((made, now));
        }
        body.draw_kept(plate, k, &mut all, &mut self.lasting);
        #[cfg(test)]
        if std::env::var_os("GB_REAL").is_none() {
            let bytes = plate.bytes();
            let mut copy = Plate::new(pw, ph).unwrap();
            copy.pixels().iter_mut().enumerate().for_each(|(i, p)| p.copy_from_slice(&bytes[i * 4..][..4]));
            return self.film.push(copy);
        }
        plate.show(self.window, at, 1.0);
        if !self.mind.hidden && unsafe { IsWindowVisible(self.window) } == 0 {
            unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
        }
    }

    // ================= what moves =================
    fn rim(&self) -> Option<Rim> {
        let since = self.lit?;
        let own = self.mind.word("border", "color");
        let own = Some(own).filter(|c| c.starts_with('#') && c.len() == 7).map(Color::read);
        let (c, c2) = own.map_or((self.mind.look.a, self.mind.look.a2), |c| (c, c.mix(0.62, WHITE)));
        let round = [9.0, 9.0, 5.6, 3.2][(self.mind.num("border", "speed") as usize).min(3)];
        let u = since.elapsed().as_secs_f32() / round;
        let v = (u * 2.0).fract();
        let (how, turn) = match self.mind.word("border", "shape") {
            "twin" => (How::Twin, u.fract()),
            "pulse" => (How::Pulse, 0.18 + 0.41 * (1.0 - (v * std::f32::consts::TAU).cos())),
            "flash" => (How::Flash, 0.08f32.max(1.0 - (v - 0.12).abs() / 0.1).max(1.0 - (v - 0.4).abs() / 0.1)),
            _ => (How::Spin, u.fract()),
        };
        Some(Rim { how, turn, c, c2 })
    }

    /// The edge moves when something comes in, or with music, and for a moment
    /// after it was changed in the settings.
    fn glow(&mut self) {
        let m = &self.mind;
        let now = Instant::now();
        let song = self.sing() && match m.word("border", "music") { "play" => true, "start" => m.song_at.is_some_and(|a| a.elapsed().as_secs() < 8), _ => false };
        let notice = m.flag("border", "notice") && m.said.as_ref().is_some_and(|s| s.level.is_none() && s.key.is_empty());
        let on = m.flag("border", "on") && !self.quiet() && (m.tries.is_some_and(|t| t > now) || song || notice);
        if on != self.lit.is_some() {
            (self.lit, self.lit_next, self.dirty) = (on.then_some(now), now, true);
        }
    }

    /// Something is on its way: a picture for each of the screen.
    fn moves(&self) -> bool {
        [&self.w, &self.h, &self.opens, &self.icons, &self.comes].iter().any(|w| w.moves())
    }

    /// When there is something to do again, whatever happens until then.
    fn due(&self) -> Option<Instant> {
        if self.window.is_null() {
            return None;
        }
        let m = &self.mind;
        let press = self.press.as_ref().filter(|p| p.free && !p.done).map(|p| p.since + Duration::from_millis(420));
        [Some(self.seconds), m.says, m.leaves, m.wide, self.coming, self.unfolds.map(|u| u.0), self.looking, self.beat, self.blinks.map(|b| b.1), self.lit.map(|_| self.lit_next), self.lives, self.tipped.as_ref().map(|t| t.0), press].into_iter().flatten().min()
    }

    fn on_time(&mut self) {
        let now = Instant::now();
        let past = |at: Option<Instant>| at.is_some_and(|a| a <= now);
        if self.seconds <= now {
            self.seconds = now + Duration::from_millis(1000 - (calendar::now() as u64 % 1000));
            self.mind.second();
            self.dirty = true;
            self.blink();
        }
        if past(self.mind.says) {
            self.mind.say();
        }
        if past(self.mind.wide) {
            (self.mind.wide, self.dirty) = (None, true);
        }
        if past(self.mind.leaves) {
            self.mind.close(self.mind.inside);
        }
        if past(self.coming) {
            self.coming = None;
            self.mind.show(None);
        }
        if let Some((_, on)) = self.unfolds.filter(|u| u.0 <= now) {
            self.unfolds = None;
            self.icons.go(if on || self.mind.flag("place", "icons") { 1.0 } else { 0.0 }, if self.mind.flag("look", "quick") { 0.1 } else { 0.24 });
            self.dirty = true;
        }
        if past(self.looking) {
            // The eyes go after the pointer in steps of their own.
            let way = (self.goal.0 - self.gaze.0, self.goal.1 - self.gaze.1);
            let there = way.0.hypot(way.1) < 0.06;
            self.gaze = if there { self.goal } else { (self.gaze.0 + way.0 * 0.4, self.gaze.1 + way.1 * 0.4) };
            (self.looking, self.dirty) = ((!there).then(|| beat_in(30)), true);
        }
        let dances = !self.quiet() && self.sing();
        if dances && self.beat.is_none_or(|b| b <= now) {
            (self.beat, self.dirty) = (Some(beat_in(120)), true);
        } else if !dances {
            self.beat = None;
        }
        if let Some((step, _)) = self.blinks.filter(|b| b.1 <= now) {
            let all = [0.5, 0.08, 0.5, 1.0];
            (self.lid, self.dirty) = (all[step.min(3)], true);
            self.blinks = (step < 3).then(|| (step + 1, now + Duration::from_millis(60)));
        }
        if self.lit.is_some() && self.lit_next <= now {
            (self.lit_next, self.turns) = (beat_in(if self.mind.open { 24 } else { 60 }), true);
        }
        if self.tipped.as_ref().is_some_and(|t| t.0 <= now) {
            self.show_tip();
        }
        if self.press.as_ref().is_some_and(|p| p.free && !p.done && p.since.elapsed().as_millis() >= 420) {
            self.lift();
        }
        let alive = self.mind.open && self.mind.page == "room" && !self.quiet() && self.mind.room().moves();
        if alive && self.lives.is_none_or(|a| a <= now) {
            (self.lives, self.stirs) = (Some(beat_in(70)), true);
        } else if !alive {
            self.lives = None;
        }
        self.glow();
    }

    fn blink(&mut self) {
        let every = if self.eyes().tired { 7500 } else { 4500 };
        if !self.quiet() && self.beat.is_none() && self.mind.c["eyes"] == true && self.blinked.elapsed().as_millis() >= every {
            (self.blinked, self.blinks) = (Instant::now(), Some((0, Instant::now())));
        }
    }

    // ================= the mouse =================
    /// From the window to a place on the open one.
    fn on_page(&self, l: LPARAM) -> (f32, f32) {
        let k = self.k();
        let (x, y) = ((l as i16) as f32 / k, (l >> 16) as i16 as f32 / k);
        let top = if self.mind.word("look", "shape") == "float" { shape::GAP } else { 0.0 };
        (x - shape::SIDE - (self.w.now() - OPEN.0) / 2.0, y - top)
    }

    /// What is there: on the page, or around it.
    fn spot(&self, p: (f32, f32)) -> Option<(Option<Act>, Option<String>, [f32; 4])> {
        if !self.mind.open {
            return None;
        }
        let on = (p.0 - LEFT, p.1 - TOP);
        let page = self.laid.as_ref().and_then(|l| l.at(on)).map(|s| (s.act.clone(), s.tip.clone(), [s.at[0] + LEFT, s.at[1] + TOP, s.at[2] + LEFT, s.at[3] + TOP]));
        page.or_else(|| self.dots.iter().rev().find(|s| lay::within(s.at, p)).map(|s| (s.act.clone(), s.tip.clone(), s.at)))
    }

    fn mouse(&mut self) {
        for (message, w, l) in MOUSE.take() {
            if self.window.is_null() {
                continue;
            }
            match message {
                WM_MOUSEMOVE => self.moved(self.on_page(l)),
                WM_MOUSELEAVE => self.gone(),
                WM_LBUTTONDOWN => self.down(self.on_page(l)),
                WM_LBUTTONUP => {
                    unsafe { ReleaseCapture() };
                    self.up(self.on_page(l));
                }
                WM_CAPTURECHANGED => {
                    if let Some((Slide::Seek, part)) = self.mind.drags {
                        self.mind.slid(Slide::Seek, part, true);
                    }
                    (self.press, self.sorts, self.mind.drags) = (None, None, None);
                    self.dirty = true;
                }
                WM_RBUTTONUP => {
                    let settings = |to: &str| match to { "light" => "display", "sound" => "sound", "airplane" => "network-airplanemode", "wifi" => "network-wifi", "bluetooth" => "bluetooth", "hotspot" => "network-mobilehotspot", _ => "notifications" }.to_owned();
                    let act = self.spot(self.on_page(l)).and_then(|s| s.0);
                    let own = if self.mind.page != "control" { None } else { match act { Some(Act::Flip(k)) => Some(settings(k)), Some(Act::Slide(Slide::Light)) => Some(settings("light")), Some(Act::Slide(Slide::Sound)) => Some(settings("sound")), _ => None } };
                    match own {
                        Some(page) => {
                            self.mind.close(true);
                            self.shared.pc.act("open".into(), json!(page));
                        }
                        None => self.mind.act(Act::Settings),
                    }
                }
                WM_MOUSEWHEEL => {
                    let mut at = POINT { x: (l as i16) as i32, y: (l >> 16) as i16 as i32 };
                    unsafe { ScreenToClient(self.window, &mut at) };
                    let p = self.on_page((at.y as u16 as LPARAM) << 16 | at.x as u16 as LPARAM);
                    self.wheel(p, (w >> 16) as i16 as f32 / 120.0);
                }
                _ => {}
            }
        }
    }

    fn moved(&mut self, p: (f32, f32)) {
        if !self.mind.inside {
            self.mind.inside = true;
            self.mind.leaves = None;
            self.dirty = true;
            unsafe { TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.window, dwHoverTime: 0 }) };
            if self.mind.c["open"] == "hover" && !self.mind.open {
                self.coming = Some(Instant::now() + Duration::from_millis(90));
            }
        }
        self.pointer = Some(p);
        if !self.mind.open {
            if let Some(press) = &mut self.press {
                press.free &= (p.0 - press.at.0).hypot(p.1 - press.at.1) < 8.0;
            }
            return;
        }
        if let Some((Act::Slide(which), place)) = self.press.as_ref().map(|h| (h.act.clone().unwrap_or(Act::Turn(0)), h.place)) {
            return self.mind.slid(which, along(which, self.mind.page, place, p), false);
        }
        if self.mind.lives.in_bed && self.press.as_ref().is_some_and(|h| h.act == Some(Act::Bed) && (p.0 - h.at.0).hypot(p.1 - h.at.1) > 8.0) {
            // From here on he hangs at the pointer, and this window has nothing
            // to do with it any more.
            self.press = None;
            unsafe { ReleaseCapture() };
            let at = pointer();
            crate::friend::wake([at.x, at.y]);
            self.mind.lives.in_bed = false;
            self.mind.lives.breath = Vec::new();
            self.mind.fresh = true;
            return;
        }
        self.sort(p);
        if let Some(press) = &mut self.press {
            press.free &= (p.0 - press.at.0).hypot(p.1 - press.at.1) < 8.0;
        }
        // The dots unfold under the pointer, and fold when it leaves them.
        let row = if self.icons.to > 0.5 { [20.0, END + 3.0, OPEN.0 - 20.0, OPEN.2] } else { [160.0, END + 3.0, OPEN.0 - 160.0, OPEN.1] };
        let on = lay::within(row, p);
        let want = self.unfolds.map_or(self.icons.to > 0.5, |u| u.1);
        if on != want && self.sorts.is_none() {
            self.unfolds = Some((Instant::now() + Duration::from_millis(if on { 70 } else { 260 }), on));
        }
        let warm = self.laid.as_ref().map(|l| l.warmth(Some((p.0 - LEFT, p.1 - TOP)))).unwrap_or_default();
        if warm != self.warmth {
            self.mind.fresh = true;
        }
        // Around the page a few things look different under it.
        self.dirty |= p.1 < TOP || p.1 > END || p.0 < LEFT || p.0 > OPEN.0 - LEFT;
        let tip = self.spot(p).and_then(|s| Some((s.1?, s.2)));
        if tip.as_ref().map(|t| &t.0) != self.tipped.as_ref().map(|t| &t.1) {
            self.untip();
            self.tipped = tip.map(|(text, at)| (Instant::now() + Duration::from_millis(550), text, at));
        }
    }

    fn gone(&mut self) {
        if self.press.is_some() || !self.mind.inside {
            return;
        }
        (self.mind.inside, self.pointer, self.coming, self.dirty, self.mind.fresh) = (false, None, None, true, true);
        self.untip();
        if self.icons.to > 0.5 && !self.mind.flag("place", "icons") {
            self.unfolds = Some((Instant::now() + Duration::from_millis(260), false));
        }
        self.mind.left();
    }

    fn down(&mut self, p: (f32, f32)) {
        self.untip();
        if self.field.is_some() && !matches!(self.spot(p), Some((Some(Act::Field(_)), ..))) {
            (self.field, self.mind.typing) = (None, None);
        }
        unsafe { SetCapture(self.window) };
        let spot = self.spot(p);
        let list = self.laid.as_ref().and_then(|l| l.roll).is_some_and(|r| lay::within(r.0, (p.0 - LEFT, p.1 - TOP)));
        let (act, place) = spot.map_or((None, [0.0; 4]), |s| (s.0, s.2));
        if let Some(Act::Slide(which)) = act {
            self.mind.slid(which, along(which, self.mind.page, place, p), false);
        }
        self.press = Some(Held { at: p, free: act.is_none() && !list && !self.mind.flag("place", "locked"), act, place, since: Instant::now(), done: false });
        self.mind.fresh = true;
    }

    fn up(&mut self, p: (f32, f32)) {
        let Some(press) = self.press.take() else { return };
        self.dirty = true;
        if let Some((_, _, order)) = self.sorts.take() {
            if order != self.mind.shown() {
                self.mind.sorted(order);
            }
        } else if let Some(Act::Slide(which)) = press.act {
            self.mind.slid(which, along(which, self.mind.page, press.place, p), true);
        } else if press.done {
        } else if !self.mind.open {
            self.coming = None;
            self.mind.show(None);
        } else if let Some(act) = press.act.filter(|_| lay::within(press.place, p)) {
            self.mind.act(act);
        }
        // Let go somewhere else, nobody is on it any more.
        let mut at = pointer();
        unsafe { ScreenToClient(self.window, &mut at) };
        if self.plate.as_ref().is_some_and(|w| at.x < 0 || at.y < 0 || at.x >= w.width || at.y >= w.height) {
            self.gone();
        }
    }

    fn wheel(&mut self, p: (f32, f32), by: f32) {
        if !self.mind.open {
            return;
        }
        if let Some((Some(Act::Slide(which)), ..)) = self.spot(p) {
            return self.mind.wheel(which, by.signum() * 0.04);
        }
        let roll = self.laid.as_ref().and_then(|l| l.roll).filter(|(at, most)| *most > 0.0 && lay::within(*at, (p.0 - LEFT, p.1 - TOP)));
        if let Some((_, most)) = roll {
            self.mind.rolled = (self.mind.rolled.min(most) - by * 48.0).clamp(0.0, most);
            self.mind.fresh = true;
        } else if self.turned.elapsed().as_millis() > 260 {
            self.turned = Instant::now();
            self.mind.act(Act::Turn(if by < 0.0 { 1 } else { -1 }));
        }
    }

    /// The icons are put in the order the person drags them to.
    fn sort(&mut self, p: (f32, f32)) {
        let Some(Held { act: Some(Act::Go(page)), at, .. }) = &self.press else { return };
        if self.icons.now() < 0.9 || self.sorts.is_none() && (p.0 - at.0).abs() < 5.0 {
            return;
        }
        let page = *page;
        // His room has its fixed place beside the settings.
        if page == "room" {
            return;
        }
        let mut order = self.sorts.take().map_or_else(|| self.mind.shown(), |s| s.2);
        let places: Vec<f32> = self.dots.iter().filter(|s| matches!(s.act, Some(Act::Go(p)) if p != "room")).map(|s| (s.at[0] + s.at[2]) / 2.0).collect();
        order.retain(|o| *o != page);
        // Without the one in the hand they are in their order.
        let side = if self.mind.english { 1.0 } else { -1.0 };
        let before = if places.len() == order.len() { places.iter().filter(|m| (p.0 - **m) * side > 0.0).count() } else { places.iter().filter(|m| (p.0 - **m) * side > 0.0).count().min(order.len()) };
        order.insert(before.min(order.len()), page);
        (self.sorts, self.dirty) = (Some((page, p.0.clamp(40.0, OPEN.0 - 40.0), order)), true);
    }

    /// A long press on a free part of it: from there on it follows the pointer
    /// along the edge until the button is let go.
    fn lift(&mut self) {
        if let (Some(press), Some(screen)) = (&mut self.press, &self.screen) {
            press.done = true;
            self.coming = None;
            self.held = Some(pointer().x - middle(screen, self.scale, self.x));
        }
    }

    /// Goes along with the pointer, and stays where it is let go.
    fn follow(&mut self) {
        let (Some(screen), Some(off)) = (&self.screen, self.held) else { return };
        let r = screen.rect;
        let wide = (r.right - r.left) as f64;
        let mut x = (pointer().x - off - r.left) as f64 / wide;
        // The middle holds it a little.
        if (x - 0.5).abs() * wide < 16.0 * over::scale(screen) {
            x = 0.5;
        }
        let x = (x.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0;
        self.turns |= self.x != x;
        self.x = x;
        let button = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { VK_RBUTTON } else { VK_LBUTTON };
        if unsafe { GetAsyncKeyState(button as i32) } >= 0 {
            self.held = None;
            self.shared.set(json!({ "place": { "x": x } }));
        }
    }

    // ================= typing and names =================
    fn type_in(&mut self, which: &'static str) {
        let place = self.laid.as_ref().and_then(|l| l.spots.iter().find(|s| s.act == Some(Act::Field(which)))).map(|s| s.at);
        let (Some(at), Some(screen)) = (place, &self.screen) else { return };
        let k = self.k();
        let top = if self.mind.word("look", "shape") == "float" { shape::GAP } else { 0.0 };
        let left = middle(screen, self.scale, self.x) as f32 - OPEN.0 / 2.0 * k;
        let px = |x: f32| (left + (LEFT + x) * k) as i32;
        let py = |y: f32| screen.rect.top + ((top + TOP + y) * k) as i32;
        let l = &self.mind.look;
        // The color it has on the shape, without what lies below.
        let back = l.ink.mix(0.09, l.back);
        self.mind.typing = Some(which);
        self.field = Some(Field::new([px(at[0] + 12.0), py(at[1] + 7.0), px(at[2] - 12.0), py(at[3] - 6.0)], (13.0 * k) as i32, &self.mind.taste.font, !self.mind.english, l.ink, back));
        self.mind.fresh = true;
    }

    /// Whether this message was one for the field that ends something.
    fn typed(&mut self, message: &MSG) -> bool {
        let Some(field) = self.field.as_ref().filter(|f| message.hwnd == f.edit && message.message == WM_KEYDOWN) else { return false };
        match message.wParam as u16 {
            VK_RETURN => {
                let text = field.text();
                field.clear();
                if let Some(which) = self.mind.typing {
                    self.mind.entered(which, &text);
                }
                true
            }
            VK_ESCAPE => {
                self.field = None;
                self.mind.close(true);
                true
            }
            _ => false,
        }
    }

    fn untip(&mut self) {
        self.tipped = None;
        if !self.label.is_null() {
            unsafe { DestroyWindow(std::mem::replace(&mut self.label, std::ptr::null_mut())) };
        }
    }

    fn show_tip(&mut self) {
        let (Some((at, text, place)), Some(screen)) = (&mut self.tipped, &self.screen) else { return };
        // The name stays until the pointer is somewhere else.
        *at = Instant::now() + Duration::from_secs(3600);
        if !self.label.is_null() {
            return;
        }
        let k = self.scale as f32 / 100.0 * over::scale(screen) as f32;
        let r = screen.rect;
        let x = middle(screen, self.scale, self.x) + (((place[0] + place[2]) / 2.0 - OPEN.0 / 2.0) * k) as i32;
        let y = r.top + ((place[3] + 6.0) * k) as i32;
        let (text, taste) = (text.clone(), self.mind.taste.clone());
        self.label = ink::label(&text, 12.0, k, &taste, |w, _| ((x - w / 2).clamp(r.left, (r.right - w).max(r.left)), y)).unwrap_or(std::ptr::null_mut());
    }

    // ================= what goes on around it =================
    /// What falls from it now, and what the weather is like if that was asked
    /// too long ago.
    fn outside(&mut self) {
        let mut out = self.shared.sky.lock().unwrap();
        let now = Instant::now();
        if out.of != self.city {
            *out = Outside { of: self.city, ..Default::default() };
        }
        let calm = self.mind.hidden || self.rest || self.mind.filled || self.held.is_some() || self.window.is_null();
        if let Some(city) = self.city.filter(|_| !calm && out.next.is_none_or(|at| at < now)) {
            out.next = Some(now + Duration::from_secs(120));
            let shared = self.shared.clone();
            std::thread::spawn(move || {
                let Some(sky) = sky::ask(city) else { return };
                let mut out = shared.sky.lock().unwrap();
                if out.of == Some(city) {
                    (out.sky, out.next) = (sky, Some(Instant::now() + Duration::from_secs(20 * 60)));
                }
            });
        }
        let real = out.sky;
        drop(out);
        let sky = match self.chance {
            Some(every) => {
                let before = self.rolled.map(|r| r.0);
                if self.rolled.is_none_or(|(_, until)| until <= now) {
                    let (sky, long) = sky::chance(before, every);
                    self.rolled = Some((sky, now + long));
                }
                self.rolled.map(|r| r.0)
            }
            None => self.chosen.or(real),
        };
        // Where Notchi is going to be: it is there in no time.
        let shape = self.screen.as_ref().map(|screen| {
            let k = self.k();
            let (x, half) = (middle(screen, self.scale, self.x), (self.w.to / 2.0 * k).round() as i32);
            let top = screen.rect.top + if self.mind.word("look", "shape") == "float" { (shape::GAP * k) as i32 } else { 0 };
            (RECT { left: x - half, top, right: x + half, bottom: top + (self.h.to * k).round() as i32 }, k)
        });
        // The snow that stays on the screen; a game has the computer for itself.
        let snows = match sky {
            Some(Sky::Snow(much)) if self.snows.1 && !self.rest && !self.window.is_null() => much,
            _ => 0,
        };
        snow::from(shape.filter(|_| !calm).map(|(r, _)| (r.left, r.right, r.bottom)));
        if self.snows.1 && !self.rest {
            snow::set(snows);
        } else {
            snow::end();
        }
        if calm || !self.snows.0 {
            self.weather.end();
        } else {
            // Not the same flakes twice.
            self.weather.set(sky.filter(|_| snows == 0));
            if let Some((r, k)) = shape {
                self.weather.follow(r, k);
            }
        }
        self.fall();
    }

    /// Pictures come for as long as something moves.
    fn fall(&mut self) {
        let on = self.weather.moves() && !self.window.is_null();
        unsafe {
            if on && self.falls == 0 {
                self.falls = SetTimer(std::ptr::null_mut(), 0, 16, None);
            } else if !on && self.falls != 0 {
                KillTimer(std::ptr::null_mut(), std::mem::take(&mut self.falls));
            }
        }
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
        if self.window.is_null() {
            return;
        }
        let (thin, away, _) = self.looks;
        let middle = self.screen.as_ref().map_or(POINT { x: 0, y: 0 }, |s| POINT { x: (s.rect.left + s.rect.right) / 2, y: (s.rect.top + s.rect.bottom) / 2 });
        // A line over a large window, and over a game or a film it may stay in.
        let here = game.as_ref().is_some_and(|name| self.screen.as_ref().is_some_and(|s| s.name == *name));
        let full = here && !away || thin && filled().contains(&(unsafe { MonitorFromPoint(middle, MONITOR_DEFAULTTONEAREST) } as isize));
        if full != self.mind.filled {
            (self.mind.filled, self.dirty) = (full, true);
        }
        // While someone plays, on whatever screen, nothing here moves.
        if game.is_some() != self.rest {
            self.rest = game.is_some();
            (self.mind.gaming, self.dirty) = (self.rest, true);
        }
        let hide = away && here;
        if hide != self.mind.hidden {
            self.mind.hidden = hide;
            if hide {
                self.mind.close(true);
                self.untip();
            }
            self.dirty = true;
            unsafe { ShowWindow(self.window, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE }) };
        }
        // Another program's window may have come over it.
        if !hide && self.field.is_none() && self.label.is_null() && unsafe { class_of(GetForegroundWindow()) } != "XamlExplorerHostIslandWindow" {
            unsafe { SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
        }
    }

    /// Whether Caps Lock is on, when that is new.
    fn caps(&mut self) {
        if !self.looks.2 || self.window.is_null() {
            self.caps = None;
            return;
        }
        let on = unsafe { GetKeyState(VK_CAPITAL as i32) } & 1 != 0;
        if self.caps.replace(on).is_some_and(|was| was != on) {
            let text = self.mind.t(if on { "on" } else { "off" }).into();
            self.mind.tell(Said::of("caps", "caps", "Caps Lock", text));
        }
    }

    /// Where the pointer is from it, in steps.
    fn gaze(&mut self) {
        let Some(screen) = self.screen.as_ref().filter(|_| !self.window.is_null() && !self.mind.hidden && !self.rest) else { return };
        let p = pointer();
        // A line has no eyes, until the pointer is there.
        if self.mind.filled && p.y > screen.rect.top + (400.0 * over::scale(screen)) as i32 {
            return;
        }
        let step = |v: i32, by: f64| ((v as f64 / by).tanh() * 6.0).round() as f32 / 6.0;
        let new = (step(p.x - screen.rect.left - ((screen.rect.right - screen.rect.left) as f64 * self.x) as i32, 700.0), step(p.y - screen.rect.top, 500.0));
        if self.goal != new {
            self.goal = new;
            self.looking.get_or_insert_with(|| beat_in(30));
        }
    }
}

impl Keeper {
    /// Where his bed is, and whether he is held near it, or lies in it.
    fn bed(&mut self) {
        use crate::friend;
        let Some(screen) = &self.screen else { return };
        let there = !self.window.is_null() && friend::there();
        if there != self.mind.lives.there {
            (self.mind.lives.there, self.dirty) = (there, true);
            if !there && self.mind.page == "room" {
                self.mind.close(true);
                self.mind.page = "home";
            }
        }
        // The whole of Notchi takes him, or his bed when the room is open.
        let k = self.k();
        let top = screen.rect.top as f32 + if self.mind.word("look", "shape") == "float" { shape::GAP * k } else { 0.0 };
        let x = middle(screen, self.scale, self.x) as f32;
        let room = self.mind.open && self.mind.page == "room";
        let place = if room { [LEFT + room::BED[0] - OPEN.0 / 2.0, TOP, LEFT + room::BED[2] - OPEN.0 / 2.0, END] } else { [-self.w.to / 2.0, 0.0, self.w.to / 2.0, self.h.to] };
        let place = [x + place[0] * k, top + place[1] * k, x + place[2] * k, top + place[3] * k].map(|v| v as i32);
        let bed = (there && !self.mind.hidden && !self.rest).then_some(place);
        if bed != self.bed {
            self.bed = bed;
            friend::bed(bed);
        }
        if !there {
            return;
        }
        let in_bed = friend::in_bed();
        if in_bed != self.mind.lives.in_bed {
            self.mind.lives.in_bed = in_bed;
            // The next time his fur may be longer, or clean again.
            self.mind.lives.breath = Vec::new();
            self.mind.lives.lay_down = None;
            self.mind.fresh = true;
            if room {
                self.mind.rest();
                // One looks at him for a moment.
                self.mind.leaves = Some(Instant::now() + Duration::from_secs(5)).filter(|_| !self.mind.inside);
            }
        }
        let button = if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 { VK_RBUTTON } else { VK_LBUTTON };
        let p = pointer();
        let near = bed.is_some() && unsafe { GetAsyncKeyState(button as i32) } < 0 && (p.x as f32 - x).abs() < 320.0 * k && p.y as f32 - top < 280.0 * k && p.y >= screen.rect.top;
        let waits = near && !in_bed && friend::held();
        if waits {
            if !room {
                self.mind.show(Some("room"));
            }
            self.mind.leaves = None;
        }
        if waits != self.mind.lives.waits {
            (self.mind.lives.waits, self.mind.fresh) = (waits, true);
            if !waits && !self.mind.inside {
                self.mind.leaves = Some(Instant::now() + Duration::from_secs(1));
            }
        }
    }
}

/// How far along a slide something is; the ones of the controls stand.
fn along(which: Slide, page: &str, [l, t, r, b]: [f32; 4], p: (f32, f32)) -> f32 {
    if page == "control" && which != Slide::Seek { (b - p.1) / (b - t) } else { (p.0 - l) / (r - l) }.clamp(0.0, 1.0)
}

/// Draws a layer on a plate of this size, which is made if there is none.
fn paint(plate: &mut Option<Plate>, w: f32, h: f32, k: f32, layer: &Layer) {
    let (pw, ph) = ((w * k).ceil() as i32, (h * k).ceil() as i32);
    if plate.as_ref().is_none_or(|p| (p.width, p.height) != (pw, ph)) {
        *plate = Plate::new(pw, ph);
    }
    if let Some(p) = plate {
        let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 };
        let _ = p.draw(|d| {
            unsafe {
                d.SetTransform(&to);
                d.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            }
            layer.run(d, &to)
        });
    }
}

fn run(shared: Arc<Shared>) {
    unsafe {
        OleInitialize(std::ptr::null());
        let mut message: MSG = std::mem::zeroed();
        // Gives the thread its queue before anyone writes to it.
        PeekMessageW(&mut message, std::ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE);
        shared.thread.store(GetCurrentThreadId(), Ordering::Release);
        let mut keeper = Keeper::new(shared);
        keeper.update();
        let (look, slow) = (SetTimer(std::ptr::null_mut(), 0, 110, None), SetTimer(std::ptr::null_mut(), 0, 700, None));
        let (mut turn, mut drag, mut soon, mut due) = (0u32, 0, 0, None);
        loop {
            if keeper.window.is_null() {
                keeper.mind.fresh = false;
            } else if keeper.moves() || keeper.mind.fresh || keeper.dirty || keeper.turns || keeper.stirs {
                // Drawn when nothing else waits, and never more often than the
                // screen shows a picture.
                while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) == 0 {
                    let was = (keeper.w.to, keeper.h.to);
                    if keeper.mind.hidden {
                        (keeper.dirty, keeper.mind.fresh) = (false, false);
                        break;
                    }
                    let moved = keeper.moves();
                    keeper.draw();
                    if was != (keeper.w.to, keeper.h.to) {
                        keeper.outside();
                    }
                    // The last picture is the one where everything is there.
                    if !moved && !keeper.moves() {
                        break;
                    }
                    let begun = Instant::now();
                    DwmFlush();
                    if begun.elapsed().as_micros() < 6000 {
                        std::thread::sleep(Duration::from_micros(6000).saturating_sub(begun.elapsed()));
                    }
                }
            }
            if due != keeper.due() {
                due = keeper.due();
                match due {
                    Some(at) => soon = SetTimer(std::ptr::null_mut(), soon, at.saturating_duration_since(Instant::now()).as_millis().clamp(10, 60_000) as u32, None),
                    None => {
                        KillTimer(std::ptr::null_mut(), std::mem::take(&mut soon));
                    }
                }
            }
            if GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) <= 0 {
                break;
            }
            let own = message.hwnd.is_null();
            match message.message {
                CHANGED if own => {
                    keeper.update();
                    keeper.outside();
                }
                TOLD if own => {
                    for news in std::mem::take(&mut *keeper.shared.news.lock().unwrap()) {
                        if !keeper.window.is_null() {
                            keeper.mind.hear(news);
                        }
                    }
                    keeper.glow();
                }
                DROP if own => keeper.dropped(),
                TYPING if own => {
                    if keeper.field.as_ref().is_some_and(|f| f.window as WPARAM == message.wParam) {
                        keeper.field = None;
                        (keeper.mind.typing, keeper.mind.fresh) = (None, true);
                        keeper.mind.left();
                    }
                }
                WM_TIMER if own && keeper.falls != 0 && message.wParam == keeper.falls => {
                    keeper.weather.frame(keeper.window);
                    keeper.fall();
                }
                COPIED if own => {
                    if let Some(new) = copied(keeper.ear) {
                        keeper.mind.copied(&new);
                    }
                }
                WM_HOTKEY => keeper.pressed(message.wParam),
                WM_TIMER if own && drag != 0 && message.wParam == drag => {
                    keeper.follow();
                    if keeper.held.is_none() {
                        KillTimer(std::ptr::null_mut(), std::mem::take(&mut drag));
                    }
                }
                WM_TIMER if own && message.wParam == look => {
                    keeper.caps();
                    keeper.gaze();
                    keeper.bed();
                }
                WM_TIMER if own && message.wParam == slow => {
                    turn += 1;
                    keeper.aside();
                    keeper.outside();
                    // Screens come and go.
                    if turn % 6 == 0 && !keeper.window.is_null() {
                        keeper.update();
                    }
                }
                WM_TIMER if own && message.wParam == soon => {
                    keeper.on_time();
                    due = None;
                }
                _ => {
                    if !keeper.typed(&message) {
                        TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                    keeper.mouse();
                }
            }
            if keeper.held.is_some() && drag == 0 {
                drag = SetTimer(std::ptr::null_mut(), 0, 12, None);
            }
        }
    }
}

impl Keeper {
    /// Something is dragged over it, went away again, or was let go.
    fn dropped(&mut self) {
        let files = std::mem::take(&mut *self.shared.files.lock().unwrap());
        self.dirty = true;
        if self.mind.is_hidden("shelf") {
            return;
        }
        if self.shared.dragged.load(Ordering::Relaxed) {
            self.mind.shelf.side = "files";
            self.mind.show(Some("shelf"));
        } else {
            self.mind.inside = false;
            self.mind.left();
        }
        if !files.is_empty() {
            self.mind.put("files", files);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pages::Look;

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
        let half = (HALF * over::scale(&screen)) as i32;
        for x in [0.0, 0.5, 1.0] {
            let middle = middle(&screen, 100, x);
            assert!(middle - half >= -1921 && middle + half <= 1);
        }
        assert!((middle(&screen, 100, 0.5) + 960).abs() <= 1);
    }

    #[test]
    fn a_picture_stays_while_it_is_the_same_but_not_for_ever() {
        let look = Look { back: Color(0, 1.0), ink: WHITE, a: WHITE, a2: WHITE, light: false };
        let body = Shape { w: 190.0, h: 34.0, round: 17.0, float: false, thin: false, fill: 1.0, gloss: true, look, rim: None, drop: false };
        let made = |at: (i32, i32), sum: u64| Made { window: 1, body: body.clone(), k: 1, at, layers: vec![((0, 0), 0, [0; 4], (9, 9), sum)] };
        let then = Instant::now();
        let last = Some((made((5, 0), 7), then));
        let after = |secs: f32| then + Duration::from_secs_f32(secs);
        assert!(!stays(None, &made((5, 0), 7), then));
        assert!(stays(last.as_ref(), &made((5, 0), 7), after(9.0)));
        assert!(!stays(last.as_ref(), &made((5, 0), 7), after(10.0)), "the window may be somewhere else by now");
        assert!(!stays(last.as_ref(), &made((6, 0), 7), after(1.0)) && !stays(last.as_ref(), &made((5, 0), 8), after(1.0)));
    }

    #[test]
    fn words_with_their_times() {
        assert_eq!(timed("[ar:x]\n[01:02.50] one\nno\n[00:03]"), vec![(62_500.0, "one".into()), (3000.0, String::new())]);
        assert_eq!(percent("a b&أ"), "a%20b%26%D8%A3");
    }

    /// Notchi without a window: each picture goes to `film`.
    fn still(lang: &str, more: Value) -> Keeper {
        unsafe { OleInitialize(std::ptr::null()) };
        let app = tauri::Builder::default().any_thread().build(tauri::generate_context!()).unwrap();
        let mut all = serde_json::to_value(Settings::defaults()).unwrap();
        all["lang"] = lang.into();
        all["desk"]["place"] = json!({ "ar": "مكة المكرمة", "en": "Makkah", "lat": 21.42, "lng": 39.82, "tz": "Asia/Riyadh", "cc": "SA" });
        all["notch"]["hidden"] = json!([]);
        all["notch"]["place"]["hello"] = json!(false);
        settings::merge(&mut all["notch"], more);
        let all: Settings = serde_json::from_value(all).unwrap();
        let now = calendar::now();
        let kept = json!({ "notch": {
            "tasks": [{ "text": "مراجعة الدرس الثالث", "done": false }, { "text": "شراء الخبز", "done": true, "on": "x" }, { "text": "Call the office", "done": false }],
            "remind": [{ "text": "اشرب الدواء", "every": 60, "again": true, "next": now + 25.0 * 60e3 }],
        } });
        let handle = app.handle().clone();
        let dir = std::env::temp_dir().join("flix-desk-notch");
        std::fs::create_dir_all(&dir).unwrap();
        let shared = Arc::new(Shared { app: handle.clone(), pc: Pc::start(&handle), desk: Desk::still(&handle, dir.join("desk.json"), kept.clone()), settings: Mutex::new(part(&all)), thread: AtomicU32::new(0), ready: AtomicBool::new(true), open: AtomicBool::new(false), news: Mutex::default(), dragged: AtomicBool::new(false), files: Mutex::default(), taken: Mutex::default(), sky: Mutex::default() });
        let mut keeper = Keeper::new(shared);
        keeper.screen = screens().into_iter().next();
        let (notch, others, desk) = part(&all);
        keeper.mind.set(serde_json::to_value(notch).unwrap(), others, desk);
        let pc = json!({
            "sound": { "level": 62, "muted": false }, "light": { "level": 80 }, "wifi": { "on": true, "name": "Home" }, "bluetooth": { "on": true }, "airplane": { "on": false }, "hotspot": { "on": false }, "quiet": { "on": false },
            "media": { "title": "A quiet evening", "artist": "Somebody", "app": "Player", "playing": true, "prev": true, "next": true, "play": true, "seek": true, "length": 214000, "position": 81000, "at": now, "cover": 0 },
            "power": null, "load": { "cpu": 23, "ram": 61 },
        });
        keeper.mind.begin(&kept, pc.as_object().unwrap().clone());
        keeper.mind.shelf.texts = vec!["https://example.com/a/long/address".into(), "نص منسوخ من قبل".into()];
        let hour = |i: usize| (now / 1000.0 / 3600.0).floor() * 3600.0 + i as f64 * 3600.0;
        keeper.mind.sky.at((21.42, 39.82));
        keeper.mind.sky.all = json!({
            "current": { "temperature_2m": 18.4, "apparent_temperature": 17.0, "relative_humidity_2m": 55, "weather_code": 2, "wind_speed_10m": 12.0, "is_day": 1 },
            "hourly": { "time": (0..12).map(hour).collect::<Vec<_>>(), "temperature_2m": [18, 19, 20, 21, 20, 18, 17, 16, 15, 14, 13, 12], "weather_code": [2, 3, 61, 0, 95, 71, 45, 0, 0, 0, 0, 0], "is_day": [1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0] },
            "daily": { "time": (0..6).map(|i| hour(i * 24)).collect::<Vec<_>>(), "temperature_2m_max": [21, 22, 19, 18, 20, 23], "temperature_2m_min": [11, 12, 9, -2, 10, 13], "weather_code": [0, 0, 0, 0, 0, 0] },
        });
        keeper.mind.notes = Some(json!({ "access": "allowed", "all": [{ "id": 4, "app": "Mail", "title": "Lunch tomorrow?", "text": "At one, the usual place", "at": now - 5.0 * 60e3 }] }));
        keeper
    }

    /// What it says and does, without its window.
    #[test]
    #[ignore]
    fn it_thinks() {
        let mut k = still("en", json!({ "tell": true, "notice": { "calm": false, "songs": true, "sound": true, "ring": "none", "seconds": 3, "caps": true }, "small": { "music": true, "timer": true, "peek": 0 }, "music": { "lyrics": false, "line": false }, "timer": { "focus": 25, "short": 5, "chain": false, "rounds": 4 }, "tasks": { "done": "keep", "top": true }, "dhikr": { "on": false }, "prayer": { "count": 0, "before": 0, "sound": "none" } }));
        let m = &mut k.mind;
        let pc = |v: Value| News::Pc(v.as_object().unwrap().clone());
        let title = |m: &Mind| m.said.as_ref().map(|s| s.title.clone());
        // A new song is said, the same one is not said again, and a louder one waits for nobody.
        m.hear(pc(json!({ "media": { "title": "Two", "artist": "B", "playing": true, "length": 1000, "position": 0 } })));
        assert_eq!(title(m).as_deref(), Some("Two"));
        m.say();
        m.hear(pc(json!({ "media": { "title": "Two", "artist": "B", "playing": false, "length": 1000, "position": 0 } })));
        assert!(m.said.is_none());
        m.hear(pc(json!({ "sound": { "level": 30, "muted": false } })));
        assert_eq!(m.said.as_ref().and_then(|s| s.level), Some(30.0));
        m.hear(pc(json!({ "sound": { "level": 0, "muted": true } })));
        assert_eq!(m.said.as_ref().map(|s| (s.icon, s.level)), Some(("mute", Some(0.0))));
        m.say();
        assert!(m.said.is_none());
        // What the person does here is not said to them.
        m.slid(Slide::Sound, 0.5, true);
        m.hear(pc(json!({ "sound": { "level": 50, "muted": false } })));
        assert!(m.said.is_none() && m.level("sound") == 0.5);
        // One after the other, each on its page.
        for t in ["a", "b"] {
            m.tell(Said::of("", "", t, String::new()));
        }
        assert_eq!(title(m).as_deref(), Some("a"));
        m.say();
        assert_eq!(title(m).as_deref(), Some("b"));
        m.show(None);
        assert!(m.said.is_none() && m.open);
        m.close(true);
        // The timer: it goes, waits, and tells of its end.
        m.act(Act::Start);
        assert_eq!(m.timers.running().as_deref(), Some("25:00"));
        m.act(Act::Start);
        assert!(m.timers.running().is_none());
        m.act(Act::Start);
        m.timers.hurry();
        m.second();
        assert_eq!((title(m).as_deref(), m.timers.phase), (Some(m.t("done")), "short"));
        m.say();
        // Tasks and reminders.
        m.entered("task", "  new one ");
        assert_eq!((m.n["tasks"][0]["text"].as_str(), m.n["tasks"].as_array().unwrap().len()), (Some("new one"), 4));
        m.act(Act::Tick(0));
        assert_eq!(m.n["tasks"][0]["done"], true);
        m.act(Act::Forget("tasks", 0));
        assert_eq!(m.n["tasks"].as_array().unwrap().len(), 3);
        m.n["remind"][0]["next"] = json!(0);
        m.second();
        assert_eq!(title(m).as_deref(), Some("اشرب الدواء"));
        assert!(m.n["remind"][0]["next"].as_f64().unwrap() > calendar::now());
        m.say();
        // One without a fixed time: always between the two, and never the same.
        m.set_(json!({ "remind": { "random": true, "least": 40, "most": 5 } }));
        assert_eq!(m.span(), (5.0, 40.0));
        m.entered("remind", "surprise");
        let mut waits = Vec::new();
        for _ in 0..60 {
            waits.push((m.n["remind"][0]["next"].as_f64().unwrap() - calendar::now()) / 60e3);
            m.n["remind"][0]["next"] = json!(0);
            m.second();
            assert_eq!(title(m).as_deref(), Some("surprise"));
        }
        assert!(waits.iter().all(|w| (4.9..=40.0).contains(w)) && waits.iter().any(|w| *w < 17.0) && waits.iter().any(|w| *w > 28.0), "{waits:?}");
        assert_eq!(m.when(&m.n["remind"][0]), "5 to 40 min");
        assert_eq!(m.when(&m.n["remind"][1]), m.until(m.n["remind"][1]["next"].as_f64().unwrap()));
        // With a shorter time in the settings, those that wait come sooner too.
        m.n["remind"][0]["next"] = json!(calendar::now() + 39.0 * 60e3);
        m.set_(json!({ "remind": { "least": 1, "most": 3 } }));
        m.second();
        assert!(m.n["remind"][0]["next"].as_f64().unwrap() <= calendar::now() + 3.0 * 60e3);
        m.act(Act::RemindEvery(30));
        assert!(!m.flag("remind", "random"));
        m.act(Act::Forget("remind", 0));
        m.say();
        m.act(Act::Drink(250));
        m.act(Act::Drink(-500));
        assert_eq!(m.drunk(), 0);
        // Pages that were taken off keep their place.
        m.c["order"] = json!(["home", "music", "timer"]);
        m.c["hidden"] = json!(["music"]);
        let mut all = m.shown();
        assert!(all[..2] == ["home", "timer"] && all.len() == 11);
        all.swap(0, 1);
        m.sorted(all);
        assert_eq!(mind::strings(&m.c["order"])[..3], ["timer", "music", "home"]);
        // By a key it opens, and by the same one it closes.
        m.hear(News::Key("weather".into()));
        assert!(m.open && m.page == "weather" && m.leaves.is_some());
        m.hear(News::Key("weather".into()));
        assert!(!m.open);
        // Out of the way of a game only Windows says something.
        m.hidden = true;
        m.tell(Said::of("", "", "c", String::new()));
        m.hear(News::Key("open".into()));
        assert!(m.said.is_none() && !m.open);
        m.hidden = false;
        // The words of a song come at their time.
        m.c["music"]["lyrics"] = true.into();
        m.c["music"]["line"] = true.into();
        m.hear(pc(json!({ "media": { "title": "Three", "artist": "", "playing": true, "length": 9000, "position": 2500, "at": calendar::now() } })));
        m.hear(News::Lyrics("Three".into(), vec![(1000.0, "one".into()), (2000.0, "two".into()), (8000.0, "three".into())]));
        assert_eq!(m.verse(), Some(["one", "two", "three"].map(String::from)));
        // A prayer is said once, a while before it and at its time.
        m.c["music"]["line"] = false.into();
        m.c["prayer"] = json!({ "count": 10, "before": 5, "sound": "none", "pause": false });
        let (r, today) = m.today().unwrap();
        let (at, name) = (today.at, r.name(today.next, today.at, true).to_owned());
        m.announce(at - 5.0 * 60e3 - 500.0);
        m.said = None;
        m.announce(at - 5.0 * 60e3 + 500.0);
        assert!(title(m).unwrap().contains(&name) || today.next == 1);
        m.said = None;
        m.announce(at + 500.0);
        assert!(title(m).is_some_and(|t| t.contains(&name)) || today.next == 1);
        m.said = None;
        m.announce(at + 1500.0);
        assert!(m.said.is_none());
        // A few words of remembrance: they wait while something is said. it waits while something is said.
        m.said = None;
        m.c["dhikr"] = json!({ "on": true, "gap": 0, "seconds": 5, "forgive": false, "praise": false, "salat": false, "own": "mine" });
        m.second();
        m.dhikr_now();
        m.second();
        assert_eq!(title(m).as_deref(), Some("mine"));
    }

    /// Draws until nothing is on its way.
    fn settle(k: &mut Keeper) {
        loop {
            k.draw();
            if !k.moves() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        k.mind.fresh = true;
        k.draw();
    }

    /// All of these on one picture, two beside each other.
    fn sheet(name: &str, all: &mut [Plate], beside: usize) {
        let (w, h) = (all.iter().map(|p| p.width).max().unwrap() + 8, all.iter().map(|p| p.height).max().unwrap() + 8);
        let (wide, high) = (w * beside as i32, h * all.len().div_ceil(beside) as i32);
        let mut out = vec![0x90u8; (wide * high * 4) as usize];
        for (i, p) in all.iter_mut().enumerate() {
            let (left, top, pw) = (i as i32 % beside as i32 * w, i as i32 / beside as i32 * h, p.width);
            for (n, q) in p.pixels().iter().enumerate() {
                let (x, y) = (left + n as i32 % pw, top + n as i32 / pw);
                let to = &mut out[((y * wide + x) * 4) as usize..][..4];
                for c in 0..4 {
                    to[c] = (q[c] as u32 + to[c] as u32 * (255 - q[3] as u32) / 255).min(255) as u8;
                }
                to[3] = 255;
            }
        }
        std::fs::write(std::env::var("GB_OUT").unwrap() + "/" + name, out).unwrap();
        println!("{name} {wide} {high}");
    }

    /// Every page and the small shapes, to look at.
    #[test]
    #[ignore]
    fn all_pages() {
        let lang = std::env::var("GB_LANG").unwrap_or("ar".into());
        let mut k = still(&lang, json!({ "calendar": { "hijri": true }, "look": { "shape": std::env::var("GB_SHAPE").unwrap_or("float".into()) } }));
        if let Ok(kind) = std::env::var("GB_SCALE") {
            k.scale = kind.parse().unwrap();
        }
        let mut all = Vec::new();
        let begun = Instant::now();
        for (page, _) in pages::PAGES {
            k.mind.show(Some(page));
            k.mind.inside = true;
            settle(&mut k);
            all.push(k.film.pop().unwrap());
            k.film.clear();
        }
        println!("pages {:?}", begun.elapsed());
        let time = |what: &str, k: &mut Keeper, full: bool| {
            let begun = Instant::now();
            for _ in 0..20 {
                (k.mind.fresh, k.turns) = (full, true);
                k.draw();
            }
            println!("{what} {:.2} ms", begun.elapsed().as_secs_f64() * 50.0);
            k.film.clear();
        };
        time("open, page new", &mut k, true);
        time("open, page kept", &mut k, false);
        k.icons.go(1.0, 0.0);
        k.mind.asking = true;
        k.mind.page = "control";
        settle(&mut k);
        all.push(k.film.pop().unwrap());
        k.mind.page = "home";
        k.lit = Some(Instant::now() - Duration::from_secs(4));
        settle(&mut k);
        all.push(k.film.pop().unwrap());
        // His room, with the icons, and he asleep in it.
        k.lit = None;
        k.mind.asking = false;
        k.mind.lives.there = true;
        k.mind.a["friend"] = "مشمش".into();
        for in_bed in [false, true] {
            k.mind.lives.in_bed = in_bed;
            k.mind.lives.breath = room_guest().into_iter().filter(|_| in_bed).collect();
            k.mind.fresh = true;
            k.mind.show(Some("room"));
            settle(&mut k);
            all.push(k.film.pop().unwrap());
        }
        time("room", &mut k, true);
        // Whoever pulls at the icon of the room moves no other one; at a page it does.
        for (page, moves) in [("room", false), ("music", true)] {
            k.press = Some(Held { at: (300.0, 220.0), act: Some(Act::Go(page)), place: [0.0; 4], since: Instant::now(), free: false, done: false });
            k.sort((200.0, 220.0));
            assert_eq!(k.sorts.take().is_some(), moves, "{page}");
            k.press = None;
        }
        k.mind.lives = Default::default();
        sheet("notch-pages.bin", &mut all, 2);
        k.lit = None;
        k.mind.close(true);
        settle(&mut k);
        time("small", &mut k, true);
        let mut all = Vec::new();
        let mut one = |k: &mut Keeper| {
            settle(k);
            all.push(k.film.pop().unwrap());
        };
        one(&mut k);
        k.mind.pc["media"]["playing"] = false.into();
        one(&mut k);
        k.mind.tell(Said::of("", "caps", "Caps Lock", "مفعّل".into()));
        one(&mut k);
        k.mind.said = None;
        k.mind.act(Act::Start);
        one(&mut k);
        k.mind.act(Act::Again);
        k.mind.c["small"]["left"] = "weather".into();
        k.mind.c["small"]["right"] = "cpu".into();
        k.lit = Some(Instant::now() - Duration::from_secs(3));
        one(&mut k);
        k.lit = None;
        for eyes in ["dots", "round", "shiny", "smile", "cat", "robot", "one"] {
            k.mind.c["look"]["eyes"] = eyes.into();
            one(&mut k);
        }
        let was = k.mind.c["look"]["shape"] == "float";
        k.mind.c["look"]["shape"] = if was { "notch" } else { "float" }.into();
        one(&mut k);
        k.lit = Some(Instant::now() - Duration::from_secs(3));
        one(&mut k);
        k.lit = None;
        k.mind.look = Look { back: WHITE, ink: Color(0x12141a, 1.0), light: true, ..k.mind.look };
        one(&mut k);
        k.mind.show(Some("control"));
        one(&mut k);
        sheet("notch-small.bin", &mut all, 3);
    }

    /// The whole of it on the real screen, beside the one that is there.
    /// Needs GB_REAL; the messages of the mouse go to its own window only.
    #[test]
    #[ignore]
    fn on_the_real_screen() {
        use crate::process::costs;
        let find = |class: &str| unsafe {
            let mut w = std::ptr::null_mut();
            loop {
                w = FindWindowExW(std::ptr::null_mut(), w, wide(class).as_ptr(), std::ptr::null());
                let mut of = 0;
                GetWindowThreadProcessId(w, &mut of);
                if w.is_null() || of == std::process::id() {
                    return w;
                }
            }
        };
        let k = still("ar", json!({ "monitor": std::env::var("GB_MONITOR").unwrap_or_default(), "place": { "x": 0.2, "locked": true }, "look": { "shape": "notch" }, "keys": { "open": "", "stay": "", "shelf": "", "control": "", "capture": "" }, "shelf": { "texts": false, "files": false }, "weather": { "effect": true, "sky": "rain" } }));
        let shared = k.shared.clone();
        drop(k);
        let pause = std::env::var("GB_PAUSE").map_or(10, |p| p.parse().unwrap());
        println!("before: {:?}", costs());
        let own = shared.clone();
        crate::process::task("notchi", move || run(own));
        std::thread::sleep(Duration::from_secs(3));
        let w = find("FlixDeskNotchi");
        assert!(!w.is_null());
        let place = || unsafe {
            let mut r: RECT = std::mem::zeroed();
            GetWindowRect(w, &mut r);
            (r.left, r.top, r.right - r.left, r.bottom - r.top)
        };
        let small = place();
        println!("small {small:?}, a game or a film: {:?}, seen {}", covered(), unsafe { IsWindowVisible(w) });
        assert!(unsafe { IsWindowVisible(w) } != 0 && small.2 < 500);
        let (a, begun) = (costs(), Instant::now());
        std::thread::sleep(Duration::from_secs(pause));
        println!("rain: {:?} {:.2} % of a core", costs(), (costs().2 - a.2) / begun.elapsed().as_millis() as f64 * 100.0);
        {
            let mut s = shared.settings.lock().unwrap();
            let mut n = serde_json::to_value(&s.0).unwrap();
            settings::merge(&mut n, json!({ "weather": { "effect": false } }));
            s.0 = serde_json::from_value(n).unwrap();
        }
        shared.post(CHANGED);
        std::thread::sleep(Duration::from_secs(1));
        let (a, begun) = (costs(), Instant::now());
        std::thread::sleep(Duration::from_secs(pause));
        println!("at rest: {:?} {:.2} % of a core", costs(), (costs().2 - a.2) / begun.elapsed().as_millis() as f64 * 100.0);
        let on = std::env::var("GB_MONITOR").unwrap_or_default();
        let k = over::scale(screens().iter().find(|s| s.name == on || on.is_empty() && s.primary).unwrap()) as f32 * shared.settings.lock().unwrap().0.scale as f32 / 100.0;
        let mouse = |message: u32, x: f32, y: f32| unsafe {
            // From a place on the open shape to one in the window.
            let (_, _, wide, _) = place();
            let x = (x - OPEN.0 / 2.0) * k + wide as f32 / 2.0;
            PostMessageW(w, message, 0, ((y * k) as i32 as LPARAM) << 16 | (x as i32 & 0xffff) as LPARAM);
        };
        let press = |x: f32, y: f32| {
            for _ in 0..4 {
                mouse(WM_MOUSEMOVE, x, y);
                std::thread::sleep(Duration::from_millis(60));
            }
            mouse(WM_LBUTTONDOWN, x, y);
            mouse(WM_LBUTTONUP, x, y);
            let mut way = Vec::new();
            for _ in 0..12 {
                mouse(WM_MOUSEMOVE, x, y);
                std::thread::sleep(Duration::from_millis(60));
                way.push(place().2);
            }
            println!("{way:?}");
        };
        let a = costs();
        press(OPEN.0 / 2.0, 15.0);
        let open = place();
        println!("open {open:?} {:?} worked {:.0} ms", costs(), costs().2 - a.2);
        assert_eq!(open.2, ((OPEN.0 + 2.0 * shape::SIDE) * k).ceil() as i32);
        // The tasks, by the key of the settings, and something is written there.
        shared.news(News::Key("tasks".into()));
        press(LEFT + 196.0, TOP + 16.0);
        let field = find("FlixDeskField");
        assert!(!field.is_null());
        unsafe {
            let edit = GetWindow(field, GW_CHILD);
            SendMessageW(edit, WM_SETTEXT, 0, wide("شيء جديد").as_ptr() as LPARAM);
            PostMessageW(edit, WM_KEYDOWN, VK_RETURN as WPARAM, 0);
        }
        std::thread::sleep(Duration::from_millis(300));
        let tasks = shared.kept()["notch"]["tasks"].to_string();
        println!("{tasks}");
        assert!(tasks.contains("شيء جديد"));
        press(OPEN.0 / 2.0, 15.0);
        assert!(find("FlixDeskField").is_null());
        // Nobody is there: it closes.
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(100));
            unsafe { PostMessageW(w, WM_MOUSELEAVE, 0, 0) };
        }
        println!("closed {:?} {:?}", place(), costs());
        assert!(place().2 < 500 || shared.pc.state()["media"]["playing"] == true);
        shared.settings.lock().unwrap().0.on = false;
        shared.post(CHANGED);
        std::thread::sleep(Duration::from_secs(1));
        assert!(find("FlixDeskNotchi").is_null());
        println!("off {:?}", costs());
    }
}
