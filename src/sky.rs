//! The weather outside, on Notchi: a few drops fall off its lower edge when it
//! rains, flakes when it snows, small clouds drift below it when it is
//! cloudy, and on a sunny day it glows. The weather comes
//! from Open-Meteo, which asks for no name and no key; the place goes there
//! only to about a kilometre.
use crate::plate::{film, Plate};
use serde_json::Value;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sky {
    /// From a drizzle, 1, to a storm, 3.
    Rain(u8),
    Snow(u8),
    Sun,
    /// From partly, 2, to all of the sky, 3.
    Clouds(u8),
}

impl Sky {
    /// From the numbers that weather services share; fog is clouds, and
    /// nothing is for a clear night.
    pub fn of(code: i64, day: bool) -> Option<Sky> {
        Some(match code {
            0 | 1 if day => Sky::Sun,
            2 => Sky::Clouds(2),
            3 | 45 | 48 => Sky::Clouds(3),
            51..=57 | 61 | 66 | 80 => Sky::Rain(1),
            63 | 81 => Sky::Rain(2),
            65 | 67 | 82 | 95..=99 => Sky::Rain(3),
            71 | 77 | 85 => Sky::Snow(1),
            73 => Sky::Snow(2),
            75 | 86 => Sky::Snow(3),
            _ => return None,
        })
    }

    pub fn named(name: &str) -> Option<Sky> {
        Some(match name {
            "rain" => Sky::Rain(2),
            "snow" => Sky::Snow(2),
            "sun" => Sky::Sun,
            "clouds" => Sky::Clouds(3),
            _ => return None,
        })
    }
}

/// The weather that comes by chance, never the one that was there before, and
/// for how long it stays: `every` minutes, or some by chance for 0.
pub fn chance(before: Option<Sky>, every: u32) -> (Sky, Duration) {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_nanos() as u32);
    let mut dice = Dice(seed | 1);
    dice.roll(0.0, 1.0);
    let others: Vec<Sky> = [Sky::Rain(2), Sky::Snow(2), Sky::Sun, Sky::Clouds(3)].into_iter().filter(|s| Some(*s) != before).collect();
    let sky = others[dice.roll(0.0, others.len() as f32) as usize % others.len()];
    let minutes = if every > 0 { every } else { dice.roll(5.0, 45.0) as u32 };
    (sky, Duration::from_secs(minutes as u64 * 60))
}

/// The city of the settings, as it is asked for.
pub fn place(place: &Value) -> Option<(f64, f64)> {
    Some((place["lat"].as_f64()?, place["lng"].as_f64()?))
}

/// How it is there now. This takes as long as the internet does.
pub fn ask((lat, lng): (f64, f64)) -> Option<Option<Sky>> {
    let mut all = Vec::new();
    crate::net::get(&format!("https://api.open-meteo.com/v1/forecast?latitude={lat:.2}&longitude={lng:.2}&current=weather_code,is_day"), |piece| {
        all.extend_from_slice(piece);
        if all.len() < 1 << 16 { Ok(()) } else { Err("too long".into()) }
    })
    .ok()?;
    let now = &serde_json::from_slice::<Value>(&all).ok()?["current"];
    Some(Sky::of(now["weather_code"].as_i64()?, now["is_day"].as_i64() == Some(1)))
}

/// How far below Notchi, and beside it, there is something, at 100 %.
const DEEP: f32 = 170.0;
const ASIDE: f32 = 70.0;

/// One drop or one flake, in pixels at 100 % from the middle of the edge.
struct Bit {
    x: f32,
    y: f32,
    speed: f32,
    size: f32,
    /// How long it is there already.
    age: f32,
    /// Its own beat, for the way a flake sways.
    turn: f32,
}

/// A small cloud that drifts below Notchi.
struct Cloud {
    x: f32,
    y: f32,
    speed: f32,
    size: f32,
    age: f32,
    life: f32,
    /// No two are the same.
    seed: u32,
    /// As it was painted, for things as large as this.
    painted: Option<(f32, Painted)>,
}

