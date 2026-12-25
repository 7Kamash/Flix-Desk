//! Snow on the screen: it falls from Notchi, and stays on the taskbar, on the
//! windows and on the clock of the desktop. What lies on a window that moves
//! falls to the ground. The mouse rolls it to balls that grow; they can be
//! taken and thrown, and two of them, one on the other, become a snowman;
//! a third one gives it a scarf, and a fourth is too much for it. It
//! runs on a thread of its own for as long as snow is there, and draws into
//! windows that the mouse goes through.
use crate::battery::{class_of, rect_of, screens};
use crate::flurry::{Dot, Flurry};
use crate::plate::{film, Plate};
use crate::process::wide;
use std::cell::Cell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, Once, OnceLock};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

static LEVEL: AtomicU8 = AtomicU8::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// All of it goes at once, and doesn't melt first.
static GONE: AtomicBool = AtomicBool::new(false);
static SOURCE: Mutex<Option<(i32, i32, i32)>> = Mutex::new(None);
/// By the name of its screen: where it begins, and the y of every pixel.
type Outline = (i32, Vec<i32>);
static CLOCKS: Mutex<Vec<(String, Outline)>> = Mutex::new(Vec::new());

/// Where it comes from: the lower edge of Notchi, from left to right. With
/// nothing, no more falls, and what lies stays.
pub fn from(edge: Option<(i32, i32, i32)>) {
    *SOURCE.lock().unwrap() = edge;
}

/// From 1, a little, to 3; with 0 what lies melts.
pub fn set(level: u8) {
    LEVEL.store(level.min(3), Ordering::SeqCst);
    if level > 0 {
        GONE.store(false, Ordering::SeqCst);
        if !RUNNING.swap(true, Ordering::SeqCst) {
            // By its name one sees what it costs.
            if std::thread::Builder::new().name("snow".into()).spawn(run).is_err() {
                RUNNING.store(false, Ordering::SeqCst);
            }
        }
    }
}

/// A game begins, or it was turned off.
pub fn end() {
    LEVEL.store(0, Ordering::SeqCst);
    GONE.store(true, Ordering::SeqCst);
}

/// The upper outline of the clock on the desktop of this screen: for every
/// pixel from `left` on, the y of the desktop where it begins, or `i32::MAX`
/// where there is nothing. None: it is gone.
pub fn clock(screen: &str, outline: Option<(i32, Vec<i32>)>) {
    let mut all = CLOCKS.lock().unwrap();
    all.retain(|(name, _)| name != screen);
    all.extend(outline.map(|o| (screen.to_owned(), o)));
}

/// Between two pictures while something is played with or falls down, while it
/// only snows, and while nothing moves.
const FRAME: Duration = Duration::from_millis(16);
const CALM: Duration = Duration::from_millis(30);
const QUIET: Duration = Duration::from_millis(60);

fn run() {
    let mut snow = Snow::new(0x2545_F491);
    let mut screen = Window::default();
    loop {
        let begun = Instant::now();
        let level = LEVEL.load(Ordering::SeqCst);
        if level == 0 && (GONE.load(Ordering::SeqCst) || snow.is_empty()) {
            break;
        }
        // What was pressed meanwhile, before the picture that answers it.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&message);
            }
        }
        screen.frame(&mut snow, level);
        std::thread::sleep(snow.pace(level).saturating_sub(begun.elapsed()));
    }
    screen.end();
    crate::friend::snow(None, 0.0);
    RUNNING.store(false, Ordering::SeqCst);
    // It may have begun again meanwhile.
    let level = LEVEL.load(Ordering::SeqCst);
    if level > 0 {
        set(level);
    }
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

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ================= what lies =================
/// So many pixels wide is one column of a pile.
const CELL: f32 = 4.0;
/// As high as it gets, and how much higher than its neighbor a column stays.
const HIGH: f32 = 34.0;
const STEEP: f32 = 1.7;
/// What a ball leaves where it has rolled.
const THIN: f32 = 2.5;

/// Something that snow can lie on: the y of every column, and none where
/// something covers it or nothing is there.
#[derive(Clone, Debug, PartialEq)]
struct Edge {
    left: f32,
    /// How far it reaches: a window that is sized keeps one of its ends.
    right: f32,
    base: Vec<Option<f32>>,
}

impl Edge {
    fn flat(left: i32, right: i32, y: i32, parts: &[(i32, i32)]) -> Edge {
        let n = ((right - left) as f32 / CELL).max(0.0) as usize;
        let open = |i: usize| { let x = left as f32 + (i as f32 + 0.5) * CELL; parts.iter().any(|&(a, b)| x >= a as f32 && x < b as f32) };
        Edge { left: left as f32, right: right as f32, base: (0..n).map(|i| open(i).then_some(y as f32)).collect() }
    }

    /// From an outline; what `over` covers is not there.
    fn of(left: i32, tops: &[i32], over: &[RECT]) -> Edge {
        let base = tops.chunks(CELL as usize).enumerate().map(|(i, c)| {
            let (x, y) = (left + (i as f32 * CELL) as i32 + 2, *c.iter().min()?);
            (y != i32::MAX && !over.iter().any(|r| x >= r.left && x < r.right && y > r.top && y <= r.bottom)).then_some(y as f32)
        });
        let all: Vec<Option<f32>> = base.collect();
        // Where it is steep nothing stays.
        let near = |a: Option<f32>, b: Option<&Option<f32>>| matches!((a, b), (Some(a), Some(Some(b))) if (a - b).abs() < 5.0);
        let base = (0..all.len()).map(|i| all[i].filter(|_| i > 0 && near(all[i], all.get(i - 1)) || near(all[i], all.get(i + 1)))).collect();
        Edge { left: left as f32, right: (left + tops.len() as i32) as f32, base }
    }
}

struct Pile {
    edge: Edge,
    heights: Vec<f32>,
    /// How far each column is from where its edge ends, in pixels.
    ends: Vec<f32>,
    /// The columns that have changed since they were drawn.
    new: Option<(usize, usize)>,
    /// It is still sliding.
    slides: bool,
}

impl Pile {
    fn new(edge: Edge) -> Pile {
        let n = edge.base.len();
        // A step in the edge is an end, too.
        let joins = |a: usize, b: usize| matches!((edge.base[a], edge.base[b]), (Some(a), Some(b)) if (a - b).abs() < 5.0);
        let mut ends = vec![0.0f32; n];
        let mut far = 0.0;
        for i in 0..n {
            far = if i > 0 && joins(i - 1, i) { far + CELL } else { CELL * 0.5 };
            ends[i] = far;
        }
        for i in (0..n).rev() {
            far = if i + 1 < n && joins(i, i + 1) { far + CELL } else { CELL * 0.5 };
            ends[i] = if edge.base[i].is_some() { ends[i].min(far) } else { 0.0 };
        }
        Pile { heights: vec![0.0; n], ends, edge, new: None, slides: false }
    }

    fn column(&self, x: f32) -> Option<usize> {
        let i = ((x - self.edge.left) / CELL).floor();
        (i >= 0.0 && (i as usize) < self.heights.len() && self.edge.base[i as usize].is_some()).then_some(i as usize)
    }

    fn middle(&self, i: usize) -> f32 {
        self.edge.left + (i as f32 + 0.5) * CELL
    }

    /// The edge at `x`, and how much lies there.
    fn at(&self, x: f32) -> Option<(f32, f32)> {
        self.column(x).map(|i| (self.edge.base[i].unwrap(), self.heights[i]))
    }

    fn touched(&mut self, i: usize) {
        self.new = Some(self.new.map_or((i, i), |(a, b)| (a.min(i), b.max(i))));
        self.slides = true;
    }

    /// Less at the ends, where it is round.
    fn most(&self, i: usize) -> f32 {
        // Hills, and never a flat roof.
        let x = self.middle(i);
        let hill = 0.76 + 0.15 * (x * 0.0127).sin() + 0.09 * (x * 0.031 + 2.0).sin();
        (6.0 + 2.0 * self.ends[i]).min(HIGH * hill)
    }

    fn joins(&self, a: usize, b: usize) -> bool {
        matches!((self.edge.base[a], self.edge.base[b]), (Some(a), Some(b)) if (a - b).abs() < 5.0)
    }

    /// Where it is too steep it slides to the side. What has no room is given
    /// back, if it is at an end: it falls off there.
    fn add(&mut self, x: f32, much: f32) -> Option<(f32, f32)> {
        let mut i = self.column(x)?;
        for _ in 0..60 {
            let lower = [i.checked_sub(1), Some(i + 1).filter(|j| *j < self.heights.len())].into_iter().flatten().filter(|j| self.joins(i, *j)).min_by(|a, b| self.heights[*a].total_cmp(&self.heights[*b]));
            match lower.filter(|j| self.heights[i] + much - self.heights[*j] > STEEP) {
                Some(j) => i = j,
                None => break,
            }
        }
        let new = (self.heights[i] + much).min(self.most(i));
        let rest = self.heights[i] + much - new;
        self.heights[i] = new;
        self.touched(i);
        if rest <= 0.01 || self.ends[i] > 6.0 * CELL {
            return None;
        }
        // To the side where nothing is.
        let free = |j: Option<usize>| j.is_none_or(|j| j >= self.heights.len() || !self.joins(i, j));
        let side = if free(i.checked_sub(1)) || (self.ends[i] > CELL && i > 0 && self.ends[i - 1] < self.ends[i]) { -1.0 } else { 1.0 };
        Some((self.middle(i) + side * (self.ends[i] + 3.0), rest))
    }

    /// Slopes that are too steep give way, softly.
    fn settle(&mut self) {
        if !std::mem::take(&mut self.slides) {
            return;
        }
        for i in 1..self.heights.len() {
            if !self.joins(i - 1, i) {
                continue;
            }
            let by = self.heights[i] - self.heights[i - 1];
            if by.abs() > STEEP * 1.6 {
                let goes = (by.abs() - STEEP * 1.6) * 0.18 * by.signum();
                self.heights[i] -= goes;
                self.heights[i - 1] += goes;
                self.touched(i - 1);
                self.touched(i);
            }
        }
    }

    /// Takes away what a round thing at `x`, `y` goes through, all but a thin
    /// layer, and says how much that was, in pixels of area.
    fn brush(&mut self, x: f32, y: f32, round: f32, leaves: f32) -> f32 {
        let mut taken = 0.0;
        let first = ((x - round - self.edge.left) / CELL).floor().max(0.0) as usize;
        for i in first..self.heights.len() {
            let far = (self.middle(i) - x) / round;
            if far > 1.0 {
                break;
            }
            let Some(base) = self.edge.base[i].filter(|_| far >= -1.0) else { continue };
            let low = (base - (y + round * (1.0 - far * far).sqrt())).max(leaves);
            // Not from below: it lies on top of that.
            if self.heights[i] > low + 0.05 && y - round < base {
                taken += self.heights[i] - low;
                self.heights[i] = low;
                self.touched(i);
            }
        }
        taken * CELL
    }

    fn is_bare(&self) -> bool {
        self.heights.iter().all(|h| *h < 0.05)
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

/// Fine powder that is gone in a moment.
struct Spray {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    left: f32,
}

/// A piece of what lay somewhere. It falls until it lies again.
struct Lump {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    /// In pixels of area.
    much: f32,
    /// Until then it holds on.
    waits: f32,
    /// How far above it the snow may be that it lands on: a heap that grows
    /// around a piece takes it in.
    deep: f32,
}

impl Lump {
    fn r(&self) -> f32 {
        (self.much / PI).sqrt().clamp(1.0, 6.0)
    }
}

#[derive(Clone, Debug)]
struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    /// How far it has rolled around, and its own shape.
    turn: f32,
    seed: f32,
    /// It lies on something.
    lies: bool,
    /// The mouse rolls it just now.
    pushed: bool,
    /// Thrown by hand: it bursts where it hits hard.
    thrown: bool,
}

/// Two or three balls, one on the other.
struct Man {
    x: f32,
    /// Where it stands.
    y: f32,
    vy: f32,
    /// How large they are, from the lowest one up.
    parts: Vec<f32>,
    /// Where its nose points, how it holds its head, and its shape.
    side: f32,
    tilt: f32,
    seed: f32,
    age: f32,
    /// Since it has got its scarf.
    warm: f32,
}

impl Man {
    /// The middles of its balls and how large they are, from below.
    fn balls(&self) -> Vec<(f32, f32, f32)> {
        let mut y = self.y;
        let mut below = 0.0;
        self.parts.iter().enumerate().map(|(i, &r)| {
            y -= if i == 0 { r * 0.93 } else { below * 0.79 + r * 0.72 };
            below = r;
            (self.x + if i + 1 == self.parts.len() { self.tilt * r } else { 0.0 }, y, r)
        }).collect()
    }

    fn face(&self) -> (f32, f32, f32) {
        self.balls()[self.parts.len() - 1]
    }

