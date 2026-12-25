//! Snow on the screen: it falls from Notchi, and stays on the taskbar and on
//! the upper edge of the windows. The mouse pushes it away, makes balls of it, and
//! can take one and throw it. It runs on a thread of its own for as long as it
//! snows, and draws into windows that the mouse goes through.
use crate::battery::{class_of, rect_of, screens};
use crate::plate::{film, Plate};
use crate::process::wide;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, Once};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

static LEVEL: AtomicU8 = AtomicU8::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
static SOURCE: Mutex<Option<(i32, i32, i32)>> = Mutex::new(None);

/// Where it comes from: the lower edge of Notchi, from left to right. With
/// nothing, no more falls, and what lies stays.
pub fn from(edge: Option<(i32, i32, i32)>) {
    *SOURCE.lock().unwrap() = edge;
}

/// From 1, a little, to 3; 0 and it is gone, with all that lies.
pub fn set(level: u8) {
    LEVEL.store(level.min(3), Ordering::SeqCst);
    if level > 0 && !RUNNING.swap(true, Ordering::SeqCst) {
        std::thread::spawn(run);
    }
}

fn run() {
    let mut snow = Snow::new(0x2545_F491);
    let mut screen = Window::default();
    loop {
        let begun = Instant::now();
        let level = LEVEL.load(Ordering::SeqCst);
        if level == 0 {
            break;
        }
        screen.frame(&mut snow, level);
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
        }
        std::thread::sleep(Duration::from_millis(33).saturating_sub(begun.elapsed()));
    }
    screen.end();
    RUNNING.store(false, Ordering::SeqCst);
    // It may have begun again meanwhile.
    set(LEVEL.load(Ordering::SeqCst));
}

/// Numbers that look random; nothing depends on them.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, from: f32, to: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        from + (to - from) * (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

// ================= what lies =================
/// So many pixels wide is one column of a pile.
const CELL: f32 = 4.0;
/// As high as it gets, and how much higher than its neighbor a column stays.
const HIGH: f32 = 20.0;
const STEEP: f32 = 2.2;

/// The snow on one edge: the taskbar, or a window.
struct Pile {
    left: f32,
    y: f32,
    heights: Vec<f32>,
    /// Columns that another window covers hold nothing.
    open: Vec<bool>,
}

impl Pile {
    fn new(left: f32, right: f32, y: f32) -> Pile {
        let n = ((right - left) / CELL).max(0.0) as usize;
        Pile { left, y, heights: vec![0.0; n], open: vec![true; n] }
    }

    fn column(&self, x: f32) -> Option<usize> {
        let i = ((x - self.left) / CELL).floor();
        (i >= 0.0 && (i as usize) < self.heights.len() && self.open[i as usize]).then_some(i as usize)
    }

    /// Where the snow ends upwards at `x`.
    fn top(&self, x: f32) -> Option<f32> {
        self.column(x).map(|i| self.y - self.heights[i])
    }

    /// Where it is too steep it slides to the side.
    fn add(&mut self, x: f32, much: f32) {
        let Some(mut i) = self.column(x) else { return };
        for _ in 0..24 {
            let lower = [i.checked_sub(1), Some(i + 1)].into_iter().flatten().filter(|j| *j < self.heights.len() && self.open[*j]).min_by(|a, b| self.heights[*a].total_cmp(&self.heights[*b]));
            match lower.filter(|j| self.heights[i] + much - self.heights[*j] > STEEP) {
                Some(j) => i = j,
                None => break,
            }
        }
        self.heights[i] = (self.heights[i] + much).min(HIGH);
    }

    /// Takes away what is around `x` down to `y`, and says how much that was.
    fn brush(&mut self, x: f32, y: f32, round: f32) -> f32 {
        let mut taken = 0.0;
        let first = ((x - round - self.left) / CELL).floor().max(0.0) as usize;
        for i in first..self.heights.len() {
            let far = (self.left + (i as f32 + 0.5) * CELL - x) / round;
            if far > 1.0 {
                break;
            }
            if far < -1.0 {
                continue;
            }
            // The brush is round: lower in its middle than at its sides.
            let keeps = (self.y - (y + round * 0.6 * (1.0 - far * far).sqrt())).max(0.0);
            if self.heights[i] > keeps {
                taken += self.heights[i] - keeps;
                self.heights[i] = keeps;
            }
        }
        taken
    }
}

