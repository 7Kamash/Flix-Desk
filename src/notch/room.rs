//! Mishmish's room in Notchi: his bed, a window with the hour and the weather
//! of the city in it, a lamp for the night, a blanket when it is cold and a
//! fan when it is hot, and what he plays with.
use crate::ink::{Color, Ink, Layer, Photo, WHITE};
use crate::sky::Sky;

/// How large it is drawn.
pub const SIZE: (f32, f32) = (412.0, 139.0);
/// Where he lies, and where the lamp and the ball are.
pub const BED: [f32; 4] = [214.0, 50.0, 388.0, 124.0];
pub const CURTAINS: [f32; 4] = [9.0, 5.0, 125.0, 90.0];
pub const LAMP: [f32; 4] = [186.0, 52.0, 212.0, 108.0];
pub const BALL: [f32; 4] = [64.0, 108.0, 86.0, 130.0];
/// Where the picture of him goes: from the pillow on, as wide as there is
/// room, and on the sheet.
pub const HIGH: f32 = 66.0;
const HIM: (f32, f32, f32) = (226.0, 366.0, 101.0);

/// He lies for a moment, and then he pulls the blanket up.
pub fn pulled(since: f32) -> f32 {
    let u = ((since - 0.7) / 1.5).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How far the curtains are drawn, so long after somebody pulled at them.
pub fn drawn(from: f32, shut: bool, since: f32) -> f32 {
    let u = (since / 0.9).clamp(0.0, 1.0);
    from + (shut as u8 as f32 - from) * u * u * (3.0 - 2.0 * u)
}

pub const COLD: f64 = 15.0;
pub const HOT: f64 = 28.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hour {
    Night,
    Dawn,
    Day,
    Dusk,
}

#[derive(Clone)]
pub struct Room {
    pub hour: Hour,
    /// What falls or shines outside; `None` is an ordinary sky.
    pub sky: Option<Sky>,
    pub clouds: bool,
    pub cold: bool,
    pub hot: bool,
    /// The lamp was switched by hand.
    pub lamp: Option<bool>,
    /// How far the curtains are drawn: 1 is shut. They are on their way.
    pub drawn: f32,
    pub slides: bool,
    /// He lies there.
    pub him: Option<Photo>,
    /// How far he has pulled the blanket up, from 0 to 1.
    pub pulled: f32,
    /// Seconds, for what moves.
    pub t: f32,
    /// He is held over it: the bed waits for him.
    pub waits: bool,
    /// When the ball was pushed, in seconds of `t`.
    pub pushed: Option<f32>,
}

/// The hour for these times of the day: night, the half hour around the
/// sun's coming and going, and the day.
pub fn hour(now: f64, rise: f64, set: f64) -> Hour {
    let near = |at: f64| (now - at).abs() < 40.0 * 60e3;
    if near(rise) { Hour::Dawn } else if near(set) { Hour::Dusk } else if now > rise && now < set { Hour::Day } else { Hour::Night }
}

const fn c(rgb: u32) -> Color {
    Color(rgb, 1.0)
}

/// Numbers that look random, always the same for the same place.
fn chance(i: usize) -> f32 {
    let x = (i as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    let x = (x ^ x >> 15).wrapping_mul(0x85EB_CA6B);
    ((x ^ x >> 13) >> 8) as f32 / (1 << 24) as f32
}

/// Draws with its own upper left corner as nought.
struct Brush<'a> {
    to: &'a mut Layer,
    x: f32,
    y: f32,
    faint: f32,
    /// Left and right are the other way around, about this place.
    mirror: Option<f32>,
}

impl Brush<'_> {
    fn flip(&self, x: f32) -> f32 {
        self.mirror.map_or(x, |m| 2.0 * m - x)
    }

    fn sides(&self, [l, t, r, b]: [f32; 4]) -> [f32; 4] {
        let (p, q) = (self.flip(l), self.flip(r));
        [p.min(q) + self.x, t + self.y, p.max(q) + self.x, b + self.y]
    }

    /// A path of pairs of numbers only, each from the corner.
    fn turn(&self, path: &str) -> String {
        let Some(m) = self.mirror else { return path.to_owned() };
        let (mut out, mut number, mut across) = (String::new(), String::new(), true);
        for c in path.chars().chain([' ']) {
            if c.is_ascii_digit() || c == '.' {
                number.push(c);
                continue;
            }
            if let Ok(v) = std::mem::take(&mut number).parse::<f32>() {
                out += &format!(" {}", if across { 2.0 * m - v } else { v });
                across = !across;
            }
            out.push(c);
        }
        out
    }

    fn area(&mut self, [l, t, r, b]: [f32; 4], round: f32, ink: impl Into<Ink>) {
        self.to.area(self.sides([l, t, r, b]), round, ink.into().fade(self.faint));
    }

    fn down(&mut self, at: [f32; 4], round: f32, a: Color, b: Color) {
        self.area(at, round, Ink::Down(vec![(0.0, a), (1.0, b)]));
    }

    fn frame(&mut self, [l, t, r, b]: [f32; 4], round: f32, wide: f32, color: Color) {
        self.to.frame(self.sides([l, t, r, b]), round, wide, color.fade(self.faint));
    }

    fn dot(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.to.dot(self.flip(x) + self.x, y + self.y, r, color.fade(self.faint));
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, color: Color) {
        self.to.line((self.flip(a.0) + self.x, a.1 + self.y), (self.flip(b.0) + self.x, b.1 + self.y), wide, color.fade(self.faint));
    }

    /// A shape in the words of an SVG path.
    fn fill(&mut self, path: &str, color: Color) {
        self.to.sign(&self.turn(path), 1.0, [self.x, self.y, 1.0], None, Some(color.fade(self.faint)));
    }

    fn draw(&mut self, path: &str, wide: f32, color: Color) {
        self.to.sign(&self.turn(path), 1.0, [self.x, self.y, 1.0], Some((color.fade(self.faint), wide)), None);
    }

    /// A light that gets weaker to its edge.
    fn glow(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.to.glow(self.flip(x) + self.x, y + self.y, r, color.fade(self.faint));
    }

    fn clip(&mut self, [l, t, r, b]: [f32; 4]) {
        self.to.clip([l + self.x, t + self.y, r + self.x, b + self.y]);
    }
}