/// A picture of a cloud: how thick it is and how much light it gets, by pixel.
struct Painted {
    wide: usize,
    tall: usize,
    dots: Vec<[f32; 2]>,
}

impl Cloud {
    /// How much of it is there: it comes and goes softly.
    fn much(&self) -> f32 {
        (self.age / 1.5).min((self.life - self.age) / 1.5).clamp(0.0, 1.0)
    }

    fn bounds(&self) -> [f32; 4] {
        let s = self.size;
        [self.x - WIDE * s - 1.0, self.y - UP * s - 1.0, self.x + WIDE * s + 1.0, self.y + DOWN * s + 1.0]
    }

    fn draw(&mut self, plate: &mut Plate, (x, y): (f32, f32), k: f32) {
        let (s, much, age) = (self.size * k, self.much(), self.age);
        if self.painted.as_ref().is_none_or(|(at, _)| *at != s) {
            self.painted = Some((s, Painted::new(s, self.seed)));
        }
        let Some((_, p)) = &self.painted else { return };
        let (left, top) = (x - WIDE * s, y - UP * s);
        // Small ones are far away, and thinner.
        let thick = 0.72 + 0.24 * ((self.size - 0.55) / 0.5).clamp(0.0, 1.0);
        // It billows, slowly: every row to its side, every column up and down.
        let (first, high) = (left.max(0.0) as i32, top.max(0.0) as i32);
        let aside: Vec<f32> = (0..p.tall as i32 + 2).map(|n| ((((high + n) as f32 + 0.5 - top) / s) * 0.21 + age * 0.55).sin() * 0.8 * s).collect();
        let down: Vec<f32> = (0..p.wide as i32 + 2).map(|n| ((((first + n) as f32 + 0.5 - left) / s) * 0.13 + age * 0.40).sin() * 0.6 * s).collect();
        plate.lay([left, top, x + WIDE * s, y + DOWN * s], |px, py| {
            let u = px - left + aside[(py as i32 - high) as usize];
            let v = py - top + down[(px as i32 - first) as usize];
            let [a, light] = p.at(u - 0.5, v - 0.5);
            if a <= 0.0 {
                return [0.0; 4];
            }
            let mix = |a: f32, b: f32| (a + (b - a) * light) as u8;
            over_([mix(112.0, 255.0), mix(126.0, 255.0), mix(150.0, 255.0)], a * thick * much, [0; 3], 0.0)
        });
    }
}

/// How far a cloud reaches from its middle, when its size is 1.
const WIDE: f32 = 42.0;
const UP: f32 = 25.0;
const DOWN: f32 = 15.0;

/// Soft noise from 0 to 1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let dot = |x: i32, y: i32| {
        let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed;
        n = (n ^ n >> 15).wrapping_mul(0x2C1B_3C6D);
        n = (n ^ n >> 12).wrapping_mul(0x297A_2D39);
        (n ^ n >> 15) as f32 / u32::MAX as f32
    };
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b, i, j) = (ease(x - i), ease(y - j), i as i32, j as i32);
    (dot(i, j) * (1.0 - a) + dot(i + 1, j) * a) * (1.0 - b) + (dot(i, j + 1) * (1.0 - a) + dot(i + 1, j + 1) * a) * b
}

/// The same in several sizes, one in the other.
fn billows(x: f32, y: f32, seed: u32) -> f32 {
    let (mut sum, mut all, mut part, mut size) = (0.0, 0.0, 1.0, 1.0);
    for n in 0..5 {
        sum += part * noise(x * size, y * size, seed.wrapping_add(n * 977));
        all += part;
        (part, size) = (part * 0.55, size * 2.1);
    }
    sum / all
}

