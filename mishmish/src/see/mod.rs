//! Looks up where the screens and the windows are. Only what any program may
//! ask: no window is touched, nothing goes into another program, and Windows
//! tells of changes by messages (`WINEVENT_OUTOFCONTEXT`).
//!
//! All of it belongs to the thread that calls `Sight::new`, which needs a
//! message loop and per-monitor DPI awareness.
pub mod bin;

use crate::world::{rect, Pane, Rect, Screen, World};
use std::cell::RefCell;
use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;

/// What came with the message, in its `wParam`.
pub const CHANGED: usize = 0;
/// Only the window it sits on has moved.
pub const MOVED: usize = 1;

struct Ears {
    wake: HWND,
    message: u32,
    watched: isize,
    panes: Vec<isize>,
    /// Told, but not looked yet: a hundred changes are one message.
    told: [bool; 2],
}

thread_local! {
    static EARS: RefCell<Option<Ears>> = const { RefCell::new(None) };
}

fn tell(ears: &mut Ears, what: usize) {
    if !std::mem::replace(&mut ears.told[what], true) {
        unsafe {
            if PostMessageW(Some(ears.wake), ears.message, WPARAM(what), LPARAM(0)).is_err() {
                ears.told[what] = false;
            }
        }
    }
}

unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, window: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW.0 || child != 0 || window.is_invalid() {
        return;
    }
    EARS.with_borrow_mut(|ears| {
        let Some(ears) = ears else { return };
        let id = window.0 as isize;
        match event {
            EVENT_OBJECT_LOCATIONCHANGE => {
                if id == ears.watched {
                    tell(ears, MOVED);
                }
            }
            // Menus, tips and buttons come and go all the time.
            EVENT_OBJECT_SHOW | EVENT_OBJECT_UNCLOAKED => {
                if !ears.told[CHANGED] && !ears.panes.contains(&id) && pane(window).is_some() {
                    tell(ears, CHANGED);
                }
            }
            EVENT_OBJECT_HIDE | EVENT_OBJECT_DESTROY | EVENT_OBJECT_CLOAKED => {
                if ears.panes.contains(&id) || id == ears.watched {
                    tell(ears, CHANGED);
                }
            }
            _ => tell(ears, CHANGED),
        }
    });
}

fn hook(first: u32, last: u32, process: u32, thread: u32) -> HWINEVENTHOOK {
    unsafe { SetWinEventHook(first, last, None, Some(heard), process, thread, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) }
}

#[derive(Default)]
struct Hooks(Vec<HWINEVENTHOOK>);

impl Hooks {
    fn clear(&mut self) {
        for hook in self.0.drain(..).filter(|h| !h.is_invalid()) {
            let _ = unsafe { UnhookWinEvent(hook) };
        }
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        self.clear();
    }
}

/// One for a thread.
pub struct Sight {
    always: Hooks,
    near: Hooks,
    resting: bool,
    /// Places of the program it lives in, which says itself where they are.
    shelves: Vec<Pane>,
    /// The hooks are the thread's own.
    _here: std::marker::PhantomData<*const ()>,
}

impl Sight {
    /// Posts `message` to `wake` when something changed; its `wParam` is
    /// `CHANGED` or `MOVED`. The next one comes after `look` or `rect`.
    ///
    /// Screens that come and go are told to every window anyway, by
    /// `WM_DISPLAYCHANGE` and `WM_SETTINGCHANGE`: look then too.
    pub fn new(wake: HWND, message: u32) -> Sight {
        EARS.set(Some(Ears { wake, message, watched: 0, panes: Vec::new(), told: [false; 2] }));
        let mut sight = Sight { always: Hooks::default(), near: Hooks::default(), resting: true, shelves: Vec::new(), _here: std::marker::PhantomData };
        sight.rest(false);
        sight
    }

    /// Everything as it is now.
    pub fn look(&mut self) -> World {
        let mut world = World { screens: screens(), panes: panes(), bins: Default::default() };
        // They are in front of all windows.
        world.panes.splice(0..0, self.shelves.iter().copied());
        EARS.with_borrow_mut(|ears| {
            if let Some(ears) = ears {
                ears.panes = world.panes.iter().map(|p| p.id).collect();
                ears.told[CHANGED] = false;
            }
        });
        world
    }

    /// Other shelves than before. True if only their places are new, so that
    /// nobody has to look at everything again.
    pub fn put(&mut self, shelves: Vec<Pane>) -> bool {
        let same = shelves.iter().map(|p| p.id).eq(self.shelves.iter().map(|p| p.id));
        self.shelves = shelves;
        same
    }