impl Room {
    fn dark(&self) -> bool {
        self.hour == Hour::Night
    }

    pub fn lit(&self) -> bool {
        // Asleep one wants only a little of it; in the dark it is on.
        self.lamp.unwrap_or(self.hour != Hour::Day && self.him.is_none() || self.dark())
    }

    /// Something in it moves by itself.
    pub fn moves(&self) -> bool {
        self.him.is_some() || self.hot || self.slides || self.drawn < 1.0 && matches!(self.sky, Some(Sky::Rain(_) | Sky::Snow(_))) || self.waits || self.pushed.is_some_and(|p| self.t - p < 1.6)
    }

    pub fn draw(&self, to: &mut Layer, at: [f32; 4], faint: f32) {
        let mut b = Brush { to, x: at[0], y: at[1], faint, mirror: None };
        let (wide, tall) = SIZE;
        let floor = 106.0;
        // The wall and the floor have the light of the hour.
        let (wall, wall2, wood, wood2) = match self.hour {
            Hour::Day => (c(0xf6e6cf), c(0xe9cfac), c(0xc99763), c(0xa87443)),
            Hour::Dawn => (c(0xf3d3bd), c(0xdcaa94), c(0xb9835a), c(0x94603c)),
            Hour::Dusk => (c(0xd99a75), c(0xa9644f), c(0x9a6140), c(0x74432b)),
            Hour::Night => (c(0x323a63), c(0x20264a), c(0x3d3347), c(0x292338)),
        };
        b.down([0.0, 0.0, wide, tall], 18.0, wall, wall2);
        // Little stars on the wallpaper.
        for row in 0..4 {
            for i in 0..13 {
                let (x, y) = (14.0 + i as f32 * 32.0 + (row % 2) as f32 * 16.0, 14.0 + row as f32 * 24.0);
                b.dot(x, y, 1.1, if self.dark() { WHITE.fade(0.1) } else { c(0x9a5b2c).fade(0.16) });
            }
        }
        // The floor goes on to the round corners below.
        b.clip([0.0, floor, wide, tall]);
        b.down([0.0, floor - 30.0, wide, tall], 18.0, wood, wood2);
        for (i, y) in [115.0, 125.5].into_iter().enumerate() {
            b.line((0.0, y), (wide, y), 0.7, Color(0, 0.16));
            for n in 0..7 {
                let x = 28.0 + n as f32 * 62.0 + i as f32 * 27.0;
                b.line((x, y), (x, y + 10.0), 0.7, Color(0, 0.13));
            }
        }
        b.to.unclip();
        b.area([0.0, floor - 4.0, wide, floor], 0.0, if self.dark() { c(0x4a5284) } else { c(0xfff6e8).fade(0.85) });
        b.area([0.0, floor, wide, floor + 1.2], 0.0, Color(0, 0.22));
        // A rug.
        b.fill("M20 129a92 11 0 0 1 184 0a92 8 0 0 1-184 0z", if self.dark() { c(0x5a4f86) } else { c(0xe9825b) });
        b.draw("M31 128.500a81 8 0 0 1 162 0a81 5.500 0 0 1-162 0z", 1.3, WHITE.fade(if self.dark() { 0.25 } else { 0.6 }));
        self.window(&mut b);
        self.shelf(&mut b);
        self.toys(&mut b);
        if self.hot {
            self.fan(&mut b);
        }
        self.lamp(&mut b);
        // The lamp is beside his head.
        b.mirror = Some((BED[0] + BED[2]) / 2.0);
        self.bed(&mut b);
        b.mirror = None;
        // At night all of it is darker than the lamp.
        if self.dark() && !self.lit() {
            b.area([0.0, 0.0, wide, tall], 18.0, c(0x070b24).fade(0.34));
        }
        self.shade(&mut b);
        if self.him.is_some() {
            // He dreams.
            for i in 0..3 {
                let u = ((self.t / 4.2 + i as f32 / 3.0).fract() * 100.0).round() / 100.0;
                let (x, y, s) = (289.0 + u * 13.0 + (u * 9.0).sin() * 2.5, 31.0 - u * 26.0, 4.5 + 4.5 * u);
                let shown = (u * 6.0).min((1.0 - u) * 3.0).min(1.0);
                b.draw(&format!("M{x} {y}h{s}L{x} {}h{s}", y + s), 1.7, if self.hour == Hour::Night { WHITE } else { c(0x5b3a28) }.fade(0.75 * shown));
            }
        }
        b.frame([0.0, 0.0, wide, tall], 18.0, 1.0, WHITE.fade(0.12));
    }

