//! The windows of the batteries: one on each taskbar that should have it.
use super::{draw, Device, Event, Kind, Shared};
use crate::paint;
use crate::process::wide;
use crate::settings::Battery;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The settings changed.
pub const CHANGED: u32 = WM_APP + 1;
/// The devices were read.
pub const DEVICES: u32 = WM_APP + 2;
/// Another part of Flix Desk has something to tell the person.
const NOTES: u32 = WM_APP + 3;
const PLACE_TIMER: usize = 1;
const NOTE_TIMER: usize = 2;

static HOST: AtomicIsize = AtomicIsize::new(0);
static WAITING: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Shows a Windows notification.
pub fn notify(title: &str, text: &str) {
    WAITING.lock().unwrap().push((title.into(), text.into()));
    unsafe { PostMessageW(HOST.load(Ordering::Acquire) as HWND, NOTES, 0, 0) };
}

struct Taskbar {
    window: HWND,
    rect: RECT,
    /// Where the clock and the icons begin.
    tray: i32,
    dpi: f32,
    screen: Screen,
}

#[derive(serde::Serialize, Clone)]
pub struct Screen {
    /// From its corner to the corner of what the taskbar leaves free.
    pub offset: [i32; 2],
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
    #[serde(skip)]
    pub rect: RECT,
    #[serde(skip)]
    pub work: RECT,
}

impl PartialEq for Screen {
    fn eq(&self, other: &Self) -> bool {
        let sides = |s: &Self| [s.rect, s.work].map(|r| [r.left, r.top, r.right, r.bottom]);
        self.name == other.name && sides(self) == sides(other)
    }
}

struct Row {
    window: HWND,
    /// The screen of its taskbar.
    screen: String,
    drawn: String,
    at: (i32, i32),
}

struct Ui {
    shared: Arc<Shared>,
    on_event: Box<dyn Fn(Event)>,
    host: HWND,
    rows: HashMap<isize, Row>,
    /// The row that is dragged, by its screen, and where the pointer and the
    /// row were when that began.
    drag: Option<(String, i32, i32)>,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
}

/// Runs `f` unless the thread is in the middle of another message.
fn with<T>(f: impl FnOnce(&mut Ui) -> T) -> Option<T> {
    UI.with(|ui| ui.try_borrow_mut().ok()?.as_mut().map(f))
}

pub fn class_of(window: HWND) -> String {
    let mut name = [0u16; 64];
    let n = unsafe { GetClassNameW(window, name.as_mut_ptr(), name.len() as i32) };
    String::from_utf16_lossy(&name[..n as usize])
}

pub fn rect_of(window: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    (unsafe { GetWindowRect(window, &mut r) } != 0).then_some(r)
}

pub fn screen_of(monitor: HMONITOR) -> Option<Screen> {
    unsafe {
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(monitor, (&raw mut info).cast()) == 0 {
            return None;
        }
        let (r, work) = (info.monitorInfo.rcMonitor, info.monitorInfo.rcWork);
        let end = info.szDevice.iter().position(|c| *c == 0).unwrap_or(info.szDevice.len());
        Some(Screen {
            name: String::from_utf16_lossy(&info.szDevice[..end]),
            width: r.right - r.left,
            height: r.bottom - r.top,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            offset: [work.left - r.left, work.top - r.top],
            rect: r,
            work,
        })
    }
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> i32 {
    (*(list as *mut Vec<HWND>)).push(window);
    1
}

pub fn children(of: HWND) -> Vec<HWND> {
    let mut list: Vec<HWND> = Vec::new();
    unsafe {
        if of.is_null() {
            EnumWindows(Some(collect), &raw mut list as LPARAM);
        } else {
            EnumChildWindows(of, Some(collect), &raw mut list as LPARAM);
        }
    }
    list
}

/// Every connected screen, for the settings page.
pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> i32 {
        (*(list as *mut Vec<Screen>)).extend(screen_of(monitor));
        1
    }
    let mut list: Vec<Screen> = Vec::new();
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(add), &raw mut list as LPARAM) };
    list.sort_by_key(|s| !s.primary);
    list
}

