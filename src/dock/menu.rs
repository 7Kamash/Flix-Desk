//! The dock's own menu: dark glass with round corners, and a sign before each
//! line.
use super::icons::Sheet;
use super::window::{turn, Canvas};
use crate::battery::pointer;
use crate::paint::{Brush, Path};
use crate::process::wide;
use crate::text::{Style, Writer};
use std::cell::RefCell;
use std::rc::Rc;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const PAD: f32 = 6.0;
const ROW: f32 = 34.0;
const GAP: f32 = 11.0;
const HEAD: f32 = 46.0;
const ACCENT: u32 = 0xFFFF_8A1F;
const RED: u32 = 0xFFFF_6B5E;

pub struct Line {
    pub id: usize,
    /// A letter of Windows' own icon font.
    pub sign: char,
    pub text: String,
    pub tick: bool,
    /// It takes something away.
    pub red: bool,
}

impl Line {
    pub fn new(id: usize, sign: char, text: String) -> Self {
        Self { id, sign, text, tick: false, red: false }
    }

    pub fn red(id: usize, sign: char, text: String) -> Self {
        Self { red: true, ..Self::new(id, sign, text) }
    }

    pub fn gap() -> Self {
        Self::new(0, ' ', String::new())
    }

    fn height(&self) -> f32 {
        if self.id == 0 { GAP } else { ROW }
    }
}

/// Where it opens: around this middle, over `top` or under `bottom`.
pub struct Place {
    pub x: f32,
    pub top: f32,
    pub bottom: f32,
    pub below: bool,
    /// On a dock that stands: the menu goes beside the icon, whose left and
    /// right ends these are, on its left or its right.
    pub beside: Option<(f32, f32, bool)>,
    pub k: f32,
}

struct Menu {
    lines: Vec<Line>,
    head: Option<(Option<Rc<Sheet>>, String)>,
    arabic: bool,
    k: f32,
    canvas: Canvas,
    writer: Rc<Writer>,
    hot: Option<usize>,
    open: bool,
    choice: usize,
}

thread_local! {
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
    static WRITER: Option<Rc<Writer>> = Writer::new().map(Rc::new);
}

fn with<T>(f: impl FnOnce(&mut Menu) -> T) -> Option<T> {
    MENU.with(|menu| menu.try_borrow_mut().ok()?.as_mut().map(f))
}

const TEXT: &str = "Segoe UI Variable Text";
const SIGNS: &str = "Segoe Fluent Icons";

impl Menu {
    /// The line at this height, in the window.
    fn at(&self, y: f32) -> Option<usize> {
        let mut top = self.first();
        for (n, line) in self.lines.iter().enumerate() {
            let bottom = top + line.height() * self.k;
            if y >= top && y < bottom {
                return (line.id != 0).then_some(n);
            }
            top = bottom;
        }
        None
    }

    fn first(&self) -> f32 {
        (PAD + if self.head.is_some() { HEAD + GAP } else { 0.0 }) * self.k
    }

    /// The next line up or down, around the ends.
    fn go(&mut self, down: bool) {
        let count = self.lines.len();
        let mut n = self.hot.unwrap_or(if down { count - 1 } else { 0 });
        for _ in 0..count {
            n = (n + if down { 1 } else { count - 1 }) % count;
            if self.lines[n].id != 0 {
                self.hot = Some(n);
                return;
            }
        }
    }

