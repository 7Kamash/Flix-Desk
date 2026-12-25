//! The dock's windows, one on each screen that has it: they draw the icons,
//! and follow the pointer.
use super::drop::{Effect, Load};
use super::glass::Glass;
use super::icons::{self, Picture, Sheet, BIN, LINE};
use super::menu::{self, Line, Place};
use super::{key, open, Event, Shared};
use crate::battery::{covered, pointer, screens, Screen};
use crate::paint::{self, color, fade, Bitmap, Brush, Font, Graphics, Path};
use crate::process::wide;
use crate::settings::{Dock as Look, DockItem};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Instant;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Ole::OleInitialize;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Something in the shared state is new.
pub const CHANGED: u32 = WM_APP + 1;
const TICK: usize = 1;
/// Is the pointer at the edge?
const PEEK: usize = 2;
/// So long the pointer waits at the edge until a hidden dock comes, and away
/// from it until it hides again.
const COME: u128 = 80;
/// How often the pointer is looked at while it is far from a hidden row's
/// edge. Near it, or while the row comes or goes, it is 30 or 15 ms as before.
const FAR: u32 = 100;
const LEAVE: u128 = 180;
pub const WM_MOUSELEAVE: u32 = 0x02A3;

/// One item on one screen.
struct Slot {
    item: DockItem,
    key: String,
    /// Its middle, from the left of the canvas: where it is drawn, and where
    /// it would be with nothing grown.
    x: f32,
    rest: f32,
    placed: bool,
    /// From 0 to 1: how far it has grown under the pointer, and come in.
    grow: f32,
    appear: f32,
    jump: Option<Instant>,
}

struct Bar {
    window: HWND,
    screen: Screen,
    /// One of the look's pixels in the screen's.
    k: f32,
    canvas: Canvas,
    /// The canvas's corner on the screen.
    at: (i32, i32),
    /// It hangs from the top, or from the left: names and jumps go away from
    /// there.
    top: bool,
    /// It stands at the left or the right edge. Everything is laid out along
    /// the row and across it; only `turn` knows which of them is x.
    tall: bool,
    /// From its edge, in the screen's pixels.
    offset: i32,
    /// How far it is from its seat, across: it follows the hand, and glides
    /// to its edge when it is let go.
    slide: f32,
    slots: Vec<Slot>,
    leaving: Vec<Slot>,
    /// The pointer on the canvas.
    mouse: Option<(f32, f32)>,
    /// Whose name shows, and how clearly.
    named: usize,
    label: f32,
    /// What the row grows around, and how much of that there is.
    focus: f32,
    near: f32,
    /// Where something would land.
    gap: Option<usize>,
    /// The item that opens the files over it.
    onto: Option<usize>,
    /// From 0, away, to 1.
    shown: f32,
    want: bool,
    visible: bool,
    /// A window is in its place, or fills the whole screen.
    hidden: bool,
    full: bool,
    /// The pointer came to the edge, or left the dock, at this time.
    since: Option<Instant>,
    peek: bool,
    /// Over the programs' windows; None until it was put anywhere.
    front: Option<bool>,
    drawn: bool,
    /// Only while the background is blurred.
    glass: Option<Glass>,
}

struct Drag {
    window: HWND,
    from: usize,
    start: POINT,
    /// It moved far enough: this isn't a click.
    on: bool,
    away: bool,
}

struct Ghost {
    window: HWND,
    canvas: Option<Canvas>,
    alpha: f32,
    fading: bool,
    away: bool,
}

