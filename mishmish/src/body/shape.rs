//! The solids it is made of: balls that can be turned all around, and limbs
//! that go along a line.
use crate::geom::{mix, smooth, v, Turn, V2, V3};
use std::f32::consts::FRAC_PI_2;

/// Something round. Each place on it is one on a ball of radius 1, which is
/// then made as wide and as high as this one.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub middle: V2,
    pub half: V2,
    /// How wide it is on top, 1 being as wide as `half`.
    pub top: f32,
    /// Above and below: 2 is round, more has fuller corners.
    pub square: (f32, f32),
    pub turn: Turn,
}

impl Ball {
    pub fn round(middle: V2, half: V2, turn: Turn) -> Self {
        Self { middle, half, top: 1.0, square: (2.0, 2.0), turn }
    }

    /// Where something is that is seen at `u` on the ball of radius 1.
    pub fn at(&self, u: V2) -> V2 {
        let r = u.len();
        let full = if r > 1e-4 && self.square != (2.0, 2.0) {
            let (c, s) = (u.x.abs() / r, u.y.abs() / r);
            let e = mix(self.square.0, self.square.1, smooth(-0.35, 0.35, u.y));
            mix(1.0, (c.powf(e) + s.powf(e)).powf(-1.0 / e), r)
        } else {
            1.0
        };
        let wide = mix(self.top, 1.0, smooth(-1.0, 0.25, u.y));
        self.middle + v(u.x * self.half.x * wide * full, u.y * self.half.y * full)
    }

    /// The line around it.
    pub fn edge(&self, points: usize) -> Vec<V2> {
        (0..points).map(|i| { let (s, c) = (i as f32 / points as f32 * std::f32::consts::TAU).sin_cos(); self.at(v(c, s)) }).collect()
    }

    /// Something flat on its skin, `right` and `down` of its front: where that
    /// is, and what is right and down there as it is seen. None at the back.
    pub fn front(&self, right: f32, down: f32) -> Option<(V2, V2, V2)> {
        let n = self.turn.of(V3::on_ball(right, down));
        if n.z < 0.06 {
            return None;
        }
        let ((sa, ca), (sb, cb)) = (right.sin_cos(), down.sin_cos());
        let across = self.turn.of(V3 { x: ca, y: 0.0, z: -sa });
        let along = self.turn.of(V3 { x: -sa * sb, y: cb, z: -ca * sb });
        Some((self.at(n.flat()), across.flat(), along.flat()))
    }
}

/// An arm, a leg, an ear, a tail or a lock of hair: it goes through its
/// points, from where it grows to its tip.
#[derive(Clone, Debug, Default)]
pub struct Limb {
    pub points: Vec<V2>,
    /// Half of its width at each of the points.
    pub wide: Vec<f32>,
}

impl Limb {
    pub fn new(points: &[V2], wide: &[f32]) -> Limb {
        debug_assert!(points.len() > 2 && points.len() == wide.len());
        Limb { points: points.to_vec(), wide: wide.to_vec() }
    }

    /// Between which points `t` is, from 0 to 1, and how far between them.
    fn between(&self, t: f32) -> (usize, f32) {
        let last = self.points.len() - 1;
        let at = t.clamp(0.0, 1.0) * last as f32;
        let i = (at as usize).min(last - 1);
        (i, at - i as f32)
    }

    /// Where it is there, and which way it goes, one long.
    pub fn at(&self, t: f32) -> (V2, V2) {
        let (i, s) = self.between(t);
        let last = self.points.len() - 1;
        let p = |k: i32| self.points[(i as i32 + k).clamp(0, last as i32) as usize];
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        let (from, to) = ((c - a) * 0.5, (d - b) * 0.5);
        let (s2, s3) = (s * s, s * s * s);
        let place = b * (2.0 * s3 - 3.0 * s2 + 1.0) + from * (s3 - 2.0 * s2 + s) + c * (3.0 * s2 - 2.0 * s3) + to * (s3 - s2);
        let way = (b - c) * (6.0 * s2 - 6.0 * s) + from * (3.0 * s2 - 4.0 * s + 1.0) + to * (3.0 * s2 - 2.0 * s);
        (place, way.unit())
    }

    pub fn width(&self, t: f32) -> f32 {
        let (i, s) = self.between(t);
        mix(self.wide[i], self.wide[i + 1], smooth(0.0, 1.0, s) * 0.5 + s * 0.5)
    }