/// The parts of `from..to` at the height `y` that none of `over` covers.
fn seen(from: i32, to: i32, y: i32, over: &[RECT]) -> Vec<(i32, i32)> {
    let mut parts = vec![(from, to)];
    for r in over.iter().filter(|r| r.top < y && r.bottom > y) {
        parts = parts.into_iter().flat_map(|(a, b)| [(a, b.min(r.left)), (a.max(r.right), b)]).filter(|(a, b)| b > a).collect();
    }
    parts
}

// ================= what moves =================
struct Flake {
    x: f32,
    y: f32,
    speed: f32,
    size: f32,
    turn: f32,
    /// It drifts a little to one side.
    drift: f32,
}

/// What flies off a pile or a ball.
struct Spray {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    left: f32,
}

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    /// For how long it has been lying still.
    rests: f32,
    /// Thrown by hand: it bursts where it hits.
    thrown: bool,
}

/// The mouse, as it is now.
#[derive(Clone, Copy, Default)]
struct Hand {
    x: f32,
    y: f32,
    pressed: bool,
    down: bool,
}

struct Snow {
    /// By window; a screen's taskbar has the number below zero.
    piles: HashMap<isize, Vec<Pile>>,
    flakes: Vec<Flake>,
    spray: Vec<Spray>,
    balls: Vec<Ball>,
    held: Option<usize>,
    /// What the mouse has pushed together for the next ball.
    carried: f32,
    last: Option<Hand>,
    speed: (f32, f32),
    screens: Vec<RECT>,
    /// Notchi's lower edge, and how much of the next flake is due.
    from: Option<(f32, f32, f32)>,
    due: f32,
    dice: Dice,
}

const GRAVITY: f32 = 900.0;

impl Snow {
    fn new(seed: u32) -> Snow {
        Snow { piles: HashMap::new(), flakes: Vec::new(), spray: Vec::new(), balls: Vec::new(), held: None, carried: 0.0, last: None, speed: (0.0, 0.0), screens: Vec::new(), from: None, due: 0.0, dice: Dice(seed) }
    }

    fn flake(&mut self, (left, right, bottom): (f32, f32, f32)) -> Flake {
        let d = &mut self.dice;
        // Not from its round corners.
        let x = d.roll(left + 12.0, (right - 12.0).max(left + 13.0));
        Flake { x, y: bottom - d.roll(0.0, 3.0), speed: d.roll(38.0, 90.0), size: d.roll(1.5, 3.6), turn: d.roll(0.0, 6.3), drift: d.roll(-14.0, 14.0) }
    }

    fn burst(&mut self, x: f32, y: f32, n: usize, push: (f32, f32)) {
        for _ in 0..n {
            if self.spray.len() >= 260 {
                return;
            }
            let d = &mut self.dice;
            self.spray.push(Spray { x, y, vx: push.0 + d.roll(-120.0, 120.0), vy: push.1 + d.roll(-190.0, 20.0), size: d.roll(1.0, 2.8), left: d.roll(0.4, 0.9) });
        }
    }