    fn high(&self) -> f32 {
        let (_, y, r) = self.face();
        self.y - y + r
    }
}

/// The mouse, as it is now.
#[derive(Clone, Copy, Default)]
struct Hand {
    x: f32,
    y: f32,
    pressed: bool,
    down: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Held {
    Ball(usize),
    /// And where it has it.
    Man(usize, f32, f32),
}

struct Snow {
    /// By window; a screen's taskbar has the number below zero, and its clock
    /// one below `CLOCK`.
    piles: HashMap<isize, Pile>,
    flakes: Vec<Flake>,
    spray: Vec<Spray>,
    lumps: Vec<Lump>,
    balls: Vec<Ball>,
    men: Vec<Man>,
    held: Option<Held>,
    /// What the mouse has pushed together for the next ball.
    carried: f32,
    /// The pointer is over something that can be taken.
    near: bool,
    last: Option<Hand>,
    speed: (f32, f32),
    screens: Vec<RECT>,
    /// Notchi's lower edge, and how much of the next flake is due.
    from: Option<(f32, f32, f32)>,
    due: f32,
    dice: Dice,
}

const CLOCK: isize = -1000;
/// Softer than the real one: it is light.
const GRAVITY: f32 = 780.0;
/// As large as a ball gets, and from there on two make a snowman.
const LARGE: f32 = 34.0;
const MAN: f32 = 6.5;
/// What bursts, in pixels in a second.
const HARD: f32 = 620.0;

impl Snow {
    fn new(seed: u32) -> Snow {
        Snow { piles: HashMap::new(), flakes: Vec::new(), spray: Vec::new(), lumps: Vec::new(), balls: Vec::new(), men: Vec::new(), held: None, carried: 0.0, near: false, last: None, speed: (0.0, 0.0), screens: Vec::new(), from: None, due: 0.0, dice: Dice(seed) }
    }

    fn is_empty(&self) -> bool {
        self.flakes.is_empty() && self.lumps.is_empty() && self.balls.is_empty() && self.men.is_empty() && self.piles.values().all(Pile::is_bare)
    }

    fn pace(&self, level: u8) -> Duration {
        let played = self.held.is_some() || self.near || self.carried > 0.0 && self.speed.0.abs() > 60.0 || !self.lumps.is_empty() || self.balls.iter().any(|b| !b.lies || b.vx != 0.0) || self.men.iter().any(|m| m.age.min(m.warm) < 2.5);
        let calm = level == 0 || !(self.flakes.is_empty() && self.spray.is_empty()) || self.speed.0.hypot(self.speed.1) > 5.0 || self.piles.values().any(|p| p.slides || p.new.is_some());
        if played { FRAME } else if calm { CALM } else { QUIET }
    }

    fn flake(&mut self, (left, right, bottom): (f32, f32, f32)) -> Flake {
        let d = &mut self.dice;
        // Not from its round corners.
        let x = d.roll(left + 10.0, (right - 10.0).max(left + 11.0));
        // Many small ones, few large ones, and those are nearer and faster.
        let size = 0.7 + 1.5 * d.roll(0.0, 1.0).powi(2);
        Flake { x, y: bottom - d.roll(0.0, 3.0), speed: 30.0 + 22.0 * size + d.roll(-6.0, 6.0), size, turn: d.roll(0.0, TAU), drift: d.roll(-17.0, 17.0) }
    }

    fn puff(&mut self, x: f32, y: f32, n: usize, push: (f32, f32), wild: f32) {
        for _ in 0..n {
            if self.spray.len() >= 220 {
                return;
            }
            let d = &mut self.dice;
            self.spray.push(Spray { x: x + d.roll(-3.0, 3.0), y, vx: push.0 + d.roll(-wild, wild), vy: push.1 + d.roll(-1.4 * wild, 0.2 * wild), size: d.roll(0.7, 1.7), left: d.roll(0.35, 0.9) });
        }
    }

    /// Falls apart in pieces that together are as much as before.
    fn crumble(&mut self, x: f32, y: f32, r: f32, much: f32, push: (f32, f32)) {
        let n = (much / 22.0).ceil().clamp(1.0, 46.0) as usize;
        for _ in 0..n {
            let d = &mut self.dice;
            let (turn, far) = (d.roll(0.0, TAU), r * d.roll(0.0, 0.9));
            let (sin, cos) = turn.sin_cos();
            let fast = d.roll(20.0, 130.0);
            self.lumps.push(Lump { x: x + cos * far, y: y + sin * far, vx: push.0 + cos * fast, vy: push.1 + sin * fast - 60.0, much: much / n as f32, waits: 0.0, deep: 0.0 });
        }
    }