    fn window(&self, b: &mut Brush) {
        let (l, t, r, bottom) = (22.0, 15.0, 112.0, 80.0);
        let gray = self.clouds || matches!(self.sky, Some(Sky::Rain(_) | Sky::Snow(_)));
        let (up, down) = match (self.hour, gray) {
            (Hour::Day, false) => (c(0x4fa8f0), c(0xc4e8ff)),
            (Hour::Day, true) => (c(0x8b9cb0), c(0xc6d0da)),
            (Hour::Dawn, false) => (c(0x7f9fd8), c(0xffcfa6)),
            (Hour::Dusk, false) => (c(0x6a4a92), c(0xff9a56)),
            (Hour::Dawn | Hour::Dusk, true) => (c(0x6d6f8e), c(0xc49a8c)),
            (Hour::Night, false) => (c(0x0b1238), c(0x2b3a78)),
            (Hour::Night, true) => (c(0x171c33), c(0x353d5c)),
        };
        b.area([l - 5.0, t - 5.0, r + 5.0, bottom + 5.0], 7.0, if self.dark() { c(0x8a86a8) } else { c(0xfffaf2) });
        b.clip([l, t, r, bottom]);
        b.down([l, t, r, bottom], 0.0, up, down);
        if self.dark() && !gray {
            for i in 0..16 {
                let glint = if i % 5 == 0 { 0.55 + 0.45 * ((self.t * 1.3 + i as f32).sin()) } else { 0.8 };
                b.dot(l + chance(i) * 90.0, t + chance(i + 40) * 42.0, 0.5 + chance(i + 80) * 0.7, WHITE.fade(glint));
            }
        }
        match self.hour {
            Hour::Night if !gray => {
                b.glow(90.0, 32.0, 19.0, c(0xf5efc8).fade(0.4));
                b.dot(90.0, 32.0, 8.5, c(0xf7f1d2));
                b.dot(86.5, 29.5, 1.7, c(0xd9cfa6));
                b.dot(92.0, 35.0, 1.2, c(0xd9cfa6));
            }
            Hour::Day if !gray => {
                b.glow(92.0, 31.0, 25.0, c(0xfff0a8).fade(0.7));
                b.dot(92.0, 31.0, 9.0, c(0xffdd55));
            }
            Hour::Dawn | Hour::Dusk if !gray => {
                b.glow(82.0, 62.0, 30.0, c(0xffc27a).fade(0.8));
                b.dot(82.0, 62.0, 9.5, c(0xffb45a));
            }
            _ => {}
        }
        if self.clouds || self.sky.is_some_and(|s| s != Sky::Sun) || self.hour == Hour::Day {
            let shade = if self.dark() { c(0x5d6688) } else if gray { c(0xeef2f6) } else { WHITE };
            let drift = self.t * 0.6;
            for (x, y, s) in [(34.0, 30.0, 1.0), (72.0, 24.0, 0.75)] {
                let x = l - 26.0 + (x + drift - l + 26.0).rem_euclid(136.0);
                for (dx, dy, r) in [(0.0, 0.0, 6.0), (7.5, -3.0, 7.5), (15.0, 0.0, 6.0)] {
                    b.dot(x + dx * s, y + dy * s, r * s, shade.fade(0.92));
                }
                b.area([x - 5.0 * s, y, x + 20.0 * s, y + 6.0 * s], 3.0, shade.fade(0.92));
            }
        }
        // Hills, white after snow.
        let snow = matches!(self.sky, Some(Sky::Snow(_)));
        let (far, near) = match (snow, self.hour) {
            (true, Hour::Night) => (c(0x8c97bf), c(0xaab4d6)),
            (true, _) => (c(0xdfe8f2), c(0xffffff)),
            (_, Hour::Night) => (c(0x1c2a4c), c(0x142038)),
            (_, Hour::Dusk) => (c(0x7a4a62), c(0x553550)),
            _ => (c(0x8cc47c), c(0x5fa85e)),
        };
        b.fill("M22 68Q42 50 66 64T112 58V80H22z", far);
        b.fill("M22 74Q48 62 74 72T112 68V80H22z", near);
        match self.sky {
            Some(Sky::Rain(much)) => for i in 0..12 * much as usize {
                let y = (chance(i) + self.t * (1.5 + chance(i + 9) * 0.6)).fract() * 74.0 + t - 8.0;
                let x = l + chance(i + 50) * 96.0;
                b.line((x, y), (x - 1.6, y + 6.0), 0.9, c(0xdcecff).fade(0.75));
            },
            Some(Sky::Snow(much)) => for i in 0..11 * much as usize {
                let y = (chance(i) + self.t * (0.13 + chance(i + 9) * 0.08)).fract() * 72.0 + t - 4.0;
                let x = l + chance(i + 50) * 92.0 + (self.t * 0.9 + i as f32).sin() * 3.0;
                b.dot(x, y, 0.9 + chance(i + 20) * 0.9, WHITE.fade(0.95));
            },
            _ => {}
        }
        b.to.unclip();
        let wood = if self.dark() { c(0x8a86a8) } else { c(0xfffaf2) };
        b.area([65.5, t, 68.5, bottom], 0.0, wood);
        b.area([l, 46.5, r, 49.0], 0.0, wood);
        b.area([l - 9.0, bottom + 3.0, r + 9.0, bottom + 8.0], 2.0, if self.dark() { c(0x9b97b8) } else { c(0xfffdf8) });
        b.area([l - 7.0, bottom + 8.0, r + 7.0, bottom + 9.5], 0.0, Color(0, 0.14));
        if snow {
            b.fill("M18 83q6-5 13-2.500t14-1 16 1.500 16-1.500 16 1 13-1 6 3.500z", WHITE);
        }
        self.curtains(b);
        b.line((9.0, 8.5), (125.0, 8.5), 2.6, if self.dark() { c(0xa9a4c8) } else { c(0xb77b4a) });
        // Its light lies on the floor.
        if !self.dark() && !gray {
            b.fill("M40 108L118 108L146 137L52 137z", c(if self.hour == Hour::Day { 0xfff3c4 } else { 0xffb877 }).fade(0.26 * (1.0 - self.drawn)));
        }
    }