impl Painted {
    fn new(s: f32, seed: u32) -> Painted {
        let (wide, tall) = (((WIDE * 2.0 * s).ceil() as usize).max(2), (((UP + DOWN) * s).ceil() as usize).max(2));
        let mut d = Dice(seed | 1);
        // Heaps of air: high in the middle, and lower to both sides.
        let heaps: Vec<[f32; 4]> = (0..9).map(|i| {
            let x = (i as f32 - 4.0) * 6.6 + d.roll(-2.5, 2.5);
            let r = 13.5 * (1.0 - (x / 40.0).powi(2)).max(0.15) * d.roll(0.72, 1.12);
            [x, 5.5 - r * d.roll(0.45, 0.85), r * 1.2, r]
        }).collect();
        let much: Vec<f32> = (0..wide * tall).map(|i| {
            let (x, y) = (((i % wide) as f32 + 0.5) / s - WIDE, ((i / wide) as f32 + 0.5) / s - UP);
            let heap = heaps.iter().map(|[hx, hy, w, h]| 1.0 - ((x - hx) / w).powi(2) - ((y - hy) / h).powi(2)).fold(-2.0, f32::max);
            // Its lower side is flat, and frayed.
            let low = 1.0 - ((y - 4.0) / 8.0).clamp(0.0, 1.0).powi(2) * 1.3;
            let torn = billows(x * 0.105 + 40.0, y * 0.14 + 40.0, seed) - 0.5;
            let v = ((heap.min(low) + torn * 2.1) / 0.85).clamp(0.0, 1.0);
            // Nothing is cut off at the sides.
            let rim = ((WIDE - x.abs()) / 5.0).min((y + UP) / 4.0).min((DOWN - y) / 4.0).clamp(0.0, 1.0);
            v * v * (3.0 - 2.0 * v) * rim
        }).collect();
        let dots = (0..wide * tall).map(|i| {
            // The light comes from above, a little from the left, and less of
            // it the more cloud it has gone through.
            let (x, y) = ((i % wide) as f32, (i / wide) as f32);
            let through: f32 = (1..=16).map(|n| {
                let (x, y) = (x - n as f32 * 0.55 * s, y - n as f32 * s);
                if x < 0.0 || y < 0.0 { 0.0 } else { much[y as usize * wide + x as usize] }
            }).sum();
            let own = billows(x / s * 0.24 + 9.0, y / s * 0.24, seed ^ 0x55) - 0.5;
            [1.0 - (-much[i] * 3.2).exp(), ((-through * 0.085).exp() * 1.08 + own * 0.30).clamp(0.0, 1.0)]
        }).collect();
        Painted { wide, tall, dots }
    }

    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        let (i, j) = (x.floor(), y.floor());
        let (a, b) = (x - i, y - j);
        let dot = |x: f32, y: f32| if x < 0.0 || y < 0.0 || x as usize >= self.wide || y as usize >= self.tall { [0.0, 1.0] } else { self.dots[y as usize * self.wide + x as usize] };
        let all = [dot(i, j), dot(i + 1.0, j), dot(i, j + 1.0), dot(i + 1.0, j + 1.0)];
        std::array::from_fn(|n| (all[0][n] * (1.0 - a) + all[1][n] * a) * (1.0 - b) + (all[2][n] * (1.0 - a) + all[3][n] * a) * b)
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

pub struct Weather {
    window: HWND,
    plate: Option<Plate>,
    sky: Option<Sky>,
    /// Notchi on the screen, and how large things are there.
    shape: RECT,
    scale: f32,
    bits: Vec<Bit>,
    clouds: Vec<Cloud>,
    /// Until the next one falls, in seconds.
    next: f32,
    last: Instant,
    dice: Dice,
    /// How much of the glow is there, and since when Notchi has its size.
    glow: f32,
    still: Instant,
    /// What the window shows now needs no more drawing.
    done: bool,
    /// Which window it lies below, and what was drawn before this picture.
    below: HWND,
    drawn: Vec<[f32; 4]>,
    /// The next picture can't wait: something other than clouds is new.
    fresh: bool,
}

/// Clouds go a few pixels in a second: more pictures of them show nothing new.
const SLOW: Duration = Duration::from_millis(46);

/// A drop hangs at the edge for so long, and swells, before it lets go.
const HANG: f32 = 0.55;

impl Weather {
    pub fn new() -> Self {
        Self {
            window: std::ptr::null_mut(),
            plate: None,
            sky: None,
            shape: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            scale: 1.0,
            bits: Vec::new(),
            clouds: Vec::new(),
            next: 0.3,
            last: Instant::now(),
            dice: Dice(0x9E37_79B9),
            glow: 0.0,
            still: Instant::now(),
            done: true,
            below: std::ptr::null_mut(),
            drawn: Vec::new(),
            fresh: true,
        }
    }