fn taskbars() -> Vec<Taskbar> {
    let main = unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) };
    let class = wide("Shell_SecondaryTrayWnd");
    let next = |after: HWND| Some(unsafe { FindWindowExW(std::ptr::null_mut(), after, class.as_ptr(), std::ptr::null()) }).filter(|w| !w.is_null());
    let others = std::iter::successors(next(std::ptr::null_mut()), |w| next(*w)).filter(|w| unsafe { IsWindowVisible(*w) } != 0);
    let mut out = Vec::new();
    for window in std::iter::once(main).filter(|w| !w.is_null()).chain(others) {
        let Some(rect) = rect_of(window) else { continue };
        let Some(screen) = screen_of(unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) }) else { continue };
        let dpi = (unsafe { GetDpiForWindow(window) } as f32 / 96.0).max(1.0);
        let tray = if window == main {
            let notify = unsafe { FindWindowExW(window, std::ptr::null_mut(), wide("TrayNotifyWnd").as_ptr(), std::ptr::null()) };
            rect_of(notify).map_or(rect.right, |r| r.left)
        } else {
            children(window)
                .into_iter()
                .filter(|w| ["ClockButton", "TrayClockWClass", "TrayNotifyWnd"].contains(&class_of(*w).as_str()))
                .filter_map(|w| rect_of(w).map(|r| r.left).filter(|left| *left > rect.left))
                .min()
                .unwrap_or(rect.right - (130.0 * dpi) as i32)
        };
        out.push(Taskbar { window, rect, tray, dpi, screen });
    }
    out
}

/// The screen that a game, a video or the like fills right now.
pub fn covered() -> Option<String> {
    let front = unsafe { GetForegroundWindow() };
    if front.is_null() || ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&class_of(front).as_str()) {
        return None;
    }
    let r = rect_of(front)?;
    let screen = screen_of(unsafe { MonitorFromWindow(front, MONITOR_DEFAULTTONEAREST) })?;
    let s = screen.rect;
    (r.left <= s.left && r.top <= s.top && r.right >= s.right && r.bottom >= s.bottom).then_some(screen.name)
}

fn wanted(d: &Device, b: &Battery) -> bool {
    d.known() && match d.kind { Kind::Laptop => b.show_laptop, Kind::Mouse => b.show_mouse, Kind::Keyboard => b.show_keyboard, Kind::Headset => b.show_headset, Kind::Controller => b.show_controller, Kind::Other => b.show_other }
}

impl Ui {
    /// How far from its place the row of this screen is.
    fn offset(&self, screen: &str) -> i32 {
        self.shared.state.lock().unwrap().settings.battery.seat(screen).offset_x
    }

    /// Puts each row where it belongs, and draws it again if it looks different.
    fn place(&mut self) {
        let (b, devices) = {
            let s = self.shared.state.lock().unwrap();
            let b = s.settings.battery.clone();
            let on = b.on && !s.rival;
            let devices: Vec<Device> = s.devices.iter().filter(|d| on && wanted(d, &b)).cloned().collect();
            (b, devices)
        };
        let mut bars = if devices.is_empty() { Vec::new() } else { taskbars() };
        bars.retain(|t| match b.monitors.as_str() {
            "all" => true,
            "selected" => b.selected.contains(&t.screen.name),
            _ => t.screen.primary,
        });
        self.rows.retain(|bar, row| {
            let keep = bars.iter().any(|t| t.window as isize == *bar);
            if !keep {
                unsafe { DestroyWindow(row.window) };
            }
            keep
        });
        let covered = covered();
        let list = devices.iter().map(|d| format!("{:?}{:?}{}", d.kind, d.percent, d.charging)).collect::<String>();
        let look = serde_json::to_string(&b).unwrap_or_default();
        for t in bars {
            let key = t.window as isize;
            if covered.as_ref() == Some(&t.screen.name) {
                if let Some(row) = self.rows.get(&key) {
                    unsafe { ShowWindow(row.window, SW_HIDE) };
                }
                continue;
            }
            let row = self.rows.entry(key).or_insert_with(|| Row { window: create(true), screen: String::new(), drawn: String::new(), at: (0, 0) });
            row.screen.clone_from(&t.screen.name);
            let height = t.rect.bottom - t.rect.top;
            let same = format!("{list}|{look}|{}|{height}|{:?}", t.dpi, (t.rect.left, t.rect.top, t.rect.right, t.tray));
            if row.drawn != same {
                let (bitmap, width) = draw::row(&devices, &b, t.dpi, height);
                let seat = b.seat(&t.screen.name);
                let x = seat.offset_x + match seat.anchor.as_str() {
                    "left" => t.rect.left + (12.0 * t.dpi) as i32,
                    "center" => t.rect.left + (t.rect.right - t.rect.left - width) / 2,
                    _ => t.tray - width - (11.0 * t.dpi).round() as i32,
                };
                row.at = (x, t.rect.top + seat.offset_y);
                show(row.window, bitmap, width, height, row.at);
                row.drawn = same;
            }
            // The taskbar comes to the front now and then.
            unsafe { SetWindowPos(row.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW) };
        }
    }