    /// The highest snow or edge that something passes on its way down, and the
    /// pile that is.
    fn lands(&self, x: f32, from: f32, to: f32, into: f32) -> Option<(isize, f32)> {
        let top = |p: &Pile| p.at(x).map(|(base, h)| base - h.min(into));
        self.piles.iter().filter_map(|(id, p)| top(p).filter(|top| from <= *top && to >= *top).map(|top| (*id, top))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Lies down there; what has no room falls on.
    fn lay_down(&mut self, id: isize, x: f32, much: f32) {
        let Some((ox, rest)) = self.piles.get_mut(&id).and_then(|p| p.add(x, much)) else { return };
        let Some((base, h)) = self.piles[&id].at(x) else { return };
        self.lumps.push(Lump { x: ox, y: base - h * 0.4, vx: self.dice.roll(-6.0, 6.0), vy: 10.0, much: rest * CELL, waits: 0.0, deep: 0.0 });
    }

    fn step(&mut self, dt: f32, time: f32, level: u8, hand: Hand) {
        if self.screens.is_empty() {
            return;
        }
        // One after the other, and more of them when it snows harder.
        if let Some(edge) = self.from.filter(|_| level > 0) {
            self.due = (self.due + dt * [0.0, 6.0, 12.0, 20.0][level.min(3) as usize]).min(3.0);
            while self.due >= 1.0 && self.flakes.len() < 700 {
                self.due -= 1.0;
                let flake = self.flake(edge);
                self.flakes.push(flake);
            }
        }
        // The air moves all of them together, a little.
        let wind = 7.0 * (time * 0.21).sin() + 4.0 * (time * 0.53 + 1.0).sin();
        for n in (0..self.flakes.len()).rev() {
            let f = &mut self.flakes[n];
            let (from, x) = (f.y, f.x + (f.drift + wind + (time * 1.1 + f.turn).sin() * 11.0) * dt);
            (f.x, f.y) = (x, f.y + f.speed * dt);
            let (to, size) = (f.y, f.size);
            let gone = match self.lands(x, from, to, HIGH) {
                Some((id, _)) => {
                    self.lay_down(id, x, 0.6 + size * 1.1);
                    true
                }
                None => !self.screens.iter().any(|r| to < r.bottom as f32 && x >= r.left as f32 - 20.0 && x <= r.right as f32 + 20.0),
            };
            if gone {
                self.flakes.swap_remove(n);
            }
        }
        if level == 0 {
            self.melt(dt);
        }
        self.hand(dt, hand);
        self.roll(dt);
        self.stand(dt);
        self.fall(dt);
        self.piles.values_mut().for_each(Pile::settle);
        for s in &mut self.spray {
            s.vy += GRAVITY * 0.35 * dt;
            // The air holds it.
            s.vx *= 1.0 - 2.2 * dt;
            (s.x, s.y, s.left) = (s.x + s.vx * dt, s.y + s.vy * dt, s.left - dt);
        }
        self.spray.retain(|s| s.left > 0.0);
    }

    fn melt(&mut self, dt: f32) {
        for p in self.piles.values_mut().filter(|p| !p.is_bare()) {
            for h in &mut p.heights {
                *h = (*h - 4.5 * dt).max(0.0);
            }
            p.new = Some((0, p.heights.len() - 1));
        }
        self.balls.iter_mut().for_each(|b| b.r -= 3.5 * dt);
        for r in self.men.iter_mut().flat_map(|m| &mut m.parts) {
            *r -= 3.2 * dt;
        }
        let small = |m: &Man| m.parts.iter().any(|r| *r < 2.0);
        if self.men.iter().any(small) {
            self.men.retain(|m| !small(m));
            self.held = None;
        }
    }

    /// The pieces, down to where they lie again.
    fn fall(&mut self, dt: f32) {
        for n in (0..self.lumps.len()).rev() {
            let l = &mut self.lumps[n];
            if l.waits > 0.0 {
                l.waits -= dt;
                continue;
            }
            l.vy = (l.vy + GRAVITY * dt).min(950.0);
            l.vx *= 1.0 - 0.8 * dt;
            let from = l.y - l.deep;
            (l.x, l.y) = (l.x + l.vx * dt, l.y + l.vy * dt);
            let (x, to, r, much, vx, fast) = (l.x, l.y, l.r(), l.much, l.vx, l.vy);
            if let Some((id, top)) = self.lands(x, from, to, HIGH).filter(|_| fast > 0.0) {
                self.lumps.swap_remove(n);
                // Flat, and not as a needle.
                let parts = ((much / CELL / 1.5).ceil() as usize).clamp(1, 9);
                for k in 0..parts {
                    let aside = (k as f32 - (parts - 1) as f32 / 2.0) * CELL;
                    self.lay_down(id, x + aside, much / CELL / parts as f32);
                }
                if fast > 250.0 && self.dice.roll(0.0, 1.0) < 0.5 {
                    self.puff(x, top - 1.0, 1 + (r / 3.0) as usize, (vx * 0.2, -20.0), 38.0);
                }
            } else if !self.screens.iter().any(|s| to < s.bottom as f32 + 10.0 && x > s.left as f32 - 10.0 && x < s.right as f32 + 10.0) {
                self.lumps.swap_remove(n);
            }
        }
    }

    /// And whether it is its head.
    fn man_at(&self, x: f32, y: f32) -> Option<(usize, bool)> {
        self.men.iter().enumerate().find_map(|(i, m)| {
            let part = m.balls().iter().rposition(|(bx, by, r)| (bx - x).hypot(by - y) < r + 2.5)?;
            Some((i, part + 1 == m.parts.len()))
        })
    }

    fn ball_at(&self, x: f32, y: f32) -> Option<usize> {
        let far = |b: &Ball| (b.x - x).hypot(b.y - y) - b.r;
        (0..self.balls.len()).filter(|i| far(&self.balls[*i]) < 9.0).min_by(|a, b| far(&self.balls[*a]).total_cmp(&far(&self.balls[*b])))
    }

    /// Whether there is something at this place that can be taken.
    fn takes(&self, x: f32, y: f32) -> bool {
        self.ball_at(x, y).is_some() || self.man_at(x, y).is_some() || self.piles.values().any(|p| p.at(x).is_some_and(|(base, h)| h > 5.0 && y >= base - h - 1.0 && y < base))
    }

    fn ball(&mut self, x: f32, y: f32, r: f32) -> Ball {
        Ball { x, y, vx: 0.0, vy: 0.0, r, turn: self.dice.roll(0.0, TAU), seed: self.dice.roll(0.0, 99.0), lies: false, pushed: false, thrown: false }
    }

    fn take(&mut self, x: f32, y: f32) {
        if let Some(i) = self.ball_at(x, y) {
            self.held = Some(Held::Ball(i));
        } else if let Some((i, head)) = self.man_at(x, y) {
            if head {
                // Its head comes off. What is left is a ball again, or a
                // smaller one.
                let (fx, fy, r) = self.men[i].face();
                let mut top = self.ball(fx, fy, r);
                (top.seed, top.turn) = (self.men[i].seed + 5.0, 0.0);
                self.men[i].parts.pop();
                if let [body] = self.men[i].parts[..] {
                    let m = self.men.swap_remove(i);
                    let mut b = self.ball(m.x, m.y - body * 0.93, body);
                    (b.seed, b.turn) = (m.seed, 0.0);
                    self.balls.push(b);
                }
                self.balls.push(top);
                self.held = Some(Held::Ball(self.balls.len() - 1));
            } else {
                self.held = Some(Held::Man(i, self.men[i].x - x, self.men[i].y - y));
            }
        } else if self.takes(x, y) {
            // A handful becomes a ball.
            let taken: f32 = self.piles.values_mut().map(|p| p.brush(x, y, 15.0, THIN)).sum();
            let ball = self.ball(x, y, (taken / PI).sqrt().clamp(5.0, 12.0));
            self.balls.push(ball);
            self.held = Some(Held::Ball(self.balls.len() - 1));
            self.puff(x, y, 5, (0.0, -30.0), 50.0);
        }
    }

    fn hand(&mut self, dt: f32, hand: Hand) {
        let last = self.last.replace(hand).unwrap_or(hand);
        let (dx, dy) = (hand.x - last.x, hand.y - last.y);
        let now = (dx / dt.max(0.001), dy / dt.max(0.001));
        // The speed of the last moments, and not of one picture alone.
        let k = (dt * 22.0).min(0.7);
        self.speed = (self.speed.0 + (now.0 - self.speed.0) * k, self.speed.1 + (now.1 - self.speed.1) * k);
        self.balls.iter_mut().for_each(|b| b.pushed = false);
        // What it has pushed together falls apart again when nothing comes to it.
        self.carried *= (1.0 - 1.5 * dt).max(0.0);
        if self.carried < 1.0 {
            self.carried = 0.0;
        }
        if hand.pressed && self.held.is_none() {
            self.take(hand.x, hand.y);
        }
        if let Some(held) = self.held {
            self.carry(held, hand, dt);
            return;
        }
        let far = dx.hypot(dy);
        // A ball waits for a hand that slows down beside it.
        if self.speed.0.hypot(self.speed.1) < 260.0 {
            for b in self.balls.iter_mut().filter(|b| b.lies && (b.x - hand.x).abs() < b.r + 70.0 && (b.y - hand.y).abs() < b.r + 40.0) {
                b.vx *= (1.0 - 11.0 * dt).max(0.0);
            }
        }
        // Coming slowly it leaves the snow as it is, to be taken.
        if far < 0.5 || far / dt.max(0.001) < 130.0 || hand.down {
            return;
        }
        // Along the snow it rolls a ball, which grows on its way.
        let along = dx.abs() >= dy.abs();
        let side = if dx < 0.0 { -1.0 } else { 1.0 };
        if along {
            let (a, b) = (last.x.min(hand.x) - 4.0, last.x.max(hand.x) + 4.0);
            let near = |b_: &Ball| b_.lies && b_.x + b_.r > a && b_.x - b_.r < b && hand.y > b_.y - b_.r * 1.1 && hand.y < b_.y + b_.r + 10.0;
            if let Some(i) = self.balls.iter().position(near) {
                let b = &mut self.balls[i];
                let goal = hand.x + side * (b.r * 0.9 + 3.0);
                if (goal - b.x) * side > 0.0 {
                    b.vx = ((goal - b.x) / dt).clamp(-2600.0, 2600.0);
                    b.pushed = true;
                }
                return;
            }
        }
        let steps = (far / 6.0).ceil().min(60.0) as usize;
        let mut taken = 0.0;
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = (hand.x - dx * (1.0 - t), hand.y - dy * (1.0 - t));
            for p in self.piles.values_mut() {
                if p.at(x).is_some_and(|(base, h)| y > base - h - 8.0 && y < base + 3.0) {
                    taken += p.brush(x, y - 2.0, 9.0, THIN);
                }
            }
        }
        if taken < 1.0 {
            return;
        }
        self.puff(hand.x, hand.y - 3.0, (taken / 40.0).ceil().min(5.0) as usize, (self.speed.0 * 0.12, -25.0), 55.0);
        if along {
            self.carried += taken;
            if self.carried > 75.0 && self.balls.len() < 24 {
                let r = (self.carried / PI).sqrt().min(12.0);
                self.carried = 0.0;
                let base = self.piles.values().filter_map(|p| p.at(hand.x)).map(|(base, _)| base).min_by(|a, b| (a - hand.y).abs().total_cmp(&(b - hand.y).abs())).unwrap_or(hand.y);
                let mut ball = self.ball(hand.x + side * r, base - THIN - r, r);
                (ball.vx, ball.lies) = (self.speed.0.clamp(-500.0, 500.0), true);
                self.balls.push(ball);
            }
        } else {
            // Across it, it only throws it about.
            let push = (self.speed.0 * 0.25, (self.speed.1 * 0.2).clamp(-260.0, 60.0) - 50.0);
            self.crumble(hand.x, hand.y - 4.0, 7.0, taken, push);
        }
    }

    fn carry(&mut self, held: Held, hand: Hand, dt: f32) {
        let fast = (self.speed.0.clamp(-1900.0, 1900.0), self.speed.1.clamp(-1900.0, 1900.0));
        let throws = fast.0.hypot(fast.1) > 240.0;
        match held {
            Held::Ball(i) => {
                let from = (self.balls[i].x, self.balls[i].y);
                // It follows softly.
                let k = 1.0 - (-dt * 38.0).exp();
                let to = (from.0 + (hand.x - from.0) * k, from.1 + (hand.y - from.1) * k);
                let far = (to.0 - from.0).hypot(to.1 - from.1);
                // Through snow it grows in the hand, too.
                if far > 0.4 {
                    let r = self.balls[i].r;
                    let taken: f32 = self.piles.values_mut().map(|p| p.brush(to.0, to.1, r, THIN)).sum();
                    self.balls[i].r = grown(r, taken);
                }
                let b = &mut self.balls[i];
                b.turn += (to.0 - from.0) / b.r * 0.25;
                (b.x, b.y, b.vx, b.vy, b.lies, b.thrown) = (to.0, to.1, 0.0, 0.0, false, false);
                if !hand.down {
                    (b.vx, b.vy) = if throws { fast } else { (fast.0 * 0.2, fast.1.max(0.0) * 0.2) };
                    b.thrown = throws;
                    self.held = None;
                }
            }
            Held::Man(i, ox, oy) => {
                let m = &mut self.men[i];
                (m.x, m.y, m.vy) = (hand.x + ox, hand.y + oy, 0.0);
                m.tilt += ((-fast.0 / 5000.0).clamp(-0.3, 0.3) - m.tilt) * (dt * 8.0).min(1.0);
                if !hand.down {
                    self.held = None;
                    if fast.0.hypot(fast.1) > 700.0 {
                        self.part(i, fast);
                    } else {
                        self.men[i].vy = fast.1.max(0.0) * 0.2;
                    }
                }
            }
        }
    }

    /// The snowman and the ball that was too much for it come down as loose
    /// snow, the lowest part first, and stay as a heap.
    fn sink(&mut self, i: usize, last: (f32, f32, f32)) {
        let m = self.men.swap_remove(i);
        for (n, (x, y, r)) in m.balls().into_iter().chain([last]).enumerate() {
            let much = PI * r * r;
            let pieces = (much / 12.0).ceil().clamp(1.0, 110.0) as usize;
            for _ in 0..pieces {
                let d = &mut self.dice;
                let (sin, cos) = d.roll(0.0, TAU).sin_cos();
                let far = r * d.roll(0.0, 1.0).sqrt() * 0.95;
                let waits = 0.05 * n as f32 + d.roll(0.0, 0.12);
                self.lumps.push(Lump { x: x + cos * far, y: y + sin * far, vx: cos * d.roll(5.0, 55.0), vy: d.roll(0.0, 40.0), much: much / pieces as f32, waits, deep: 40.0 });
            }
            self.puff(x, y, (r * 0.5) as usize, (0.0, -10.0), 45.0);
        }
        // The list has another order now.
        if matches!(self.held, Some(Held::Man(..))) {
            self.held = None;
        }
    }

    /// Balls again, on their way.
    fn part(&mut self, i: usize, push: (f32, f32)) {
        let m = self.men.swap_remove(i);
        for (n, (x, y, r)) in m.balls().into_iter().enumerate() {
            let mut b = self.ball(x, y, r);
            let more = 1.0 + 0.25 * n as f32;
            // To both sides, or they would lie on each other again.
            let side = if n % 2 == 0 { -1.0 } else { 1.0 };
            (b.vx, b.vy, b.thrown) = (push.0 * more + side * self.dice.roll(90.0, 170.0), push.1 * more, push.0.hypot(push.1) > HARD);
            self.balls.push(b);
        }
        // The list has another order now.
        if matches!(self.held, Some(Held::Man(..))) {
            self.held = None;
        }
    }

    fn roll(&mut self, dt: f32) {
        let mut burst = Vec::new();
        for i in 0..self.balls.len() {
            if self.held == Some(Held::Ball(i)) {
                continue;
            }
            let b = &mut self.balls[i];
            let was = (b.x, b.y);
            b.vy += GRAVITY * dt;
            (b.x, b.y) = (b.x + b.vx * dt, b.y + b.vy * dt);
            let (x, r, feet, to, hard, thrown, falls) = (b.x, b.r, was.1 + b.r, b.y + b.r, b.vx.hypot(b.vy), b.thrown, b.vy >= 0.0);
            // A little below counts too: it rolls over what is higher.
            let on = self.lands(x, feet - 6.0, to + 2.0, THIN).filter(|_| falls);
            if let Some((_, top)) = on {
                if thrown && hard > HARD {
                    burst.push(i);
                    continue;
                }
                let b = &mut self.balls[i];
                let (new, fast) = (!b.lies, b.vy);
                b.y = top - r;
                b.vy = if fast > 260.0 { -0.16 * fast } else { 0.0 };
                (b.lies, b.thrown) = (true, false);
                b.turn += (b.x - was.0) / r;
                // Slower and slower, and then it stays.
                b.vx *= (1.0 - 1.5 * dt).max(0.0);
                b.vx = (b.vx.abs() - 45.0 * dt).max(0.0).copysign(b.vx);
                let (y, gone) = (b.y, b.x - was.0);
                if new && fast > 200.0 {
                    self.puff(x, top, 5, (0.0, -20.0), 60.0);
                }
                if gone.abs() > 0.05 || new {
                    // All along its way, however fast it was.
                    let steps = (gone.abs() / (r * 0.5)).ceil().clamp(1.0, 40.0) as usize;
                    let mut taken = 0.0;
                    for k in 1..=steps {
                        let at = was.0 + gone * k as f32 / steps as f32;
                        taken += self.piles.values_mut().map(|p| p.brush(at, y, r, THIN)).sum::<f32>();
                    }
                    let b = &mut self.balls[i];
                    let large = grown(b.r, taken);
                    (b.y, b.r) = (b.y - (large - b.r), large);
                    // The snow it goes through holds it.
                    b.vx *= 1.0 - (taken / 2500.0).min(0.2);
                    if taken > 25.0 && self.dice.roll(0.0, 1.0) < 0.35 {
                        self.puff(x + r * 0.7 * gone.signum(), top - 3.0, 2, (gone.signum() * 40.0, -25.0), 35.0);
                    }
                }
                let b = &mut self.balls[i];
                if std::mem::take(&mut b.pushed) {
                    b.vx = b.vx.clamp(-420.0, 420.0);
                }
            } else {
                let b = &mut self.balls[i];
                b.lies = false;
                b.turn += b.vx * dt / r * 0.3;
                // Over an edge it isn't as fast as the mouse was.
                if std::mem::take(&mut b.pushed) {
                    b.vx = b.vx.clamp(-420.0, 420.0);
                }
            }
            // Out of every screen, to whatever side, it is gone.
            let b = &mut self.balls[i];
            let out = !self.screens.iter().any(|s| b.x + b.r >= s.left as f32 && b.x - b.r <= s.right as f32 && b.y + b.r >= s.top as f32 && b.y - b.r <= s.bottom as f32);
            if b.r < 2.0 || out {
                b.r = 0.0;
            }
        }
        for i in burst {
            let b = self.balls[i].clone();
            self.balls[i].r = 0.0;
            self.crumble(b.x, b.y, b.r, PI * b.r * b.r, (b.vx * 0.22, -b.vy.abs() * 0.12));
            self.puff(b.x, b.y, (b.r * 1.6) as usize, (b.vx * 0.12, -40.0), 120.0);
        }
        self.meet();
        self.visit();
        // Too many: the smallest one goes.
        if self.balls.len() > 24 && self.held.is_none() {
            if let Some(b) = self.balls.iter_mut().min_by(|a, b| a.r.total_cmp(&b.r)) {
                b.r = 0.0;
            }
        }
        // The one in the hand keeps its place in the list.
        if let Some(Held::Ball(h)) = self.held {
            self.held = (self.balls[h].r > 0.0).then(|| Held::Ball(self.balls[..h].iter().filter(|b| b.r > 0.0).count()));
        }
        self.balls.retain(|b| b.r > 0.0);
    }

    /// Balls that touch: beside each other they push, and one that comes to
    /// lie on another makes a snowman of the two.
    fn meet(&mut self) {
        let mut made = None;
        for i in 0..self.balls.len() {
            for j in 0..self.balls.len() {
                let (a, b) = (&self.balls[i], &self.balls[j]);
                if i == j || a.r <= 0.0 || b.r <= 0.0 || self.held == Some(Held::Ball(i)) || self.held == Some(Held::Ball(j)) {
                    continue;
                }
                let (dx, dy) = (a.x - b.x, a.y - b.y);
                let (far, both) = (dx.hypot(dy), a.r + b.r);
                if far >= both {
                    continue;
                }
                // `a` is the upper one.
                if dy < -0.45 * both && b.lies {
                    if dx.abs() < 0.62 * b.r.max(a.r) && a.r.min(b.r) >= MAN && a.vx.hypot(a.vy) < HARD && a.vy >= 0.0 && self.men.len() < 8 {
                        made = Some((i, j));
                    } else {
                        // It slides off to the side.
                        let side = if dx < 0.0 { -1.0 } else { 1.0 };
                        let a = &mut self.balls[i];
                        a.vx += side * 25.0;
                        a.x += side * 0.8;
                        a.vy = a.vy.min(60.0);
                    }
                } else if i < j && dy.abs() < 0.45 * both {
                    let side = if dx < 0.0 { -1.0 } else { 1.0 };
                    let push = (both - far) * 0.5 * side;
                    let (va, vb) = (a.vx, b.vx);
                    (self.balls[i].x, self.balls[j].x) = (self.balls[i].x + push, self.balls[j].x - push);
                    if (va - vb) * side < 0.0 {
                        (self.balls[i].vx, self.balls[j].vx) = (vb * 0.8 + va * 0.1, va * 0.8 + vb * 0.1);
                    }
                }
            }
        }
        if let Some((i, j)) = made {
            let (head, body) = (self.balls[i].clone(), self.balls[j].clone());
            (self.balls[i].r, self.balls[j].r) = (0.0, 0.0);
            let mut parts = vec![body.r, head.r];
            sorted(&mut parts);
            let side = if self.dice.roll(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            self.men.push(Man { x: body.x, y: body.y + body.r, vy: 0.0, parts, side, tilt: ((head.x - body.x) / body.r * 0.25).clamp(-0.18, 0.18), seed: body.seed, age: 0.0, warm: 0.0 });
            self.puff(body.x, body.y - body.r, 6, (0.0, -15.0), 45.0);
        }
    }

    /// Balls that come to a snowman: one more on top makes it larger, and the
    /// next one is too much. Thrown at it they knock it over.
    fn visit(&mut self) {
        for n in 0..self.balls.len() {
            let b = &self.balls[n];
            if b.r <= 0.0 || self.held == Some(Held::Ball(n)) {
                continue;
            }
            let (x, y, r, vx, vy) = (b.x, b.y, b.r, b.vx, b.vy);
            let hit = self.men.iter().enumerate().find_map(|(i, m)| {
                let (n, part) = m.balls().into_iter().enumerate().rev().find(|(_, (bx, by, br))| (bx - x).hypot(by - y) < br + r)?;
                Some((i, n + 1 == m.parts.len(), part))
            });
            let Some((i, head, (bx, by, br))) = hit else { continue };
            if matches!(self.held, Some(Held::Man(h, ..)) if h == i) {
                continue;
            }
            let side = if x < bx { -1.0 } else { 1.0 };
            if vx.hypot(vy) > HARD * 0.8 {
                self.part(i, (vx * 0.5, -120.0));
                self.balls[n].vx *= 0.3;
                return;
            }
            let on = head && by - y > 0.45 * (br + r) && (x - bx).abs() < 0.62 * br.max(r) && vy >= 0.0 && r >= MAN;
            if !on {
                let b = &mut self.balls[n];
                // Out of it by as much as it is in it.
                let aside = ((br + r).powi(2) - (y - by).powi(2)).max(0.0).sqrt();
                b.x += side * (aside - (x - bx).abs()).clamp(0.0, 4.0);
                b.vx = side * (vx.abs() * 0.3).max(12.0);
                continue;
            }
            if self.men[i].parts.len() >= 3 {
                self.balls[n].r = 0.0;
                self.sink(i, (x, y, r));
                return;
            }
            self.balls[n].r = 0.0;
            let m = &mut self.men[i];
            m.parts.push(r);
            sorted(&mut m.parts);
            (m.warm, m.tilt) = (0.0, ((x - bx) / br * 0.25).clamp(-0.18, 0.18));
            self.puff(bx, by - br, 6, (0.0, -15.0), 45.0);
        }
    }

    fn stand(&mut self, dt: f32) {
        let mut parts = Vec::new();
        for i in 0..self.men.len() {
            self.men[i].age += dt;
            self.men[i].warm += dt;
            if matches!(self.held, Some(Held::Man(h, ..)) if h == i) {
                continue;
            }
            let m = &mut self.men[i];
            let from = m.y;
            m.vy += GRAVITY * dt;
            m.y += m.vy * dt;
            let (x, to, fast) = (m.x, m.y, m.vy);
            if let Some((_, top)) = self.lands(x, from - 6.0, to + 2.0, THIN) {
                let m = &mut self.men[i];
                (m.y, m.vy) = (top, 0.0);
                if fast > 520.0 {
                    parts.push(i);
                }
            } else if !self.screens.iter().any(|s| to - 80.0 <= s.bottom as f32 && x > s.left as f32 - 30.0 && x < s.right as f32 + 30.0) {
                parts.push(i);
            }
        }
        for i in parts.into_iter().rev() {
            self.part(i, (0.0, -90.0));
        }
    }

    /// The edges as they are now. What lay on one that moved or went falls.
    fn lay(&mut self, edges: HashMap<isize, Edge>) {
        let mut old = std::mem::take(&mut self.piles);
        for (id, edge) in edges {
            let Some(was) = old.remove(&id) else {
                self.piles.insert(id, Pile::new(edge));
                continue;
            };
            if was.edge == edge {
                self.piles.insert(id, was);
                continue;
            }
            // Moved as a whole, or only made larger or smaller at one end.
            let moved = id > CLOCK && was.edge.left != edge.left && was.edge.right != edge.right;
            let mut new = Pile::new(edge);
            let mut falls = Vec::new();
            for (i, h) in was.heights.iter().enumerate().filter(|(_, h)| **h > 0.0) {
                let (x, base) = (was.middle(i), was.edge.base[i].unwrap_or(0.0));
                match new.column(x).filter(|j| !moved && new.edge.base[*j].is_some_and(|b| (b - base).abs() < 1.5)) {
                    Some(j) => new.heights[j] = new.heights[j].max(*h),
                    None => falls.push((x, base, *h)),
                }
            }
            new.new = Some((0, new.heights.len().max(1) - 1)).filter(|_| !new.heights.is_empty());
            self.piles.insert(id, new);
            self.drop_off(&falls);
        }
        for p in old.into_values() {
            let falls: Vec<_> = p.heights.iter().enumerate().filter(|(_, h)| **h > 0.0).map(|(i, h)| (p.middle(i), p.edge.base[i].unwrap_or(0.0), *h)).collect();
            self.drop_off(&falls);
        }
    }

    /// Columns with nothing below them any more: down with all of it, in
    /// pieces, and not all at the same time.
    fn drop_off(&mut self, columns: &[(f32, f32, f32)]) {
        let all: f32 = columns.iter().map(|c| c.2 * CELL).sum();
        if all < 1.0 {
            return;
        }
        let piece = (all / 420.0).max(14.0);
        for &(x, base, h) in columns {
            let mut left = h * CELL;
            while left > 0.0 {
                // The last bit comes whole or not at all, and on average that is right.
                let much = if left >= piece { piece } else if self.dice.roll(0.0, piece) < left { piece } else { 0.0 };
                if much > 0.0 && self.lumps.len() < 1400 {
                    let up = h * self.dice.roll(0.0, 1.0);
                    let d = &mut self.dice;
                    self.lumps.push(Lump { x: x + d.roll(-2.0, 2.0), y: base - up, vx: d.roll(-16.0, 16.0), vy: d.roll(0.0, 40.0), much, waits: d.roll(0.0, 0.16) + 0.004 * (h - up), deep: 0.0 });
                }
                left -= piece;
            }
            if self.dice.roll(0.0, 1.0) < 0.12 {
                self.puff(x, base, 1, (0.0, 20.0), 30.0);
            }
        }
    }

    /// Where most of it lies that somebody small could play with, and how much
    /// there is of it in all, from 0 to 1.
    fn heap(&self) -> (Option<[i32; 2]>, f32) {
        let mut best = (6.0f32, None);
        let mut all = 0.0;
        for (id, p) in self.piles.iter().filter(|(id, _)| **id > CLOCK) {
            all += p.heights.iter().sum::<f32>();
            let n = (120.0 / CELL) as usize;
            for (k, part) in p.heights.windows(n).enumerate().step_by(6) {
                let mean = part.iter().sum::<f32>() / n as f32;
                // Rather on the ground.
                let mean = if *id < 0 { mean * 1.3 } else { mean };
                let i = k + n / 2;
                if let Some(y) = p.edge.base[i].filter(|_| mean > best.0) {
                    best = (mean, Some([p.middle(i) as i32, y as i32]));
                }
            }
        }
        (best.1, (all / (HIGH * 160.0)).min(1.0))
    }

    /// Somebody scoops snow there.
    fn scoop(&mut self, x: f32, y: f32) {
        let taken: f32 = self.piles.values_mut().filter(|p| p.at(x).is_some_and(|(base, _)| (base - y).abs() < 40.0)).map(|p| p.brush(x, y - 6.0, 24.0, 3.0)).sum();
        if taken > 20.0 {
            self.puff(x, y - 8.0, 5, (0.0, -30.0), 60.0);
        }
    }
}

/// The largest one down, where the difference is seen.
fn sorted(parts: &mut [f32]) {
    if parts.windows(2).any(|w| w[1] > w[0] * 1.12) {
        parts.sort_by(|a, b| b.total_cmp(a));
    }
}

/// As large as it is with that much more snow on it.
fn grown(r: f32, taken: f32) -> f32 {
    // The larger it is the less stays on it.
    let sticks = 0.40 * (1.0 - (r / LARGE).powi(4)).max(0.0);
    (r * r + taken * sticks / PI).sqrt().min(LARGE).max(r)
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

/// It hangs over the corners of a window by that much.
const ASIDE: i32 = 3;

/// Programs lay a clear window over a whole screen, to draw on it now and then
/// (NVIDIA's overlay does, all day). It covers nothing.
fn sheer(r: &RECT, style: u32, screens: &[RECT]) -> bool {
    style & WS_EX_LAYERED != 0 && style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 && screens.iter().any(|s| r.left <= s.left + 8 && r.top <= s.top + 8 && r.right >= s.right - 8 && r.bottom >= s.bottom - 60)
}

/// The taskbars, the windows and the clocks that snow can lie on.
fn edges(screens: &[RECT], clocks: &[(String, Outline)]) -> HashMap<isize, Edge> {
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
    let own = std::process::id();
    for window in all {
        let style = unsafe { GetWindowLongPtrW(window, GWL_EXSTYLE) } as u32;
        if unsafe { IsWindowVisible(window) == 0 || IsIconic(window) != 0 } || style & WS_EX_TRANSPARENT != 0 || cloaked(window) {
            continue;
        }
        let class = class_of(window);
        if ["Progman", "WorkerW", "FlixDeskSnow"].contains(&class.as_str()) {
            continue;
        }
        let tool = style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 && style & WS_EX_APPWINDOW == 0;
        // Our own things on the desktop cover nothing.
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(window, &mut pid) };
        if pid == own && tool && style & WS_EX_TOPMOST == 0 {
            continue;
        }
        let Some(r) = frame_of(window) else { continue };
        if sheer(&r, style, screens) {
            continue;
        }
        if class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd" {
            bars.push(r);
            continue;
        }
        let named = unsafe { GetWindowTextLengthW(window) } > 0;
        let large = r.right - r.left > 160 && r.bottom - r.top > 80;
        // One that fills its screen has no edge to lie on.
        let room = screens.iter().any(|s| r.top > s.top + 8 && r.top < s.bottom - 8 && r.left < s.right && r.right > s.left);
        if !tool && named && large && room {
            let (a, b) = (r.left - ASIDE, r.right + ASIDE);
            out.insert(window as isize, Edge::flat(a, b, r.top, &seen(a, b, r.top, &over)));
        }
        if !tool || large {
            over.push(r);
        }
    }
    // The taskbar stays where its screen ends, also while it hides.
    for (n, s) in screens.iter().enumerate() {
        let bar = bars.iter().find(|r| r.left < s.right && r.right > s.left && r.top > s.top + (s.bottom - s.top) / 2 && r.top < s.bottom - 8);
        let y = bar.map_or(s.bottom, |r| r.top);
        out.insert(-(n as isize) - 1, Edge::flat(s.left, s.right, y, &[(s.left, s.right)]));
    }
    // The clocks are below all windows.
    for (n, (_, (left, tops))) in clocks.iter().enumerate() {
        out.insert(CLOCK - n as isize, Edge::of(*left, tops, &over));
    }
    out
}

/// So large that the pointer doesn't leave it from one picture to the next.
const GRAB: i32 = 32;

/// Whether the button went down on the snow: the window under the pointer heard
/// it, or was there while it happened.
fn pressed(heard: bool, there: bool, before: bool, down: bool) -> bool {
    heard || there && !before && down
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
        let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, GRAB, GRAB, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null());
        // As good as not there, but not so clear that a press goes through.
        SetLayeredWindowAttributes(window, 0, 1, LWA_ALPHA);
        window
    }
}

/// One screen as it is drawn.
struct Sheet {
    screen: RECT,
    window: HWND,
    /// As much of the screen as something lies on, and where that is. All of a
    /// wide screen would be 30 MB.
    plate: Plate,
    rect: RECT,
    /// When it last had to be about as large as it is.
    filled: Instant,
    /// The balls and snowmen of the last picture, and what else is to be
    /// drawn anew.
    moved: Vec<(RECT, [f32; 6])>,
    /// The card draws the flakes, if it can. After it has failed a few times,
    /// the plate does.
    flurry: Option<Flurry>,
    failed: u8,
    fell: Instant,
    /// When there was a flake last.
    snowed: Instant,
}

/// Not as anything looks: it has to be drawn.
const STALE: [f32; 6] = [f32::NAN; 6];

struct Window {
    sheets: Vec<Sheet>,
    grabber: HWND,
    grabs: bool,
    /// The button was down in the last picture.
    down: bool,
    looked: Option<Instant>,
    /// When Mishmish was last told of it, and last looked at.
    told: Option<Instant>,
    watched: Option<Instant>,
    last: Option<Instant>,
    time: f32,
}

impl Default for Window {
    fn default() -> Self {
        Window { sheets: Vec::new(), grabber: std::ptr::null_mut(), grabs: false, down: false, looked: None, told: None, watched: None, last: None, time: 0.0 }
    }
}

fn due(at: &mut Option<Instant>, every: u64) -> bool {
    let due = at.is_none_or(|at| at.elapsed() > Duration::from_millis(every));
    if due {
        *at = Some(Instant::now());
    }
    due
}

impl Window {
    fn frame(&mut self, snow: &mut Snow, level: u8) {
        let dt = self.last.replace(Instant::now()).map_or(0.016, |at| at.elapsed().as_secs_f32()).clamp(0.001, 0.05);
        snow.from = SOURCE.lock().unwrap().map(|(l, r, b)| (l as f32, r as f32, b as f32));
        self.time += dt;
        // A window with snow on it that is moved lets go of it at once.
        let shaken = snow.piles.iter().any(|(id, p)| *id > 0 && !p.is_bare() && frame_of(*id as HWND).is_none_or(|r| {
            let y = p.edge.base.iter().flatten().next().copied();
            (r.left - ASIDE) as f32 != p.edge.left || (r.right + ASIDE) as f32 != p.edge.right || y.is_some_and(|y| y != r.top as f32)
        }));
        if due(&mut self.looked, 200) || shaken {
            self.look(snow);
        }
        if self.grabber.is_null() {
            self.grabber = grabber();
        }
        self.friend(snow, level);
        let mut p = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut p) };
        let down = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0;
        let pressed = pressed(PRESSED.take(), self.grabs, self.down, down);
        snow.step(dt, self.time, level, Hand { x: p.x as f32, y: p.y as f32, pressed, down });
        // While the button is down it stays as it is: hidden before the press
        // has reached it, it would never hear of that.
        let grabs = snow.held.is_some() || if down { self.grabs } else { snow.takes(p.x as f32, p.y as f32) };
        (self.down, snow.near) = (down, grabs);
        unsafe {
            if grabs {
                SetWindowPos(self.grabber, HWND_TOPMOST, p.x - GRAB / 2, p.y - GRAB / 2, GRAB, GRAB, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            } else if self.grabs {
                ShowWindow(self.grabber, SW_HIDE);
            }
        }
        self.grabs = grabs;
        for s in &mut self.sheets {
            s.draw(snow);
        }
        snow.piles.values_mut().for_each(|p| p.new = None);
    }