    /// The highest snow or edge that something passes on its way down.
    fn lands(&mut self, x: f32, from: f32, to: f32) -> Option<(&mut Pile, f32)> {
        self.piles.values_mut().flatten().filter_map(|p| p.top(x).filter(|top| from <= *top && to >= *top).map(|top| (p, top))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn step(&mut self, dt: f32, time: f32, level: u8, hand: Hand) {
        if self.screens.is_empty() {
            return;
        }
        // One after the other, and more of them when it snows harder.
        if let Some(edge) = self.from {
            self.due = (self.due + dt * [0.0, 4.0, 7.0, 11.0][level as usize]).min(2.0);
            while self.due >= 1.0 && self.flakes.len() < 260 {
                self.due -= 1.0;
                let flake = self.flake(edge);
                self.flakes.push(flake);
            }
        }
        for n in (0..self.flakes.len()).rev() {
            let f = &mut self.flakes[n];
            let (from, x) = (f.y, f.x + (f.drift + (time * 1.3 + f.turn).sin() * 16.0) * dt);
            (f.x, f.y) = (x, f.y + f.speed * dt);
            let (to, size) = (f.y, f.size);
            let gone = match self.lands(x, from, to) {
                Some((pile, _)) => {
                    pile.add(x, size * 0.55);
                    true
                }
                None => !self.screens.iter().any(|r| to < r.bottom as f32 && x >= r.left as f32 - 20.0 && x <= r.right as f32 + 20.0),
            };
            if gone {
                self.flakes.swap_remove(n);
            }
        }
        self.hand(dt, hand);
        self.roll(dt);
        for s in &mut self.spray {
            s.vy += GRAVITY * 0.6 * dt;
            (s.x, s.y, s.left) = (s.x + s.vx * dt, s.y + s.vy * dt, s.left - dt);
        }
        self.spray.retain(|s| s.left > 0.0);
    }

    /// Whether there is something at this place that can be taken.
    fn takes(&self, x: f32, y: f32) -> bool {
        self.balls.iter().any(|b| (b.x - x).hypot(b.y - y) < b.r + 4.0) || self.piles.values().flatten().any(|p| p.top(x).is_some_and(|top| p.y - top > 3.0 && y >= top - 2.0 && y < p.y))
    }

    fn hand(&mut self, dt: f32, hand: Hand) {
        let last = self.last.replace(hand).unwrap_or(hand);
        let (dx, dy) = (hand.x - last.x, hand.y - last.y);
        let now = (dx / dt.max(0.001), dy / dt.max(0.001));
        self.speed = (self.speed.0 * 0.4 + now.0 * 0.6, self.speed.1 * 0.4 + now.1 * 0.6);
        if hand.pressed && self.held.is_none() {
            self.held = self.balls.iter().position(|b| (b.x - hand.x).hypot(b.y - hand.y) < b.r + 6.0);
            if self.held.is_none() && self.takes(hand.x, hand.y) {
                // A handful becomes a ball.
                let taken: f32 = self.piles.values_mut().flatten().filter(|p| (p.y - hand.y).abs() < HIGH + 6.0).map(|p| p.brush(hand.x, hand.y - 6.0, 20.0)).sum();
                self.balls.push(Ball { x: hand.x, y: hand.y, vx: 0.0, vy: 0.0, r: (5.0 + taken.sqrt() * 0.6).min(13.0), rests: 0.0, thrown: false });
                self.held = Some(self.balls.len() - 1);
            }
        }
        if let Some(i) = self.held {
            let b = &mut self.balls[i];
            (b.x, b.y, b.vx, b.vy, b.rests) = (hand.x, hand.y, 0.0, 0.0, 0.0);
            if !hand.down {
                (b.vx, b.vy, b.thrown) = (self.speed.0.clamp(-2200.0, 2200.0), self.speed.1.clamp(-2200.0, 2200.0), true);
                self.held = None;
            }
            return;
        }
        // Passing through the snow, it pushes it away. Coming slowly it leaves
        // it as it is, to be taken.
        let far = dx.hypot(dy);
        if far < 0.5 || far / dt.max(0.001) < 220.0 || hand.down {
            return;
        }
        let steps = (far / 8.0).ceil().min(40.0) as usize;
        let mut taken = 0.0;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = (hand.x - dx * (1.0 - t), hand.y - dy * (1.0 - t));
            for p in self.piles.values_mut().flatten().filter(|p| y > p.y - HIGH - 6.0 && y < p.y + 4.0) {
                taken += p.brush(x, y, 13.0);
            }
        }
        if taken > 0.5 {
            let push = (self.speed.0 * 0.15, self.speed.1 * 0.1 - 40.0);
            self.burst(hand.x, hand.y, (taken / 6.0).ceil().min(10.0) as usize, push);
            self.carried += taken;
        }
        if self.carried > 130.0 && self.balls.len() < 14 {
            self.carried = 0.0;
            let r = self.dice.roll(5.0, 8.0);
            self.balls.push(Ball { x: hand.x, y: hand.y - r, vx: (self.speed.0 * 0.3).clamp(-350.0, 350.0), vy: -180.0, r, rests: 0.0, thrown: false });
        }
    }

    fn roll(&mut self, dt: f32) {
        let mut burst = Vec::new();
        for i in 0..self.balls.len() {
            if self.held == Some(i) {
                continue;
            }
            let b = &mut self.balls[i];
            b.vy += GRAVITY * dt;
            let (from, x, to, r, vy, thrown) = (b.y + b.r, b.x + b.vx * dt, b.y + b.vy * dt + b.r, b.r, b.vy, b.thrown);
            (b.x, b.y) = (x, to - r);
            let hard = b.vx.hypot(vy);
            // A little below counts too: it rolls over what is higher.
            let edge = self.lands(x, from - 6.0, to).map(|(pile, top)| {
                let grows = pile.brush(x, top + 1.5, r);
                (top, grows)
            });
            let b = &mut self.balls[i];
            if let Some((top, grows)) = edge.filter(|_| b.vy >= 0.0) {
                if thrown && hard > 450.0 {
                    burst.push(i);
                    continue;
                }
                b.r = (b.r + grows * 0.012).min(16.0);
                b.y = top - b.r;
                b.vy = if b.vy > 140.0 { -b.vy * 0.35 } else { 0.0 };
                b.vx *= (1.0 - 1.6 * dt).max(0.0);
                b.thrown = false;
            }
            b.rests = if b.vx.abs() < 14.0 && b.vy.abs() < 40.0 { b.rests + dt } else { 0.0 };
            // It melts after a while.
            if b.rests > 9.0 {
                b.r -= 3.0 * dt;
            }
            // Out of every screen, to whatever side, it is gone.
            let out = !self.screens.iter().any(|s| b.x + b.r >= s.left as f32 && b.x - b.r <= s.right as f32 && b.y + b.r >= s.top as f32 && b.y - b.r <= s.bottom as f32);
            if b.r < 2.0 || out {
                b.r = 0.0;
            }
        }
        for &i in &burst {
            let (x, y, r, push) = { let b = &self.balls[i]; (b.x, b.y, b.r, (b.vx * 0.12, -30.0)) };
            self.burst(x, y, (r * 2.5) as usize, push);
            self.balls[i].r = 0.0;
        }
        // The one in the hand keeps its place in the list.
        let held = self.held.map(|h| self.balls[..h].iter().filter(|b| b.r > 0.0).count());
        self.balls.retain(|b| b.r > 0.0);
        self.held = held;
    }

    /// The edges as they are now. What lay on an edge that moved or went falls.
    fn lay(&mut self, edges: HashMap<isize, (RECT, Vec<(i32, i32)>)>) {
        let mut old = std::mem::take(&mut self.piles);
        for (id, (r, parts)) in edges {
            let mut piles = old.remove(&id).unwrap_or_default();
            let new = parts.iter().map(|&(a, b)| {
                let mut pile = Pile::new(r.left as f32, r.right as f32, r.top as f32);
                for i in 0..pile.heights.len() {
                    let x = pile.left + (i as f32 + 0.5) * CELL;
                    pile.open[i] = x >= a as f32 && x < b as f32;
                    if pile.open[i] {
                        pile.heights[i] = piles.iter().filter(|p| p.left == pile.left && p.y == pile.y).find_map(|p| p.column(x).map(|c| p.heights[c])).unwrap_or(0.0);
                    }
                }
                pile
            }).collect::<Vec<_>>();
            if piles.first().zip(new.first()).is_some_and(|(a, b)| a.left != b.left || a.y != b.y) {
                piles.drain(..).for_each(|p| self.drop_off(p));
            }
            self.piles.insert(id, new);
        }
        old.into_values().flatten().for_each(|p| self.drop_off(p));
    }

    fn drop_off(&mut self, pile: Pile) {
        for (i, h) in pile.heights.iter().enumerate().step_by(6) {
            if *h > 3.0 {
                self.burst(pile.left + i as f32 * CELL, pile.y - h * 0.5, 2, (0.0, 60.0));
            }
        }
    }
}

// ================= the windows =================
fn cloaked(window: HWND) -> bool {
    let mut on = 0u32;
    unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&raw mut on).cast(), 4) };
    on != 0
}