    /// Tells the person once when a battery gets low.
    fn check_low(&mut self) {
        let mut note = None;
        {
            let mut s = self.shared.state.lock().unwrap();
            let (alerts, level, ar) = (s.settings.battery.alerts, s.settings.battery.alert_level, s.settings.lang == "ar");
            // Windows tells about the computer's own.
            for d in s.devices.iter_mut().filter(|d| d.known() && d.kind != Kind::Laptop) {
                let percent = d.percent.unwrap_or(100) as u32;
                if percent > level + 5 {
                    d.told = false;
                } else if percent <= level && !d.told {
                    d.told = true;
                    if alerts {
                        note = Some(match (d.kind, ar) {
                            (Kind::Mouse, true) => format!("بطارية الماوس منخفضة: {percent}%"),
                            (Kind::Keyboard, true) => format!("بطارية لوحة المفاتيح منخفضة: {percent}%"),
                            (Kind::Headset, true) => format!("بطارية السماعة منخفضة: {percent}%"),
                            (Kind::Controller, true) => format!("بطارية يد اللعب منخفضة: {percent}%"),
                            (Kind::Controller, false) => format!("The controller battery is low: {percent}%"),
                            (Kind::Mouse, false) => format!("The mouse battery is low: {percent}%"),
                            (Kind::Keyboard, false) => format!("The keyboard battery is low: {percent}%"),
                            (Kind::Headset, false) => format!("The headset battery is low: {percent}%"),
                            (_, true) => format!("بطارية {} منخفضة: {percent}%", if d.name.is_empty() { "الجهاز" } else { &d.name }),
                            (_, false) => format!("The battery of {} is low: {percent}%", if d.name.is_empty() { "a device" } else { &d.name }),
                        });
                    }
                }
            }
        }
        if let Some(text) = note {
            self.note(Some(("Flix Desk", &text, NIIF_WARNING)));
        }
    }

    /// A Windows notification. It needs an icon of its own by the clock for
    /// as long as it shows.
    fn note(&self, note: Option<(&str, &str, u32)>) {
        unsafe {
            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = self.host;
            data.uID = 1;
            Shell_NotifyIconW(NIM_DELETE, &data);
            let Some((title, text, kind)) = note else { return };
            let copy = |to: &mut [u16], from: &str| {
                let last = to.len() - 1;
                to[..last].iter_mut().zip(from.encode_utf16()).for_each(|(t, f)| *t = f);
            };
            data.uFlags = NIF_ICON | NIF_INFO | NIF_TIP;
            // The program's own icon.
            data.hIcon = LoadIconW(GetModuleHandleW(std::ptr::null()), 32512 as _);
            data.dwInfoFlags = kind;
            copy(&mut data.szTip, "Flix Desk");
            copy(&mut data.szInfoTitle, title);
            copy(&mut data.szInfo, text);
            Shell_NotifyIconW(NIM_ADD, &data);
            SetTimer(self.host, NOTE_TIMER, 7000, None);
        }
    }
}

fn show(window: HWND, bitmap: HBITMAP, width: i32, height: i32, at: (i32, i32)) {
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(screen);
        let old = SelectObject(memory, bitmap);
        let (to, from, size) = (POINT { x: at.0, y: at.1 }, POINT { x: 0, y: 0 }, SIZE { cx: width, cy: height });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(window, screen, &to, &size, memory, &from, 0, &blend, ULW_ALPHA);
        SelectObject(memory, old);
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
}