    fn draw(&self) {
        let (k, g, width) = (self.k, self.canvas.g.0, self.canvas.width as f32);
        // From the side where the reading starts.
        let side = |x: f32, w: f32| if self.arabic { width - (x + w) * k } else { x * k };
        let inner = width / k;
        let split = |y: f32| self.canvas.g.rect(0x1FFF_FFFF, 12.0 * k, y.round(), width - 24.0 * k, k.round().max(1.0));
        let head = (PAD + HEAD / 2.0) * k;
        unsafe { GdipGraphicsClear(g, 0) };
        if let Some((sheet, _)) = &self.head {
            if let Some(sheet) = sheet {
                self.canvas.put(sheet, side(12.0, 28.0) + 14.0 * k, head);
            }
            split((PAD + HEAD + GAP / 2.0) * k);
        }
        let mut y = self.first();
        for (n, line) in self.lines.iter().enumerate() {
            let height = line.height() * k;
            if line.id == 0 {
                split(y + height / 2.0);
            } else if self.hot == Some(n) {
                let path = Path::round_rect(PAD * k, y + k, width - 2.0 * PAD * k, height - 2.0 * k, 6.0 * k);
                let brush = Brush::new(if line.red { 0x38FF_5A4A } else { 0x24FF_FFFF });
                unsafe { GdipFillPath(g, brush.0.cast(), path.0) };
            }
            y += height;
        }
        unsafe { GdipFlush(g, FlushIntentionSync) };
        // The words go over it.
        self.writer.on(self.canvas.dc, self.canvas.width, self.canvas.height, |w| {
            if let Some((_, name)) = &self.head {
                w.line(name, Style(TEXT, 14.5 * k, true), 0xFFFF_FFFF, (side(50.0, inner - 62.0), head - 14.0 * k, (inner - 62.0) * k, 28.0 * k), self.arabic);
            }
            let mut y = self.first();
            for (n, line) in self.lines.iter().enumerate() {
                let height = line.height() * k;
                if line.id != 0 {
                    let hot = self.hot == Some(n);
                    let strong = if line.red { RED } else { ACCENT };
                    let mark = |c: char, color: u32, x: f32| w.line(&c.to_string(), Style(SIGNS, 16.0 * k, false), color, (side(x, 28.0), y, 28.0 * k, height), self.arabic);
                    mark(line.sign, if line.tick || hot { strong } else { 0xC8FF_FFFF }, 14.0);
                    let end = if line.tick { 44.0 } else { 14.0 };
                    let color = if hot && line.red { RED } else { 0xF2FF_FFFF };
                    w.line(&line.text, Style(TEXT, 14.0 * k, false), color, (side(44.0, inner - 44.0 - end), y, (inner - 44.0 - end) * k, height), self.arabic);
                    if line.tick {
                        mark('\u{E73E}', ACCENT, inner - 40.0);
                    }
                }
                y += height;
            }
        });
    }