    /// What to show from now on. What falls already falls to its end.
    pub fn set(&mut self, sky: Option<Sky>) {
        if sky != self.sky {
            self.sky = sky;
            (self.done, self.fresh) = (false, true);
        }
    }

    /// Where Notchi is now.
    pub fn follow(&mut self, shape: RECT, scale: f32) {
        let old = self.shape;
        if (old.left, old.top, old.right, old.bottom, self.scale) != (shape.left, shape.top, shape.right, shape.bottom, scale) {
            // What falls doesn't jump when only its size is new.
            let by = (old.bottom - shape.bottom) as f32 / scale;
            self.bits.iter_mut().filter(|b| b.age > HANG).for_each(|b| b.y += by);
            self.bits.retain(|b| b.y >= 0.0);
            (self.shape, self.scale, self.still, self.done, self.fresh) = (shape, scale, Instant::now(), false, true);
        }
    }

    /// Everything goes at once: a game begins, or Notchi does.
    pub fn end(&mut self) {
        self.bits.clear();
        self.clouds.clear();
        (self.sky, self.glow, self.done, self.plate, self.drawn) = (None, 0.0, true, None, Vec::new());
        if !self.window.is_null() {
            unsafe { DestroyWindow(std::mem::replace(&mut self.window, std::ptr::null_mut())) };
        }
    }

    /// Whether a next picture is needed, soon.
    pub fn moves(&self) -> bool {
        !self.done
    }

    /// Whether the last picture, so long ago, is still good enough.
    fn waits(&self, since: Duration) -> bool {
        !self.fresh && since < SLOW && self.bits.is_empty() && self.glow == 0.0 && (matches!(self.sky, Some(Sky::Clouds(_))) || self.sky.is_none() && !self.clouds.is_empty())
    }

    /// The next picture, below that window.
    pub fn frame(&mut self, over: HWND) {
        let since = self.last.elapsed();
        if self.below == over && self.waits(since) {
            return;
        }
        self.fresh = false;
        let dt = since.as_secs_f32().min(0.1);
        self.last = Instant::now();
        let half = (self.shape.right - self.shape.left) as f32 / 2.0 / self.scale;
        self.step(dt, half);
        let sunny = self.sky == Some(Sky::Sun);
        // It waits until Notchi has its new size, and comes softly.
        let to = if sunny && self.still.elapsed() > Duration::from_millis(520) { 1.0 } else { 0.0 };
        self.glow += (to - self.glow).clamp(-dt * 5.0, dt * 1.6);
        self.done = self.bits.is_empty() && self.clouds.is_empty() && !matches!(self.sky, Some(Sky::Clouds(_))) && (self.sky.is_none() && self.glow == 0.0 || sunny && self.glow == 1.0);
        if self.done && self.sky.is_none() {
            return self.end();
        }
        self.draw(over, half);
    }