fn create(row: bool) -> HWND {
    let style = if row { WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE } else { WS_EX_TOOLWINDOW };
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        CreateWindowExW(style, wide("GlassBarBattery").as_ptr(), wide("Flix Desk").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null())
    }
}

pub fn pointer() -> POINT {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    p
}

fn menu(window: HWND) {
    let Some(ar) = with(|ui| ui.shared.state.lock().unwrap().settings.lang == "ar") else { return };
    let t = |a, e| wide(if ar { a } else { e });
    let choice = unsafe {
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, 1, t("إعدادات البطاريات", "Battery settings").as_ptr());
        AppendMenuW(menu, MF_STRING, 2, t("تحديث الآن", "Refresh now").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, 3, t("إخفاء البطاريات", "Hide the batteries").as_ptr());
        // Without this the menu stays open when the person clicks elsewhere.
        SetForegroundWindow(window);
        let p = pointer();
        let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON | if ar { TPM_LAYOUTRTL } else { 0 };
        let choice = TrackPopupMenu(menu, flags, p.x, p.y, 0, window, std::ptr::null());
        DestroyMenu(menu);
        choice
    };
    with(|ui| match choice {
        1 => (ui.on_event)(Event::Open),
        2 => {
            ui.shared.state.lock().unwrap().ask = [true; 2];
            ui.shared.wake.notify_all();
        }
        3 => (ui.on_event)(Event::Hide),
        _ => {}
    });
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        CHANGED | DEVICES => {
            with(|ui| {
                if message == DEVICES {
                    ui.check_low();
                }
                ui.place();
            });
        }
        NOTES => {
            let waiting = std::mem::take(&mut *WAITING.lock().unwrap());
            with(|ui| waiting.iter().for_each(|(title, text)| ui.note(Some((title, text, NIIF_INFO)))));
        }
        WM_TIMER if w == PLACE_TIMER => {
            with(|ui| {
                super::laptop(&mut ui.shared.state.lock().unwrap().devices, super::laptop_level());
                ui.place();
            });
        }
        WM_TIMER if w == NOTE_TIMER => {
            KillTimer(window, NOTE_TIMER);
            with(|ui| ui.note(None));
        }
        WM_LBUTTONDOWN => {
            SetCapture(window);
            with(|ui| {
                let Some(screen) = ui.rows.values().find(|r| r.window == window).map(|r| r.screen.clone()) else { return };
                let offset = ui.offset(&screen);
                ui.drag = Some((screen, pointer().x, offset));
            });
        }
        WM_MOUSEMOVE => {
            with(|ui| {
                let Some((screen, from, offset)) = ui.drag.clone() else { return };
                let to = (offset + pointer().x - from).clamp(-2500, 2500);
                if ui.offset(&screen) != to {
                    ui.shared.state.lock().unwrap().settings.battery.shift(&screen, to);
                    ui.place();
                }
            });
        }
        WM_LBUTTONUP => {
            with(|ui| {
                if let Some((screen, _, was)) = ui.drag.take() {
                    let now = ui.offset(&screen);
                    if now != was {
                        (ui.on_event)(Event::Moved(screen, now));
                    }
                }
            });
            ReleaseCapture();
        }
        WM_LBUTTONDBLCLK => {
            with(|ui| (ui.on_event)(Event::Open));
        }
        WM_RBUTTONUP => menu(window),
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

pub fn run(shared: Arc<Shared>, on_event: Box<dyn Fn(Event)>) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        paint::start();
        let name = wide("GlassBarBattery");
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(std::ptr::null()),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            lpszClassName: name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        let host = create(false);
        UI.with(|ui| *ui.borrow_mut() = Some(Ui { shared: shared.clone(), on_event, host, rows: HashMap::new(), drag: None }));
        SetTimer(host, PLACE_TIMER, 1500, None);
        shared.window.store(host as isize, Ordering::Release);
        HOST.store(host as isize, Ordering::Release);
        PostMessageW(host, DEVICES, 0, 0);
        let mut message = std::mem::zeroed();
        while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