fn frame_of(window: HWND) -> Option<RECT> {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let got = unsafe { DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut r).cast(), size_of::<RECT>() as u32) };
    if got == 0 { Some(r) } else { rect_of(window) }
}

/// The taskbars and the windows that snow can lie on, each with the parts of
/// its upper edge that are seen.
fn edges(screens: &[RECT]) -> HashMap<isize, (RECT, Vec<(i32, i32)>)> {
    unsafe extern "system" fn add(window: HWND, list: LPARAM) -> i32 {
        (*(list as *mut Vec<HWND>)).push(window);
        1
    }
    // From the one on top to the one below all others.
    let mut all: Vec<HWND> = Vec::new();
    unsafe { EnumWindows(Some(add), &raw mut all as LPARAM) };
    let mut over: Vec<RECT> = Vec::new();
    let mut out = HashMap::new();
    let mut bars = Vec::new();
    for window in all {
        let style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
        if unsafe { IsWindowVisible(window) == 0 || IsIconic(window) != 0 } || style & WS_EX_TRANSPARENT != 0 || cloaked(window) {
            continue;
        }
        let class = class_of(window);
        if ["Progman", "WorkerW", "FlixDeskSnow"].contains(&class.as_str()) {
            continue;
        }
        let Some(r) = frame_of(window) else { continue };
        if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
            bars.push((window as isize, r));
            continue;
        }
        let tool = style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 && style & WS_EX_APPWINDOW == 0;
        let named = unsafe { GetWindowTextLengthW(window) } > 0;
        let large = r.right - r.left > 160 && r.bottom - r.top > 80;
        // One that fills its screen has no edge to lie on.
        let room = screens.iter().any(|s| r.top > s.top + 8 && r.top < s.bottom - 8 && r.left < s.right && r.right > s.left);
        if !tool && named && large && room {
            out.insert(window as isize, (r, seen(r.left + 6, r.right - 6, r.top, &over)));
        }
        if !tool || large {
            over.push(r);
        }
    }
    // The taskbar stays where its screen ends, also while it hides.
    for (n, s) in screens.iter().enumerate() {
        let bar = bars.iter().find(|(_, r)| r.left < s.right && r.right > s.left && r.top > s.top + (s.bottom - s.top) / 2 && r.top < s.bottom - 8);
        let y = bar.map_or(s.bottom, |(_, r)| r.top);
        let r = RECT { left: s.left, top: y, right: s.right, bottom: y + 1 };
        out.insert(-(n as isize) - 1, (r, vec![(s.left, s.right)]));
    }
    out
}