    fn step(&mut self, dt: f32, half: f32) {
        let (more, snow) = match self.sky {
            Some(Sky::Rain(n)) => (n, false),
            Some(Sky::Snow(n)) => (n, true),
            _ => (0, false),
        };
        self.drift(dt, half);
        self.next -= dt;
        if more > 0 && self.next <= 0.0 && half > 0.0 {
            let d = &mut self.dice;
            // Not at the round corners.
            let x = d.roll(-1.0, 1.0) * (half - 16.0).max(half * 0.5);
            let bit = if snow {
                Bit { x, y: d.roll(-2.0, 0.0), speed: d.roll(22.0, 40.0), size: d.roll(1.6, 3.4), age: 0.0, turn: d.roll(0.0, 6.3) }
            } else {
                Bit { x, y: 0.0, speed: 0.0, size: d.roll(2.2, 3.6), age: 0.0, turn: 0.0 }
            };
            self.bits.push(bit);
            self.next = d.roll(0.35, 1.25) / more as f32 * if snow { 0.8 } else { 1.0 };
        }
        for b in &mut self.bits {
            b.age += dt;
            if b.speed > 0.0 && b.turn != 0.0 {
                b.y += b.speed * dt;
                b.x += (b.age * 1.7 + b.turn).sin() * 9.0 * dt;
            } else if b.age > HANG {
                b.speed += 520.0 * dt;
                b.y += b.speed * dt;
            }
        }
        self.bits.retain(|b| b.y < DEEP);
    }