    pub fn long(&self) -> f32 {
        self.points.windows(2).map(|p| (p[1] - p[0]).len()).sum()
    }

    /// How far its root is round: up to there it begins before 0.
    pub fn cap(&self) -> f32 {
        self.wide[0] / self.long().max(1e-3)
    }

    /// Where it is, which way it goes, and how wide it is there. `cap` is what
    /// the function of that name says.
    pub fn place(&self, t: f32, cap: f32) -> (V2, V2, f32) {
        let (at, way) = self.at(t);
        if t >= 0.0 || cap <= 0.0 {
            return (at, way, self.width(t));
        }
        let back = (t / cap).max(-1.0);
        (at + way * (back * self.wide[0]), way, self.wide[0] * (1.0 - back * back).sqrt())
    }

    /// The line around a piece of it: down on one side and back on the other.
    /// Its root is round when it begins before 0.
    pub fn edge(&self, from: f32, to: f32) -> Vec<V2> {
        self.edge_by(from, to, |_, wide| wide)
    }

    /// The same for something around it: `by` says how wide that is at a place
    /// where the limb has some width.
    pub fn edge_by(&self, from: f32, to: f32, by: impl Fn(f32, f32) -> f32) -> Vec<V2> {
        const STEPS: usize = 15;
        const ROUND: usize = 6;
        let cap = self.cap();
        let from = from.max(-cap);
        // As many around its root as a part of a circle needs.
        let round = if from < 0.0 { ROUND } else { 0 };
        let place = |i: usize, side: f32| {
            let t = if i < round { from * (i as f32 / ROUND as f32 * FRAC_PI_2).cos() } else { mix(from.max(0.0), to, (i - round) as f32 / (STEPS - round) as f32) };
            let (p, way, wide) = self.place(t, cap);
            p + way.side() * (side * by(t, wide))
        };
        (0..=STEPS).map(|i| place(i, 1.0)).chain((0..=STEPS).rev().map(|i| place(i, -1.0))).collect()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_keeps_its_middle_and_its_size() {
        let b = Ball { square: (2.4, 2.4), ..Ball::round(v(3.0, -40.0), v(45.0, 40.0), Turn::new(0.0, 0.0)) };
        assert!((b.at(v(0.0, 0.0)) - b.middle).len() < 1e-3);
        let right = b.at(v(1.0, 0.2)) - b.middle;
        assert!(right.x > 44.0, "the sides stay where they are: {right:?}");
        // Fuller only between the sides.
        let corner = std::f32::consts::FRAC_1_SQRT_2;
        assert!((b.at(v(corner, corner)) - b.middle).len() > v(45.0 * corner, 40.0 * corner).len() + 1.0);
    }

    #[test]
    fn a_face_turns_away() {
        let ball = |turn| Ball::round(v(0.0, -40.0), v(40.0, 40.0), Turn::new(turn, 0.0));
        let (ahead, across, along) = ball(0.0).front(0.0, 0.0).unwrap();
        assert!((ahead - v(0.0, -40.0)).len() < 1e-4 && (across - v(1.0, 0.0)).len() < 1e-5 && (along - v(0.0, 1.0)).len() < 1e-5);
        let (aside, across, along) = ball(1.0).front(0.0, 0.0).unwrap();
        assert!(aside.x > 30.0 && across.len() < 0.6 && (along.len() - 1.0).abs() < 1e-5, "seen from the side it is narrow");
        assert!(ball(1.8).front(0.0, 0.0).is_none() && ball(3.1).front(0.0, 0.0).is_none());
    }

    #[test]
    fn a_limb_goes_through_its_points() {
        let points = [v(0.0, 0.0), v(0.0, 10.0), v(6.0, 18.0), v(16.0, 20.0)];
        let l = Limb::new(&points, &[3.0, 5.0, 4.0, 1.0]);
        for (i, p) in points.iter().enumerate() {
            let t = i as f32 / 3.0;
            assert!((l.at(t).0 - *p).len() < 1e-3 && (l.width(t) - l.wide[i]).abs() < 1e-3);
            assert!((l.at(t).1.len() - 1.0).abs() < 1e-4);
        }
        assert!((26.0..32.0).contains(&l.long()));
        // It is around all of it, and not far from it.
        for p in l.edge(0.0, 1.0) {
            let near = (0..=60).map(|i| (l.at(i as f32 / 60.0).0 - p).len()).fold(f32::MAX, f32::min);
            assert!(near < 5.3, "{p:?} is {near} away");
        }
    }
}