thread_local! {
    static PRESSED: Cell<bool> = const { Cell::new(false) };
}

/// A small window under the pointer while it is over snow: a press there is
/// for the snow, and not for what lies below.
fn grabber() -> HWND {
    unsafe extern "system" fn hear(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        match message {
            WM_LBUTTONDOWN => {
                PRESSED.set(true);
                0
            }
            WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
            _ => DefWindowProcW(window, message, w, l),
        }
    }
    static CLASS: Once = Once::new();
    let class = wide("FlixDeskSnow");
    unsafe {
        let own = GetModuleHandleW(std::ptr::null());
        CLASS.call_once(|| {
            let mut c: WNDCLASSW = std::mem::zeroed();
            (c.lpszClassName, c.hInstance) = (class.as_ptr(), own);
            c.lpfnWndProc = Some(hear);
            c.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_HAND);
            RegisterClassW(&c);
        });
        let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 14, 14, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null());
        // As good as not there, but not so clear that a press goes through.
        SetLayeredWindowAttributes(window, 0, 1, LWA_ALPHA);
        window
    }
}

/// One screen as it is drawn.
struct Sheet {
    rect: RECT,
    window: HWND,
    plate: Plate,
    /// What moved in the last picture, and where snow lay.
    moved: Vec<RECT>,
    lay: Vec<RECT>,
}

#[derive(Default)]
struct Window {
    sheets: Vec<Sheet>,
    grabber: HWND2,
    looked: Option<Instant>,
    last: Option<Instant>,
    time: f32,
}

/// A window handle that may be none at first.
struct HWND2(HWND);

impl Default for HWND2 {
    fn default() -> Self {
        HWND2(std::ptr::null_mut())
    }
}