struct Ui {
    shared: Arc<Shared>,
    send: Sender<Event>,
    look: Look,
    arabic: bool,
    on: bool,
    bars: Vec<Bar>,
    pictures: HashMap<String, Picture>,
    /// The pictures in the sizes that are drawn.
    sized: HashMap<(String, i32), Rc<Sheet>>,
    drag: Option<Drag>,
    ghost: Ghost,
    /// The whole row can be dragged, and is: where the pointer was when that
    /// began, and how far the row's middle was from it, along and across.
    placing: bool,
    carry: Option<(HWND, POINT, (f32, f32))>,
    carried: bool,
    /// Its settings are open while things are arranged.
    picked: bool,
    accent: u32,
    /// The last thing that was taken off, and where it was.
    undo: Option<(usize, DockItem)>,
    menu: bool,
    last: Instant,
    /// How often PEEK fires now; 0 while it doesn't.
    pace: u32,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
    /// Something still moves.
    static MOVING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` unless the thread is in the middle of another message.
fn with<T>(f: impl FnOnce(&mut Ui) -> T) -> Option<T> {
    UI.with(|ui| ui.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Pixels that go to the screen with their alpha.
pub struct Canvas {
    pub dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pub width: i32,
    pub height: i32,
    pub g: Graphics,
    _image: Bitmap,
}

impl Canvas {
    pub fn new(width: i32, height: i32) -> Self {
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: -height, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            let old = SelectObject(dc, bitmap);
            let mut raw = std::ptr::null_mut();
            // PixelFormat32bppPARGB
            GdipCreateBitmapFromScan0(width, height, width * 4, 0x000E_200B, bits.cast(), &mut raw);
            let image = Bitmap(raw);
            let g = Graphics::on(&image);
            GdipSetSmoothingMode(g.0, SmoothingModeAntiAlias);
            GdipSetTextRenderingHint(g.0, TextRenderingHintAntiAliasGridFit);
            g.smooth();
            Self { dc, bitmap, old, width, height, g, _image: image }
        }
    }

    fn show(&self, window: HWND, at: (i32, i32), alpha: f32) {
        unsafe {
            GdipFlush(self.g.0, FlushIntentionSync);
            let (to, from, size) = (POINT { x: at.0, y: at.1 }, POINT { x: 0, y: 0 }, SIZE { cx: self.width, cy: self.height });
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(window, std::ptr::null_mut(), &to, &size, self.dc, &from, 0, &blend, ULW_ALPHA);
        }
    }

    fn clear(&self) {
        unsafe { GdipGraphicsClear(self.g.0, 0) };
    }

    /// In its own size, on whole pixels: it stays as sharp as it is.
    pub fn put(&self, sheet: &Sheet, x: f32, y: f32) {
        let size = sheet.picture_size();
        let (x, y) = ((x - size as f32 / 2.0).round() as i32, (y - size as f32 / 2.0).round() as i32);
        unsafe { GdipDrawImageRectI(self.g.0, sheet.bitmap.0.cast(), x, y, size, size) };
    }

    fn put_sized(&self, sheet: &Sheet, x: f32, y: f32, size: f32) {
        unsafe { GdipDrawImageRect(self.g.0, sheet.bitmap.0.cast(), x - size / 2.0, y - size / 2.0, size, size) };
    }

    fn width_of(&self, text: &str, font: &Font) -> f32 {
        let mut format = std::ptr::null_mut();
        unsafe { GdipStringFormatGetGenericTypographic(&mut format) };
        self.g.text_width(text, font, format)
    }

    /// A word with a dark line around it, around `x`.
    fn word(&self, text: &str, font: &Font, color: u32, x: f32, y: f32, alpha: f32) {
        let mut format = std::ptr::null_mut();
        unsafe { GdipStringFormatGetGenericTypographic(&mut format) };
        let width = self.g.text_width(text, font, format);
        let x = (x - width / 2.0).clamp(2.0, (self.width as f32 - width - 2.0).max(2.0)).round();
        let text = wide(text);
        let draw = |dx: f32, dy: f32, color: u32| {
            let brush = Brush::new(color);
            let at = RectF { X: x + dx, Y: y.round() + dy, Width: 0.0, Height: 0.0 };
            unsafe { GdipDrawString(self.g.0, text.as_ptr(), -1, font.0, &at, format, brush.0.cast()) };
        };
        for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
            draw(dx, dy, fade(0, (alpha * 90.0) as u32));
        }
        draw(0.0, 0.0, fade(color, (alpha * 255.0) as u32));
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// Moves `value` towards `to`, the faster the farther. True while it moves.
fn ease(value: &mut f32, to: f32, rate: f32, dt: f32, near: f32) -> bool {
    if *value == to {
        return false;
    }
    *value += (to - *value) * (1.0 - (-rate * dt).exp());
    if (to - *value).abs() < near {
        *value = to;
    }
    true
}

/// How far each place has grown and where its middle goes, when all of them
/// make room around `focus`. What is there stays there and everything else
/// flows from it, so nothing jumps when the pointer goes from one icon to the
/// next, and the ends of the row keep still.
fn swell(rest: &[f32], focus: f32, near: f32, pitch: f32, spread: u32, extra: f32) -> (Vec<f32>, Vec<f32>) {
    let reach = spread as f32 + 0.5;
    let growth: Vec<f32> = rest.iter().map(|x| near * (((focus - x).abs() / pitch / reach).min(1.0) * std::f32::consts::FRAC_PI_2).cos().powi(2)).collect();
    let to = |x: f32| {
        let (from, until) = (focus.min(x), focus.max(x));
        let more: f32 = rest.iter().zip(&growth).map(|(m, g)| g * extra * ((m + pitch / 2.0).min(until) - (m - pitch / 2.0).max(from)).max(0.0) / pitch).sum();
        x + more * (x - focus).signum()
    };
    let places = rest.iter().map(|x| to(*x)).collect();
    (growth, places)
}

/// A line between two icons, around this point.
fn divider(g: &Graphics, look: &Look, x: f32, y: f32, k: f32, length: f32, tall: bool) {
    let strength = (look.line_fill.min(100) * 255 / 100) as f32;
    let color = color(&look.line_color).unwrap_or(0xFFFF_FFFF);
    let w = (look.line_width as f32 * k).round().max(1.0);
    let (left, top, h) = ((x - w / 2.0).round(), (y - length / 2.0).round(), length.round().max(1.0));
    // On a dock that stands it lies.
    let turn = |x: f32, y: f32, w: f32, h: f32| if tall { (y, x, h, w) } else { (x, y, w, h) };
    let rect = |color: u32, x: f32, y: f32, w: f32, h: f32| {
        let (x, y, w, h) = turn(x, y, w, h);
        g.rect(color, x, y, w, h);
    };
    let round = |x: f32, y: f32, w: f32, h: f32| {
        let (x, y, w, h) = turn(x, y, w, h);
        let (path, brush) = (Path::round_rect(x, y, w, h, w.min(h) / 2.0), Brush::new(fade(color, strength as u32)));
        unsafe { GdipFillPath(g.0, brush.0.cast(), path.0) };
    };
    match look.line_style.as_str() {
        "line" => round(left, top, w, h),
        // Gone at both ends.
        "fade" => (0..h as i32).for_each(|n| {
            let part = ((n as f32 + 0.5) / h * std::f32::consts::PI).sin();
            rect(fade(color, (strength * part) as u32), left, top + n as f32, w, 1.0);
        }),
        "dots" => {
            let d = w + 2.0 * k;
            [-1.0, 0.0, 1.0].iter().for_each(|n| round(x - d / 2.0, y + n * (length - d) / 2.0 - d / 2.0, d, d));
        }
        "dot" => {
            let d = w + 4.0 * k;
            round(x - d / 2.0, y - d / 2.0, d, d);
        }
        "space" => {}
        // Nexus's own: a light line and a dark one.
        _ => {
            let left = x.round() - w;
            rect(fade(color, strength as u32), left, top, w, h);
            rect(fade(0xFF80_8080, (strength * 0.61) as u32), left + w, top, w, h);
        }
    }
}

/// How high a started icon jumps, from 0 to 1, or nothing when it's over.
fn hop(since: Instant) -> Option<f32> {
    let t = since.elapsed().as_secs_f32() / 0.44;
    let n = t.floor();
    (n < 3.0).then(|| {
        let part = (t - n) * 2.0 - 1.0;
        (1.0 - part * part) * [1.0, 0.65, 0.3][n as usize]
    })
}

impl Bar {
    /// A point along and across the row, on the canvas; and back.
    fn turn(&self, (along, across): (f32, f32)) -> (f32, f32) {
        if self.tall { (across, along) } else { (along, across) }
    }

    /// The pointer is in the third of the screen next to the edge it comes
    /// out of: it may be there in a moment.
    fn close(&self, p: (f32, f32)) -> bool {
        let r = self.screen.rect;
        let (here, from, until) = (self.turn(p), self.turn((r.left as f32, r.top as f32)), self.turn((r.right as f32, r.bottom as f32)));
        let band = (until.1 - from.1) * 0.3;
        if self.top { here.1 < from.1 + band } else { here.1 >= until.1 - band }
    }

    /// The canvas along the row, and across it.
    fn long(&self) -> f32 {
        if self.tall { self.canvas.height as f32 } else { self.canvas.width as f32 }
    }

    fn deep(&self) -> f32 {
        if self.tall { self.canvas.width as f32 } else { self.canvas.height as f32 }
    }

    /// The box behind the icons on the screen: left, top, right and bottom.
    fn area(&self, look: &Look) -> [f32; 4] {
        let (left, half, middle) = (self.left(look, self.slots.len()) - self.pitch(look) * 0.17 - look.pad as f32 * self.k, self.thick(look) / 2.0, self.middle(look));
        let (a, b) = (self.turn((left, middle - half)), self.turn((self.long() - left, middle + half)));
        let (x, y) = (self.at.0 as f32, self.at.1 as f32);
        [x + a.0, y + a.1, x + b.0, y + b.1]
    }

    fn size(&self, look: &Look) -> f32 {
        look.size as f32 * self.k
    }

    fn pitch(&self, look: &Look) -> f32 {
        (look.size + look.gap) as f32 * self.k
    }

    /// The box behind the icons is this high.
    fn thick(&self, look: &Look) -> f32 {
        self.size(look) + self.pitch(look) * 0.45 + 2.0 * look.pad as f32 * self.k
    }

    /// The middle of the icons, across the canvas.
    fn middle(&self, look: &Look) -> f32 {
        let half = self.thick(look) / 2.0;
        if self.top { half + 1.0 } else { self.deep() - half - 1.0 }
    }

    /// Puts the canvas where the row belongs on its screen.
    fn seat(&mut self, look: &Look) {
        let (work, place, side) = (self.screen.work, look.places.get(&self.screen.name), look.side(&self.screen.name));
        self.top = side.map_or(place.is_some_and(|p| p[1] < 0.5), |s| s == "top" || s == "left");
        // All of it stays on the screen.
        let inside = |middle: f32, half: f32, all: f32| if half * 2.0 >= all { all / 2.0 } else { middle.clamp(half, all - half) };
        let (from, until) = (self.turn((work.left as f32, work.top as f32)), self.turn((work.right as f32, work.bottom as f32)));
        let place = place.map_or((0.5, 0.5), |p| self.turn((p[0] as f32, p[1] as f32)));
        let (long, deep) = (until.0 - from.0, until.1 - from.1);
        let half = look.items.len() as f32 * self.pitch(look) / 2.0 + self.pitch(look) * 0.17 + look.pad as f32 * self.k;
        let along = from.0 + inside(place.0 * long, half, long) - self.long() / 2.0;
        let across = match side {
            None => from.1 + inside(place.1 * deep, self.thick(look) / 2.0, deep) - self.middle(look),
            Some(_) if self.top => from.1 + self.offset as f32,
            Some(_) => until.1 - self.offset as f32 - self.deep(),
        };
        let at = self.turn((along, across));
        self.at = (at.0 as i32, at.1 as i32);
    }

    /// The left end of a row with this many places.
    fn left(&self, look: &Look, places: usize) -> f32 {
        (self.long() - places as f32 * self.pitch(look)) / 2.0
    }

    /// The place under the pointer, by where the items rest.
    fn hit(&self, look: &Look) -> Option<usize> {
        let (x, y) = self.mouse?;
        let half = self.thick(look) / 2.0;
        let place = ((x - self.left(look, self.slots.len())) / self.pitch(look)).floor();
        ((y - self.middle(look)).abs() <= half + 2.0 && place >= 0.0 && place < self.slots.len() as f32).then_some(place as usize)
    }

    fn contains(&self, look: &Look, p: POINT, more: f32) -> bool {
        let (x, y) = self.turn(((p.x - self.at.0) as f32, (p.y - self.at.1) as f32));
        let left = self.left(look, self.slots.len()) - more;
        (y - self.middle(look)).abs() <= self.thick(look) / 2.0 + more && x >= left && x <= self.long() - left
    }

    fn mouse_at(&mut self, p: POINT) {
        self.mouse = Some(self.turn(((p.x - self.at.0) as f32, (p.y - self.at.1) as f32)));
    }
}

impl Ui {
    fn say(&self, event: Event) {
        self.shared.pending.fetch_add(1, Ordering::AcqRel);
        let _ = self.send.send(event);
    }

    fn keep(&mut self) {
        self.say(Event::Items(self.look.items.clone()));
    }

    fn sheet(&mut self, key: &str, size: i32) -> Option<Rc<Sheet>> {
        let id = (key.to_owned(), size);
        if let Some(sheet) = self.sized.get(&id) {
            return Some(sheet.clone());
        }
        let sheet = Rc::new(self.pictures.get(key)?.scaled(size.max(1)).sheet());
        self.sized.insert(id, sheet.clone());
        Some(sheet)
    }

    fn bar(&mut self, window: HWND) -> Option<&mut Bar> {
        self.bars.iter_mut().find(|b| b.window == window)
    }

    /// Takes what is new from the other threads.
    fn update(&mut self) {
        let (mut look, arabic, on, pictures, placing, picked, accent) = {
            let mut s = self.shared.state.lock().unwrap();
            (s.look.clone(), s.arabic, s.look.on && s.ready && !s.rival, std::mem::take(&mut s.pictures), s.placing, s.picked, s.accent)
        };
        for (key, picture) in pictures {
            self.sized.retain(|(k, _), _| *k != key);
            self.pictures.insert(key, picture);
        }
        let count = self.look.items.len();
        // What the person just did here is still on its way to the settings.
        // While it is in the hand only the hand says where it is.
        if self.shared.pending.load(Ordering::Acquire) > 0 || self.carry.is_some() {
            look.items = std::mem::take(&mut self.look.items);
            look.places = std::mem::take(&mut self.look.places);
            look.sides = std::mem::take(&mut self.look.sides);
            look.size = self.look.size;
        }
        if (look.size, look.grow) != (self.look.size, self.look.grow) {
            self.sized.clear();
        }
        if (placing, picked, accent) != (self.placing, self.picked, self.accent) {
            if placing != self.placing {
                self.carry = None;
            }
            (self.placing, self.picked, self.accent) = (placing, picked, accent);
            self.bars.iter_mut().for_each(|b| (b.drawn, b.front) = (false, None));
        }
        let shape = |l: &Look| ((l.monitor.clone(), l.edge.clone(), l.places.clone(), l.sides.clone()), (l.offset, l.side_offset), l.size, l.gap, l.grow, l.spread, l.font_size, l.pad);
        let again = shape(&look) != shape(&self.look)
            || on != self.on
            || look.items.len() != count;
        self.look = look;
        self.arabic = arabic;
        self.on = on;
        self.arrange(again);
        self.fill();
        self.wake();
    }

    /// Makes the windows, where they belong.
    fn arrange(&mut self, again: bool) {
        let look = &self.look;
        let mut wanted = if self.on { screens() } else { Vec::new() };
        wanted.retain(|s| match look.monitor.as_str() {
            "all" => true,
            "primary" => s.primary,
            name => s.name == name,
        });
        if self.on && wanted.is_empty() {
            // Its screen isn't connected now.
            wanted = screens().into_iter().filter(|s| s.primary).collect();
        }
        let same = !again && wanted.len() == self.bars.len() && wanted.iter().zip(&self.bars).all(|(s, b)| *s == b.screen);
        if same {
            return;
        }
        let mut old = std::mem::take(&mut self.bars);
        for screen in wanted {
            let before = old.iter().position(|b| b.screen.name == screen.name).map(|i| old.remove(i));
            let monitor = unsafe { MonitorFromPoint(POINT { x: screen.rect.left + 1, y: screen.rect.top + 1 }, MONITOR_DEFAULTTONEAREST) };
            let (mut dpi, mut dpi_y) = (96, 96);
            unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
            // The room the neighbours take when they grow along counts too.
            let along = if look.spread > 0 { look.size as f32 * (look.grow as f32 / 100.0 - 1.0).max(0.0) * (look.spread as f32 + 0.5) } else { 0.0 };
            let full = (look.size + look.gap) as f32 * (look.items.len() + 1) as f32 + along;
            let tall = matches!(look.side(&screen.name), Some("left" | "right"));
            let room = if tall { screen.work.bottom - screen.work.top } else { screen.width };
            // A long row gets smaller, so that all of it fits.
            let k = (dpi as f32 / 96.0).min((room - 24) as f32 / full);
            let (size, pitch) = (look.size as f32 * k, (look.size + look.gap) as f32 * k);
            let grown = size * (look.grow as f32 / 100.0 - 1.0);
            // Long names at the ends, a place more on both sides, and what
            // the neighbours need when they grow along.
            let margin = (100.0 * k).max(pitch * 1.5) + (grown * look.spread as f32) + look.pad as f32 * k;
            let long = (pitch * look.items.len() as f32 + margin * 2.0).ceil() as i32;
            let above = (size + 15.0 * k + look.font_size as f32 * k * 1.5).max(size * look.grow as f32 / 200.0 + size) - size / 2.0;
            // Beside a dock that stands, a name needs its whole length.
            let above = if tall { above.max(260.0 * k) } else { above };
            let deep = (size + pitch * 0.45 + look.pad as f32 * k * 2.0 + above).ceil() as i32 + 2;
            let mut offset = if tall { look.side_offset } else { look.offset } as f32 * dpi as f32 / 96.0;
            if crate::setup::trial() {
                // Next to the real Nexus, to be compared with it.
                offset += 90.0;
            }
            let offset = offset as i32;
            let canvas = if tall { Canvas::new(deep, long) } else { Canvas::new(long, deep) };
            let mut bar = match before {
                Some(mut bar) => {
                    let shift = (long as f32 - bar.long()) / 2.0;
                    bar.slots.iter_mut().chain(&mut bar.leaving).for_each(|s| (s.x, s.rest) = (s.x + shift, s.rest + shift));
                    bar.focus += shift;
                    if bar.tall != tall {
                        // Turned: they don't slide there from the other way's
                        // places, which can be longer than this edge.
                        bar.slots.iter_mut().for_each(|s| s.placed = false);
                    }
                    (bar.canvas, bar.screen, bar.k, bar.tall, bar.offset) = (canvas, screen, k, tall, offset);
                    bar
                }
                None => {
                    let window = create(false);
                    super::drop::register(window);
                    Bar {
                        window,
                        screen,
                        k,
                        canvas,
                        at: (0, 0),
                        top: false,
                        tall,
                        offset,
                        slide: 0.0,
                        slots: Vec::new(),
                        leaving: Vec::new(),
                        mouse: None,
                        named: 0,
                        label: 0.0,
                        focus: 0.0,
                        near: 0.0,
                        gap: None,
                        onto: None,
                        shown: 0.0,
                        want: true,
                        visible: false,
                        hidden: false,
                        full: false,
                        since: None,
                        peek: false, front: None,
                        drawn: false,
                        glass: None,
                    }
                }
            };
            bar.seat(look);
            bar.drawn = false;
            self.bars.push(bar);
        }
        for mut bar in old {
            if let Some(glass) = bar.glass.take() {
                glass.end();
            }
            unsafe { DestroyWindow(bar.window) };
        }
    }

    /// Gives every bar the items of the settings, and keeps what moves.
    fn fill(&mut self) {
        let bin_full = self.shared.state.lock().unwrap().bin_full;
        for bar in &mut self.bars {
            let mut old = std::mem::take(&mut bar.slots);
            let first = old.is_empty();
            for item in &self.look.items {
                let key = key(item, bin_full);
                let slot = match old.iter().position(|s| s.item == *item).or_else(|| old.iter().position(|s| s.item.path == item.path && s.item.args == item.args && item.path != LINE)) {
                    Some(i) => Slot { item: item.clone(), key, ..old.remove(i) },
                    None => Slot { item: item.clone(), key, x: 0.0, rest: 0.0, placed: false, grow: 0.0, appear: if first { 1.0 } else { 0.0 }, jump: None },
                };
                bar.slots.push(slot);
            }
            bar.leaving.extend(old);
            bar.drawn = false;
        }
    }

    fn wake(&mut self) {
        if !MOVING.get() {
            self.last = Instant::now();
            MOVING.set(true);
        }
    }

    /// One step of everything that moves, then the picture of it.
    fn frame(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().clamp(0.001, 0.05);
        self.last = Instant::now();
        let mut moving = false;
        let carried = self.drag.as_ref().filter(|d| d.on).map(|d| (d.window, d.from));
        for i in 0..self.bars.len() {
            let more = self.step(i, dt, carried);
            moving |= more;
            if more || !self.bars[i].drawn {
                self.draw(i, carried);
            }
        }
        if self.ghost.fading {
            moving |= ease(&mut self.ghost.alpha, 0.0, 14.0, dt, 0.02);
            if self.ghost.alpha == 0.0 {
                self.ghost.fading = false;
                unsafe { ShowWindow(self.ghost.window, SW_HIDE) };
            } else if let Some(canvas) = &self.ghost.canvas {
                let r = crate::battery::rect_of(self.ghost.window).unwrap_or_default();
                canvas.show(self.ghost.window, (r.left, r.top), self.ghost.alpha);
            }
        }
        MOVING.set(moving);
    }

    fn step(&mut self, i: usize, dt: f32, carried: Option<(HWND, usize)>) -> bool {
        let look = &self.look;
        let bar = &mut self.bars[i];
        let carried = carried.filter(|c| c.0 == bar.window).map(|c| c.1);
        let pitch = bar.pitch(look);
        let hover = if carried.is_some() || bar.gap.is_some() || self.placing { None } else { bar.onto.or_else(|| bar.hit(look)) };
        let mut moving = false;
        // Where each one goes: around an open place, without the carried one.
        let count = bar.slots.len() - carried.is_some() as usize + bar.gap.is_some() as usize;
        let left = bar.left(look, count);
        let mut place = 0;
        let mut goals = Vec::with_capacity(bar.slots.len());
        for n in 0..bar.slots.len() {
            if carried == Some(n) {
                goals.push(None);
                continue;
            }
            if bar.gap == Some(place) {
                place += 1;
            }
            goals.push(Some(left + (place as f32 + 0.5) * pitch));
            place += 1;
        }
        for (slot, goal) in bar.slots.iter_mut().zip(goals) {
            let Some(goal) = goal else { continue };
            if !slot.placed {
                (slot.rest, slot.placed) = (goal, true);
            }
            moving |= ease(&mut slot.rest, goal, 18.0, dt, 0.3);
        }
        // The neighbours grow along, by how near the pointer is.
        let together = look.spread > 0;
        if let (Some(_), Some((x, _)), true) = (hover, bar.mouse, together) {
            if bar.near < 0.05 {
                bar.focus = x;
            }
            moving |= ease(&mut bar.focus, x, 45.0, dt, 0.2);
            moving |= ease(&mut bar.near, 1.0, 14.0, dt, 0.005);
        } else {
            moving |= ease(&mut bar.near, 0.0, 14.0, dt, 0.005);
        }
        let extra = look.size as f32 * bar.k * (look.grow as f32 / 100.0 - 1.0);
        let rest: Vec<f32> = bar.slots.iter().map(|s| s.rest).collect();
        let (growth, places) = swell(&rest, bar.focus, bar.near, pitch, look.spread, extra);
        for (n, slot) in bar.slots.iter_mut().enumerate() {
            // Less than a pixel is nothing for the ones that aren't growing.
            if bar.near == 0.0 || growth[n] > 0.0 || (places[n] - slot.x).abs() > 0.8 {
                slot.x = places[n];
            }
            match slot.item.path == LINE {
                true => slot.grow = 0.0,
                // On its own it grows in its place.
                false if !together => moving |= ease(&mut slot.grow, (hover == Some(n)) as u32 as f32, 24.0, dt, 0.01),
                false => slot.grow = growth[n],
            }
            moving |= ease(&mut slot.appear, 1.0, 12.0, dt, 0.01);
            if slot.jump.is_some_and(|since| hop(since).is_none()) {
                slot.jump = None;
                moving = true;
            }
            moving |= slot.jump.is_some();
        }
        for slot in &mut bar.leaving {
            moving |= ease(&mut slot.appear, 0.0, 14.0, dt, 0.02);
        }
        let gone = bar.leaving.len();
        bar.leaving.retain(|s| s.appear > 0.0);
        moving |= gone != bar.leaving.len();
        if let Some(h) = hover.filter(|h| bar.slots[*h].item.path != LINE) {
            if bar.named != h {
                (bar.named, bar.label) = (h, bar.label * 0.4);
            }
            moving |= ease(&mut bar.label, 1.0, 9.0, dt, 0.02);
        } else {
            moving |= ease(&mut bar.label, 0.0, 16.0, dt, 0.02);
        }
        if self.carry.is_none() {
            moving |= ease(&mut bar.slide, 0.0, 15.0, dt, 0.5);
        }
        moving |= ease(&mut bar.shown, bar.want as u32 as f32, 32.0, dt, 0.01);
        moving
    }

    fn draw(&mut self, i: usize, carried: Option<(HWND, usize)>) {
        let look = self.look.clone();
        let runs = self.shared.state.lock().unwrap().runs.clone();
        let (size, middle, pitch, k) = {
            let bar = &self.bars[i];
            (bar.size(&look), bar.middle(&look), bar.pitch(&look), bar.k)
        };
        let whole = size.round() as i32;
        let full = (size * look.grow as f32 / 100.0).round() as i32;
        let carried = carried.filter(|c| c.0 == self.bars[i].window).map(|c| c.1);
        // Which picture each one needs now.
        let bar = &self.bars[i];
        let up = if bar.top { 1.0 } else { -1.0 };
        let all: Vec<(String, f32, f32, f32, bool, bool)> = (bar.slots.iter().enumerate().filter(|(n, _)| Some(*n) != carried).map(|(_, s)| s))
            .chain(&bar.leaving)
            .map(|s| {
                let high = s.jump.and_then(hop).unwrap_or(0.0) * size * 0.9;
                let now = size * (1.0 + (look.grow as f32 / 100.0 - 1.0) * s.grow) * s.appear;
                (s.key.clone(), s.x, middle + up * high, now, s.item.path == LINE, runs.contains(&s.item.path) && s.appear == 1.0)
            })
            .collect();
        let sheets: Vec<Option<Rc<Sheet>>> = all.iter().map(|(key, _, _, now, line, _)| if *line { None } else { self.sheet(key, if *now == size { whole } else { full }) }).collect();
        let light = look.dots.then(|| {
            let id = (format!("light {}", look.dot_color), (size * 0.45).round() as i32);
            self.sized.entry(id.clone()).or_insert_with(|| Rc::new(icons::light(color(&look.dot_color).unwrap_or(0xFFE8_202A)).scaled(id.1.max(4)).sheet())).clone()
        });
        let bar = &mut self.bars[i];
        let canvas = &bar.canvas;
        canvas.clear();
        let count = bar.slots.len() - carried.is_some() as usize + bar.gap.is_some() as usize;
        let ends = all.iter().fold((bar.left(&look, count), bar.long() - bar.left(&look, count)), |(l, r), s| (l.min(s.1 - pitch / 2.0), r.max(s.1 + pitch / 2.0)));
        let (thick, side) = (bar.thick(&look), pitch * 0.17 + look.pad as f32 * k);
        // Next to invisible is enough to keep the space between two icons
        // part of the dock.
        let back = fade(color(&look.back).unwrap_or(0), (look.fill * 255 / 100).max(1));
        let radius = (look.radius as f32 * k).clamp(0.5, thick / 2.0);
        let area = [ends.0 - side, middle - thick / 2.0, ends.1 + side, middle + thick / 2.0];
        let area = { let (a, b) = (bar.turn((area[0], area[1])), bar.turn((area[2], area[3]))); [a.0, a.1, b.0, b.1] };
        let path = Path::round_rect(area[0], area[1], area[2] - area[0], area[3] - area[1], radius);
        let brush = Brush::new(back);
        unsafe { GdipFillPath(canvas.g.0, brush.0.cast(), path.0) };
        if look.border > 0 {
            let w = k.round().max(1.0);
            let path = Path::round_rect(area[0] + w / 2.0, area[1] + w / 2.0, area[2] - area[0] - w, area[3] - area[1] - w, (radius - w / 2.0).max(0.5));
            canvas.g.line(fade(color(&look.border_color).unwrap_or(0xFFFF_FFFF), look.border.min(100) * 255 / 100), w, &path, false);
        }
        for ((_, x, y, now, line, on), sheet) in all.iter().zip(&sheets) {
            if *line {
                divider(&canvas.g, &look, *x, middle, k, *now * look.line_length as f32 / 100.0, bar.tall);
                continue;
            }
            let at = bar.turn((*x, *y));
            match sheet {
                Some(sheet) if *now == size || *now == full as f32 => canvas.put(sheet, at.0, at.1),
                Some(sheet) => canvas.put_sized(sheet, at.0, at.1, *now),
                None => {}
            }
            if let (true, Some(light)) = (*on, &light) {
                // Below the icon, or on the side of the screen's edge.
                let at = bar.turn((*x, middle + if bar.tall && bar.top { -0.45 } else { 0.45 } * size));
                canvas.put(light, at.0, at.1);
            }
        }
        if self.placing {
            // Around the box, and what to do beside it.
            let w = (1.5 * k).round().max(1.0);
            let path = Path::round_rect(area[0] + w / 2.0, area[1] + w / 2.0, area[2] - area[0] - w, area[3] - area[1] - w, (radius - w / 2.0).max(0.5));
            // Whole while its settings are open or it is in the hand.
            let held = self.picked || self.carry.is_some();
            canvas.g.line(if held { self.accent } else { 0xE6FF_FFFF }, if held { (2.0 * k).round() } else { w }, &path, !held);
        } else if look.labels && bar.label > 0.0 {
            if let Some(slot) = bar.slots.get(bar.named) {
                let height = look.font_size as f32 * k;
                let font = Font::new(&look.font, height);
                let ink = color(&look.label_color).unwrap_or(0xFFFF_FFFF);
                if bar.tall {
                    let half = canvas.width_of(&slot.item.name, &font) / 2.0;
                    let x = middle + up * ((size * look.grow as f32 / 200.0).max(bar.thick(&look) / 2.0) + 12.0 * k + half);
                    canvas.word(&slot.item.name, &font, ink, x, slot.x - height * 0.62, bar.label);
                } else {
                    let y = middle + up * (size + 15.0 * k) - height * 0.58;
                    let y = y.clamp(1.0, (bar.canvas.height as f32 - height * 1.3).max(1.0));
                    canvas.word(&slot.item.name, &font, ink, slot.x, y, bar.label);
                }
            }
        }
        let away = bar.turn((0.0, (1.0 - bar.shown) * 16.0 * k * -up + bar.slide));
        let at = (bar.at.0 + away.0.round() as i32, bar.at.1 + away.1.round() as i32);
        if look.blur == 0 {
            if let Some(glass) = bar.glass.take() {
                glass.end();
            }
        } else if bar.shown > 0.0 {
            if bar.glass.is_none() {
                bar.glass = Glass::new(bar.window);
            }
            if let Some(glass) = &mut bar.glass {
                glass.show([at.0, at.1, canvas.width, canvas.height], area, radius, look.blur as f32 * k, bar.shown);
            }
        } else if let Some(glass) = &mut bar.glass {
            glass.hide();
        }
        if bar.shown > 0.0 {
            canvas.show(bar.window, at, bar.shown);
        }
        if bar.visible != (bar.shown > 0.0) {
            bar.visible = bar.shown > 0.0;
            unsafe { ShowWindow(bar.window, if bar.visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
            bar.front = None;
        }
        bar.drawn = true;
        if bar.front.is_none() {
            self.layer();
        }
    }

    /// Now and then: is the dock in the way of something?
    fn tick(&mut self) {
        if self.carry.is_some() {
            return;
        }
        if self.placing && unsafe { GetAsyncKeyState(VK_ESCAPE as i32) } < 0 {
            self.say(Event::Cancel);
        }
        self.arrange(false);
        if self.bars.is_empty() {
            return;
        }
        let full = covered();
        let filled = if self.look.hide == "max" { open::filled() } else { Vec::new() };
        let front = if self.look.hide == "cover" { open::front_rect() } else { None };
        let look = &self.look;
        for bar in &mut self.bars {
            let r = bar.screen.rect;
            bar.full = full.as_ref() == Some(&bar.screen.name);
            bar.hidden = match look.hide.as_str() {
                "max" => filled.contains(&(unsafe { MonitorFromPoint(POINT { x: r.left + 1, y: r.top + 1 }, MONITOR_DEFAULTTONEAREST) } as isize)),
                "cover" => front.is_some_and(|f| {
                    let [left, top, right, bottom] = bar.area(look);
                    (f.left as f32) < right && (f.right as f32) > left && (f.top as f32) < bottom && (f.bottom as f32) > top
                }),
                "always" | "behind" => true,
                _ => false,
            };
        }
        self.peek();
        self.layer();
        self.pace();
    }

    /// While a row is hidden the pointer is looked at often near the edge it
    /// comes out of, and while it comes or goes; further away less often, as
    /// it can't ask for it from there.
    fn pace(&mut self) {
        let quick = if self.look.hide == "behind" { 30 } else { 15 };
        let every = if !self.bars.iter().any(|b| b.hidden) {
            0
        } else if self.menu || self.drag.is_some() || self.placing || {
            let p = pointer();
            self.bars.iter().any(|b| b.hidden && (b.peek || b.since.is_some() || b.close((p.x as f32, p.y as f32))))
        } {
            quick
        } else {
            FAR
        };
        if every != self.pace {
            self.pace = every;
            unsafe {
                if every == 0 {
                    KillTimer(self.ghost.window, PEEK);
                } else {
                    SetTimer(self.ghost.window, PEEK, every, None);
                }
            }
        }
    }

    /// Behind the windows, or over them.
    fn layer(&mut self) {
        let behind = self.look.hide == "behind";
        let mut low = Vec::new();
        for bar in self.bars.iter_mut().filter(|b| b.visible) {
            let front = !behind || bar.peek || self.placing;
            let mut windows = vec![bar.window];
            windows.extend(bar.glass.as_ref().and_then(Glass::window));
            if !front {
                low.append(&mut windows);
            } else if bar.front != Some(true) {
                for (n, window) in windows.iter().enumerate() {
                    let above = if n == 0 { HWND_TOPMOST } else { windows[0] };
                    unsafe { SetWindowPos(*window, above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
                }
            }
            bar.front = Some(front);
        }
        // Again and again: another window can get below it, and "show desktop"
        // lifts the desktop.
        crate::desk::lay_down(&low);
        // Whoever walks on the windows can stand on it, too.
        let look = &self.look;
        crate::friend::shelves(self.bars.iter().filter(|b| b.visible && b.want && b.front == Some(true)).map(|b| (b.window as isize, b.area(look).map(|v| v.round() as i32))).collect());
    }

    /// Does the pointer ask for a hidden dock, or is it done with it?
    fn peek(&mut self) {
        let p = pointer();
        let busy = self.menu || self.drag.is_some() || self.placing;
        let look = &self.look;
        let behind = look.hide == "behind";
        let (mut wake, mut turned) = (false, false);
        for bar in &mut self.bars {
            let was = bar.peek;
            let (r, top) = (bar.screen.rect, bar.top);
            if bar.hidden && !busy {
                // Along the row, and across it.
                let (here, from, until) = (bar.turn((p.x as f32, p.y as f32)), bar.turn((r.left as f32, r.top as f32)), bar.turn((r.right as f32, r.bottom as f32)));
                let (area, at) = (bar.area(look), bar.turn((bar.at.0 as f32, bar.at.1 as f32)));
                let (left, right) = (bar.turn((area[0], area[1])), bar.turn((area[2], area[3])));
                let along = here.0 >= left.0 && here.0 < right.0;
                let edge = here.0 >= from.0 && here.0 < until.0 && if top { here.1 == from.1 } else { here.1 == until.1 - 1.0 };
                // Between the edge and the dock, the pointer is on its way.
                // The room for the names of a dock that stands is no part of it.
                let (low, high) = if bar.tall { (left.1 - 12.0 * bar.k, right.1 + 12.0 * bar.k) } else { (at.1, at.1 + bar.deep()) };
                let near = along && if top { here.1 >= from.1 && here.1 < high } else { here.1 < until.1 && here.1 > low };
                let turn = if bar.peek { !near } else { edge && along };
                let wait = if bar.peek { LEAVE } else { COME };
                match (turn, bar.since) {
                    (false, _) => bar.since = None,
                    (true, None) => bar.since = Some(Instant::now()),
                    (true, Some(since)) if since.elapsed().as_millis() >= wait => (bar.peek, bar.since) = (!bar.peek, None),
                    _ => {}
                }
            } else if !bar.hidden {
                (bar.peek, bar.since) = (false, None);
            }
            let want = !bar.full && (!bar.hidden || bar.peek || behind) || self.placing;
            wake |= want != bar.want;
            bar.want = want;
            turned |= bar.peek != was;
        }
        if wake {
            self.wake();
        }
        if behind && turned {
            self.layer();
        }
        self.pace();
    }

    /// The whole row follows the hand, and goes to the edge that it comes near.
    fn carry_to(&mut self, p: POINT) {
        let Some((window, start, grab)) = self.carry else { return };
        let Some(bar) = self.bars.iter_mut().find(|b| b.window == window) else { return };
        if (p.x - start.x).abs().max((p.y - start.y).abs()) < 4 && !self.carried {
            return;
        }
        let begins = !std::mem::replace(&mut self.carried, true);
        let (work, k, name) = (bar.screen.work, bar.k, bar.screen.name.clone());
        let was = self.look.side(&name).map(str::to_owned);
        let away = [("bottom", work.bottom - p.y), ("top", p.y - work.top), ("left", p.x - work.left), ("right", work.right - p.x)];
        // It leaves its edge later than it comes to another one, and in a
        // corner the other one has to be clearly nearer.
        let held = away.iter().find(|a| Some(a.0) == was.as_deref() && (a.1 as f32) < 130.0 * k);
        let near = away.iter().min_by_key(|a| a.1).filter(|a| (a.1 as f32) < 70.0 * k && held.is_none_or(|h| (h.1 - a.1) as f32 > 28.0 * k));
        let side = near.or(held).map(|a| a.0);
        let tall = matches!(side, Some("left" | "right"));
        let (w, h) = ((work.right - work.left) as f64, (work.bottom - work.top) as f64);
        let (dx, dy) = if tall { (grab.1, grab.0) } else { grab };
        let mut to = [(p.x as f64 + dx as f64 - work.left as f64) / w, (p.y as f64 + dy as f64 - work.top as f64) / h];
        // The middle of the screen holds it a little.
        let (n, all) = if tall { (1, h) } else { (0, w) };
        if ((to[n] - 0.5) * all).abs() < 10.0 * k as f64 {
            to[n] = 0.5;
        }
        let hand = if tall { p.x as f32 + dx } else { p.y as f32 + dy };
        self.look.places.insert(name.clone(), to.map(|v| (v.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0));
        self.look.sides.insert(name.clone(), side.unwrap_or_default().to_owned());
        let tell = (begins || side != was.as_deref()).then(|| Event::Near(name, side.unwrap_or_default().to_owned()));
        let turned = bar.tall != tall;
        if side != was.as_deref() {
            self.arrange(true);
        }
        let look = &self.look;
        if let Some(bar) = self.bars.iter_mut().find(|b| b.window == window) {
            bar.seat(look);
            // In the open its seat is where the hand is, as far as the screen goes.
            bar.slide = if side.is_some() { hand - bar.turn((bar.at.0 as f32, bar.at.1 as f32)).1 - bar.middle(look) } else { 0.0 };
            if turned {
                bar.shown = 0.3;
            }
            bar.drawn = false;
        }
        if let Some(event) = tell {
            self.say(event);
        }
        self.wake();
    }

    /// Lets go of the row; true when it was held.
    fn put_down(&mut self) -> bool {
        let Some((window, ..)) = self.carry.take() else { return false };
        let moved = std::mem::take(&mut self.carried);
        let Some(bar) = self.bar(window) else { return true };
        bar.drawn = false;
        let name = bar.screen.name.clone();
        if !moved {
            self.say(Event::Pick(name));
        } else if let Some(to) = self.look.places.get(&name).copied() {
            let side = self.look.sides.get(&name).cloned().unwrap_or_default();
            self.say(Event::Place(name, side, to));
        }
        self.wake();
        true
    }

    /// The wheel over the row: larger or smaller icons.
    fn resize(&mut self, up: bool) {
        let size = (self.look.size as i32 + if up { 2 } else { -2 }).clamp(16, 96) as u32;
        if size != self.look.size {
            self.look.size = size;
            self.sized.clear();
            self.arrange(true);
            self.say(Event::Size(size));
            self.wake();
        }
    }

    fn jump(&mut self, window: HWND, n: usize) {
        if self.look.bounce {
            if let Some(slot) = self.bar(window).and_then(|b| b.slots.get_mut(n)) {
                slot.jump = Some(Instant::now());
            }
            self.wake();
        }
    }

    /// Opens it, even if it already runs.
    fn start(&mut self, window: HWND, n: usize, admin: bool) {
        let Some(item) = self.look.items.get(n).cloned() else { return };
        if item.path != LINE {
            open::launch(&item, None, admin);
            self.jump(window, n);
        }
    }

    fn owner(&self, n: usize) -> Option<open::Owner> {
        open::Owner::of(self.look.items.get(n)?, &self.look.items)
    }

    fn remove(&mut self, n: usize) {
        if n < self.look.items.len() {
            let item = self.look.items.remove(n);
            if item.path != LINE {
                self.undo = Some((n, item));
            }
            self.changed();
        }
    }

    fn insert(&mut self, n: usize, items: Vec<DockItem>) {
        let n = n.min(self.look.items.len());
        self.look.items.splice(n..n, items);
        self.changed();
    }

    /// The items are different: the bars get another width.
    fn changed(&mut self) {
        self.arrange(true);
        self.fill();
        self.keep();
        self.wake();
        self.shared.wake.notify_all();
    }

    /// The icon in the hand, half clear, with a word when letting go of it
    /// takes it off.
    fn paint_ghost(&mut self) {
        let Some(drag) = &self.drag else { return };
        let (away, from, window) = (drag.away, drag.from, drag.window);
        let Some(bar) = self.bars.iter().find(|b| b.window == window) else { return };
        let (Some(slot), k) = (bar.slots.get(from), bar.k) else { return };
        let (key, line) = (slot.key.clone(), slot.item.path == LINE);
        let size = bar.size(&self.look) * 1.2;
        let sheet = self.sheet(&key, size.round() as i32);
        let (width, height) = ((120.0 * k) as i32, (size + 34.0 * k) as i32);
        let canvas = Canvas::new(width, height);
        canvas.clear();
        let x = width as f32 / 2.0;
        match sheet {
            Some(sheet) => canvas.put(&sheet, x, size / 2.0),
            None if line => canvas.g.rect(0xE0FF_FFFF, x - k, size * 0.2, 2.0 * k, size * 0.6),
            None => {}
        }
        if away {
            let font = Font::new(if self.arabic { "Segoe UI" } else { &self.look.font }, 12.5 * k);
            let stays = self.look.off == "shortcut" && !line;
            let text = match (stays, self.arabic) {
                (true, true) => "اختصار هنا",
                (true, false) => "Shortcut here",
                (false, true) => "إزالة",
                (false, false) => "Remove",
            };
            canvas.word(text, &font, 0xFFFF_FFFF, x, size + 5.0 * k, 1.0);
        }
        (self.ghost.canvas, self.ghost.alpha, self.ghost.fading, self.ghost.away) = (Some(canvas), if away { 0.95 } else { 0.8 }, false, away);
        self.move_ghost();
        unsafe { ShowWindow(self.ghost.window, SW_SHOWNOACTIVATE) };
    }

    fn move_ghost(&self) {
        let Some(canvas) = &self.ghost.canvas else { return };
        let (p, half) = (pointer(), self.drag.as_ref().and_then(|d| self.bars.iter().find(|b| b.window == d.window)).map_or(0.0, |b| b.size(&self.look) * 0.6));
        canvas.show(self.ghost.window, (p.x - canvas.width / 2, p.y - half as i32), self.ghost.alpha);
    }

    fn drag_to(&mut self, p: POINT) {
        let Some(drag) = &mut self.drag else { return };
        let window = drag.window;
        let Some(bar) = self.bars.iter_mut().find(|b| b.window == window) else { return };
        if !drag.on {
            let far = (p.x - drag.start.x).abs().max((p.y - drag.start.y).abs()) as f32 > 6.0 * bar.k;
            if !far || self.look.locked {
                return;
            }
            drag.on = true;
        }
        if unsafe { GetAsyncKeyState(VK_ESCAPE as i32) } < 0 {
            // This ends the drag, with nothing done.
            unsafe { PostMessageW(window, WM_RBUTTONDOWN, 0, 0) };
            return;
        }
        bar.mouse_at(p);
        let inside = bar.contains(&self.look, p, bar.size(&self.look) * 0.7);
        let place = ((bar.mouse.map_or(0.0, |m| m.0) - bar.left(&self.look, bar.slots.len())) / bar.pitch(&self.look)).floor();
        bar.gap = inside.then(|| place.clamp(0.0, bar.slots.len() as f32 - 1.0) as usize);
        let again = drag.away == inside || self.ghost.canvas.is_none() || self.ghost.fading;
        drag.away = !inside;
        if again { self.paint_ghost() } else { self.move_ghost() }
        self.wake();
    }

    /// Ends a drag; `done` is false when it was called off.
    fn let_go(&mut self, done: bool) {
        let Some(drag) = self.drag.take() else { return };
        if !drag.on {
            return;
        }
        let gap = self.bar(drag.window).and_then(|b| b.gap.take());
        let p = pointer();
        if let Some(slot) = self.bar(drag.window).and_then(|b| {
            let x = b.turn(((p.x - b.at.0) as f32, (p.y - b.at.1) as f32)).0;
            b.slots.get_mut(drag.from).map(|s| (s, x))
        }) {
            // It slides from the hand into its place.
            (slot.0.x, slot.0.rest) = (slot.1, slot.1);
        }
        match gap {
            _ if !done => {}
            Some(to) if to != drag.from => {
                let item = self.look.items.remove(drag.from);
                self.look.items.insert(to, item);
                self.changed();
            }
            Some(_) => {}
            // It stays on the dock if no shortcut can be made of it.
            None if self.look.off == "shortcut" && self.look.items.get(drag.from).is_some_and(|i| i.path != LINE && !super::out::put(i, (p.x, p.y))) => {}
            None => {
                if let Some(slot) = self.bar(drag.window).and_then(|b| (drag.from < b.slots.len()).then(|| b.slots.remove(drag.from))) {
                    drop(slot);
                }
                self.remove(drag.from);
                self.ghost.fading = true;
            }
        }
        if !self.ghost.fading {
            self.ghost.canvas = None;
            unsafe { ShowWindow(self.ghost.window, SW_HIDE) };
        }
        self.wake();
    }
}

impl Sheet {
    fn picture_size(&self) -> i32 {
        let mut w = 0;
        unsafe { GdipGetImageWidth(self.bitmap.0.cast(), &mut w) };
        w as i32
    }
}

/// Something from another program is over the dock.
pub fn drag_over(window: isize, load: &Load, at: (i32, i32), alt: bool) -> Effect {
    with(|ui| {
        let look = ui.look.clone();
        let Some(bar) = ui.bar(window as HWND) else { return Effect::None };
        bar.mouse_at(POINT { x: at.0, y: at.1 });
        // By where the icons rest without an open place: so nothing flickers.
        let spot = (bar.mouse.map_or(0.0, |m| m.0) - bar.left(&look, bar.slots.len())) / bar.pitch(&look);
        let on = (spot >= 0.0 && spot < bar.slots.len() as f32 && (0.2..0.8).contains(&spot.fract())).then_some(spot as usize);
        let effect = on.and_then(|n| {
            let item = &bar.slots[n].item;
            match () {
                _ if item.path == LINE => None,
                _ if alt && load.picture.is_some() => Some((n, Effect::Copy)),
                _ if item.path == BIN && !load.files.is_empty() => Some((n, Effect::Move)),
                _ if load.documents && open::takes_files(item) => Some((n, Effect::Copy)),
                _ => None,
            }
        });
        let effect = match effect {
            Some((n, effect)) => {
                (bar.gap, bar.onto) = (None, Some(n));
                effect
            }
            None if look.locked => {
                (bar.gap, bar.onto) = (None, None);
                Effect::None
            }
            None => {
                (bar.gap, bar.onto) = (Some(spot.round().clamp(0.0, bar.slots.len() as f32) as usize), None);
                Effect::Add
            }
        };
        ui.wake();
        effect
    })
    .unwrap_or(Effect::None)
}

pub fn drag_out(window: isize) {
    with(|ui| {
        if let Some(bar) = ui.bar(window as HWND) {
            (bar.gap, bar.onto, bar.mouse) = (None, None, None);
        }
        ui.wake();
    });
}

pub fn dropped(window: isize, load: Load, at: (i32, i32), alt: bool) {
    let effect = drag_over(window, &load, at, alt);
    with(|ui| {
        let Some(bar) = ui.bar(window as HWND) else { return };
        let (gap, onto) = (bar.gap.take(), bar.onto.take());
        bar.mouse = None;
        match (effect, onto, gap) {
            (Effect::Add, _, Some(n)) => ui.insert(n, load.items),
            (Effect::Move, _, _) => open::throw_away(load.files),
            (Effect::Copy, Some(n), _) if alt => {
                if let (Some(item), Some(picture)) = (ui.look.items.get_mut(n), load.picture) {
                    item.icon = picture;
                    ui.changed();
                }
            }
            (Effect::Copy, Some(n), _) => {
                let files = load.files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(" ");
                open::launch(&ui.look.items[n], Some(files), false);
                ui.jump(window as HWND, n);
            }
            _ => {}
        }
        ui.wake();
    });
}

fn create(ghost: bool) -> HWND {
    let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | if ghost { WS_EX_TRANSPARENT } else { 0 };
    let name = if ghost { "Flix Desk" } else { "Flix Desk dock" };
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        CreateWindowExW(style, wide("GlassBarDock").as_ptr(), wide(name).as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), module, std::ptr::null())
    }
}

/// Shows a menu at an item, or at the pointer where there is none. Returns
/// the number of the choice.
fn choose(window: HWND, n: Option<usize>, arabic: bool, lines: Vec<Line>) -> usize {
    let Some(Some((head, place))) = with(|ui| {
        ui.menu = true;
        let look = ui.look.clone();
        let bar = ui.bar(window)?;
        let (k, half, below) = (bar.k, bar.size(&look) * look.grow as f32 / 200.0 + 10.0 * bar.k, bar.top);
        let slot = n.and_then(|n| bar.slots.get(n));
        let here = bar.turn((pointer().x as f32, pointer().y as f32)).0 - bar.turn((bar.at.0 as f32, bar.at.1 as f32)).0;
        let (x, y) = bar.turn((slot.map_or(here, |s| s.x), bar.middle(&look)));
        let (x, y) = (bar.at.0 as f32 + x, bar.at.1 as f32 + y);
        let beside = bar.tall.then_some((x - half, x + half, below));
        let head = slot.filter(|s| s.item.path != LINE).map(|s| (s.key.clone(), s.item.name.clone()));
        let head = head.map(|(key, name)| (ui.sheet(&key, (28.0 * k).round() as i32), name));
        Some((head, Place { x, top: y - half, bottom: y + half, below, beside, k }))
    }) else {
        return 0;
    };
    let choice = menu::choose(lines, head, arabic, place);
    with(|ui| {
        ui.menu = false;
        let p = pointer();
        let look = ui.look.clone();
        if let Some(bar) = ui.bar(window).filter(|b| !b.contains(&look, p, 0.0)) {
            bar.mouse = None;
        }
        ui.wake();
    });
    choice
}

fn short(title: String) -> String {
    if title.chars().count() > 60 { title.chars().take(58).chain(['…']).collect() } else { title }
}

fn click(window: HWND, n: usize, again: bool) {
    let Some(Some((item, owner, arabic))) = with(|ui| Some((ui.look.items.get(n)?.clone(), ui.owner(n), ui.arabic))) else { return };
    if item.path == LINE {
        return;
    }
    let windows = if again { Vec::new() } else { owner.map(|o| o.windows()).unwrap_or_default() };
    match &windows[..] {
        [] => drop(with(|ui| ui.start(window, n, false))),
        [one] if one.is_front() => one.minimise(),
        [one] => one.front(),
        many => {
            let lines = many.iter().enumerate().map(|(i, w)| Line { tick: w.is_front(), ..Line::new(i + 1, '\u{E737}', short(w.title())) }).collect();
            if let Some(w) = choose(window, Some(n), arabic, lines).checked_sub(1).and_then(|i| many.get(i)) {
                w.front();
            }
        }
    }
}

fn menu(window: HWND, n: Option<usize>) {
    let Some((item, owner, ar, locked, undo)) =
        with(|ui| (n.and_then(|n| ui.look.items.get(n).cloned()), n.and_then(|n| ui.owner(n)), ui.arabic, ui.look.locked, ui.undo.as_ref().map(|u| u.1.name.clone())))
    else {
        return;
    };
    let t = |a: &str, e: &str| (if ar { a } else { e }).to_owned();
    let windows = owner.map(|o| o.windows()).unwrap_or_default();
    let mut lines: Vec<Line> = Vec::new();
    if let Some(item) = &item {
        for (i, w) in windows.iter().take(12).enumerate() {
            lines.push(Line { tick: w.is_front(), ..Line::new(100 + i, '\u{E737}', short(w.title())) });
        }
        if !windows.is_empty() {
            lines.push(Line::gap());
        }
        if item.path != LINE {
            lines.push(Line::new(1, '\u{E8A7}', if windows.is_empty() { t("افتح", "Open") } else { t("نافذة جديدة", "Open a new one") }));
            if open::is_program(item) {
                lines.push(Line::new(2, '\u{E7EF}', t("افتح كمسؤول", "Run as administrator")));
            }
            if open::is_file(item) {
                lines.push(Line::new(3, '\u{E838}', t("افتح مكان الملف", "Open file location")));
            }
            if item.path == BIN {
                lines.push(Line::red(4, '\u{E74D}', t("إفراغ سلة المحذوفات", "Empty Recycle Bin")));
            }
            if !windows.is_empty() {
                lines.push(Line::red(5, '\u{E711}', if windows.len() == 1 { t("أغلق النافذة", "Close window") } else { t("أغلق كل النوافذ", "Close all windows") }));
            }
            lines.push(Line::gap());
            lines.push(Line::new(6, '\u{E70F}', t("تعديل…", "Edit…")));
        }
        lines.push(Line::red(7, '\u{E77A}', t("إزالة من الشريط", "Remove from the dock")));
        lines.push(Line::new(8, '\u{E710}', t("أضف خطًا فاصلًا هنا", "Add a line here")));
        lines.push(Line::gap());
    }
    if let Some(name) = undo {
        lines.push(Line::new(9, '\u{E7A7}', format!("{} «{}»", t("تراجع", "Put back"), short(name))));
    }
    lines.push(Line { tick: locked, ..Line::new(10, '\u{E72E}', t("قفل الترتيب", "Lock the icons")) });
    lines.push(Line::new(13, '\u{E7C2}', t("رتّب سطح المكتب", "Arrange the desktop")));
    lines.push(Line::new(11, '\u{E713}', t("إعدادات الشريط", "Dock settings")));
    lines.push(Line::new(12, '\u{ED1A}', t("إخفاء الشريط", "Hide the dock")));
    let choice = choose(window, n, ar, lines);
    let n = n.unwrap_or(0);
    match (choice, item) {
        (1, _) => drop(with(|ui| ui.start(window, n, false))),
        (2, _) => drop(with(|ui| ui.start(window, n, true))),
        (3, Some(item)) => open::reveal(&item),
        (4, _) => open::empty_bin(),
        (5, _) => windows.iter().for_each(|w| w.close()),
        (6, _) => drop(with(|ui| ui.say(Event::Edit(n)))),
        (7, _) => drop(with(|ui| ui.remove(n))),
        (8, _) => drop(with(|ui| ui.insert(n, vec![DockItem { path: LINE.into(), ..Default::default() }]))),
        (9, _) => drop(with(|ui| {
            if let Some((at, item)) = ui.undo.take() {
                ui.insert(at, vec![item]);
            }
        })),
        (10, _) => drop(with(|ui| ui.say(Event::Lock(!locked)))),
        (11, _) => drop(with(|ui| ui.say(Event::Open))),
        (13, _) => drop(with(|ui| ui.say(Event::Arrange))),
        (12, _) => drop(with(|ui| ui.say(Event::Hide))),
        (id, _) if id >= 100 => windows[id - 100].front(),
        _ => {}
    }
}

fn hit(window: HWND) -> Option<usize> {
    with(|ui| {
        let look = ui.look.clone();
        let bar = ui.bar(window)?;
        bar.mouse_at(pointer());
        bar.hit(&look)
    })?
}

unsafe extern "system" fn procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        CHANGED => drop(with(|ui| ui.update())),
        WM_TIMER if w == TICK => drop(with(|ui| ui.tick())),
        WM_TIMER if w == PEEK => drop(with(|ui| ui.peek())),
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: window, dwHoverTime: 0 };
            TrackMouseEvent(&mut track);
            with(|ui| {
                let p = pointer();
                if ui.placing {
                    return ui.carry_to(p);
                }
                if ui.drag.is_some() {
                    return ui.drag_to(p);
                }
                if ui.menu {
                    return;
                }
                if let Some(bar) = ui.bar(window) {
                    bar.mouse_at(p);
                    ui.wake();
                }
            });
        }
        WM_MOUSELEAVE => {
            with(|ui| {
                if ui.menu || ui.drag.is_some() {
                    return;
                }
                if let Some(bar) = ui.bar(window) {
                    bar.mouse = None;
                    ui.wake();
                }
            });
        }
        WM_LBUTTONDOWN if with(|ui| ui.placing) == Some(true) => {
            with(|ui| {
                let (p, look) = (pointer(), ui.look.clone());
                ui.carry = ui.bar(window).map(|b| {
                    let (at, p2) = (b.turn((b.at.0 as f32, b.at.1 as f32)), b.turn((p.x as f32, p.y as f32)));
                    b.drawn = false;
                    (window, p, (at.0 + b.long() / 2.0 - p2.0, at.1 + b.middle(&look) - p2.1))
                });
                ui.wake();
            });
            SetCapture(window);
        }
        WM_LBUTTONDOWN => {
            if let Some(n) = hit(window) {
                with(|ui| ui.drag = Some(Drag { window, from: n, start: pointer(), on: false, away: false }));
                SetCapture(window);
            }
        }
        WM_LBUTTONUP if with(|ui| ui.put_down() || ui.placing) == Some(true) => drop(ReleaseCapture()),
        WM_LBUTTONUP => {
            let clicked = with(|ui| {
                let n = ui.drag.as_ref().filter(|d| !d.on).map(|d| d.from);
                ui.let_go(true);
                n
            })
            .flatten();
            ReleaseCapture();
            if let Some(n) = clicked.filter(|n| hit(window) == Some(*n)) {
                click(window, n, GetKeyState(VK_SHIFT as i32) < 0);
            }
        }
        // Another button, or Windows, calls the drag off.
        WM_CAPTURECHANGED => drop(with(|ui| {
            if !ui.put_down() {
                ui.let_go(false);
            }
        })),
        WM_MOUSEWHEEL if with(|ui| ui.placing) == Some(true) => drop(with(|ui| ui.resize((w >> 16) as i16 > 0))),
        WM_RBUTTONUP | WM_MBUTTONUP if with(|ui| ui.placing) == Some(true) => drop(with(|ui| ui.say(Event::Placed))),
        WM_MBUTTONUP => {
            if let Some(n) = hit(window) {
                click(window, n, true);
            }
        }
        WM_RBUTTONDOWN => {
            if with(|ui| ui.drag.is_some()) == Some(true) {
                ReleaseCapture();
            }
        }
        WM_RBUTTONUP => {
            let n = hit(window);
            menu(window, n);
        }
        _ => return DefWindowProcW(window, message, w, l),
    }
    0
}

/// Waits for messages, or draws the next picture while something moves. What
/// `catch` takes goes no further. False when the thread should end.
pub fn turn(message: &mut MSG, catch: &mut dyn FnMut(&MSG) -> bool) -> bool {
    unsafe {
        if MOVING.get() {
            while PeekMessageW(message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if message.message == WM_QUIT {
                    return false;
                }
                if !catch(message) {
                    TranslateMessage(message);
                    DispatchMessageW(message);
                }
            }
            with(|ui| ui.frame());
            DwmFlush();
            return true;
        }
        if GetMessageW(message, std::ptr::null_mut(), 0, 0) <= 0 {
            return false;
        }
        if !catch(message) {
            TranslateMessage(message);
            DispatchMessageW(message);
        }
        true
    }
}

pub fn run(shared: Arc<Shared>, send: Sender<Event>) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        OleInitialize(std::ptr::null());
        paint::start();
        let name = wide("GlassBarDock");
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(std::ptr::null()),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            lpszClassName: name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        // The icon in the hand has a window of its own; it also gets the news.
        let window = create(true);
        let look = Look { items: Vec::new(), on: false, ..shared.state.lock().unwrap().look.clone() };
        let ui = Ui {
            shared: shared.clone(),
            send,
            look,
            arabic: true,
            on: false,
            bars: Vec::new(),
            pictures: HashMap::new(),
            sized: HashMap::new(),
            drag: None,
            ghost: Ghost { window, canvas: None, alpha: 0.0, fading: false, away: false },
            undo: None,
            placing: false,
            carry: None,
            carried: false,
            picked: false,
            accent: 0xFFFF_7A00,
            menu: false,
            last: Instant::now(),
            pace: 0,
        };
        UI.with(|cell| *cell.borrow_mut() = Some(ui));
        shared.window.store(window as isize, Ordering::Release);
        PostMessageW(window, CHANGED, 0, 0);
        SetTimer(window, TICK, 200, None);
        let mut message: MSG = std::mem::zeroed();
        while turn(&mut message, &mut |_| false) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pointer goes along the whole row in small steps: every icon moves
    /// along smoothly, and the ends keep still while it is far from them.
    #[test]
    fn the_row_does_not_shake() {
        let pitch = 43.0;
        for spread in 1..=5 {
            let rest: Vec<f32> = (0..30).map(|n| 100.0 + (n as f32 + 0.5) * pitch).collect();
            let (mut before, mut ends): (Option<Vec<f32>>, Vec<(f32, f32)>) = (None, Vec::new());
            for step in 0..(30.0 * pitch) as i32 * 4 {
                let focus = 100.0 + step as f32 / 4.0;
                let (growth, x) = swell(&rest, focus, 1.0, pitch, spread, 20.0);
                assert!(growth.iter().all(|g| (0.0..=1.0).contains(g)));
                assert!(x.windows(2).all(|w| w[1] - w[0] >= pitch - 0.01));
                if let Some(before) = &before {
                    let most = x.iter().zip(before).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                    assert!(most < 0.25, "spread {spread}: {most} at {focus}");
                }
                if (focus - 100.0) / pitch > spread as f32 + 1.0 && (focus - 100.0) / pitch < 29.0 - spread as f32 {
                    ends.push((x[0], x[29]));
                }
                before = Some(x);
            }
            let range = |f: fn(&(f32, f32)) -> f32| ends.iter().map(f).fold((f32::MAX, f32::MIN), |r, v| (r.0.min(v), r.1.max(v)));
            let (l, r) = (range(|e| e.0), range(|e| e.1));
            println!("spread {spread}: the ends move by {:.2} and {:.2}", l.1 - l.0, r.1 - r.0);
            assert!(l.1 - l.0 < 2.0 && r.1 - r.0 < 2.0);
        }
    }

    /// The dock at each edge, with the pointer on it and in the hand; nothing
    /// comes on the screen. Pictures of it are written to the folder GB_OUT.
    /// cargo test stands_at_every_edge -- --ignored
    #[test]
    #[ignore]
    fn it_stands_at_every_edge() {
        let mut look = crate::settings::Settings::defaults().dock;
        (look.monitor, look.fill, look.blur, look.radius, look.pad, look.border) = ("primary".into(), 60, 0, 18, 5, 16);
        let (send, news) = std::sync::mpsc::channel();
        let state = super::super::State { look: look.clone(), arabic: true, placing: false, picked: false, accent: 0xFFFF_7A00, rival: false, ready: true, pictures: Vec::new(), runs: Default::default(), bin_full: false };
        let shared = Arc::new(Shared { state: std::sync::Mutex::new(state), wake: Default::default(), window: Default::default(), pending: Default::default() });
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            OleInitialize(std::ptr::null());
            paint::start();
            let name = wide("GlassBarDock");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: GetModuleHandleW(std::ptr::null()), lpszClassName: name.as_ptr(), ..std::mem::zeroed() });
        }
        let ghost = Ghost { window: unsafe { create(true) }, canvas: None, alpha: 0.0, fading: false, away: false };
        let mut ui = Ui { shared: shared.clone(), send, look: Look { items: Vec::new(), on: false, ..look.clone() }, arabic: true, on: false, bars: Vec::new(), pictures: HashMap::new(), sized: HashMap::new(), drag: None, ghost, undo: None, placing: false, carry: None, carried: false, picked: false, accent: 0, menu: false, last: Instant::now(), pace: 0 };
        for item in &look.items {
            if let Some(picture) = super::super::icons::load(item, false) {
                ui.pictures.insert(key(item, false), picture);
            }
            shared.state.lock().unwrap().runs.insert(item.path.clone());
        }
        let inside = |ui: &Ui, what: &str| {
            let (bar, work) = (&ui.bars[0], ui.bars[0].screen.work);
            let [l, t, r, b] = bar.area(&ui.look);
            assert!(l >= work.left as f32 - 1.0 && t >= work.top as f32 - 1.0 && r <= work.right as f32 + 1.0 && b <= work.bottom as f32 + 1.0, "{what}: {:?}", [l, t, r, b]);
            [l, t, r, b]
        };
        let still = |ui: &mut Ui| {
            for _ in 0..400 {
                if !ui.step(0, 0.016, None) {
                    break;
                }
            }
            ui.draw(0, None);
        };
        let save = |ui: &Ui, name: &str| {
            let Some(folder) = std::env::var_os("GB_OUT") else { return };
            let bar = &ui.bars[0];
            let sheet = Bitmap::new(bar.canvas.width, bar.canvas.height);
            Graphics::on(&sheet).rect(0xFF3A_5468, 0.0, 0.0, bar.canvas.width as f32, bar.canvas.height as f32);
            unsafe { GdipDrawImageRectI(Graphics::on(&sheet).0, bar.canvas._image.0.cast(), 0, 0, bar.canvas.width, bar.canvas.height) };
            let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
            let file = std::path::Path::new(&folder).join(format!("dock-{name}.png"));
            unsafe { GdipSaveImageToFile(sheet.0.cast(), wide(&file.to_string_lossy()).as_ptr(), &png, std::ptr::null()) };
        };
        for edge in crate::settings::EDGES {
            shared.state.lock().unwrap().look.edge = edge.into();
            ui.update();
            let bar = &ui.bars[0];
            assert_eq!(bar.tall, matches!(edge, "left" | "right"));
            let (work, offset) = (bar.screen.work, bar.offset as f32);
            let area = inside(&ui, edge);
            let gap = match edge {
                "bottom" => work.bottom as f32 - area[3],
                "top" => area[1] - work.top as f32,
                "left" => area[0] - work.left as f32,
                _ => work.right as f32 - area[2],
            };
            assert!((gap - offset).abs() <= 2.0, "{edge}: {gap} and {offset}");
            // The pointer is over the fourth icon.
            let bar = &mut ui.bars[0];
            bar.want = true;
            let along = bar.slots[3].rest;
            let p = bar.turn((if along > 0.0 { along } else { bar.left(&look, bar.slots.len()) + 3.5 * bar.pitch(&look) }, bar.middle(&look)));
            let p = POINT { x: bar.at.0 + p.0 as i32, y: bar.at.1 + p.1 as i32 };
            assert!(bar.contains(&look, p, 0.0));
            bar.mouse_at(p);
            still(&mut ui);
            save(&ui, edge);
            assert_eq!(ui.bars[0].named, 3, "{edge}");
            ui.bars[0].mouse = None;
        }
        // In the hand, from the right edge to all others and into the open.
        shared.state.lock().unwrap().placing = true;
        ui.update();
        let work = ui.bars[0].screen.work;
        let (w, h) = (work.right - work.left, work.bottom - work.top);
        let at = |x: f64, y: f64| POINT { x: work.left + (w as f64 * x) as i32, y: work.top + (h as f64 * y) as i32 };
        let start = at(0.995, 0.5);
        let bar = &ui.bars[0];
        let (corner, here) = (bar.turn((bar.at.0 as f32, bar.at.1 as f32)), bar.turn((start.x as f32, start.y as f32)));
        ui.carry = Some((bar.window, start, (corner.0 + bar.long() / 2.0 - here.0, corner.1 + bar.middle(&look) - here.1)));
        shared.pending.store(1, Ordering::Release);
        let name = bar.screen.name.clone();
        for (to, side) in [(at(0.99, 0.6), "right"), (at(0.6, 0.5), ""), (at(0.5, 0.01), "top"), (at(0.3, 0.02), "top"), (at(0.005, 0.4), "left"), (at(0.02, 0.5), "left"), (at(0.4, 0.99), "bottom"), (at(0.0, 0.9), "left"), (at(0.4, 0.4), "")] {
            ui.carry_to(to);
            assert_eq!(ui.look.sides[&name], side);
            // The news about it come back while it is still in the hand.
            shared.pending.store(0, Ordering::Release);
            ui.update();
            assert_eq!(ui.look.sides[&name], side);
            // It is drawn where the hand is, at an edge too.
            let bar = &ui.bars[0];
            let (seat, hand) = (bar.turn((bar.at.0 as f32, bar.at.1 as f32)).1 + bar.middle(&look) + bar.slide, bar.turn((to.x as f32, to.y as f32)).1);
            if side != "" {
                assert!((seat - hand).abs() < bar.thick(&look), "{side}: {seat} and {hand}");
            }
            assert_eq!(ui.bars[0].tall, matches!(side, "left" | "right"));
            inside(&ui, side);
        }
        still(&mut ui);
        save(&ui, "hand");
        ui.carry_to(at(0.99, 0.5));
        assert!(ui.put_down() && ui.bars[0].slide != 0.0);
        still(&mut ui);
        assert_eq!(ui.bars[0].slide, 0.0);
        save(&ui, "glided");
        let seen: Vec<Event> = news.try_iter().collect();
        // Many icons: all of them stay between the edges, over the taskbar.
        while ui.look.items.len() < 38 {
            let more = ui.look.items[ui.look.items.len() % 9].clone();
            ui.look.items.push(more);
        }
        ui.arrange(true);
        ui.fill();
        still(&mut ui);
        inside(&ui, "many");
        save(&ui, "many");
        // Under the pointer it gets longer, and still stays between them.
        let before = (ui.look.grow, ui.look.spread);
        (ui.look.grow, ui.look.spread, ui.placing) = (200, 4, false);
        for part in [0.02, 0.3, 0.5, 0.98] {
            ui.arrange(true);
            still(&mut ui);
            let bar = &mut ui.bars[0];
            let n = (part * 38.0) as usize;
            bar.mouse = Some((bar.slots[n].rest, bar.middle(&ui.look)));
            for _ in 0..400 {
                ui.step(0, 0.016, None);
            }
            let (bar, pitch) = (&ui.bars[0], ui.bars[0].pitch(&ui.look));
            let from = bar.turn((bar.at.0 as f32, bar.at.1 as f32)).0;
            let ends = (from + bar.slots[0].x - pitch * 0.67, from + bar.slots[37].x + pitch * 0.67);
            assert!(bar.near == 1.0 && ends.0 >= work.top as f32 && ends.1 <= work.bottom as f32, "{part}: {ends:?} in {} to {}", work.top, work.bottom);
        }
        (ui.look.grow, ui.look.spread) = before;
        ui.bars[0].mouse = None;
        ui.arrange(true);
        still(&mut ui);
        // Just turned, the icons are at once where they belong.
        let bar = &ui.bars[0];
        ui.carry = Some((bar.window, at(0.5, 0.5), (0.0, 0.0)));
        for (to, all) in [(at(0.5, 0.99), work.right - work.left), (at(0.99, 0.5), work.bottom - work.top)] {
            ui.carry_to(to);
            ui.step(0, 0.016, None);
            let bar = &ui.bars[0];
            let long = bar.slots[37].x - bar.slots[0].x;
            assert!((long - bar.pitch(&ui.look) * 37.0).abs() < 1.0 && long < all as f32, "{long} of {all}");
        }
        // Carried from edge to edge while the wheel makes it larger and smaller.
        let bar = &ui.bars[0];
        ui.carry = Some((bar.window, at(0.5, 0.5), (0.0, 0.0)));
        for (n, to) in [at(0.99, 0.5), at(0.5, 0.5), at(0.01, 0.9), at(0.5, 0.99), at(0.99, 0.99), at(0.99, 0.1)].into_iter().enumerate() {
            ui.carry_to(to);
            inside(&ui, &format!("many {n}"));
            for up in [true, true, false, false, false] {
                ui.resize(up);
                inside(&ui, &format!("many {n}, size {}", ui.look.size));
                ui.carry_to(POINT { x: to.x, y: to.y - 3 });
                inside(&ui, &format!("many {n} again, size {}", ui.look.size));
            }
        }
        ui.carry = None;
        let events = seen;
        assert_eq!(events.iter().filter(|e| matches!(e, Event::Near(..))).count(), 8);
        assert!(matches!(events.last(), Some(Event::Place(_, side, [x, y])) if side == "right" && *x > 0.9 && (y - 0.5).abs() < 0.05));
        news.try_iter().for_each(drop);
        let look = ui.look.clone();
        ui.resize(true);
        assert!(matches!(news.try_iter().next(), Some(Event::Size(size)) if size == look.size + 2));
    }
}