    /// The window it sits on: every move of it is told.
    pub fn watch(&mut self, id: Option<isize>) {
        let id = id.unwrap_or(0);
        let same = EARS.with_borrow_mut(|ears| ears.as_mut().is_none_or(|e| std::mem::replace(&mut e.watched, id) == id));
        if same && !self.near.0.is_empty() == (id != 0) {
            return;
        }
        self.near.clear();
        EARS.with_borrow_mut(|ears| ears.iter_mut().for_each(|e| e.told[MOVED] = false));
        if id == 0 || self.resting || self.shelves.iter().any(|p| p.id == id) {
            return;
        }
        // Only that program is listened to: elsewhere things move all the time.
        let mut process = 0;
        let thread = unsafe { GetWindowThreadProcessId(HWND(id as _), Some(&mut process)) };
        if thread != 0 {
            self.near.0.push(hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, process, thread));
        }
    }

    /// Where that window is; None if it is closed, minimized or not to be seen.
    pub fn rect(&self, id: isize) -> Option<Rect> {
        EARS.with_borrow_mut(|ears| ears.iter_mut().for_each(|e| e.told[MOVED] = false));
        self.shelves.iter().find(|p| p.id == id).map(|p| p.at).or_else(|| pane(HWND(id as _)))
    }

    /// Listens to nothing at all, as during a game, or does so again: look then.
    pub fn rest(&mut self, yes: bool) {
        if yes == self.resting {
            return;
        }
        self.resting = yes;
        self.always.clear();
        self.near.clear();
        if yes {
            return;
        }
        for (first, last) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
            (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ] {
            self.always.0.push(hook(first, last, 0, 0));
        }
        let watched = EARS.with_borrow_mut(|ears| ears.as_mut().map_or(0, |e| {
            e.told = [false; 2];
            std::mem::take(&mut e.watched)
        }));
        self.watch((watched != 0).then_some(watched));
    }
}

impl Drop for Sight {
    fn drop(&mut self) {
        self.always.clear();
        self.near.clear();
        EARS.set(None);
    }
}

fn numbers(r: &RECT) -> Rect {
    rect(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32)
}

fn class(window: HWND) -> String {
    let mut name = [0u16; 128];
    let long = unsafe { GetClassNameW(window, &mut name) };
    String::from_utf16_lossy(&name[..long.max(0) as usize])
}

/// Parts of Windows itself that lie over or under everything.
const NOT_WINDOWS: [&str; 8] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Windows.UI.Core.CoreWindow",
    "XamlExplorerHostIslandWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "ForegroundStaging",
];

fn seen(window: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        cloaked == 0 && IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool()
    }
}

/// Where a window is, if it is one that a person would call a window.
fn pane(window: HWND) -> Option<Rect> {
    unsafe {
        if !seen(window) || GetAncestor(window, GA_ROOT) != window {
            return None;
        }
        let style = WINDOW_EX_STYLE(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32);
        let aside = style.contains(WS_EX_TOOLWINDOW) || style.contains(WS_EX_NOACTIVATE);
        if style.contains(WS_EX_TRANSPARENT) || aside && !style.contains(WS_EX_APPWINDOW) || GetWindowTextLengthW(window) == 0 {
            return None;
        }
        if style.contains(WS_EX_LAYERED) {
            let (mut alpha, mut flags) = (255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
            let known = GetLayeredWindowAttributes(window, None, Some(&mut alpha), Some(&mut flags)).is_ok();
            if known && flags.contains(LWA_ALPHA) && alpha < 40 {
                return None;
            }
        }
        // Without the invisible border around it.
        let mut at = RECT::default();
        if DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut at).cast(), size_of::<RECT>() as u32).is_err() {
            GetWindowRect(window, &mut at).ok()?;
        }
        if at.right - at.left < 120 || at.bottom - at.top < 60 || NOT_WINDOWS.contains(&class(window).as_str()) {
            return None;
        }
        Some(numbers(&at))
    }
}

/// From the front to the back.
fn panes() -> Vec<Pane> {
    unsafe extern "system" fn add(window: HWND, all: LPARAM) -> BOOL {
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        if process != GetCurrentProcessId() {
            if let Some(at) = pane(window) {
                (*(all.0 as *mut Vec<Pane>)).push(Pane { id: window.0 as isize, at });
            }
        }
        true.into()
    }
    let mut all: Vec<Pane> = Vec::new();
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut all as isize)) };
    all
}

/// The bars of Windows that are on the screen, and not hidden below it.
fn bars() -> Vec<Rect> {
    let mut all = Vec::new();
    for name in [windows::core::w!("Shell_TrayWnd"), windows::core::w!("Shell_SecondaryTrayWnd")] {
        let mut last = None;
        while let Ok(bar) = unsafe { FindWindowExW(None, last, name, None) } {
            let mut at = RECT::default();
            if seen(bar) && unsafe { GetWindowRect(bar, &mut at) }.is_ok() {
                all.push(numbers(&at));
            }
            last = Some(bar);
        }
    }
    all
}

/// The upper edge of the bar at the lower end of this screen, if it has one.
fn floor(all: &Rect, bars: &[Rect]) -> f32 {
    bars.iter()
        .filter(|b| b.left < all.right && b.right > all.left && b.wide() > b.high() && b.bottom >= all.bottom - 2.0 && b.top < all.bottom - 8.0 && b.top > all.top + all.high() / 2.0)
        .map(|b| b.top)
        .next()
        .unwrap_or(all.bottom)
}

pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, all: LPARAM) -> BOOL {
        (*(all.0 as *mut Vec<HMONITOR>)).push(monitor);
        true.into()
    }
    let (mut monitors, bars): (Vec<HMONITOR>, _) = (Vec::new(), bars());
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut monitors as isize)) };
    let one = |monitor: HMONITOR| {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast::<MONITORINFO>()) }.as_bool() {
            return None;
        }
        let (mut dpi, mut same) = (96, 96);
        let _ = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same) };
        let all = numbers(&info.monitorInfo.rcMonitor);
        let long = info.szDevice.iter().position(|c| *c == 0).unwrap_or(info.szDevice.len());
        Some(Screen { name: String::from_utf16_lossy(&info.szDevice[..long]), floor: floor(&all, &bars), all, scale: dpi as f32 / 96.0, main: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0 })
    };
    monitors.into_iter().filter_map(one).collect()
}

#[cfg(test)]
mod tests;