    fn close(&mut self, choice: usize) {
        if self.open {
            (self.open, self.choice) = (false, choice);
        }
    }
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let y = || (l >> 16) as i16 as f32;
    let again = |new: Option<bool>| {
        if new == Some(true) {
            InvalidateRect(window, std::ptr::null(), 0);
        }
    };
    match message {
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(window, &mut paint);
            with(|m| {
                m.draw();
                BitBlt(dc, 0, 0, m.canvas.width, m.canvas.height, m.canvas.dc, 0, 0, SRCCOPY);
            });
            EndPaint(window, &paint);
        }
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            TrackMouseEvent(&mut track);
            again(with(|m| {
                let hot = m.at(y());
                std::mem::replace(&mut m.hot, hot) != hot
            }));
        }
        super::window::WM_MOUSELEAVE => again(with(|m| m.hot.take().is_some())),
        WM_LBUTTONUP | WM_RBUTTONUP => drop(with(|m| {
            if let Some(n) = m.at(y()) {
                m.close(m.lines[n].id);
            }
        })),
        WM_KEYDOWN => again(with(|m| {
            match w as u16 {
                VK_DOWN | VK_TAB => m.go(true),
                VK_UP => m.go(false),
                VK_RETURN | VK_SPACE => {
                    if let Some(n) = m.hot {
                        m.close(m.lines[n].id);
                    }
                }
                VK_ESCAPE => m.close(0),
                _ => return false,
            }
            true
        })),
        WM_ACTIVATE if w & 0xFFFF == WA_INACTIVE as usize => drop(with(|m| m.close(0))),
        // A click elsewhere, if the menu couldn't come to the front.
        WM_TIMER => {
            let p = pointer();
            let down = GetAsyncKeyState(VK_LBUTTON as i32) < 0 || GetAsyncKeyState(VK_RBUTTON as i32) < 0;
            if down && GetWindowThreadProcessId(WindowFromPoint(p), std::ptr::null_mut()) != GetCurrentThreadId() {
                with(|m| m.close(0));
            }
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

/// What is behind the window shows through it, soft and in this color.
fn glass(window: HWND, color: u32) {
    #[repr(C)]
    struct Accent {
        state: i32,
        flags: i32,
        color: u32,
        animation: i32,
    }
    #[repr(C)]
    struct Attribute {
        attribute: i32,
        data: *mut Accent,
        size: usize,
    }
    unsafe {
        let user = GetModuleHandleW(wide("user32.dll").as_ptr());
        if let Some(set) = GetProcAddress(user, c"SetWindowCompositionAttribute".as_ptr().cast()) {
            let set: unsafe extern "system" fn(HWND, *mut Attribute) -> i32 = std::mem::transmute(set);
            // ACCENT_ENABLE_ACRYLICBLURBEHIND; its red and blue are swapped.
            let color = color & 0xFF00_FF00 | (color & 0xFF) << 16 | color >> 16 & 0xFF;
            let mut accent = Accent { state: 4, flags: 0, color, animation: 0 };
            set(window, &mut Attribute { attribute: 19, data: &mut accent, size: size_of::<Accent>() });
        }
    }
}

/// Shows the menu and waits. Returns the number of the choice, or 0.
pub fn choose(lines: Vec<Line>, head: Option<(Option<Rc<Sheet>>, String)>, arabic: bool, place: Place) -> usize {
    let Some(writer) = WRITER.with(Clone::clone) else { return 0 };
    let k = place.k;
    let area = unsafe {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
        let spot = RECT { left: place.x as i32, top: place.top as i32, right: place.x as i32 + 1, bottom: place.bottom as i32 };
        GetMonitorInfoW(MonitorFromRect(&spot, MONITOR_DEFAULTTONEAREST), &mut info);
        info.rcWork
    };
    let width = {
        let lines = lines.iter().filter(|l| l.id != 0).map(|l| writer.width(&l.text, Style(TEXT, 14.0 * k, false)) / k + if l.tick { 92.0 } else { 64.0 });
        let head = head.iter().map(|h| writer.width(&h.1, Style(TEXT, 14.5 * k, true)) / k + 66.0);
        lines.chain(head).fold(216.0, f32::max).min(380.0)
    };
    let height = lines.iter().map(Line::height).sum::<f32>() + 2.0 * PAD + if head.is_some() { HEAD + GAP } else { 0.0 };
    let (width, height) = ((width * k).round() as i32, (height * k).round() as i32);
    let x = (place.x as i32 - width / 2).clamp(area.left + 4, (area.right - width - 4).max(area.left + 4));
    let y = if place.below { place.bottom as i32 } else { place.top as i32 - height }.clamp(area.top + 4, (area.bottom - height - 4).max(area.top + 4));
    let (x, y) = match place.beside {
        None => (x, y),
        Some((left, right, after)) => {
            let middle = ((place.top + place.bottom) / 2.0) as i32 - height / 2;
            let x = if after { right as i32 } else { left as i32 - width };
            (x.clamp(area.left + 4, (area.right - width - 4).max(area.left + 4)), middle.clamp(area.top + 4, (area.bottom - height - 4).max(area.top + 4)))
        }
    };
    MENU.set(Some(Menu { lines, head, arabic, k, canvas: Canvas::new(width, height), writer, hot: None, open: true, choice: 0 }));
    unsafe {
        let (name, module) = (wide("GlassBarMenu"), GetModuleHandleW(std::ptr::null()));
        let class = WNDCLASSW { lpfnWndProc: Some(procedure), hInstance: module, hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW), lpszClassName: name.as_ptr(), ..std::mem::zeroed() };
        RegisterClassW(&class);
        let window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, name.as_ptr(), wide("Flix Desk menu").as_ptr(), WS_POPUP, x, y, width, height, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null());
        // Windows draws the glass, the round corners, the edge and the shadow.
        let set = |what: i32, value: i32| DwmSetWindowAttribute(window, what as u32, (&raw const value).cast(), 4);
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
        set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
        set(DWMWA_BORDER_COLOR, 0x0048_4244);
        glass(window, 0xA617_151A);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        SetTimer(window, 1, 50, None);
        let mut message: MSG = std::mem::zeroed();
        // A press outside only closes it.
        let mut catch = |m: &MSG| {
            let out = matches!(m.message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) && m.hwnd != window;
            if out {
                with(|m| m.close(0));
            }
            out
        };
        while with(|m| m.open) == Some(true) {
            if !turn(&mut message, &mut catch) {
                PostQuitMessage(0);
                break;
            }
        }
        let choice = MENU.take().map_or(0, |m| m.choice);
        DestroyWindow(window);
        choice
    }
}