    /// One on each side. Open they are gathered there, and shut they meet in
    /// the middle and hang down in folds.
    fn curtains(&self, b: &mut Brush) {
        let (cloth, fold) = if self.dark() { (c(0x6b5aa8), c(0x54458c)) } else { (c(0xff9d6b), c(0xec7f4c)) };
        let u = self.drawn;
        let to = |open: f32, shut: f32| open + (shut - open) * u;
        // Its inner edge, from above to below.
        let edge = [to(37.0, 67.6), to(35.0, 67.2), to(22.0, 67.8), to(18.0, 67.0), to(21.0, 68.0)];
        // And where that is for a part of it.
        let part = |n: usize, k: f32| { let from = if n < 2 { 12.0 } else { 11.0 }; from + (edge[n] - from) * k };
        for left in [true, false] {
            let x = |x: f32| if left { x } else { 134.0 - x };
            b.fill(&format!("M{} 9H{}Q{} 32 {} 46Q{} 66 {} 88H{}z", x(12.0), x(edge[0]), x(edge[1]), x(edge[2]), x(edge[3]), x(edge[4]), x(11.0)), cloth);
            // Spread out it has more folds, each with a light side.
            for (k, shown) in [(0.2, 1.0), (0.52, 1.0), (0.36, u), (0.68, u), (0.84, u)] {
                if shown > 0.0 {
                    let line = |off: f32| format!("M{} 10Q{} 32 {} 46Q{} 66 {} 87", x(part(0, k) + off), x(part(1, k) + off), x(part(2, k) + off), x(part(3, k) + off), x(part(4, k) + off));
                    b.draw(&line(0.0), 1.2 + 0.8 * u, fold.fade(shown));
                    b.draw(&line(2.4), 1.4, WHITE.fade(0.14 * shown * u));
                }
            }
            if u > 0.0 {
                b.draw(&format!("M{} 9Q{} 32 {} 46Q{} 66 {} 88", x(edge[0]), x(edge[1]), x(edge[2]), x(edge[3]), x(edge[4])), 1.0, fold.fade(u));
            }
        }
    }

    /// Without the light of the window the room is darker: a little on a sunny
    /// day, for that comes through the cloth, more under clouds and in the
    /// evening, and most at night. The lamp helps.
    fn shade(&self, b: &mut Brush) {
        if self.drawn <= 0.0 {
            return;
        }
        let gray = self.clouds || matches!(self.sky, Some(Sky::Rain(_) | Sky::Snow(_)));
        // How dark it gets, and how much comes through.
        let (dark, through, light) = match (self.hour, gray) {
            (Hour::Day, false) => (0.30, 0.42, c(0xffe9a8)),
            (Hour::Day, true) => (0.38, 0.16, c(0xe6ecf2)),
            (Hour::Dawn, _) => (0.42, 0.20, c(0xffd9a8)),
            (Hour::Dusk, _) => (0.46, 0.18, c(0xffb070)),
            (Hour::Night, _) => (0.44, 0.0, WHITE),
        };
        let lit = self.lit();
        let (wide, tall) = SIZE;
        let night = if self.dark() { c(0x04061a) } else { c(0x1e1220) };
        b.area([0.0, 0.0, wide, tall], 18.0, night.fade(dark * self.drawn * if lit { 0.5 } else { 1.0 }));
        if lit {
            b.glow(199.5, 67.0, 58.0, c(0xffc766).fade(0.34 * self.drawn));
        }
        if through > 0.0 {
            let much = through * self.drawn;
            // The panes shine through, with the cross between them.
            for [l, r] in [[22.0, 65.5], [68.5, 112.0]] {
                for [t, bottom] in [[15.0, 46.5], [49.0, 80.0]] {
                    b.area([l - 1.2, t - 1.2, r + 1.2, bottom + 1.2], 3.0, light.fade(much * 0.4));
                    b.area([l, t, r, bottom], 2.0, light.fade(much * 0.6));
                }
            }
            b.glow(67.0, 47.0, 74.0, light.fade(much * 0.5));
            // And a narrow streak falls between them onto the floor.
            if !gray {
                b.line((67.5, 12.0), (67.5, 86.0), 0.9, light.fade(much * 1.6));
                b.fill("M66 108L69.500 108L78 137L70 137z", light.fade(much * 0.7));
            }
        }
    }

    fn shelf(&self, b: &mut Brush) {
        let dim = if self.dark() { 0.4 } else { 0.0 };
        let c = |rgb: u32| c(rgb).mix(1.0 - dim, Color(0x20264a, 1.0));
        b.area([134.0, 41.0, 192.0, 45.0], 1.5, c(0xa9703f));
        b.area([134.0, 45.0, 192.0, 46.5], 0.0, Color(0, 0.13));
        for (x, h, w, rgb) in [(138.0, 17.0, 5.0, 0xe4573d), (143.5, 14.0, 4.5, 0x3f8fd6), (148.5, 18.5, 5.5, 0x5cae66), (154.5, 15.0, 4.0, 0xf2b63c)] {
            b.area([x, 41.0 - h, x + w, 41.0], 1.0, c(rgb));
            b.area([x + 1.0, 44.0 - h, x + w - 1.0, 45.0 - h], 0.0, WHITE.fade(0.45));
        }
        // A cactus.
        b.fill("M171 34h12l-1.500 7h-9z", c(0xd9683f));
        b.area([174.0, 20.0, 180.0, 35.0], 3.0, c(0x5aa564));
        b.draw("M174.500 30h-3.500v-4M179.500 28h3.500v-4", 2.6, c(0x5aa564));
        b.dot(177.0, 20.0, 1.8, c(0xff8fb0));
        // A picture of an apricot.
        b.area([322.0, 13.0, 350.0, 39.0], 2.5, c(0xb77b4a));
        b.area([324.5, 15.5, 347.5, 36.5], 1.0, c(0xfff4e0));
        b.dot(336.0, 27.5, 6.2, c(0xffa13d));
        b.dot(334.0, 25.5, 2.0, WHITE.fade(0.45));
        b.fill("M336 21.500q1-4.500 6-4.500q-.5 5-6 4.500z", c(0x5cae66));
    }

