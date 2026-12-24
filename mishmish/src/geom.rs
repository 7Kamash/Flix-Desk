//! Points, soft steps and dice. Everything is in the creature's own units: it
//! is about 100 high, stands on y = 0, and y grows downwards as on a screen.
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

pub const fn v(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// The same way, one long. Nothing stays nothing.
    pub fn unit(self) -> V2 {
        let l = self.len();
        if l > 1e-6 { self * (1.0 / l) } else { V2::default() }
    }

    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }

    /// Turned by a right angle, clockwise on the screen.
    pub fn side(self) -> V2 {
        v(-self.y, self.x)
    }

    pub fn turned(self, angle: f32) -> V2 {
        let (s, c) = angle.sin_cos();
        v(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    pub fn to(self, other: V2, t: f32) -> V2 {
        v(mix(self.x, other.x, t), mix(self.y, other.y, t))
    }

    pub fn times(self, by: V2) -> V2 {
        v(self.x * by.x, self.y * by.y)
    }

    /// The other side of the creature.
    pub fn mirrored(self) -> V2 {
        v(-self.x, self.y)
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        v(self.x + o.x, self.y + o.y)
    }
}

impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        v(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, by: f32) -> V2 {
        v(self.x * by, self.y * by)
    }
}

impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        v(-self.x, -self.y)
    }
}

impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        *self = *self + o;
    }
}

/// The corners of the smallest box around all of them.
pub fn bounds(points: &[V2]) -> (V2, V2) {
    let first = points.first().copied().unwrap_or_default();
    points.iter().fold((first, first), |(a, b), p| (v(a.x.min(p.x), a.y.min(p.y)), v(b.x.max(p.x), b.y.max(p.y))))
}

/// The same with a depth: z grows towards the one who looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn unit(self) -> V3 {
        let l = self.len();
        if l > 1e-6 { self * (1.0 / l) } else { V3::default() }
    }

    /// As it is seen, without its depth.
    pub fn flat(self) -> V2 {
        v(self.x, self.y)
    }

    /// On a ball of radius 1, how far to the right and down of its front it
    /// is, in radians.
    pub fn on_ball(right: f32, down: f32) -> V3 {
        let ((a, front), (b, wide)) = (right.sin_cos(), down.sin_cos());
        v3(a * wide, b, front * wide)
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, by: f32) -> V3 {
        v3(self.x * by, self.y * by, self.z * by)
    }
}

/// How something round is turned: first its front goes down, then to the side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    right: (f32, f32),
    down: (f32, f32),
}

impl Turn {
    /// In radians. What was in front is then to the right, and further down.
    pub fn new(right: f32, down: f32) -> Turn {
        Turn { right: right.sin_cos(), down: down.sin_cos() }
    }

    pub fn of(&self, p: V3) -> V3 {
        let ((s, c), (y, z)) = (self.down, (p.y, p.z));
        let (y, z) = (y * c + z * s, z * c - y * s);
        let (s, c) = self.right;
        v3(p.x * c + z * s, y, z * c - p.x * s)
    }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 before `from`, 1 after `to`, and a soft way between. Works backwards too.
pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Dice that fall the same way for the same seed.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5851_f42d_4c95_7f2d)
    }

    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// From 0 to just below 1.
    pub fn roll(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        mix(a, b, self.roll())
    }

    /// From -1 to 1, mostly near 0.
    pub fn about(&mut self) -> f32 {
        self.roll() + self.roll() - 1.0
    }
}

/// Something that is pulled to a place, goes too far, and comes to rest there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub at: f32,
    pub speed: f32,
}

impl Spring {
    /// `beats` is how often a second it swings, `calm` how fast that ends: at
    /// 1 it doesn't swing at all.
    pub fn step(&mut self, dt: f32, to: f32, beats: f32, calm: f32) {
        let w = beats * std::f32::consts::TAU;
        // In short steps, or a stiff one would fly away.
        let steps = (dt * w * 3.0).ceil().max(1.0);
        let dt = dt / steps;
        for _ in 0..steps as usize {
            self.speed += (w * w * (to - self.at) - 2.0 * calm * w * self.speed) * dt;
            self.at += self.speed * dt;
        }
    }

    pub fn still(&self, to: f32, by: f32) -> bool {
        (self.at - to).abs() < by && self.speed.abs() < by * 8.0
    }
}