    /// Where screens, windows and clocks are now.
    fn look(&mut self, snow: &mut Snow) {
        let rects: Vec<RECT> = screens().iter().map(|s| s.rect).collect();
        let same = rects.len() == snow.screens.len() && rects.iter().zip(&snow.screens).all(|(r, s)| (r.left, r.top, r.right, r.bottom) == (s.left, s.top, s.right, s.bottom));
        if !same {
            self.close();
            self.sheets = rects.iter().filter_map(|&rect| {
                // Without pixels there is no window either.
                let plate = Plate::new(STEP, STEP)?;
                let part = RECT { left: rect.left, top: rect.bottom - STEP, right: rect.left + STEP, bottom: rect.bottom };
                Some(Sheet { screen: rect, window: film(), plate, rect: part, filled: Instant::now(), moved: Vec::new(), flurry: None, failed: 0, fell: Instant::now(), snowed: Instant::now() })
            }).collect();
            for s in &mut self.sheets {
                let all = RECT { left: 0, top: 0, right: s.plate.width, bottom: s.plate.height };
                s.plate.fill(all, |_, _| [0.0; 4]);
                s.plate.show_part(s.window, (s.rect.left, s.rect.top), &all);
                unsafe { ShowWindow(s.window, SW_SHOWNOACTIVATE) };
            }
            snow.screens = rects.clone();
            snow.piles.values_mut().filter(|p| !p.heights.is_empty()).for_each(|p| p.new = Some((0, p.heights.len() - 1)));
        }
        let clocks = CLOCKS.lock().unwrap().clone();
        let before: Vec<RECT> = snow.piles.values().filter(|p| !p.is_bare()).filter_map(whole).collect();
        let was: Vec<isize> = snow.piles.iter().filter(|(_, p)| !p.is_bare()).map(|(id, _)| *id).collect();
        let edges = edges(&rects, &clocks);
        if was.iter().any(|id| edges.get(id) != Some(&snow.piles[id].edge)) {
            // What was drawn there goes with it.
            for s in &mut self.sheets {
                let own: Vec<RECT> = before.iter().filter_map(|r| s.clip(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32)).collect();
                s.moved.extend(own.into_iter().map(|r| (r, STALE)));
            }
        }
        snow.lay(edges);
        for s in &self.sheets {
            for window in [Some(s.window), s.flurry.as_ref().map(|f| f.window)].into_iter().flatten() {
                unsafe { SetWindowPos(window, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
            }
        }
    }

    /// Mishmish hears where he can play, and where he does he takes some.
    fn friend(&mut self, snow: &mut Snow, level: u8) {
        if due(&mut self.told, 4000) {
            let (at, much) = snow.heap();
            crate::friend::snow(at.filter(|_| level > 0), much);
        }
        if due(&mut self.watched, 300) {
            if let Some([x, y]) = crate::friend::scoops() {
                snow.scoop(x as f32, y as f32);
            }
        }
    }

    fn close(&mut self) {
        for s in self.sheets.drain(..) {
            unsafe { DestroyWindow(s.window) };
        }
    }

    fn end(&mut self) {
        self.close();
        if !self.grabber.is_null() {
            unsafe { DestroyWindow(std::mem::replace(&mut self.grabber, std::ptr::null_mut())) };
        }
    }
}

// ================= how it looks =================
/// How far it hangs down over its edge.
const HANGS: f32 = 9.0;

/// So wide is a strip, in pixels.
const STRIP: i32 = 64;
/// A plate gets larger by so many pixels at once.
const STEP: i32 = 256;

/// All that a pile can be drawn in, on the desktop.
fn whole(p: &Pile) -> Option<RECT> {
    part(p, 0, p.heights.len().checked_sub(1)?)
}

fn part(p: &Pile, from: usize, to: usize) -> Option<RECT> {
    // The neighbors are drawn with them: it is soft from column to column.
    let (from, to) = (from.saturating_sub(4), (to + 4).min(p.heights.len() - 1));
    let all = p.edge.base[from..=to].iter().flatten();
    let (top, low) = (all.clone().copied().reduce(f32::min)?, all.copied().reduce(f32::max)?);
    let left = p.edge.left;
    Some(RECT { left: (left + from as f32 * CELL) as i32 - 2, top: (top - HIGH) as i32 - 3, right: (left + (to + 1) as f32 * CELL) as i32 + 2, bottom: (low + HANGS) as i32 + 3 })
}

fn meets(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

impl Sheet {
    /// From the desktop to this picture, as far as it is on it.
    fn clip(&self, l: f32, t: f32, r: f32, b: f32) -> Option<RECT> {
        let (left, top) = (self.rect.left as f32, self.rect.top as f32);
        let out = RECT { left: ((l - left).floor() as i32).max(0), top: ((t - top).floor() as i32).max(0), right: ((r - left).ceil() as i32).min(self.plate.width), bottom: ((b - top).ceil() as i32).min(self.plate.height) };
        (out.right > out.left && out.bottom > out.top).then_some(out)
    }

    /// Whether the card has drawn them.
    fn flakes(&mut self, dots: &[Dot]) -> bool {
        // It may be back, or have a new driver.
        if self.failed > 0 && self.fell.elapsed().as_secs() > 120 {
            self.failed = 0;
        }
        if self.window.is_null() || self.failed > 2 {
            return false;
        }
        if !dots.is_empty() {
            self.snowed = Instant::now();
        } else if self.snowed.elapsed().as_secs() > 20 {
            // Its memory is for others then.
            self.flurry = None;
        }
        if self.flurry.is_none() && dots.is_empty() {
            return true;
        }
        let drawn = (|| {
            let flurry = match &mut self.flurry {
                Some(f) => f,
                none => none.insert(Flurry::new(self.screen)?),
            };
            flurry.draw(dots)
        })();
        if drawn.is_err() {
            // The card was taken away, or there is none.
            (self.failed, self.fell) = (self.failed + 1, Instant::now());
            self.flurry = None;
        }
        drawn.is_ok()
    }

    /// Makes the plate as large as it has to be, and says so if it is another
    /// one: nothing is on it then.
    fn fit(&mut self, snow: &Snow, all: bool) {
        if self.window.is_null() {
            return;
        }
        let s = self.screen;
        let lie = snow.piles.values().filter_map(|p| {
            let there = |h: &f32| *h > 0.0;
            part(p, p.heights.iter().position(there)?, p.heights.iter().rposition(there)?)
        });
        let round = |x: f32, y: f32, aside: f32, up: f32, down: f32| RECT { left: (x - aside) as i32 - 6, top: (y - up) as i32 - 6, right: (x + aside) as i32 + 6, bottom: (y + down) as i32 + 6 };
        let balls = snow.balls.iter().map(|b| round(b.x, b.y, b.r * 1.1, b.r * 1.1, b.r * 1.1));
        let men = snow.men.iter().map(|m| round(m.x, m.y, m.parts[0].max(m.parts[1]) * 1.9, m.high(), 2.0));
        let need = lie.chain(balls).chain(men).filter(|r| meets(r, &s)).chain(all.then_some(s)).reduce(|a, b| RECT { left: a.left.min(b.left), top: a.top.min(b.top), right: a.right.max(b.right), bottom: a.bottom.max(b.bottom) });
        let area = |r: &RECT| (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
        let has = self.rect;
        // In steps, so that it isn't a new one for every flake.
        let want = need.map_or(RECT { left: s.left, top: s.bottom - STEP, right: s.left + STEP, bottom: s.bottom }, |r| {
            let low = |v: i32, from: i32| from + (v.max(from) - from) / STEP * STEP;
            let high = |v: i32, from: i32, to: i32| (from + ((v - from).max(1) + STEP - 1) / STEP * STEP).min(to);
            RECT { left: low(r.left, s.left), top: low(r.top, s.top), right: high(r.right, s.left, s.right), bottom: high(r.bottom, s.top, s.bottom) }
        });
        let holds = want.left >= has.left && want.top >= has.top && want.right <= has.right && want.bottom <= has.bottom;
        if need.is_none() && area(&has) <= area(&want) {
            return;
        }
        if area(&want) * 2 > area(&has) {
            self.filled = Instant::now();
        }
        // Smaller only after a while: a ball that was up there comes again.
        if holds && self.filled.elapsed().as_secs() < 5 {
            return;
        }
        let Some(plate) = Plate::new(want.right - want.left, want.bottom - want.top) else { return };
        (self.plate, self.rect, self.filled) = (plate, want, Instant::now());
        self.moved = vec![(RECT { left: 0, top: 0, right: self.plate.width, bottom: self.plate.height }, STALE)];
    }

    /// Where something round is.
    fn place(&self, x: f32, y: f32, r: f32) -> Option<RECT> {
        self.clip(x - r - 2.0, y - r - 2.0, x + r + 2.0, y + r + 2.0)
    }

    fn draw(&mut self, snow: &Snow) {
        // All that is small, for the card from the corner of the screen.
        let small = || snow.lumps.iter().map(|l| (l.x, l.y, l.r(), l.x * 0.05, 1.0)).chain(snow.flakes.iter().map(|f| (f.x, f.y, f.size, f.turn + f.y * 0.02, 0.45 + 0.25 * f.size))).chain(snow.spray.iter().map(|s| (s.x, s.y, s.size, s.left * 9.0, (s.left * 3.0).min(0.9))));
        let s = self.screen;
        let dots: Vec<Dot> = small().filter(|d| d.0 > s.left as f32 - 12.0 && d.0 < s.right as f32 + 12.0 && d.1 > s.top as f32 - 12.0 && d.1 < s.bottom as f32 + 12.0).map(|(x, y, r, turn, much)| Dot { x: x - s.left as f32, y: y - s.top as f32, r, turn, much }).collect();
        let card = self.flakes(&dots);
        self.fit(snow, !card);
        let at = (self.rect.left as f32, self.rect.top as f32);
        // Else by the strips of the plate they are in.
        let small: Vec<(RECT, Dot)> = if card { Vec::new() } else { small().filter_map(|(x, y, r, turn, much)| Some((self.place(x, y, r * 1.4)?, Dot { x: x - at.0, y: y - at.1, r, turn, much }))).collect() };
        let mut strips: Vec<Vec<usize>> = vec![Vec::new(); (self.plate.width / STRIP + 1) as usize];
        for (i, (r, _)) in small.iter().enumerate() {
            (r.left / STRIP..=r.right / STRIP).for_each(|n| strips[n as usize].push(i));
        }
        let balls: Vec<(RECT, &Ball, bool)> = snow.balls.iter().enumerate().filter_map(|(i, b)| Some((self.place(b.x, b.y, b.r * 1.06)?, b, snow.held == Some(Held::Ball(i))))).collect();
        let men: Vec<(RECT, &Man)> = snow.men.iter().filter_map(|m| {
            let aside = m.parts[0].max(m.parts[1]) * 1.9 + 4.0;
            Some((self.clip(m.x - aside, m.y - m.high() - 4.0, m.x + aside, m.y + 3.0)?, m))
        }).collect();
        let piles: Vec<(RECT, &Pile)> = snow.piles.values().filter(|p| !p.is_bare()).filter_map(|p| { let r = whole(p)?; Some((self.clip(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32)?, p)) }).collect();
        let of = |b: &(RECT, &Ball, bool)| (b.0, [b.1.x, b.1.y, b.1.r, b.1.turn, b.1.seed, b.2 as u8 as f32]);
        // From then on nothing about it is new.
        let man = |m: &(RECT, &Man)| (m.0, [m.1.x, m.1.y, m.1.high(), m.1.tilt, m.1.age.min(3.0), m.1.warm.min(3.0)]);
        let moved: Vec<(RECT, [f32; 6])> = small.iter().map(|s| (s.0, STALE)).chain(balls.iter().map(of)).chain(men.iter().map(man)).collect();
        let new: Vec<RECT> = snow.piles.values().filter_map(|p| { let (a, b) = p.new?; let r = part(p, a, b)?; self.clip(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32) }).collect();
        // Only where something is new, and there all of it.
        let other = |all: &[(RECT, [f32; 6])], than: &[(RECT, [f32; 6])]| all.iter().filter(|a| !than.iter().any(|b| a.1 == b.1)).map(|a| a.0).collect::<Vec<_>>();
        let changed: Vec<RECT> = if small.is_empty() { [other(&self.moved, &moved), other(&moved, &self.moved), new].concat() } else { self.moved.iter().chain(&moved).map(|m| m.0).chain(new).collect() };
        let to = &mut self.plate;
        for r in &changed {
            to.fill(*r, |_, _| [0.0; 4]);
            men.iter().filter(|m| meets(&m.0, r)).for_each(|m| draw_man(to, r, m.1, at));
            balls.iter().filter(|b| !b.2 && meets(&b.0, r)).for_each(|b| draw_ball(to, r, b.1, at));
            piles.iter().filter(|p| meets(&p.0, r)).for_each(|p| draw_pile(to, r, p.1, at));
            for n in r.left / STRIP..=r.right / STRIP {
                // One that is in two strips is drawn once.
                for (_, s) in strips[n as usize].iter().map(|i| &small[*i]).filter(|(own, _)| n == (own.left / STRIP).max(r.left / STRIP) && meets(own, r)) {
                    draw_speck(to, r, (s.x, s.y), s.r, s.turn, s.much);
                }
            }
            balls.iter().filter(|b| b.2 && meets(&b.0, r)).for_each(|b| draw_ball(to, r, b.1, at));
        }
        // A call for every flake would cost far more than a few larger parts.
        for r in &together(changed.into_iter()) {
            to.show_part(self.window, (self.rect.left, self.rect.top), r);
        }
        self.moved = moved;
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

/// What `to` covers of what is below it.
fn over(to: [f32; 4], below: [f32; 4]) -> [f32; 4] {
    let rest = 1.0 - to[3] / 255.0;
    std::array::from_fn(|i| to[i] + below[i] * rest)
}

/// Only inside of `clip`.
fn lay(to: &mut Plate, clip: &RECT, [l, t, r, b]: [f32; 4], color: impl Fn(f32, f32) -> [f32; 4]) {
    let area = [l.floor().max(clip.left as f32), t.floor().max(clip.top as f32), r.min(clip.right as f32), b.min(clip.bottom as f32)];
    if area[2] > area[0] && area[3] > area[1] {
        to.lay(area, color);
    }
}

const WHITE: f32 = 236.0;
const GRAIN: usize = 256;

/// How much darker the snow is at a place: soft clouds with a grain in them,
/// as if it were rubbed on paper. It repeats.
fn grain(x: f32, y: f32) -> f32 {
    static ALL: OnceLock<Vec<f32>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut dice = Dice(77);
        let mut soft = |n: usize| {
            let dots: Vec<f32> = (0..n * n).map(|_| dice.roll(0.0, 1.0)).collect();
            move |x: usize, y: usize| {
                let of = |v: usize| { let v = v as f32 * n as f32 / GRAIN as f32; (v as usize, smooth(0.0, 1.0, v.fract())) };
                let ((i, a), (j, b)) = (of(x), of(y));
                let at = |i: usize, j: usize| dots[(j % n) * n + i % n];
                (at(i, j) * (1.0 - a) + at(i + 1, j) * a) * (1.0 - b) + (at(i, j + 1) * (1.0 - a) + at(i + 1, j + 1) * a) * b
            }
        };
        let (wide, fine) = (soft(5), soft(13));
        let mut dots = Dice(991);
        (0..GRAIN * GRAIN).map(|i| {
            let (x, y) = (i % GRAIN, i / GRAIN);
            let cloud = smooth(0.42, 0.72, 0.65 * wide(x, y) + 0.35 * fine(x, y));
            let dot = dots.roll(0.0, 1.0);
            cloud * (4.0 + if dot > 0.45 { 9.0 * dot } else { 0.0 }) + 2.5 * dot
        }).collect()
    });
    let of = |v: f32| (v.floor() as i32).rem_euclid(GRAIN as i32) as usize;
    all[of(y) * GRAIN + of(x)]
}

fn draw_pile(to: &mut Plate, clip: &RECT, p: &Pile, (left, top): (f32, f32)) {
    let n = p.heights.len();
    // Soft hills: each column with its neighbors on the same edge.
    let first = ((clip.left as f32 + left - p.edge.left) / CELL).floor().max(0.0) as usize;
    let first = first.saturating_sub(2).min(n - 1);
    let last = (((clip.right as f32 + left - p.edge.left) / CELL).ceil().max(0.0) as usize + 2).min(n - 1);
    let soft: Vec<f32> = (first..=last).map(|i| {
        let (mut sum, mut all) = (p.heights[i] * 3.0, 3.0);
        for (side, weight) in [(-1i32, 2.0), (1, 2.0), (-2, 1.0), (2, 1.0)] {
            let j = i as i32 + side;
            if j >= 0 && (j as usize) < n && p.joins(i, j as usize) {
                (sum, all) = (sum + p.heights[j as usize] * weight, all + weight);
            }
        }
        sum / all
    }).collect();
    // For every pixel from the left: its upper and lower line, and how much of
    // it there is.
    let from = clip.left.max((p.edge.left - left) as i32 - 1);
    let until = clip.right.min((p.edge.left - left + n as f32 * CELL) as i32 + 1);
    let lines: Vec<[f32; 3]> = (from..until).map(|px| {
        let x = px as f32 + 0.5 + left - p.edge.left;
        let k = x / CELL - 0.5;
        let i = (k.round().max(0.0) as usize).clamp(first, last);
        let Some(base) = p.edge.base[i] else { return [0.0; 3] };
        // To the column on the other side of this pixel.
        let j = (if k < i as f32 { i.saturating_sub(1) } else { i + 1 }).clamp(first, last);
        let t = (k - i as f32).abs().min(1.0);
        let joins = i == j || p.joins(i, j);
        let (hi, hj) = (soft[i - first], if joins { soft[j - first] } else { soft[i - first] });
        let mut h = hi + (hj - hi) * t;
        let base = if joins { base + (p.edge.base[j].unwrap_or(base) - base) * t } else { base };
        // Round where the edge ends.
        let inside = (x - (i as f32 + 0.5) * CELL).abs();
        let end = if p.ends[i] > CELL { p.ends[i] + if p.ends[j] > p.ends[i] { inside } else { -inside } } else { p.ends[i] + if joins && i != j { inside } else { -inside } };
        let round = (h * 0.8).clamp(1.0, 15.0);
        let bow = (1.0 - (1.0 - (end / round).clamp(0.0, 1.0)).powi(2)).sqrt();
        h *= bow;
        // It hangs down in waves, more where there is more.
        let world = p.edge.left + x;
        let wave = 0.62 + 0.24 * (world * 0.043).sin() + 0.14 * (world * 0.101 + 1.7).sin();
        let hangs = (h * 0.34).min(HANGS) * wave;
        [base - top - h, base - top + hangs, (h / 1.2).min(1.0)]
    }).collect();
    let Some(high) = lines.iter().filter(|l| l[2] > 0.0).map(|l| l[0]).reduce(f32::min) else { return };
    let low = lines.iter().map(|l| l[1]).fold(high, f32::max);
    lay(to, clip, [from as f32, high - 2.0, until as f32, low + 2.0], |x, y| {
        let [a, b, much] = lines[((x - from as f32) as usize).min(lines.len() - 1)];
        if much <= 0.0 || y < a - 2.0 || y > b + 2.0 {
            return [0.0; 4];
        }
        let white = (y - a + 0.5).clamp(0.0, 1.0) * (b - y + 0.5).clamp(0.0, 1.0) * much;
        // A breath of shadow around it: on a white window it is seen, too.
        let shade = ink([60.0, 72.0, 92.0], 0.16 * much * (1.0 - ((a - y).max(y - b).max(0.0) / 2.0)).max(0.0));
        if white <= 0.0 {
            return shade;
        }
        let deep = smooth(0.35, 1.0, (y - a) / (b - a).max(1.0)) * 9.0;
        let v = WHITE - grain(x + left, y + top) - deep;
        over(ink([v, v, v - 1.0 + deep * 0.35], white), shade)
    });
}

/// A flake or a piece: small, and with corners.
pub fn draw_speck(to: &mut Plate, clip: &RECT, (x, y): (f32, f32), r: f32, turn: f32, much: f32) {
    let (sin, cos) = turn.sin_cos();
    lay(to, clip, [x - r - 1.5, y - r - 1.5, x + r + 1.5, y + r + 1.5], |px, py| {
        let (dx, dy) = (px - x, py - y);
        let (u, v) = ((dx * cos + dy * sin).abs(), (dy * cos - dx * sin).abs());
        // Between a circle and a square, and flatter to one side.
        let far = (u * 0.92).hypot(v * 1.25).max((u + v) * 0.74);
        let white = (r - far + 0.5).clamp(0.0, 1.0) * much.min(1.0);
        let shade = (r + 0.9 - far).clamp(0.0, 1.0) * 0.14 * much.min(1.0);
        over(ink([234.0, 234.0, 233.0], white), ink([60.0, 72.0, 92.0], shade))
    });
}

/// A ball is never quite round.
fn bulge(turn: f32, seed: f32) -> f32 {
    1.0 + 0.020 * (3.0 * turn + seed).sin() + 0.013 * (5.0 * turn + seed * 2.3).sin() + 0.007 * (8.0 * turn + seed * 1.1).sin()
}

fn draw_round(to: &mut Plate, clip: &RECT, (x, y): (f32, f32), r: f32, turn: f32, seed: f32) {
    let (sin, cos) = turn.sin_cos();
    let most = r * 1.05 + 2.0;
    lay(to, clip, [x - most, y - most, x + most, y + most], |px, py| {
        let (dx, dy) = (px - x, py - y);
        let far = dx.hypot(dy);
        if far > most {
            return [0.0; 4];
        }
        let edge = if far > r * 0.9 { r * bulge(dy.atan2(dx) - turn, seed) } else { r };
        let white = (edge - far + 0.5).clamp(0.0, 1.0);
        let shade = ink([60.0, 72.0, 92.0], 0.16 * (1.0 - (far - edge).max(0.0) / 2.0).max(0.0));
        // The grain turns with it, the light doesn't.
        let own = grain(dx * cos + dy * sin + seed * 31.0, dy * cos - dx * sin + seed * 17.0);
        let dark = smooth(0.25, 1.0, (dx * 0.45 + dy * 0.9) / r) * 17.0;
        let v = WHITE - own - dark;
        over(ink([v, v, v - 1.0 + dark * 0.4], white), shade)
    });
}

fn draw_ball(to: &mut Plate, clip: &RECT, b: &Ball, (left, top): (f32, f32)) {
    draw_round(to, clip, (b.x - left, b.y - top), b.r, b.turn, b.seed);
}

/// From one point to another, thinner or wider to its end.
fn draw_line(to: &mut Plate, clip: &RECT, (ax, ay): (f32, f32), (bx, by): (f32, f32), (wa, wb): (f32, f32), color: [f32; 3]) {
    let (dx, dy) = (bx - ax, by - ay);
    let all = (dx * dx + dy * dy).max(0.001);
    let w = wa.max(wb) + 1.0;
    lay(to, clip, [ax.min(bx) - w, ay.min(by) - w, ax.max(bx) + w + 1.0, ay.max(by) + w + 1.0], |x, y| {
        let t = (((x - ax) * dx + (y - ay) * dy) / all).clamp(0.0, 1.0);
        let far = (x - ax - dx * t).hypot(y - ay - dy * t);
        ink(color, (wa + (wb - wa) * t - far + 0.5).clamp(0.0, 1.0))
    });
}

/// Its arms come first, then its eyes and buttons, and the nose at last.
fn draw_man(to: &mut Plate, clip: &RECT, m: &Man, (left, top): (f32, f32)) {
    let all: Vec<_> = m.balls().into_iter().map(|(x, y, r)| (x - left, y - top, r)).collect();
    // Its arms are at the ball below its head.
    let ((hx, hy, r), (bx, by, body)) = (all[all.len() - 1], all[all.len() - 2]);
    let (arms, eyes, nose) = (smooth(0.35, 0.95, m.age), smooth(0.85, 1.15, m.age), smooth(1.10, 1.60, m.age));
    let (twig, coal, carrot) = ([92.0, 84.0, 78.0], [52.0, 52.0, 54.0], [226.0, 122.0, 74.0]);
    for side in [-1.0f32, 1.0] {
        let thick = (body * 0.045).max(0.7);
        let at = (bx + side * body * 0.84, by - body * 0.12);
        let end = (at.0 + side * body * 0.60 * arms, at.1 - body * (0.42 + 0.06 * side * m.seed.sin()) * arms);
        if arms > 0.0 {
            draw_line(to, clip, at, end, (thick * 1.2, thick), twig);
            // Two fingers.
            let k = smooth(0.6, 1.0, arms) * body * 0.20;
            let joint = (at.0 + (end.0 - at.0) * 0.66, at.1 + (end.1 - at.1) * 0.66);
            draw_line(to, clip, joint, (joint.0 + side * k * 1.1, joint.1 + k * 0.10), (thick, thick * 0.7), twig);
            draw_line(to, clip, joint, (joint.0 + side * k * 0.10, joint.1 - k * 1.2), (thick, thick * 0.7), twig);
        }
    }
    for (i, (x, y, r)) in all.iter().enumerate() {
        draw_round(to, clip, (*x, *y), *r, 0.0, m.seed + 5.0 * i as f32);
    }
    let look = m.side * r * 0.10;
    let dot = |to: &mut Plate, x: f32, y: f32, size: f32| draw_line(to, clip, (x, y), (x, y), (size, size), coal);
    if eyes > 0.0 {
        for side in [-1.0f32, 1.0] {
            dot(to, hx + look + side * r * 0.30, hy - r * 0.20 + m.tilt * side * r * 0.3, (r * 0.095).max(0.8) * eyes);
        }
        for i in 0..3 {
            dot(to, bx + look * 0.6, by - body * (0.42 - 0.30 * i as f32), (body * 0.055).max(0.7) * eyes);
        }
    }
    // With three of them it is a tall one, and wears a scarf.
    let scarf = if all.len() > 2 { smooth(0.4, 1.0, m.warm) } else { 0.0 };
    if scarf > 0.0 {
        let (red, dark) = ([222.0, 112.0, 80.0], [196.0, 90.0, 62.0]);
        let (y, wide, thick) = (hy + r * 0.80, r * 0.74 * scarf, (r * 0.17).max(1.4));
        let knot = (hx + m.side * r * 0.30, y + thick * 0.4);
        let end = (knot.0 + m.side * r * 0.16, knot.1 + r * 0.95 * smooth(0.7, 1.4, m.warm));
        draw_line(to, clip, knot, end, (thick * 0.95, thick * 1.25), dark);
        draw_line(to, clip, (hx - wide, y - r * 0.06), (hx, y + r * 0.05), (thick * 0.9, thick), red);
        draw_line(to, clip, (hx, y + r * 0.05), (hx + wide, y - r * 0.06), (thick, thick * 0.9), red);
    }
    if nose > 0.0 {
        let root = (hx + look, hy + r * 0.10);
        draw_line(to, clip, root, (root.0 + m.side * r * 0.62 * nose, root.1 + r * 0.06), ((r * 0.12).max(1.0), (r * 0.035).max(0.4)), carrot);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const AWAY: Hand = Hand { x: -900.0, y: -900.0, pressed: false, down: false };

    fn ground() -> (isize, Edge) {
        (-1, Edge::flat(0, 800, 560, &[(0, 800)]))
    }

    fn flat() -> Snow {
        let mut s = Snow::new(7);
        s.screens = vec![RECT { left: 0, top: 0, right: 800, bottom: 600 }];
        s.lay([ground()].into());
        s
    }

    fn fill(s: &mut Snow, id: isize, h: f32) {
        let p = s.piles.get_mut(&id).unwrap();
        (0..p.heights.len()).for_each(|i| p.heights[i] = if p.edge.base[i].is_some() { h.min(p.most(i)) } else { 0.0 });
    }

    /// Everything there is, in pixels of area.
    fn all(s: &Snow) -> f32 {
        s.piles.values().flat_map(|p| &p.heights).sum::<f32>() * CELL + s.lumps.iter().map(|l| l.much).sum::<f32>()
    }

    fn on(s: &Snow, id: isize) -> f32 {
        s.piles[&id].heights.iter().sum::<f32>() * CELL
    }

    fn rests(s: &mut Snow, secs: f32) {
        (0..(secs * 60.0) as usize).for_each(|n| s.step(1.0 / 60.0, n as f32 / 60.0, 1, AWAY));
    }

    #[test]
    fn it_comes_from_notchi_and_lies_in_soft_hills() {
        let mut s = flat();
        s.step(0.016, 0.0, 3, AWAY);
        assert!(s.flakes.is_empty(), "nothing without Notchi");
        s.from = Some((340.0, 460.0, 40.0));
        for n in 0..4000 {
            s.step(1.0 / 60.0, n as f32 / 60.0, 3, AWAY);
            assert!(s.flakes.iter().all(|f| f.y >= 36.0));
        }
        let p = &s.piles[&-1];
        assert!(on(&s, -1) > 2500.0 && p.heights.iter().all(|h| (0.0..=HIGH).contains(h)));
        assert!(p.heights.windows(2).all(|w| (w[0] - w[1]).abs() < 6.0), "{:?}", p.heights);
        assert!(p.heights[100] > 5.0 * p.heights[2], "most of it below Notchi: {:?}", p.heights);
    }

    #[test]
    fn what_lay_on_a_window_that_moves_lies_on_the_ground() {
        let mut s = flat();
        let window = |x: i32, y: i32| (5isize, Edge::flat(x, x + 200, y, &[(x, x + 200)]));
        s.lay([ground(), window(100, 200)].into());
        fill(&mut s, 5, 20.0);
        let before = all(&s);
        s.lay([ground(), window(100, 200)].into());
        assert!(s.lumps.is_empty(), "nothing has moved");
        // Made wider to the right it keeps its snow.
        s.lay([ground(), (5, Edge::flat(100, 380, 200, &[(100, 380)]))].into());
        assert!(s.lumps.is_empty() && on(&s, 5) == before);
        s.lay([ground(), window(260, 200)].into());
        assert!(on(&s, 5) == 0.0 && s.lumps.len() > 50);
        assert!((all(&s) / before - 1.0).abs() < 0.15, "{} of {before}", all(&s));
        // It was moved far to the side: all of it goes past it.
        s.lay([ground(), window(560, 200)].into());
        rests(&mut s, 4.0);
        assert!(s.lumps.is_empty() && on(&s, -1) > before * 0.8, "{} of {before}", on(&s, -1));
        // Closed, the same.
        fill(&mut s, 5, 20.0);
        s.lay([ground()].into());
        assert!(!s.lumps.is_empty());
    }

    #[test]
    fn it_lies_on_the_digits_of_the_clock_and_falls_off_them() {
        let mut tops = vec![i32::MAX; 200];
        tops[20..80].fill(300);
        tops[120..180].fill(320);
        let clock = |tops: &[i32], over: &[RECT]| (CLOCK, Edge::of(300, tops, over));
        let mut s = flat();
        s.lay([ground(), clock(&tops, &[])].into());
        s.from = Some((300.0, 500.0, 40.0));
        for n in 0..12000 {
            s.step(1.0 / 60.0, n as f32 / 60.0, 3, AWAY);
        }
        let p = &s.piles[&CLOCK];
        assert!(p.heights[12] > 8.0 && p.heights[37] > 8.0 && p.heights[25] == 0.0, "{:?}", p.heights);
        assert!(p.heights[5] < p.heights[12], "round at its end");
        assert!(on(&s, -1) > 1000.0, "what has no room falls off");
        // Another minute: one digit is gone, the other one keeps its snow.
        let (kept, falls) = (p.heights[12], s.lumps.len());
        tops[120..180].fill(i32::MAX);
        s.lay([ground(), clock(&tops, &[])].into());
        assert!(s.piles[&CLOCK].heights[12] == kept && s.piles[&CLOCK].heights[37] == 0.0 && s.lumps.len() > falls);
        // A window over it.
        s.lay([ground(), clock(&tops, &[RECT { left: 0, top: 100, right: 700, bottom: 500 }])].into());
        assert!(on(&s, CLOCK) == 0.0);
    }

    fn sweep(s: &mut Snow, from: f32, to: f32, y: f32) {
        let n = ((to - from).abs() / 9.0) as usize;
        for i in 0..=n {
            s.step(1.0 / 60.0, 0.0, 1, Hand { x: from + (to - from) * i as f32 / n as f32, y, ..Hand::default() });
        }
    }

    #[test]
    fn the_mouse_rolls_a_ball_that_grows_with_the_snow_it_gathers() {
        let mut s = flat();
        fill(&mut s, -1, 20.0);
        let before = all(&s);
        sweep(&mut s, 100.0, 220.0, 548.0);
        assert_eq!(s.balls.len(), 1);
        let small = s.balls[0].r;
        sweep(&mut s, 220.0, 480.0, 548.0);
        assert!(s.balls.len() == 1 && s.balls[0].r > small + 4.0, "from {small} to {}", s.balls[0].r);
        assert!(all(&s) < before - 1000.0);
        let p = &s.piles[&-1];
        assert!(p.heights[60] >= 1.0 && p.heights[60] < 9.0 && p.heights[190] > 15.0, "a thin layer behind it: {:?}", &p.heights[40..80]);
        // It comes to rest, and stays as it is while it snows.
        rests(&mut s, 12.0);
        assert!(s.balls.len() == 1 && s.balls[0].vx == 0.0 && s.balls[0].lies && s.balls[0].r <= LARGE);
    }

    fn placed(s: &mut Snow, x: f32, r: f32) {
        let mut b = s.ball(x, 560.0 - r, r);
        b.lies = true;
        s.balls.push(b);
    }

    #[test]
    fn a_press_on_a_ball_is_never_lost() {
        // Heard in time, seen in time, and neither for one that began elsewhere.
        assert!(pressed(true, false, true, true) && pressed(false, true, false, true));
        assert!(!pressed(false, true, true, true) && !pressed(false, false, false, true) && !pressed(false, true, false, false));
    }

    #[test]
    fn a_ball_waits_for_the_hand_that_comes_for_it() {
        for speed in [250.0f32, 600.0, 1400.0] {
            let mut s = flat();
            placed(&mut s, 400.0, 18.0);
            rests(&mut s, 0.3);
            // The hand comes fast, slows down over half a second, and presses.
            let (mut x, mut v) = (400.0 - speed * 0.4, speed);
            for n in 0..70 {
                if n > 22 {
                    // It goes to where the ball is by then.
                    v = ((s.balls[0].x - x) * 6.0).clamp(-speed, speed);
                }
                x += v / 60.0;
                s.step(1.0 / 60.0, 0.0, 1, Hand { x, y: 542.0, ..Hand::default() });
            }
            assert!(s.takes(x, 542.0), "{speed}: the hand at {x}, the ball at {}", s.balls[0].x);
            s.step(1.0 / 60.0, 0.0, 1, Hand { x, y: 542.0, pressed: true, down: true });
            assert_eq!(s.held, Some(Held::Ball(0)));
            for n in 0..30 {
                s.step(1.0 / 60.0, 0.0, 1, Hand { x, y: 542.0 - 6.0 * n as f32, pressed: false, down: true });
            }
            assert!(s.balls[0].y < 400.0, "it comes along");
        }
    }

    #[test]
    fn a_little_snow_is_no_ball_later_on() {
        let mut s = flat();
        s.carried = 60.0;
        rests(&mut s, 5.0);
        assert!(s.carried == 0.0);
        // Pushed over an edge, it falls down there and doesn't fly away.
        let mut b = s.ball(400.0, 200.0, 12.0);
        (b.vx, b.pushed) = (2600.0, true);
        s.balls.push(b);
        s.roll(0.016);
        assert!(s.balls[0].vx <= 420.0);
    }

    #[test]
    fn two_balls_on_each_other_are_a_snowman() {
        let mut s = flat();
        placed(&mut s, 200.0, 20.0);
        placed(&mut s, 300.0, 13.0);
        rests(&mut s, 0.5);
        let hand = |x: f32, y: f32, pressed, down| Hand { x, y, pressed, down };
        s.step(0.016, 0.0, 1, hand(300.0, 547.0, true, true));
        assert_eq!(s.held, Some(Held::Ball(1)));
        for i in 0..60 {
            let t = (i as f32 / 40.0).min(1.0);
            s.step(0.016, 0.0, 1, hand(300.0 - 98.0 * t, 547.0 - 75.0 * (t * 2.0).min(1.0), false, true));
        }
        s.step(0.016, 0.0, 1, hand(202.0, 472.0, false, false));
        rests(&mut s, 3.0);
        assert!(s.balls.is_empty() && s.men.len() == 1, "{:?}", s.balls);
        let m = &s.men[0];
        assert!(m.parts == [20.0, 13.0] && (m.y - 560.0).abs() < 0.1 && m.age > 2.0);
        // Its head comes off again.
        let (x, y, _) = m.face();
        s.step(0.016, 0.0, 1, hand(x, y, true, true));
        assert!(s.men.is_empty() && s.balls.len() == 2 && s.held == Some(Held::Ball(1)));
    }

    #[test]
    fn a_third_ball_is_its_head_and_a_fourth_one_is_too_much() {
        let mut s = flat();
        placed(&mut s, 400.0, 20.0);
        for r in [16.0, 12.0] {
            let b = s.ball(402.0, 440.0, r);
            s.balls.push(b);
            rests(&mut s, 2.0);
        }
        assert!(s.balls.is_empty() && s.men.len() == 1 && s.men[0].parts == [20.0, 16.0, 12.0]);
        let b = s.ball(401.0, 400.0, 10.0);
        s.balls.push(b);
        let before = on(&s, -1);
        rests(&mut s, 5.0);
        // Loose snow, no balls, and about as much as the four were.
        assert!(s.men.is_empty() && s.balls.is_empty() && s.lumps.is_empty(), "{} {:?}", s.men.len(), s.balls);
        let (more, all) = (on(&s, -1) - before, PI * (400.0 + 256.0 + 144.0 + 100.0));
        assert!(more > 0.8 * all && more < 1.05 * all, "{more} of {all}");
    }

    #[test]
    fn a_ball_that_is_thrown_bursts_and_its_snow_stays() {
        let mut s = flat();
        fill(&mut s, -1, 14.0);
        let hand = |x: f32, y: f32, pressed, down| Hand { x, y, pressed, down };
        s.step(0.016, 0.0, 1, hand(200.0, 552.0, false, false));
        assert!(s.takes(200.0, 552.0));
        s.step(0.016, 0.0, 1, hand(200.0, 552.0, true, true));
        assert!(matches!(s.held, Some(Held::Ball(0))));
        for i in 0..20 {
            s.step(0.016, 0.0, 1, hand(200.0, 552.0 - 20.0 * i as f32, false, true));
        }
        for i in 0..8 {
            s.step(0.016, 0.0, 1, hand(200.0 + 14.0 * i as f32, 172.0 + 12.0 * i as f32, false, true));
        }
        s.step(0.016, 0.0, 1, hand(312.0, 268.0, false, false));
        assert!(s.held.is_none() && s.balls[0].thrown && s.balls[0].vx > 200.0);
        let before = on(&s, -1);
        rests(&mut s, 3.0);
        assert!(s.balls.is_empty() && s.lumps.is_empty() && on(&s, -1) > before);
    }

    #[test]
    fn what_goes_out_of_the_screen_is_gone() {
        for (vx, vy) in [(3000.0, 0.0), (-3000.0, 0.0), (0.0, -3000.0)] {
            let mut s = flat();
            let mut b = s.ball(400.0, 100.0, 8.0);
            (b.vx, b.vy, b.thrown) = (vx, vy, true);
            s.balls.push(b);
            (0..15).for_each(|_| s.roll(0.033));
            assert!(s.balls.is_empty() && s.lumps.is_empty(), "{vx} {vy}");
        }
    }

    #[test]
    fn it_melts_when_the_weather_changes() {
        let mut s = flat();
        fill(&mut s, -1, HIGH);
        placed(&mut s, 200.0, 20.0);
        (0..60 * 12).for_each(|_| s.step(1.0 / 60.0, 0.0, 0, AWAY));
        assert!(s.is_empty());
    }

    #[test]
    fn a_window_covers_the_edge_below_it_and_mishmish_hears_of_heaps() {
        let r = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        assert_eq!(seen(0, 100, 50, &[r(20, 40, 40, 60), r(70, 0, 200, 90), r(0, 60, 100, 90)]), [(0, 20), (40, 70)]);
        let mut s = flat();
        assert_eq!(s.heap(), (None, 0.0));
        s.piles.get_mut(&-1).unwrap().heights[80..130].fill(20.0);
        let (Some([x, y]), much) = s.heap() else { panic!() };
        assert!((330..510).contains(&x) && y == 560 && much > 0.1 && much < 0.3);
        // Where a window covers it he can't get to it: he hears of the next.
        let mut t = flat();
        t.lay([(-1, Edge::flat(0, 800, 560, &[(0, 360), (440, 800)]))].into());
        t.piles.get_mut(&-1).unwrap().heights[80..120].fill(30.0);
        t.piles.get_mut(&-1).unwrap().heights[10..60].fill(12.0);
        assert!(t.heap().0.is_some());
        s.scoop(x as f32, y as f32);
        assert!(s.piles[&-1].at(x as f32).unwrap().1 < 8.0);
    }

    /// That much snow falls on a clock with this outline: how it looks, and how
    /// high it lies on each column.
    pub fn on_a_clock(tops: &[i32], tall: i32, secs: u32) -> (Vec<u8>, Vec<f32>) {
        let wide = tops.len() as i32;
        let mut s = Snow::new(11);
        s.screens = vec![RECT { left: 0, top: 0, right: wide, bottom: tall + 60 }];
        let tops: Vec<i32> = tops.iter().map(|y| if *y == i32::MAX { *y } else { *y + 40 }).collect();
        s.lay([(CLOCK, Edge::of(0, &tops, &[]))].into());
        s.from = Some((wide as f32 * 0.25, wide as f32 * 0.75, 2.0));
        (0..60 * secs).for_each(|n| s.step(1.0 / 60.0, n as f32 / 60.0, 3, AWAY));
        let mut sheet = Sheet { screen: s.screens[0], rect: s.screens[0], filled: Instant::now(), window: std::ptr::null_mut(), plate: Plate::new(wide, tall + 60).unwrap(), moved: vec![(s.screens[0], STALE)], flurry: None, failed: 0, fell: Instant::now(), snowed: Instant::now() };
        sheet.draw(&s);
        (sheet.plate.bytes(), s.piles[&CLOCK].heights.clone())
    }

    #[test]
    fn a_clear_window_over_the_screen_covers_nothing() {
        let r = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        let screens = [r(0, 0, 5120, 1440), r(1524, -1235, 3720, 0)];
        // NVIDIA's overlay, as it was found over the clock.
        assert!(sheer(&r(0, 0, 5119, 1440), 0x0808_0080, &screens));
        assert!(!sheer(&r(0, 0, 5120, 1440), 0x0020_0100, &screens), "a window");
        assert!(!sheer(&r(100, 100, 900, 700), 0x0808_0080, &screens), "a menu");
    }

    /// The real edges and windows for some seconds; says what it costs.
    #[test]
    #[ignore]
    fn on_the_screen_for_a_moment() {
        let (mut snow, mut screen) = (Snow::new(3), Window::default());
        let r = screens()[0].rect;
        let middle = (r.left + r.right) / 2;
        from(Some((middle - 120, middle + 120, r.top + 40)));
        let far: Vec<f32> = (0..2400).map(|n| n as f32 / 60.0).collect();
        // As if it had snowed for a while.
        screen.look(&mut snow);
        snow.from = Some((middle as f32 - 120.0, middle as f32 + 120.0, r.top as f32 + 40.0));
        far.iter().for_each(|t| snow.step(1.0 / 60.0, *t, 3, AWAY));
        let (begun, mut own, mut n, mut worst) = (Instant::now(), 0.0, 0, 0.0f64);
        while begun.elapsed().as_secs() < 5 {
            let at = Instant::now();
            screen.frame(&mut snow, 3);
            let took = at.elapsed().as_secs_f64();
            (own, worst, n) = (own + took, worst.max(took), n + 1);
            std::thread::sleep(snow.pace(3).saturating_sub(at.elapsed()));
        }
        println!("{n} pictures of {:.2} ms, at most {:.1}, {:.1} % of a core, {} flakes, {} edges, {} screens", own / n as f64 * 1000.0, worst * 1000.0, own / begun.elapsed().as_secs_f64() * 100.0, snow.flakes.len(), snow.piles.len(), screen.sheets.len());
        let rects: Vec<RECT> = screen.sheets.iter().map(|s| s.rect).collect();
        let at = Instant::now();
        (0..20).for_each(|_| drop(edges(&rects, &[])));
        println!("edges {:.2} ms", at.elapsed().as_secs_f64() * 50.0);
        screen.end();
    }

    /// Needs a screen: the plate has room for all that lies, and lets it go.
    #[test]
    #[ignore]
    fn the_plate_is_as_large_as_what_lies_there() {
        let (mut snow, mut screen) = (Snow::new(5), Window::default());
        screen.look(&mut snow);
        let s = screen.sheets[0].screen;
        snow.piles.clear();
        let y = s.bottom - 48;
        snow.lay([(-1, Edge::flat(s.left, s.right, y, &[(s.left, s.right)]))].into());
        snow.piles.get_mut(&-1).unwrap().heights[200..300].fill(20.0);
        snow.piles.get_mut(&-1).unwrap().touched(200);
        let sheet = &mut screen.sheets[0];
        let wet = |sheet: &mut Sheet| sheet.plate.pixels().iter().filter(|p| p[3] > 200).count();
        sheet.draw(&snow);
        assert!(sheet.plate.height <= 2 * STEP && sheet.plate.width <= 4 * STEP, "{} {}", sheet.plate.width, sheet.plate.height);
        let (lay, at) = (wet(sheet), sheet.rect);
        assert!(lay > 100 * 4 * 15, "{lay}");
        // A ball far above, and to the side.
        let b = snow.ball((s.left + 100) as f32, (s.top + 100) as f32, 20.0);
        snow.balls.push(b);
        sheet.draw(&snow);
        assert!(sheet.rect.top <= s.top + 80 && sheet.rect.left <= s.left + 80);
        assert!(wet(sheet) > lay + 1000 && wet(sheet) < lay + 1500, "all of it is on the new one: {}", wet(sheet));
        snow.balls.clear();
        sheet.draw(&snow);
        assert!(wet(sheet) == lay);
        sheet.filled = Instant::now() - Duration::from_secs(9);
        sheet.draw(&snow);
        assert!((sheet.rect.left, sheet.rect.top) == (at.left, at.top) && wet(sheet) == lay);
        println!("{} KB for the snow, {} KB for all of the screen", sheet.plate.width * sheet.plate.height * 4 / 1024, (s.right - s.left) * (s.bottom - s.top) * 4 / 1024);
        screen.end();
    }

    /// The card draws them as the processor does.
    #[test]
    #[ignore]
    fn the_card_draws_the_same_flakes() {
        let dots: Vec<Dot> = (0..60).map(|i| Dot { x: 14.0 + (i % 12) as f32 * 24.3, y: 14.0 + (i / 12) as f32 * 24.7, r: [0.8, 1.2, 2.0, 3.3, 5.8][i / 12], turn: i as f32 * 0.4, much: if i % 2 == 0 { 1.0 } else { 0.5 } }).collect();
        let card = crate::flurry::pixels(300, 130, &dots).unwrap();
        let mut plate = Plate::new(300, 130).unwrap();
        let clip = RECT { left: 0, top: 0, right: 300, bottom: 130 };
        plate.fill(clip, |_, _| [0.0; 4]);
        dots.iter().for_each(|d| draw_speck(&mut plate, &clip, (d.x, d.y), d.r, d.turn, d.much));
        let own = plate.bytes();
        let sum = |all: &[u8]| all.iter().map(|b| *b as f64).sum::<f64>();
        println!("{} and {}", sum(&card), sum(&own));
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/flurry.bin"), [card.clone(), own.clone()].concat()).unwrap();
        }
        assert!((sum(&card) / sum(&own) - 1.0).abs() < 0.08);
    }

    /// Small screens with much on them; GB_OUT says where the pictures go.
    #[test]
    #[ignore]
    fn pictures_of_it() {
        let (w, h) = (800, 420);
        let mut s = Snow::new(11);
        s.screens = vec![RECT { left: 0, top: 0, right: w, bottom: h }];
        let mut tops = vec![i32::MAX; 120];
        tops[0..40].fill(180);
        tops[56..76].fill(180);
        for (i, t) in tops[80..120].iter_mut().enumerate() {
            *t = 180 + ((i as f32 - 20.0).powi(2) / 14.0) as i32;
        }
        let ground = || (-1, Edge::flat(0, w, 380, &[(0, w)]));
        let window = |x: i32| (5isize, Edge::flat(x, x + 260, 260, &[(x, x + 260)]));
        let clock = || (CLOCK, Edge::of(560, &tops, &[]));
        s.lay([ground(), window(120), clock()].into());
        s.from = Some((150.0, 650.0, 20.0));
        let save = |s: &Snow, name: &str| {
            let mut sheet = Sheet { screen: s.screens[0], rect: s.screens[0], filled: Instant::now(), window: std::ptr::null_mut(), plate: Plate::new(w, h).unwrap(), moved: vec![(s.screens[0], STALE)], flurry: None, failed: 0, fell: Instant::now(), snowed: Instant::now() };
            sheet.draw(s);
            if let Ok(to) = std::env::var("GB_OUT") {
                std::fs::write(format!("{to}/snow-{name}.bin"), sheet.plate.bytes()).unwrap();
            }
        };
        for n in 0..60 * 400 {
            s.step(1.0 / 60.0, n as f32 / 60.0, 3, AWAY);
        }
        save(&s, "1");
        sweep(&mut s, 130.0, 290.0, 250.0);
        save(&s, "2");
        rests(&mut s, 2.0);
        placed(&mut s, 480.0, 24.0);
        s.balls.last_mut().unwrap().y = 380.0 - 24.0;
        rests(&mut s, 0.3);
        let mut head = s.ball(484.0, 300.0, 16.0);
        head.vy = 10.0;
        s.balls.push(head);
        rests(&mut s, 2.5);
        let third = s.ball(482.0, 250.0, 12.0);
        placed(&mut s, 590.0, 17.0);
        let small = s.ball(588.0, 300.0, 12.0);
        s.balls.extend([third, small]);
        rests(&mut s, 2.5);
        save(&s, "3");
        s.lay([ground(), window(20), clock()].into());
        for _ in 0..16 {
            s.step(1.0 / 60.0, 0.0, 3, AWAY);
        }
        save(&s, "4");
        rests(&mut s, 3.0);
        save(&s, "5");
        // A fourth ball on a snowman of three.
        let mut s = Snow { screens: s.screens, ..Snow::new(5) };
        s.lay([ground()].into());
        placed(&mut s, 400.0, 30.0);
        s.balls[0].y = 350.0;
        for r in [23.0, 17.0, 14.0] {
            let b = s.ball(401.0, 200.0, r);
            s.balls.push(b);
            if r > 14.0 {
                rests(&mut s, 2.0);
            }
        }
        save(&s, "fourth-0");
        let mut n = 0;
        while !s.men.is_empty() && n < 200 {
            s.step(1.0 / 60.0, 0.0, 0, AWAY);
            n += 1;
        }
        for (name, steps) in [("1", 3), ("2", 9), ("3", 12), ("4", 120)] {
            (0..steps).for_each(|_| s.step(1.0 / 60.0, 0.0, 0, AWAY));
            save(&s, &format!("fourth-{name}"));
        }
        assert!(s.men.is_empty() && s.balls.is_empty());
    }
}
