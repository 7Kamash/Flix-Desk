//! Clocks that belong to the wallpaper in other ways than glass does: lit
//! from behind the hills, written in stars, mirrored in what is below them.
//! Each takes its colors, its light and its ground from the picture behind
//! it. numbers.rs says how tall the numbers are and where the land begins.
mod one;
mod two;
use crate::numbers::S;
use crate::wall::{Dye, View};

pub const ALL: [&str; 10] = ["land", "horizon", "fog", "stars", "beams", "water", "carved", "mirror", "drip", "paper"];

/// All that one is drawn from, in pixels of its picture.
pub struct Scene<'a> {
    pub w: usize,
    pub h: usize,
    pub text: &'a str,
    /// How wide a number is, and how large things are on this screen.
    pub unit: f32,
    pub scale: f32,
    /// Half of how thick a line is.
    pub half: f32,
    /// Where the numbers begin, and how tall each is, and the tallest.
    pub x: f32,
    pub y: f32,
    pub each: &'a [f32],
    pub tall: f32,
    /// How far from the edge of the numbers; less than nothing is inside.
    /// Added to `half` it is how far from the middle of their lines.
    pub d: Vec<f32>,
    /// How much of the sky each pixel has: 0 is land before the numbers.
    pub sky: Vec<f32>,
    /// For each column the row where the land begins; the foot of the numbers
    /// if no land was found.
    pub line: Vec<f32>,
    pub land: bool,
    /// The wallpaper: as it is, a little soft, and very soft.
    pub sharp: View,
    pub soft: View,
    pub far: View,
    /// The color of the clock, blue, green, red.
    pub ink: Dye,
    /// The strongest color of the wallpaper there, bright; if it has none,
    /// the second color of the desktop.
    pub vivid: Dye,
    /// How light it is behind the numbers, from 0 to 1.
    pub light: f32,
}

/// A pixel: its color from 0 to 255 and how much of it there is from 0 to 1,
/// not multiplied.
pub type Dot = (Dye, f32);

pub fn smooth(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: Dye, b: Dye, part: f32) -> Dye {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
}

pub fn times(a: Dye, by: f32) -> Dye {
    a.map(|v| (v * by).clamp(0.0, 255.0))
}

/// How light a color is, from 0 to 1.
pub fn lightness(c: Dye) -> f32 {
    (0.114 * c[0] + 0.587 * c[1] + 0.299 * c[2]) / 255.0
}

/// The same hue as light as this, with more or less color in it.
pub fn toned(c: Dye, light: f32, color: f32) -> Dye {
    let gray = lightness(c) * 255.0;
    c.map(|v| (light * 255.0 + (v - gray) * color).clamp(0.0, 255.0))
}

/// One over the other.
pub fn over(top: Dot, below: Dot) -> Dot {
    let a = top.1 + below.1 * (1.0 - top.1);
    if a <= 0.0 { ([0.0; 3], 0.0) } else { (std::array::from_fn(|i| (top.0[i] * top.1 + below.0[i] * below.1 * (1.0 - top.1)) / a), a) }
}

/// Always the same for the same numbers, from 0 to 1.
pub fn chance(x: i32, y: i32) -> f32 {
    let n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1_274_126_177);
    ((n ^ n >> 16) & 0xffff) as f32 / 65535.0
}

/// Soft clouds of chance, from 0 to 1, about one wide.
pub fn cloud(x: f32, y: f32) -> f32 {
    let one = |x: f32, y: f32| {
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
        let c = |a: i32, b: i32| chance(i as i32 + a, j as i32 + b);
        (c(0, 0) * (1.0 - u) + c(1, 0) * u) * (1.0 - v) + (c(0, 1) * (1.0 - u) + c(1, 1) * u) * v
    };
    (0..4).fold((0.0, 0.5, 1.0), |(sum, part, by), i| (sum + part * one(x * by + i as f32 * 17.3, y * by - i as f32 * 9.1), part / 2.0, by * 2.07)).0 / 0.9375
}

impl Scene<'_> {
    /// How far a place is from the edge of the numbers, between the pixels.
    pub fn off(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x.clamp(0.0, self.w as f32 - 1.001), y.clamp(0.0, self.h as f32 - 1.001));
        let (i, u, v) = (y as usize * self.w + x as usize, x.fract(), y.fract());
        (self.d[i] * (1.0 - u) + self.d[i + 1] * u) * (1.0 - v) + (self.d[i + self.w] * (1.0 - u) + self.d[i + self.w + 1] * u) * v
    }

    /// Which way leads out of the numbers here, one long.
    pub fn out(&self, x: usize, y: usize) -> (f32, f32) {
        let at = |x: usize, y: usize| self.d[y.min(self.h - 1) * self.w + x.min(self.w - 1)];
        let (u, v) = (at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1)));
        let long = u.hypot(v).max(1e-4);
        (u / long, v / long)
    }

    /// How much of a pixel the numbers have.
    pub fn cover(&self, i: usize) -> f32 {
        (0.5 - self.d[i]).clamp(0.0, 1.0)
    }

    /// A soft shadow that keeps bright things readable on a bright sky: how
    /// much of it there is, none on a dark one.
    pub fn shade(&self, i: usize, wide: f32) -> f32 {
        smooth(0.35, 0.80, self.light) * 0.42 * (1.0 - smooth(0.0, wide, self.d[i].max(0.0)))
    }

    /// Asks for each pixel.
    pub fn each_dot(&self, f: impl Fn(usize, usize, usize) -> Dot) -> Vec<Dot> {
        (0..self.w * self.h).map(|i| f(i, i % self.w, i / self.w)).collect()
    }
}

/// How much larger the picture is than the numbers: around them, and below.
pub fn room(style: &str, unit: f32) -> (i32, i32) {
    let (side, below) = match style {
        "horizon" => (0.55, 0.9),
        "beams" => (0.45, 0.7),
        "mirror" => (0.75, 1.5),
        "drip" => (0.25, 1.1),
        "fog" => (0.5, 0.5),
        "stars" => (0.4, 0.4),
        "water" => (0.35, 0.4),
        _ => (0.2, 0.2),
    };
    ((unit * side).ceil() as i32, (unit * below).ceil() as i32)
}

/// The strongest color of a picture, bright; or this one for a gray picture.
pub fn vivid(of: &View, other: Dye) -> Dye {
    let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
    for c in of.pixels.iter().step_by(7) {
        let (low, high) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        let much = if high > 24.0 { ((high - low) / high).powi(3) * (high / 255.0) } else { 0.0 };
        (0..3).for_each(|i| sum[i] += c[i] / high.max(1.0) * much);
        all += much;
    }
    let count = of.pixels.len().div_ceil(7).max(1) as f32;
    if all / count < 0.004 {
        return other;
    }
    let (low, high) = (sum[0].min(sum[1]).min(sum[2]), sum[0].max(sum[1]).max(sum[2]));
    if high - low < high * 0.06 { other } else { sum.map(|v| 255.0 * (0.22 + 0.78 * (v - low) / (high - low))) }
}

pub fn paint(style: &str, s: &Scene) -> Vec<Dot> {
    match style {
        "land" => one::land(s),
        "horizon" => one::horizon(s),
        "beams" => one::beams(s),
        "mirror" => one::mirror(s),
        "drip" => one::drip(s),
        "fog" => two::fog(s),
        "stars" => two::stars(s),
        "water" => two::water(s),
        "carved" => two::carved(s),
        _ => two::paper(s),
    }
}

/// Half of how thick a line is, for a number so wide.
pub fn half(unit: f32) -> f32 {
    S * unit / 2.0
}