    fn toys(&self, b: &mut Brush) {
        let dim = if self.dark() { 0.35 } else { 0.0 };
        let c = |rgb: u32| c(rgb).mix(1.0 - dim, Color(0x20264a, 1.0));
        // Blocks.
        for (x, y, rgb) in [(22.0, 113.0, 0x3f8fd6), (35.0, 113.0, 0xf2b63c), (28.5, 101.0, 0xe4573d)] {
            b.area([x, y, x + 12.0, y + 12.0], 2.0, c(rgb));
            b.frame([x + 2.5, y + 2.5, x + 9.5, y + 9.5], 1.0, 1.0, WHITE.fade(0.5));
        }
        // The ball rolls away and comes back.
        let u = self.pushed.map_or(1.0, |p| ((self.t - p) / 1.6).clamp(0.0, 1.0));
        let way = (u * std::f32::consts::PI).sin();
        let (x, y, turn) = (75.0 + way * 38.0, 119.0 - (u * std::f32::consts::PI * 3.0).sin().abs() * 9.0 * (1.0 - u), way * 4.2);
        b.area([x - 9.0, 128.0, x + 9.0, 131.5], 2.0, Color(0, 0.16));
        b.dot(x, y, 10.0, c(0xf4f1ea));
        for i in 0..3 {
            let a = turn + i as f32 * 2.094;
            let (s, k) = a.sin_cos();
            let (s2, k2) = (a + 1.05).sin_cos();
            b.fill(&format!("M{x} {y}L{} {}A10 10 0 0 1 {} {}z", x + 10.0 * k, y + 10.0 * s, x + 10.0 * k2, y + 10.0 * s2), c([0xe4573d, 0x3f8fd6, 0xf2b63c][i]));
        }
        b.dot(x, y, 2.0, c(0xf4f1ea));
        b.dot(x - 3.5, y - 4.0, 2.2, WHITE.fade(0.45));
        // A small boat on wheels.
        b.fill("M100 118h24l-4 7h-16z", c(0x5cae66));
        b.line((111.0, 118.0), (111.0, 104.0), 1.4, c(0xa9703f));
        b.fill("M112.500 104.500v11h9z", c(0xfff4e0));
        b.fill("M109.500 107v8.500h-6.500z", c(0xe4573d));
        b.dot(106.0, 126.0, 2.4, c(0x54342a));
        b.dot(118.0, 126.0, 2.4, c(0x54342a));
    }

    fn fan(&self, b: &mut Brush) {
        let (x, y) = (147.0, 63.0);
        let metal = if self.dark() { c(0x7f88ad) } else { c(0x7f8b99) };
        b.area([134.0, 118.0, 160.0, 122.5], 2.2, metal);
        b.line((x, 80.0), (x, 119.0), 3.0, metal);
        b.dot(x, y, 18.0, WHITE.fade(0.26));
        for i in 0..3 {
            let a = self.t * 11.0 + i as f32 * 2.094;
            let at = |a: f32, r: f32| (x + r * a.cos(), y + r * a.sin());
            let (p, q, m) = (at(a, 15.0), at(a + 0.95, 15.0), at(a + 0.5, 17.0));
            b.fill(&format!("M{x} {y}L{} {}Q{} {} {} {}z", p.0, p.1, m.0, m.1, q.0, q.1), c(0x4aa8e8).fade(0.72));
        }
        b.draw(&format!("M{} {y}a18 18 0 1 0 36 0a18 18 0 1 0-36 0z", x - 18.0), 1.8, metal);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            b.line((x + 5.0 * a.cos(), y + 5.0 * a.sin()), (x + 17.0 * a.cos(), y + 17.0 * a.sin()), 0.6, metal.fade(0.8));
        }
        b.dot(x, y, 4.0, c(0xf4f1ea));
        // The wind goes to the bed.
        for i in 0..3 {
            let u = (self.t * 0.8 + i as f32 / 3.0).fract();
            let (x, y) = (170.0 + u * 34.0, 55.0 + i as f32 * 8.0);
            b.draw(&format!("M{x} {y}q5-3.500 10 0t10 0"), 1.2, WHITE.fade(0.7 * (u * 4.0).min((1.0 - u) * 2.0).min(1.0)));
        }
    }

    fn lamp(&self, b: &mut Brush) {
        let on = self.lit();
        let wood = if self.dark() { c(0x5d4a63) } else { c(0xb77b4a) };
        // A small table.
        b.area([186.0, 84.0, 213.0, 88.0], 1.5, wood);
        b.area([189.0, 88.0, 210.0, 114.0], 1.5, wood.mix(0.82, Color(0, 1.0)));
        b.area([191.5, 91.0, 207.5, 100.5], 1.5, wood);
        b.dot(199.5, 95.8, 1.3, c(0xf7e3a8));
        if on {
            b.glow(199.5, 67.0, if self.dark() { 62.0 } else { 34.0 }, c(0xffc766).fade(if self.dark() { 0.8 } else { 0.55 }));
        }
        b.line((199.5, 74.0), (199.5, 82.0), 2.4, c(0xf4f1ea));
        b.area([193.5, 81.0, 205.5, 84.5], 1.7, c(0xf4f1ea));
        b.fill("M193.500 57h12l5 17h-22z", if on { c(0xffe2a0) } else if self.dark() { c(0x7d6f96) } else { c(0xf6d8a4) });
    }

    fn bed(&self, b: &mut Brush) {
        let night = if self.dark() { if self.lit() { 0.8 } else { 0.62 } } else { 1.0 };
        let c = |rgb: u32| c(rgb).mix(night, Color(0x1c2148, 1.0));
        let (wood, dark) = (c(0xc98a52), c(0xa66a38));
        b.area([218.0, 122.0, 388.0, 128.0], 3.0, Color(0, 0.2));
        // The head of the bed is at the right.
        b.area([376.0, 44.0, 386.0, 126.0], 4.0, wood);
        b.dot(381.0, 44.0, 6.0, wood);
        b.dot(379.5, 42.5, 1.8, WHITE.fade(0.35));
        b.area([216.0, 78.0, 225.0, 126.0], 4.0, wood);
        b.dot(220.5, 78.0, 5.5, wood);
        b.area([222.0, 107.0, 378.0, 118.0], 2.0, dark);
        b.area([222.0, 107.0, 378.0, 109.0], 0.0, WHITE.fade(0.18));
        // The mattress, the sheet and the pillow.
        b.area([223.0, 94.0, 378.0, 109.0], 5.0, c(0xfffaf0));
        b.area([223.0, 102.0, 378.0, 104.0], 0.0, c(0x9fc4e8));
        b.fill("M326 95Q322 79 335 78Q352 74 369 78Q379 80 375 95Q350 99 326 95z", c(0xffffff));
        b.draw("M331 90Q350 95 371 90", 1.0, c(0xcfd6e2));
        if let Some(him) = &self.him {
            let [l, t, r, bottom] = Self::lies(him);
            b.to.photo(him, [l + b.x, t + b.y, r + b.x, bottom + b.y], 0.0, b.faint);
        }
        // Without him a thick one lies folded at his feet.
        if self.cold && self.him.is_none() {
            let (wool, wool2) = (c(0x4f86c6), c(0x3c6da9));
            b.area([228.0, 83.0, 288.0, 97.0], 5.0, wool);
            b.area([228.0, 88.5, 288.0, 91.0], 0.0, WHITE.fade(0.32));
            for x in [240.0, 256.0, 272.0] {
                b.line((x, 84.0), (x, 96.0), 2.2, wool2);
            }
        } else if !self.hot {
            let mirror = b.mirror.take();
            self.blanket(b, night);
            b.mirror = mirror;
        }
        if self.waits {
            let more = 0.55 + 0.45 * (self.t * 5.0).sin().abs();
            let [l, t, r, bottom] = BED;
            b.frame([l - 2.0, t - 12.0, r + 2.0, bottom + 6.0], 14.0, 2.4, Color(0xffb14a, more));
        }
    }
}