/// Soft hills between -1 and 1, one about every unit.
pub fn hills(x: f32, y: f32, seed: u64) -> f32 {
    let at = |ix: i32, iy: i32| Dice::new(seed ^ (ix as u32 as u64) << 32 ^ (iy as u32 as u64)).roll() * 2.0 - 1.0;
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (smooth(0.0, 1.0, x - fx), smooth(0.0, 1.0, y - fy));
    let (ix, iy) = (fx as i32, fy as i32);
    mix(mix(at(ix, iy), at(ix + 1, iy), tx), mix(at(ix, iy + 1), at(ix + 1, iy + 1), tx), ty)
}

/// A curve with two handles.
#[derive(Clone, Copy, Debug)]
pub struct Curve(pub V2, pub V2, pub V2, pub V2);

impl Curve {
    pub fn at(&self, t: f32) -> V2 {
        let s = 1.0 - t;
        self.0 * (s * s * s) + self.1 * (3.0 * s * s * t) + self.2 * (3.0 * s * t * t) + self.3 * (t * t * t)
    }

    /// Which way it goes there, one long.
    pub fn way(&self, t: f32) -> V2 {
        let s = 1.0 - t;
        ((self.1 - self.0) * (s * s) + (self.2 - self.1) * (2.0 * s * t) + (self.3 - self.2) * (t * t)).unit()
    }

    pub fn long(&self) -> f32 {
        let points: Vec<V2> = (0..=12).map(|i| self.at(i as f32 / 12.0)).collect();
        points.windows(2).map(|p| (p[1] - p[0]).len()).sum()
    }

    pub fn mirrored(&self) -> Curve {
        Curve(self.0.mirrored(), self.1.mirrored(), self.2.mirrored(), self.3.mirrored())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dice_are_fair_and_the_same_each_time() {
        let all = |seed| { let mut d = Dice::new(seed); (0..4000).map(|_| d.roll()).collect::<Vec<_>>() };
        let a = all(7);
        assert_eq!(a, all(7));
        assert_ne!(a, all(8));
        assert!(a.iter().all(|r| (0.0..1.0).contains(r)));
        let middle = a.iter().sum::<f32>() / a.len() as f32;
        assert!((middle - 0.5).abs() < 0.02, "{middle}");
    }

    #[test]
    fn turning_moves_the_front() {
        let front = v3(0.0, 0.0, 1.0);
        let near = |a: V3, b: V3| (a - b).len() < 1e-5;
        assert!(near(Turn::new(0.0, 0.0).of(front), front));
        assert!(near(Turn::new(0.4, 0.0).of(front), V3::on_ball(0.4, 0.0)));
        assert!(near(Turn::new(0.4, 0.3).of(front), V3::on_ball(0.4, 0.3)));
        assert!(near(Turn::new(std::f32::consts::PI, 0.0).of(v3(1.0, 0.0, 0.0)), v3(-1.0, 0.0, 0.0)), "from behind, right is left");
        let p = v3(0.3, -0.5, 0.2);
        assert!((Turn::new(1.1, -0.7).of(p).len() - p.len()).abs() < 1e-5, "it keeps its size");
    }

    #[test]
    fn a_spring_comes_to_rest_however_long_the_steps_are() {
        for dt in [0.004, 0.016, 0.2] {
            let mut s = Spring { at: 0.0, speed: 9.0 };
            let mut far = 0.0f32;
            for _ in 0..(4.0 / dt) as usize {
                s.step(dt, 1.0, 3.0, 0.25);
                far = far.max(s.at);
            }
            assert!(s.still(1.0, 0.01) && far < 2.5 && far > 1.0, "{dt}: {s:?}, as far as {far}");
        }
    }

    #[test]
    fn steps_are_soft_both_ways() {
        assert_eq!((smooth(0.0, 1.0, -3.0), smooth(0.0, 1.0, 0.5), smooth(0.0, 1.0, 9.0)), (0.0, 0.5, 1.0));
        assert_eq!((smooth(1.0, 0.0, 0.0), smooth(1.0, 0.0, 1.0)), (1.0, 0.0));
    }

    #[test]
    fn a_curve_begins_and_ends_where_it_should() {
        let c = Curve(v(1.0, 2.0), v(4.0, 0.0), v(9.0, 3.0), v(5.0, -7.0));
        assert_eq!((c.at(0.0), c.at(1.0)), (c.0, c.3));
        assert!((c.way(0.3).len() - 1.0).abs() < 1e-5);
        assert_eq!(c.mirrored().at(0.5), c.at(0.5).mirrored());
    }

    #[test]
    fn hills_are_soft() {
        for i in 0..200 {
            let x = i as f32 * 0.13;
            assert!((hills(x, 0.4, 3) - hills(x + 0.01, 0.4, 3)).abs() < 0.05);
        }
    }
}