impl Window {
    fn frame(&mut self, snow: &mut Snow, level: u8) {
        let dt = self.last.replace(Instant::now()).map_or(0.033, |at| at.elapsed().as_secs_f32()).min(0.05);
        snow.from = SOURCE.lock().unwrap().map(|(l, r, b)| (l as f32, r as f32, b as f32));
        self.time += dt;
        if self.looked.is_none_or(|at| at.elapsed() > Duration::from_millis(200)) {
            self.looked = Some(Instant::now());
            let rects: Vec<RECT> = screens().iter().map(|s| s.rect).collect();
            let same = rects.len() == self.sheets.len() && rects.iter().zip(&self.sheets).all(|(r, s)| (r.left, r.top, r.right, r.bottom) == (s.rect.left, s.rect.top, s.rect.right, s.rect.bottom));
            if !same {
                self.close();
                self.sheets = rects.iter().filter_map(|&rect| Some(Sheet { rect, window: film(), plate: Plate::new(rect.right - rect.left, rect.bottom - rect.top)?, moved: Vec::new(), lay: Vec::new() })).collect();
                for s in &mut self.sheets {
                    let all = RECT { left: 0, top: 0, right: s.plate.width, bottom: s.plate.height };
                    s.plate.fill(all, |_, _| [0.0; 4]);
                    s.plate.show_part(s.window, (s.rect.left, s.rect.top), &all);
                    unsafe { ShowWindow(s.window, SW_SHOWNOACTIVATE) };
                }
                snow.screens = rects.clone();
            }
            snow.lay(edges(&rects));
            for s in &self.sheets {
                unsafe { SetWindowPos(s.window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
            }
        }
        if self.grabber.0.is_null() {
            self.grabber.0 = grabber();
        }
        let mut p = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut p) };
        let down = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0;
        snow.step(dt, self.time, level, Hand { x: p.x as f32, y: p.y as f32, pressed: PRESSED.take(), down });
        unsafe {
            if snow.held.is_some() || snow.takes(p.x as f32, p.y as f32) {
                SetWindowPos(self.grabber.0, HWND_TOPMOST, p.x - 7, p.y - 7, 14, 14, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            } else {
                ShowWindow(self.grabber.0, SW_HIDE);
            }
        }
        for s in &mut self.sheets {
            s.draw(snow);
        }
    }

    fn close(&mut self) {
        for s in self.sheets.drain(..) {
            unsafe { DestroyWindow(s.window) };
        }
    }

    fn end(&mut self) {
        self.close();
        if !self.grabber.0.is_null() {
            unsafe { DestroyWindow(std::mem::take(&mut self.grabber).0) };
        }
    }
}

impl Sheet {
    fn draw(&mut self, snow: &Snow) {
        let (left, top, wide, tall) = (self.rect.left as f32, self.rect.top as f32, self.plate.width, self.plate.height);
        let clip = |l: f32, t: f32, r: f32, b: f32| {
            let out = RECT { left: ((l - left).floor() as i32).max(0), top: ((t - top).floor() as i32).max(0), right: ((r - left).ceil() as i32).min(wide), bottom: ((b - top).ceil() as i32).min(tall) };
            (out.right > out.left && out.bottom > out.top).then_some(out)
        };
        let mut moved = Vec::new();
        let dot = |x: f32, y: f32, r: f32| clip(x - r - 1.0, y - r - 1.0, x + r + 1.0, y + r + 1.0);
        moved.extend(snow.flakes.iter().filter_map(|f| dot(f.x, f.y, f.size * 1.7)));
        moved.extend(snow.spray.iter().filter_map(|s| dot(s.x, s.y, s.size * 1.7)));
        moved.extend(snow.balls.iter().filter_map(|b| dot(b.x, b.y, b.r + 2.0)));
        let piles: Vec<&Pile> = snow.piles.values().flatten().filter(|p| p.heights.iter().any(|h| *h > 0.2)).collect();
        let lay: Vec<RECT> = piles.iter().filter_map(|p| clip(p.left, p.y - HIGH - 2.0, p.left + p.heights.len() as f32 * CELL, p.y + 1.0)).collect();
        for r in self.moved.iter().chain(&self.lay).chain(&lay) {
            self.plate.fill(*r, |_, _| [0.0; 4]);
        }
        for p in &piles {
            draw_pile(&mut self.plate, p, (left, top));
        }
        for f in &snow.flakes {
            draw_dot(&mut self.plate, f.x - left, f.y - top, f.size * 1.7, 1.0);
        }
        for s in &snow.spray {
            draw_dot(&mut self.plate, s.x - left, s.y - top, s.size * 1.7, (s.left * 2.5).min(1.0));
        }
        for b in &snow.balls {
            draw_ball(&mut self.plate, b.x - left, b.y - top, b.r);
        }
        // A call for every flake costs far more than a few larger parts.
        for r in together(self.moved.iter().chain(&moved).chain(&self.lay).chain(&lay).copied()) {
            self.plate.show_part(self.window, (self.rect.left, self.rect.top), &r);
        }
        (self.moved, self.lay) = (moved, lay);
    }
}

/// Joins those that are near each other, where that adds little to draw.
fn together(rects: impl Iterator<Item = RECT>) -> Vec<RECT> {
    let size = |r: &RECT| (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
    let mut out: Vec<RECT> = Vec::new();
    for mut r in rects {
        while let Some((i, both)) = out.iter().enumerate().find_map(|(i, o)| {
            let both = RECT { left: o.left.min(r.left), top: o.top.min(r.top), right: o.right.max(r.right), bottom: o.bottom.max(r.bottom) };
            (size(&both) <= size(o) + size(&r) + 30_000).then_some((i, both))
        }) {
            out.swap_remove(i);
            r = both;
        }
        out.push(r);
    }
    out
}

/// Premultiplied, blue first, of a color with `a` from 0 to 1.
fn ink([r, g, b]: [f32; 3], a: f32) -> [f32; 4] {
    [b * a, g * a, r * a, 255.0 * a]
}

fn draw_pile(plate: &mut Plate, p: &Pile, (left, top): (f32, f32)) {
    let n = p.heights.len();
    let at = |x: f32| {
        // Soft from column to column.
        let k = (x / CELL - 0.5).clamp(0.0, (n - 1) as f32);
        let (i, t) = (k as usize, k.fract());
        let j = (i + 1).min(n - 1);
        p.heights[i] + (p.heights[j] - p.heights[i]) * t
    };
    let (x0, y0) = (p.left - left, p.y - top);
    plate.lay([x0, y0 - HIGH - 2.0, x0 + n as f32 * CELL, y0], |x, y| {
        let h = at(x - x0);
        let under = y - (y0 - h);
        if h < 0.2 || under < -1.0 {
            return [0.0; 4];
        }
        let much = (under + 1.0).min(1.0) * (h / 1.5).min(1.0);
        // A blue line along its top, for a white window behind it.
        let deep = (under / h.max(1.0)).clamp(0.0, 1.0);
        let color = if under < 0.6 { [176.0, 203.0, 232.0] } else { [255.0 - 34.0 * deep, 255.0 - 22.0 * deep, 255.0 - 6.0 * deep] };
        ink(color, much)
    });
}

fn draw_dot(plate: &mut Plate, x: f32, y: f32, r: f32, much: f32) {
    plate.lay([x - r, y - r, x + r, y + r], |px, py| {
        let far = (px - x).hypot(py - y) / r;
        let (white, blue) = (((0.66 - far) / 0.22).clamp(0.0, 1.0), (1.0 - far).clamp(0.0, 1.0));
        let (w, b) = (ink([255.0; 3], white * much), ink([143.0, 178.0, 218.0], blue * 0.55 * much));
        std::array::from_fn(|i| w[i] + b[i] * (1.0 - w[3] / 255.0))
    });
}

fn draw_ball(plate: &mut Plate, x: f32, y: f32, r: f32) {
    plate.lay([x - r - 1.0, y - r - 1.0, x + r + 1.0, y + r + 1.0], |px, py| {
        let far = (px - x).hypot(py - y);
        let much = (r - far + 0.5).clamp(0.0, 1.0);
        // Lit from above on the left.
        let dark = (((px - x + r * 0.35).hypot(py - y + r * 0.35)) / (r * 1.6)).min(1.0);
        let edge = if far > r - 1.2 { 0.55 } else { 0.0 };
        let color = [255.0 - 60.0 * dark - 50.0 * edge, 255.0 - 40.0 * dark - 30.0 * edge, 255.0 - 12.0 * dark - 10.0 * edge];
        ink(color, much)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> Snow {
        let mut s = Snow::new(7);
        s.screens = vec![RECT { left: 0, top: 0, right: 800, bottom: 600 }];
        s.lay([(-1, (RECT { left: 0, top: 560, right: 800, bottom: 561 }, vec![(0, 800)]))].into_iter().collect());
        s
    }

    fn all(s: &Snow) -> f32 {
        s.piles.values().flatten().flat_map(|p| &p.heights).sum()
    }

    #[test]
    fn it_lies_on_the_edge_and_not_too_high_or_steep() {
        let mut s = flat();
        let away = Hand { x: -100.0, y: -100.0, ..Hand::default() };
        s.step(0.033, 0.0, 3, away);
        assert!(s.flakes.is_empty());
        s.from = Some((340.0, 460.0, 40.0));
        for n in 0..4000 {
            s.step(0.033, n as f32 * 0.033, 3, away);
            assert!(s.flakes.iter().all(|f| f.y >= 37.0 && (100.0..700.0).contains(&f.x)));
        }
        let p = &s.piles[&-1][0];
        assert!(all(&s) > 500.0 && p.heights.iter().all(|h| (0.0..=HIGH).contains(h)));
        let mut one = Pile::new(0.0, 100.0, 50.0);
        (0..40).for_each(|_| one.add(50.0, 2.0));
        assert!(one.heights.windows(2).all(|w| (w[0] - w[1]).abs() <= STEEP + 2.0), "{:?}", one.heights);
    }

    #[test]
    fn the_mouse_pushes_it_away_and_makes_balls_of_it() {
        let mut s = flat();
        s.piles.get_mut(&-1).unwrap()[0].heights.fill(14.0);
        let before = all(&s);
        for n in 0..20 {
            s.hand(0.033, Hand { x: 100.0 + n as f32 * 30.0, y: 552.0, ..Hand::default() });
        }
        assert!(all(&s) < before - 300.0 && !s.balls.is_empty() && !s.spray.is_empty());
    }

    #[test]
    fn a_ball_is_taken_thrown_and_bursts() {
        let mut s = flat();
        s.piles.get_mut(&-1).unwrap()[0].heights.fill(14.0);
        let hand = |x: f32, y: f32, pressed, down| Hand { x, y, pressed, down };
        s.hand(0.033, hand(200.0, 552.0, false, false));
        s.hand(0.033, hand(200.0, 552.0, true, true));
        assert!(s.held.is_some());
        s.hand(0.033, hand(240.0, 450.0, false, true));
        s.hand(0.033, hand(245.0, 520.0, false, false));
        assert!(s.held.is_none() && s.balls.iter().any(|b| b.thrown && b.vx > 0.0));
        s.spray.clear();
        for _ in 0..120 {
            s.roll(0.033);
        }
        assert!(s.balls.iter().all(|b| !b.thrown) && !s.spray.is_empty());
    }

    #[test]
    fn what_goes_out_of_the_screen_is_gone() {
        for (vx, vy) in [(3000.0, 0.0), (-3000.0, 0.0), (0.0, -3000.0)] {
            let mut s = flat();
            s.balls.push(Ball { x: 400.0, y: 100.0, vx, vy, r: 8.0, rests: 0.0, thrown: true });
            (0..15).for_each(|_| s.roll(0.033));
            assert!(s.balls.is_empty() && s.spray.is_empty(), "{vx} {vy}");
        }
    }

    #[test]
    fn a_window_covers_the_edge_below_it_and_snow_falls_off_one_that_moves() {
        let r = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        assert_eq!(seen(0, 100, 50, &[r(20, 40, 40, 60), r(70, 0, 200, 90), r(0, 60, 100, 90)]), [(0, 20), (40, 70)]);
        let mut s = flat();
        let edge = |y| [(5, (r(100, y, 300, y + 200), vec![(100, 300)]))].into_iter().collect::<HashMap<_, _>>();
        s.lay(edge(200));
        s.piles.get_mut(&5).unwrap()[0].heights.fill(10.0);
        s.lay(edge(200));
        assert!(all(&s) > 0.0 && s.spray.is_empty());
        s.lay(edge(260));
        assert!(all(&s) == 0.0 && !s.spray.is_empty());
    }

    /// The real edges and windows for some seconds; says what it costs.
    #[test]
    #[ignore]
    fn on_the_screen_for_a_moment() {
        let (mut snow, mut screen) = (Snow::new(3), Window::default());
        let r = screens()[0].rect;
        from(Some(((r.left + r.right) / 2 - 95, (r.left + r.right) / 2 + 95, r.top + 40)));
        let (begun, mut own, mut n) = (Instant::now(), 0.0, 0);
        while begun.elapsed().as_secs() < 8 {
            let at = Instant::now();
            screen.frame(&mut snow, 3);
            own += at.elapsed().as_secs_f64();
            n += 1;
            std::thread::sleep(Duration::from_millis(33));
        }
        println!("{n} pictures of {:.2} ms, {} screens, {} edges", own / n as f64 * 1000.0, screen.sheets.len(), snow.piles.len());
        let sizes: Vec<_> = screen.sheets.iter().map(|s| (s.plate.width, s.plate.height)).collect();
        let rects: Vec<RECT> = screen.sheets.iter().map(|s| s.rect).collect();
        let at = Instant::now();
        (0..20).for_each(|_| drop(edges(&rects)));
        println!("edges {:.2} ms, screens {sizes:?}", at.elapsed().as_secs_f64() * 50.0);
        let at = Instant::now();
        (0..20).for_each(|_| screen.sheets.iter_mut().for_each(|s| s.draw(&snow)));
        println!("draw {:.2} ms", at.elapsed().as_secs_f64() * 50.0);
        screen.end();
    }

    /// A small screen with much on it; GB_OUT says where the picture goes.
    #[test]
    #[ignore]
    fn a_picture_of_it() {
        let mut s = flat();
        s.screens[0] = RECT { left: 0, top: 0, right: 600, bottom: 300 };
        s.lay([(-1, (RECT { left: 0, top: 270, right: 600, bottom: 271 }, vec![(0, 600)])), (5, (RECT { left: 180, top: 130, right: 420, bottom: 260 }, vec![(186, 414)]))].into_iter().collect());
        let away = Hand { x: -100.0, y: -100.0, ..Hand::default() };
        s.from = Some((230.0, 370.0, 20.0));
        for n in 0..3000 {
            s.step(0.033, n as f32 * 0.033, 3, away);
        }
        for n in 0..16 {
            s.step(0.033, 99.0, 3, Hand { x: 40.0 + n as f32 * 14.0, y: 262.0, ..Hand::default() });
        }
        let mut sheet = Sheet { rect: s.screens[0], window: std::ptr::null_mut(), plate: Plate::new(600, 300).unwrap(), moved: Vec::new(), lay: Vec::new() };
        sheet.plate.fill(RECT { left: 0, top: 0, right: 600, bottom: 300 }, |_, _| [0.0; 4]);
        sheet.draw(&s);
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/snow.bin"), sheet.plate.bytes()).unwrap();
        }
    }
}