    fn drift(&mut self, dt: f32, half: f32) {
        let want = match self.sky {
            Some(Sky::Clouds(n)) if half > 0.0 => n as usize + 1,
            _ => 0,
        };
        let reach = half + ASIDE - 46.0;
        for c in &mut self.clouds {
            c.age += dt;
            c.x += c.speed * dt;
            // It goes when the sky clears, and before it leaves its place.
            if want == 0 || c.x.abs() > reach {
                c.life = c.life.min(c.age + 1.5);
            }
        }
        self.clouds.retain(|c| c.age < c.life);
        if self.clouds.len() < want {
            let first = self.clouds.is_empty();
            let d = &mut self.dice;
            let x = d.roll(-reach, reach);
            let speed = d.roll(3.0, 9.0) * if d.roll(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let new = Cloud { x, y: d.roll(20.0, 46.0), speed, size: d.roll(0.55, 1.05), age: 0.0, life: d.roll(14.0, 30.0), seed: (d.roll(1.0, 9.0e6)) as u32, painted: None };
            // Not all of them at once, but for the first.
            if first || d.roll(0.0, 1.0) < dt * 1.5 {
                self.clouds.push(new);
            }
        }
    }

    fn draw(&mut self, over: HWND, half: f32) {
        let k = self.scale;
        let (wide, tall) = (((half + ASIDE) * 2.0 * k).ceil() as i32, ((DEEP + 6.0) * k).ceil() as i32 + (self.shape.bottom - self.shape.top));
        if self.plate.as_ref().is_none_or(|p| (p.width, p.height) != (wide, tall)) {
            (self.drawn, self.plate) = (Vec::new(), Plate::new(wide, tall));
        }
        let Some(plate) = &mut self.plate else { return };
        if self.window.is_null() {
            (self.window, self.below) = (film(), std::ptr::null_mut());
        }
        let (middle, edge) = (wide as f32 / 2.0, (self.shape.bottom - self.shape.top) as f32);
        // Only what is new goes to the screen: what was drawn before, and now.
        let falls = self.bits.iter().map(|b| [b.x - 12.0, b.y - 14.0, b.x + 12.0, b.y + 8.0]).reduce(around);
        let now: Vec<[f32; 4]> = falls.into_iter().chain(self.clouds.iter().map(Cloud::bounds)).collect();
        let fresh = self.below.is_null() || self.sky == Some(Sky::Sun) || self.glow > 0.0;
        let all = RECT { left: 0, top: 0, right: wide, bottom: tall };
        let parts: Vec<RECT> = if fresh { vec![all] } else {
            apart(self.drawn.iter().chain(&now).copied()).into_iter().map(|[l, t, r, b]| RECT { left: ((middle + l * k) as i32).max(0), top: ((edge + t * k) as i32).max(0), right: ((middle + r * k) as i32).min(wide), bottom: ((edge + b * k) as i32).min(tall) }).filter(|r| r.right > r.left && r.bottom > r.top).collect()
        };
        if self.glow > 0.0 {
            let (much, (w1, h1), (w2, h2)) = (self.glow, (half + ASIDE - 4.0, edge / k + 58.0), (half + 30.0, edge / k + 30.0));
            plate.fill(all, |x, y| {
                let (x, y) = ((x - middle) / k, y / k);
                let soft = |w: f32, h: f32| (1.0 - (x / w).powi(2) - (y / h).powi(2)).max(0.0).powf(1.8);
                over_([0xFF, 0xD9, 0x8A], 0.6 * much * soft(w2, h2), [0xFF, 0xB3, 0x47], 0.45 * much * soft(w1, h1))
            });
        } else {
            parts.iter().for_each(|part| plate.fill(*part, |_, _| [0.0; 4]));
        }
        for b in &self.bits {
            let gone = 1.0 - ((b.y - DEEP * 0.55) / (DEEP * 0.45)).clamp(0.0, 1.0);
            b.draw(plate, (middle + b.x * k, edge + b.y * k), k, gone);
        }
        for c in &mut self.clouds {
            c.draw(plate, (middle + c.x * k, edge + c.y * k), k);
        }
        self.drawn = now;
        let at = ((self.shape.left + self.shape.right - wide) / 2, self.shape.top);
        parts.iter().for_each(|part| plate.show_part(self.window, at, part));
        if self.below != over {
            self.below = over;
            unsafe { SetWindowPos(self.window, over, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW) };
        }
    }
}

fn around(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Those that lie on each other, or nearly, become one.
fn apart(all: impl Iterator<Item = [f32; 4]>) -> Vec<[f32; 4]> {
    let mut out: Vec<[f32; 4]> = Vec::new();
    for mut a in all {
        while let Some(i) = out.iter().position(|b| a[0] < b[2] + 2.0 && b[0] < a[2] + 2.0 && a[1] < b[3] + 2.0 && b[1] < a[3] + 2.0) {
            a = around(a, out.swap_remove(i));
        }
        out.push(a);
    }
    out
}

/// One color over another, as the screen wants them: blue, green and red
/// already with their alpha.
fn over_([r, g, b]: [u8; 3], a: f32, [r2, g2, b2]: [u8; 3], a2: f32) -> [f32; 4] {
    let mix = |v: u8, v2: u8| v as f32 * a + v2 as f32 * a2 * (1.0 - a);
    [mix(b, b2), mix(g, g2), mix(r, r2), 255.0 * (a + a2 * (1.0 - a))]
}

impl Bit {
    /// Pixel by pixel: they are so few that nothing else is as quick.
    fn draw(&self, plate: &mut Plate, (x, y): (f32, f32), k: f32, gone: f32) {
        let grown = (self.age / HANG).min(1.0);
        if self.turn != 0.0 {
            // White, with a little blue around it for a white window behind.
            let (r, much) = (self.size * 1.7 * k, gone * grown);
            return plate.lay([x - r, y - r, x + r, y + r], |px, py| {
                let far = (px - x).hypot(py - y) / r;
                let (white, blue) = (((0.66 - far) / 0.22).clamp(0.0, 1.0), (1.0 - far).clamp(0.0, 1.0));
                over_([255; 3], white * much, [0x8F, 0xB2, 0xDA], blue * 0.55 * much)
            });
        }
        let r = self.size * (0.35 + 0.65 * grown) * k;
        // The longer the faster it is; while it hangs, its upper part is still
        // in the edge.
        let long = r * (1.8 + (self.speed / 260.0).min(1.3));
        let y = y + if self.speed == 0.0 { r * (grown * 1.5 - 0.9) } else { r * 0.6 };
        plate.lay([x - r - 1.0, y - long - 1.0, x + r + 1.0, y + r + 1.0], |px, py| {
            let (dx, dy) = (px - x, py - y);
            // Round below and pointed above.
            let inside = if dy >= 0.0 { r - dx.hypot(dy) } else { r * (1.0 + dy / long).max(0.0).powf(0.85) * (1.0 - (dy / long).powi(2) * 0.35) - dx.abs() };
            let much = (inside + 0.5).clamp(0.0, 1.0) * gone;
            let light = (1.0 - ((dx + r * 0.35) / (r * 0.3)).hypot((dy - r * 0.05) / (r * 0.45))).clamp(0.0, 1.0);
            let dark = ((dx + r * 0.3).hypot(dy + r * 0.2) / (r * 1.7)).min(1.0);
            let mix = |a: f32, b: f32| (a + (b - a) * dark) as u8;
            over_([255; 3], light * much, [mix(205.0, 63.0), mix(234.0, 143.0), mix(255.0, 212.0)], 0.92 * much)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The processor time of this program, in seconds.
    fn busy() -> f64 {
        use windows_sys::Win32::{Foundation::FILETIME, System::Threading::{GetCurrentProcess, GetProcessTimes}};
        let mut t = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 4];
        let [a, b, kernel, user] = &mut t;
        unsafe { GetProcessTimes(GetCurrentProcess(), a, b, kernel, user) };
        t[2..].iter().map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7).sum()
    }

    #[test]
    fn the_numbers_of_the_weather() {
        assert_eq!([0, 2, 3, 45, 53, 65, 75, 95].map(|n| Sky::of(n, true)), [Some(Sky::Sun), Some(Sky::Clouds(2)), Some(Sky::Clouds(3)), Some(Sky::Clouds(3)), Some(Sky::Rain(1)), Some(Sky::Rain(3)), Some(Sky::Snow(3)), Some(Sky::Rain(3))]);
        assert_eq!((Sky::of(0, false), Sky::of(61, false)), (None, Some(Sky::Rain(1))));
    }

    #[test]
    fn it_rains_and_stops() {
        let mut w = Weather::new();
        w.set(Some(Sky::Rain(3)));
        for _ in 0..600 {
            w.step(1.0 / 60.0, 95.0);
        }
        assert!((2..30).contains(&w.bits.len()) && w.bits.iter().all(|b| b.x.abs() < 95.0 && b.y >= 0.0 && b.y < DEEP));
        w.set(None);
        for _ in 0..200 {
            w.step(1.0 / 60.0, 95.0);
        }
        assert!(w.bits.is_empty());
    }

    #[test]
    fn clouds_drift_and_go_and_chance_is_never_the_same_twice() {
        let mut w = Weather::new();
        w.set(Some(Sky::Clouds(3)));
        for _ in 0..3000 {
            w.step(1.0 / 60.0, 95.0);
        }
        assert!((1..=4).contains(&w.clouds.len()) && w.clouds.iter().all(|c| c.x.abs() < 95.0 + ASIDE));
        w.set(None);
        for _ in 0..200 {
            w.step(1.0 / 60.0, 95.0);
        }
        assert!(w.clouds.is_empty());
        for before in [Sky::Rain(2), Sky::Snow(2), Sky::Sun, Sky::Clouds(3)] {
            let (sky, long) = chance(Some(before), 10);
            assert!(sky != before && long.as_secs() == 600);
            assert!((300..2700).contains(&chance(None, 0).1.as_secs()));
        }
    }

    #[test]
    fn clouds_alone_need_fewer_pictures_and_each_its_own_part() {
        let ms = Duration::from_millis;
        let mut w = Weather::new();
        w.set(Some(Sky::Clouds(3)));
        assert!(!w.waits(ms(5)), "the first one comes at once");
        w.fresh = false;
        assert!(w.waits(ms(16)) && !w.waits(ms(50)));
        w.follow(RECT { left: 0, top: 0, right: 190, bottom: 40 }, 1.0);
        assert!(!w.waits(ms(5)), "Notchi has moved");
        w.fresh = false;
        w.glow = 0.3;
        assert!(!w.waits(ms(5)));
        w.glow = 0.0;
        w.bits.push(Bit { x: 0.0, y: 9.0, speed: 30.0, size: 2.0, age: 1.0, turn: 1.0 });
        assert!(!w.waits(ms(5)), "what falls stays smooth");
        w.bits.clear();
        w.set(Some(Sky::Rain(1)));
        w.fresh = false;
        assert!(!w.waits(ms(5)));
        // The last one joins the first two.
        let (a, b, c) = ([0.0, 0.0, 10.0, 10.0], [30.0, 0.0, 40.0, 10.0], [9.0, 5.0, 31.0, 8.0]);
        assert_eq!(apart([a, b].into_iter()), [a, b]);
        assert_eq!(apart([a, b, c].into_iter()), [[0.0, 0.0, 40.0, 10.0]]);
    }

    /// Some clouds beside each other, on dark and on light.
    #[test]
    #[ignore]
    fn a_picture_of_clouds() {
        let mut plate = Plate::new(800, 300).unwrap();
        plate.fill(RECT { left: 0, top: 0, right: 800, bottom: 300 }, |_, y| if y < 150.0 { [70.0, 44.0, 30.0, 255.0] } else { [240.0, 238.0, 236.0, 255.0] });
        for i in 0..8 {
            let mut c = Cloud { x: 0.0, y: 0.0, speed: 0.0, size: [1.05, 0.9, 0.75, 0.6][i % 4], age: 5.0, life: 30.0, seed: 7000 + 991 * i as u32, painted: None };
            let k = if i % 4 < 2 { 2.0 } else { 1.0 };
            c.draw(&mut plate, ([100.0, 330.0, 520.0, 680.0][i % 4], 90.0 + 150.0 * (i / 4) as f32), k);
        }
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/clouds.bin"), plate.bytes()).unwrap();
        }
    }

    /// GB_OUT says where the pictures go.
    #[test]
    #[ignore]
    fn on_the_screen_for_a_moment() {
        for (name, sky) in [("rain", Sky::Rain(3)), ("snow", Sky::Snow(3)), ("sun", Sky::Sun), ("clouds", Sky::Clouds(3))] {
            let mut w = Weather::new();
            w.set(Some(sky));
            w.follow(RECT { left: 600, top: 0, right: 790, bottom: 40 }, 1.0);
            // The first pictures load what draws them.
            for _ in 0..30 {
                w.frame(HWND_TOPMOST);
                std::thread::sleep(Duration::from_millis(16));
            }
            let begun = Instant::now();
            let (was, mut own, mut n) = (busy(), 0.0, 0);
            while begun.elapsed().as_secs() < 5 && w.moves() {
                let at = Instant::now();
                w.frame(HWND_TOPMOST);
                own += at.elapsed().as_secs_f64();
                n += 1;
                std::thread::sleep(Duration::from_millis(16));
            }
            println!("{name}: {n} pictures of {:.2} ms, {:.2} % of a core, {} bits", own / n.max(1) as f64 * 1000.0, (busy() - was) / begun.elapsed().as_secs_f64() * 100.0, w.bits.len());
            if let (Ok(to), Some(p)) = (std::env::var("GB_OUT"), &w.plate) {
                std::fs::write(format!("{to}/sky-{name}.bin"), p.bytes()).unwrap();
                println!("{name} {} {}", p.width, p.height);
            }
            w.end();
        }
    }
}