/// The blanket reaches from here to the end of the bed.
const FEET: f32 = 376.0;
/// A place on it every so many units.
const STEP: f32 = 3.0;

impl Room {
    /// Where the picture of him goes: left, top, right, bottom.
    fn lies(him: &Photo) -> [f32; 4] {
        let (l, r, bottom) = HIM;
        let high = ((r - l) * him.h as f32 / him.w as f32).min(HIGH);
        let wide = high * him.w as f32 / him.h as f32;
        let x = l + (r - l - wide) / 2.0;
        [x, bottom - high, x + wide, bottom]
    }

    /// How high cloth lies at each step from `from` on: on him where he is,
    /// from him down to the mattress in a slope, as cloth does, and soft.
    fn drape(&self, from: f32, thick: f32) -> Vec<f32> {
        let count = ((FEET - from) / STEP).ceil().max(2.0) as usize + 1;
        // A little more on both sides, so that the ends are soft too.
        let more = 8;
        let all: Vec<f32> = (0..count + 2 * more)
            .map(|i| {
                let x = from + (i as f32 - more as f32) * STEP;
                let bed = 93.0;
                let Some(him) = &self.him else { return bed };
                let [l, t, r, bottom] = Self::lies(him);
                if x < l || x > r {
                    return bed;
                }
                him.top(((x - l) / (r - l) * him.w as f32) as u32).map_or(bed, |y| (t + y as f32 / him.h as f32 * (bottom - t)).min(bed))
            })
            .collect();
        // Cloth hangs through between two high places only a little.
        let slope: Vec<f32> = (0..all.len()).map(|i| all.iter().enumerate().map(|(n, y)| y + n.abs_diff(i) as f32 * STEP * 1.5).fold(f32::MAX, f32::min)).collect();
        (more..count + more).map(|i| (i - 4..=i + 4).map(|n| slope[n] * (5.0 - n.abs_diff(i) as f32)).sum::<f32>() / 25.0 - thick).collect()
    }

    /// The blanket over him: he pulls it up when he has lain down.
    fn blanket(&self, b: &mut Brush, night: f32) {
        let c = |rgb: u32| c(rgb).mix(night, Color(0x1c2148, 1.0));
        let (cloth, line, turned) = if self.cold { (c(0x5a92d2), c(0x2f5c98), c(0xf7f3ec)) } else { (c(0xffb27d), c(0xd97438), c(0xfff4e8)) };
        let (up, thick) = match &self.him {
            Some(him) => {
                let [l, _, r, _] = Self::lies(him);
                // To his chin when it is cold, else only over his belly.
                (l + (r - l) * if self.cold { 0.54 } else { 0.64 }, if self.cold { 3.4 } else { 1.8 })
            }
            None => (296.0, 2.0),
        };
        let from = FEET - 12.0 - (FEET - 12.0 - up) * self.pulled;
        let tops = &self.drape(from, thick)[..];
        let last = tops.len() - 1;
        let x = &|i: usize| (from + i as f32 * STEP).min(FEET);
        let hem = &|x: f32| 113.5 + (x * 0.19).sin() * 1.3 + (x * 0.07 + 1.0).sin() * 0.9;
        // Its end goes around him: from behind him forward, and down over the
        // edge of the bed.
        let (y0, y1) = (tops[0], hem(from));
        let round = (y1 - y0) * 0.27;
        let end = &|u: f32| {
            let v = 1.0 - u;
            let (a, b, c, d) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
            (from + 1.0 - round * (b * 0.85 + c * 1.2 + d * 0.62), a * y0 + b * (y0 + (y1 - y0) * 0.1) + c * (y0 + (y1 - y0) * 0.62) + d * y1)
        };
        let join = |all: &mut dyn Iterator<Item = (f32, f32)>| all.enumerate().map(|(i, (x, y))| format!("{}{x:.2} {y:.2}", if i == 0 { 'M' } else { 'L' })).collect::<String>();
        let steps = |from: usize| (from..=16).map(|i| i as f32 / 16.0);
        // A line over all of it, so far from the upper edge to the hem.
        let over = |part: f32| std::iter::once(end(part)).chain((1..=last).map(move |i| (x(i), tops[i] + (hem(x(i)) - tops[i]) * part)));
        let shape = |part: f32| {
            let first = (part * 16.0).ceil() as usize;
            join(&mut over(part).chain((1..=last).rev().map(|i| (x(i), hem(x(i))))).chain(steps(first).rev().map(end))) + "z"
        };
        // What it covers is in its shade.
        for (wide, dark) in [(11.0, 0.06), (7.0, 0.08), (4.0, 0.1)] {
            b.draw(&join(&mut steps(3).map(|u| (end(u).0 - 0.8, end(u).1))), wide, Color(0x3a1c10, dark));
        }
        b.fill(&shape(0.0), cloth);
        // It is round: lighter on top, darker the further down.
        for part in [0.3, 0.42, 0.54, 0.66, 0.78, 0.9] {
            b.fill(&shape(part), line.fade(0.1));
        }
        let high = |i: usize| hem(x(i)) - tops[i];
        if self.cold {
            // The pattern of the wool goes over him with the cloth.
            for part in [0.24, 0.5, 0.76] {
                b.draw(&join(&mut over(part)), 2.6, WHITE.fade(0.2));
                b.draw(&join(&mut over(part + 0.055)), 0.8, WHITE.fade(0.3));
            }
            for i in (4..last).step_by(6) {
                let (a, y) = (x(i), tops[i]);
                b.draw(&format!("M{a:.2} {:.2}Q{:.2} {:.2} {:.2} {:.2}", y + 0.8, a + 2.6, y + high(i) * 0.5, a + 0.6, hem(a) - 0.6), 2.2, line.fade(0.35));
            }
        }
        // Folds: they come from where he is highest and get wider below. A
        // dark side and a light one each.
        let mut folds = vec![(0.16, 0.2, 0.96, 3.4), (0.36, 0.42, 0.98, 2.6), (0.52, 0.16, 0.9, 3.8), (0.7, 0.34, 0.97, 2.8), (0.87, 0.12, 0.92, 3.2)];
        if last < 14 {
            folds.truncate(3);
        }
        for (at, begin, end, wide) in folds {
            let i = ((last as f32 * at) as usize).min(last);
            let lean = (at - 0.35) * 11.0;
            let (a, y) = (x(i), tops[i]);
            let (y0, y1) = (y + high(i) * begin, y + high(i) * end);
            let (mid, foot) = ((y0 + y1) / 2.0, (a + lean).min(FEET - 2.0));
            b.fill(&format!("M{a:.2} {y0:.2}Q{:.2} {mid:.2} {:.2} {y1:.2}L{:.2} {y1:.2}Q{:.2} {mid:.2} {a:.2} {y0:.2}z", a + lean * 0.3 - wide * 0.4, foot - wide * 0.5, foot + wide * 0.5, a + lean * 0.3 + wide * 0.55), line.fade(0.4));
            b.draw(&format!("M{:.2} {:.2}Q{:.2} {mid:.2} {:.2} {:.2}", a + 1.6, y0 + 2.0, a + lean * 0.3 + wide * 0.55 + 1.3, foot + wide * 0.5 + 1.2, y1 - 1.0), 1.2, WHITE.fade(0.26));
        }
        // Where it goes over the edge of the mattress.
        b.draw(&(1..=last).map(|i| format!("{}{:.2} {:.2}", if i == 1 { 'M' } else { 'L' }, x(i), (tops[i] + 9.0).max(100.0) + (x(i) * 0.11).sin() * 0.7)).collect::<String>(), 3.4, line.fade(0.16));
        // Light on its upper edge, and the hem.
        b.draw(&(0..=last).map(|i| format!("{}{:.2} {:.2}", if i == 0 { 'M' } else { 'L' }, x(i), tops[i] + 1.7)).collect::<String>(), 1.7, WHITE.fade(0.34));
        b.draw(&(0..=last).map(|i| format!("{}{:.2} {:.2}", if i == 0 { 'M' } else { 'L' }, x(i), hem(x(i)) - 2.2)).collect::<String>(), 0.9, line.fade(0.5));
        // The end at his chest is turned back, with the light side out.
        let wide = if self.cold { 9.5 } else { 7.0 } * (0.5 + round / 28.0).min(1.0);
        let inner = |u: f32| (end(u).0 + wide * (0.3 + 0.7 * (u * 1.9).min(1.0)), end(u).1 + 0.7);
        b.draw(&join(&mut steps(0).map(|u| (inner(u).0 + 1.1, inner(u).1 + 0.5))), 3.0, line.fade(0.42));
        b.fill(&(join(&mut steps(0).map(end).chain(steps(0).rev().map(inner))) + "z"), turned);
        b.draw(&join(&mut steps(3).map(|u| ((end(u).0 + inner(u).0) / 2.0 + 0.6, end(u).1 - 1.5))), 0.9, c(0xb9a48f).fade(0.5));
        b.draw(&join(&mut steps(1).map(|u| (inner(u).0 - 1.0, inner(u).1))), 1.6, c(0xb9a48f).fade(0.32));
        b.draw(&join(&mut steps(2).map(|u| (end(u).0 + 0.9, end(u).1))), 1.0, WHITE.fade(0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plate::Plate;
    use windows_numerics::Matrix3x2;

    #[test]
    fn the_blanket_lies_on_him() {
        let him = crate::notch::room_guest().unwrap();
        let mut room = Room { hour: Hour::Day, sky: None, clouds: false, cold: true, hot: false, lamp: None, drawn: 0.0, slides: false, him: Some(him.clone()), pulled: 1.0, t: 0.0, waits: false, pushed: None };
        let [l, _, r, _] = Room::lies(&him);
        let from = l + (r - l) * 0.5;
        let on = room.drape(from, 3.0);
        // Nowhere below his belly, never steeper than cloth lies, flat at the end of the bed.
        for (i, y) in on.iter().enumerate() {
            let x = from + i as f32 * STEP;
            let top = him.top(((x - l) / (r - l) * him.w as f32) as u32).map_or(93.0, |t| 101.0 - HIGH.min((r - l) * him.h as f32 / him.w as f32) * (1.0 - t as f32 / him.h as f32));
            assert!(*y < top + 4.0, "{x} {y} {top}");
        }
        assert!(on.windows(2).all(|w| (w[0] - w[1]).abs() <= STEP * 1.52) && on.iter().fold(99.0f32, |a, y| a.min(*y)) < 70.0 && on.last().unwrap() > &80.0, "{on:?}");
        room.him = None;
        assert!(room.drape(296.0, 2.0).iter().all(|y| (y - 91.0).abs() < 0.01));
        assert_eq!((pulled(0.5), pulled(9.0)), (0.0, 1.0));
    }

    #[test]
    fn the_curtains_go_all_the_way_and_back() {
        assert_eq!((drawn(0.0, true, 0.0), drawn(0.0, true, 5.0), drawn(1.0, false, 5.0)), (0.0, 1.0, 0.0));
        // Who pulls again on the way starts from there.
        assert_eq!(drawn(0.4, false, 0.0), 0.4);
        let rain = Room { hour: Hour::Day, sky: Some(Sky::Rain(2)), clouds: true, cold: false, hot: false, lamp: None, drawn: 0.0, slides: false, him: None, pulled: 1.0, t: 0.0, waits: false, pushed: None };
        assert!(rain.moves() && !Room { drawn: 1.0, ..rain.clone() }.moves(), "nobody sees the rain behind them");
        assert!(Room { drawn: 1.0, slides: true, ..rain }.moves());
    }

    #[test]
    fn the_hours() {
        let h = 36e5;
        assert_eq!([3.0, 6.5, 12.0, 17.8, 23.0].map(|at| hour(at * h, 7.0 * h, 17.5 * h)), [Hour::Night, Hour::Dawn, Hour::Day, Hour::Dusk, Hour::Night]);
    }

    /// Eight of them, to look at.
    #[test]
    #[ignore]
    fn rooms() {
        let calm = Room { hour: Hour::Day, sky: None, clouds: false, cold: false, hot: false, lamp: None, drawn: 0.0, slides: false, him: None, pulled: 1.0, t: 3.3, waits: false, pushed: None };
        let him = crate::notch::room_guest();
        let all = [
            calm.clone(),
            Room { hot: true, him: him.clone(), ..calm.clone() },
            Room { hour: Hour::Dawn, him: him.clone(), ..calm.clone() },
            Room { hour: Hour::Dusk, clouds: true, him: him.clone(), pulled: 0.5, ..calm.clone() },
            Room { hour: Hour::Night, him: him.clone(), ..calm.clone() },
            Room { hour: Hour::Night, sky: Some(Sky::Snow(2)), cold: true, him: him.clone(), lamp: Some(false), ..calm.clone() },
            Room { sky: Some(Sky::Rain(2)), cold: true, him: him.clone(), ..calm.clone() },
            Room { sky: Some(Sky::Snow(2)), cold: true, waits: true, pushed: Some(2.8), ..calm.clone() },
            // And with the curtains: open and shut, by day and by night.
            Room { drawn: 0.5, slides: true, ..calm.clone() },
            Room { drawn: 1.0, him: him.clone(), ..calm.clone() },
            Room { drawn: 1.0, sky: Some(Sky::Rain(2)), him: him.clone(), ..calm.clone() },
            Room { drawn: 1.0, hour: Hour::Dusk, him: him.clone(), ..calm.clone() },
            Room { drawn: 1.0, hour: Hour::Night, him: him.clone(), ..calm.clone() },
            Room { drawn: 1.0, hour: Hour::Night, lamp: Some(false), him: him.clone(), ..calm },
        ];
        let k = 1.5;
        let plate = Plate::new((844.0 * k) as i32, (1033.0 * k) as i32).unwrap();
        let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 };
        let mut layer = Layer::new(&[]);
        for (i, room) in all.iter().enumerate() {
            let (x, y) = (5.0 + (i % 2) as f32 * 420.0, 5.0 + (i / 2) as f32 * 147.0);
            room.draw(&mut layer, [x, y, x + SIZE.0, y + SIZE.1], 1.0);
        }
        let begun = std::time::Instant::now();
        plate.draw(|d| { unsafe { d.SetTransform(&to) }; layer.run(d, &to) }).unwrap();
        println!("one room {:.2} ms", begun.elapsed().as_secs_f64() * 125.0);
        std::fs::write(std::env::var("GB_OUT").unwrap() + "/rooms.bin", plate.bytes()).unwrap();
        println!("rooms.bin {} {}", plate.width, plate.height);
    }
}
