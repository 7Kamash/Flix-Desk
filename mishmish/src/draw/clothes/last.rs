//! What a shoe is made on: how wide, how low and how high it is from its heel
//! to its tip, and the tube around the ankle. How it is seen from any side
//! follows from that.
use super::prints::Fabric;
use crate::geom::{mix, v, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A cut across a shoe: how far ahead it is, half of how wide, and how high
/// its lower and its upper edge are.
pub(super) type Hoop = (f32, f32, f32, f32);

#[derive(Clone, Copy)]
pub(super) struct Last<'a> {
    pub hoops: &'a [Hoop],
    /// All of it stands so much higher.
    pub lift: f32,
    /// Which way its tip is.
    pub turn: (f32, f32),
    /// A sole has corners; what is above it is round.
    pub flat: bool,
}

impl<'a> Last<'a> {
    pub fn new(hoops: &'a [Hoop], lift: f32, turn: f32) -> Last<'a> {
        Last { hoops, lift, turn: turn.sin_cos(), flat: false }
    }

    pub fn flat(hoops: &'a [Hoop], lift: f32, turn: f32) -> Last<'a> {
        Last { flat: true, ..Last::new(hoops, lift, turn) }
    }

    /// From its heel to its tip.
    pub fn all(&self) -> (f32, f32) {
        (self.hoops[0].0, self.hoops[self.hoops.len() - 1].0)
    }

    /// Half of how wide it is there, its lower edge and its upper one.
    pub fn cut(&self, ahead: f32) -> [f32; 3] {
        let last = self.hoops.len() - 1;
        let i = self.hoops[1..last].iter().take_while(|h| h.0 < ahead).count();
        let list = |k: usize| { let h = self.hoops[k]; [h.1, h.2, h.3] };
        let slope = |k: usize| { let (a, b) = (k.saturating_sub(1), (k + 1).min(last)); (list(a), list(b), self.hoops[b].0 - self.hoops[a].0) };
        let long = self.hoops[i + 1].0 - self.hoops[i].0;
        let t = ((ahead - self.hoops[i].0) / long).clamp(0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        let (from, to, before, after) = (list(i), list(i + 1), slope(i), slope(i + 1));
        std::array::from_fn(|n| {
            let (a, b) = ((before.1[n] - before.0[n]) / before.2 * long, (after.1[n] - after.0[n]) / after.2 * long);
            let at = from[n] * (2.0 * t3 - 3.0 * t2 + 1.0) + a * (t3 - 2.0 * t2 + t) + to[n] * (3.0 * t2 - 2.0 * t3) + b * (t3 - t2);
            at + if n > 0 { self.lift } else { 0.0 }
        })
    }

    /// How high it is there, of what it is in its middle.
    fn arch(&self, across: f32) -> f32 {
        if self.flat { 1.0 } else { (1.0 - across.abs().min(1.0).powi(3)).sqrt() }
    }

    /// Where something is that is so far across, up and ahead.
    pub fn put(&self, across: f32, high: f32, ahead: f32) -> V2 {
        v(across * self.turn.1 + ahead * self.turn.0, -high - self.lift)
    }

    /// Between which places it is seen, from one place along it to another.
    pub fn span(&self, (from, to): (f32, f32)) -> (f32, f32) {
        let (s, c) = (self.turn.0, self.turn.1.abs());
        (0..=16).map(|i| mix(from, to, i as f32 / 16.0)).fold((f32::MAX, f32::MIN), |(a, b), z| { let w = self.cut(z)[0] * c; (a.min(z * s - w), b.max(z * s + w)) })
    }

    /// The line around it from one place along it to another.
    pub fn outline(&self, (from, to): (f32, f32)) -> Vec<V2> {
        const COLUMNS: usize = 26;
        let (s, c) = (self.turn.0, self.turn.1.abs());
        let (left, right) = self.span((from, to));
        let widest = self.hoops.iter().map(|h| h.1).fold(0.0, f32::max) * c;
        let edges: Vec<(f32, f32, f32)> = (0..=COLUMNS).map(|i| {
            let x = mix(left, right, 0.5 - 0.5 * (i as f32 / COLUMNS as f32 * PI).cos());
            // Only what is between these can be seen there.
            let (a, b) = if s.abs() > 0.02 { let (a, b) = ((x - widest) / s, (x + widest) / s); (a.min(b), a.max(b)) } else { (from, to) };
            let (a, b) = (a.clamp(from, to), b.clamp(from, to));
            let (mut low, mut high, mut best) = (f32::MAX, f32::MIN, f32::MAX);
            for k in 0..=16 {
                let z = mix(a, b, k as f32 / 16.0);
                let [w, under, over] = self.cut(z);
                let off = ((x - z * s) / (w * c).max(0.02)).abs();
                if off <= 1.0 {
                    (low, high, best) = (low.min(under), high.max(mix(under, over, self.arch(off))), 0.0);
                } else if off < best {
                    (low, high, best) = (under, if self.flat { over } else { under }, off);
                }
            }
            (x, low, high)
        }).collect();
        edges.iter().map(|e| v(e.0, -e.2)).chain(edges.iter().rev().map(|e| v(e.0, -e.1))).collect()
    }

    /// A place on top of it, `across` being -1 to 1 from side to side, and how
    /// much it is turned to you: less than 0 is behind.
    pub fn on(&self, ahead: f32, across: f32) -> (V2, f32) {
        let t = across.clamp(-1.0, 1.0);
        let [w, low, high] = self.cut(ahead);
        let next = self.cut(ahead + 0.2);
        let (wider, higher) = ((next[0] - w) * 5.0, (next[2] - high) * 5.0);
        let (y, tall) = (self.arch(t), (high - low).max(0.1));
        let way = (3.0 * t * t.abs() / w.max(0.1), 2.0 * y / tall, -2.0 * y * y * higher / tall - 3.0 * t.abs().powi(3) * wider / w.max(0.1));
        let seen = (way.2 * self.turn.1 - way.0 * self.turn.0) / (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().max(1e-3);
        (v(w * t * self.turn.1 + ahead * self.turn.0, -mix(low, high, y)), seen)
    }

    /// The line around a block with corners at these: across, up and ahead.
    pub fn solid(&self, corners: &[(f32, f32, f32)]) -> Vec<V2> {
        around(&corners.iter().flat_map(|(x, y, z)| [self.put(*x, *y, *z), self.put(-x, *y, *z)]).collect::<Vec<_>>())
    }

    /// Through places on it, as far as they are seen.
    pub fn line(&self, places: &[(f32, f32)]) -> Vec<V2> {
        places.windows(2).flat_map(|p| (0..5).map(move |i| (mix(p[0].0, p[1].0, i as f32 / 4.0), mix(p[0].1, p[1].1, i as f32 / 4.0)))).map(|(z, x)| self.on(z, x)).filter(|p| p.1 > 0.0).map(|p| p.0).collect()
    }

    /// Across it at one place, as far as that is seen.
    pub fn over(&self, ahead: f32, (from, to): (f32, f32)) -> Vec<V2> {
        (0..=14).map(|i| self.on(ahead, mix(from, to, i as f32 / 14.0))).filter(|p| p.1 > 0.0).map(|p| p.0).collect()
    }

    /// A band over it. None if that is behind.
    pub fn band(&self, (from, to): (f32, f32), across: (f32, f32)) -> Option<Vec<V2>> {
        let (a, b) = (self.over(from, across), self.over(to, across));
        (a.len() > 1 && b.len() > 1).then(|| a.into_iter().chain(b.into_iter().rev()).collect())
    }

    /// To print on it: down is ahead, and around is from side to side.
    pub fn fabric(&'a self) -> Fabric<'a> {
        let (from, to) = self.all();
        Fabric::new(move |down, across| self.on(mix(from, to, down), across), to - from, TAU * 9.0, 0.0)
    }
}

/// What goes up around the ankle. A way around it begins at its front, and
/// goes to the right when that looks at you.
#[derive(Clone, Copy)]
pub(super) struct Shaft {
    /// Half of it across and along, and how far ahead its middle is.
    pub half: V2,
    pub ahead: f32,
    /// How high it begins and ends, and how much wider it is on top.
    pub from: f32,
    pub to: f32,
    pub flare: f32,
    pub turn: (f32, f32),
}

impl Shaft {
    /// Where that is seen, and how much it is turned to you. One looks a little
    /// down on it.
    pub fn at(&self, high: f32, way: f32) -> (V2, f32) {
        let by = mix(1.0, self.flare, (high - self.from) / (self.to - self.from));
        let ((s, c), (sin, cos)) = (way.sin_cos(), self.turn);
        let (x, z) = (s * self.half.x * by, c * self.half.y * by);
        let out = v(s / self.half.x, c / self.half.y).unit();
        (v(x * cos + (self.ahead + z) * sin, -high + 0.11 * (z * cos - x * sin)), out.y * cos - out.x * sin)
    }

    /// The way around it that is next to you.
    pub fn nearest(&self) -> f32 {
        -(self.half.y * self.turn.0).atan2(self.half.x * self.turn.1)
    }

    /// Around it from its left edge to the right one, as high as `high` says
    /// for a way around.
    pub fn ring(&self, high: impl Fn(f32) -> f32) -> Vec<V2> {
        (0..=18).map(|i| { let way = self.nearest() + mix(-FRAC_PI_2, FRAC_PI_2, i as f32 / 18.0); self.at(high(way), way).0 }).collect()
    }

    /// Between two of those.
    pub fn band(&self, low: impl Fn(f32) -> f32, high: impl Fn(f32) -> f32) -> Vec<V2> {
        self.ring(high).into_iter().chain(self.ring(low).into_iter().rev()).collect()
    }

    /// Through places on it, by how high they are and the way around, as far as
    /// they are seen.
    pub fn line(&self, places: &[(f32, f32)]) -> Vec<V2> {
        places.windows(2).flat_map(|p| (0..5).map(move |i| (mix(p[0].0, p[1].0, i as f32 / 4.0), mix(p[0].1, p[1].1, i as f32 / 4.0)))).map(|(high, way)| self.at(high, way)).filter(|p| p.1 > 0.02).map(|p| p.0).collect()
    }

    /// A piece of it between two ways around. None if that is behind.
    pub fn patch(&self, (low, high): (f32, f32), (from, to): (f32, f32)) -> Option<Vec<V2>> {
        let row = |high: f32| (0..=14).map(|i| self.at(high, mix(from, to, i as f32 / 14.0))).filter(|p| p.1 > 0.0).map(|p| p.0).collect::<Vec<_>>();
        let (a, b) = (row(high), row(low));
        (a.len() > 1 && b.len() > 1).then(|| a.into_iter().chain(b.into_iter().rev()).collect())
    }

    pub fn fabric(&self) -> Fabric<'_> {
        Fabric::new(move |down, way| self.at(mix(self.to, self.from, down), way), self.to - self.from, (self.half.x + self.half.y) * PI, self.nearest())
    }
}

/// The line around all of these, as a rubber band would lie.
pub(super) fn around(points: &[V2]) -> Vec<V2> {
    let mut all = points.to_vec();
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |all: &mut dyn Iterator<Item = &V2>| {
        let mut line: Vec<V2> = Vec::new();
        for p in all {
            while line.len() > 1 && { let (a, b) = (line[line.len() - 2], line[line.len() - 1]); (b - a).side().dot(*p - b) <= 0.0 } {
                line.pop();
            }
            line.push(*p);
        }
        line.pop();
        line
    };
    let mut line = half(&mut all.iter());
    line.extend(half(&mut all.iter().rev()));
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::bounds;

    const PLAIN: [Hoop; 5] = [(-9.4, 6.0, 1.2, 7.0), (-6.0, 9.0, 1.2, 9.0), (2.0, 10.0, 1.2, 7.6), (9.0, 9.0, 1.2, 5.4), (14.0, 4.0, 1.2, 3.0)];

    #[test]
    fn a_shoe_is_as_long_as_it_is_from_the_side_and_as_wide_from_the_front() {
        for (turn, from, to) in [(0.0, -10.0, 10.0), (PI, -10.0, 10.0), (FRAC_PI_2, -9.4, 14.0), (-FRAC_PI_2, -14.0, 9.4)] {
            let line = Last::new(&PLAIN, 0.0, turn).outline((-9.4, 14.0));
            let (low, high) = bounds(&line);
            assert!((low.x - from).abs() < 0.2 && (high.x - to).abs() < 0.2, "{turn}: {low:?} {high:?}");
            assert!((high.y + 1.2).abs() < 0.1 && (-9.4..-8.6).contains(&low.y), "{turn}: {low:?} {high:?}");
        }
        // And between them somewhere between those, on the ground all the time.
        for i in 0..40 {
            let last = Last::new(&PLAIN, 2.0, i as f32 * 0.16);
            let (low, high) = bounds(&last.outline((-9.4, 14.0)));
            assert!((19.0..26.5).contains(&(high.x - low.x)) && (high.y + 3.2).abs() < 0.1, "{i}: {low:?} {high:?}");
        }
    }

    #[test]
    fn its_top_is_seen_from_the_front_and_its_sides_from_there() {
        let from = |turn: f32| Last::new(&PLAIN, 0.0, turn);
        assert!(from(0.0).on(8.0, 0.0).1 > 0.1 && from(PI).on(8.0, 0.0).1 < 0.0);
        // With its tip to the right one sees what was on the left.
        assert!(from(FRAC_PI_2).on(2.0, -0.95).1 > 0.5 && from(FRAC_PI_2).on(2.0, 0.95).1 < 0.0);
        assert!(from(PI).over(8.0, (-0.3, 0.3)).is_empty() && from(PI).band((4.0, 8.0), (-0.3, 0.3)).is_none());
    }

    #[test]
    fn around_the_ankle_the_nearest_is_what_you_see() {
        for i in 0..30 {
            let turn = i as f32 * 0.21;
            let shaft = Shaft { half: v(10.6, 9.6), ahead: -2.4, from: 5.0, to: 14.0, flare: 1.0, turn: turn.sin_cos() };
            assert!(shaft.at(9.0, shaft.nearest()).1 > 0.98, "{turn}");
            let ring = shaft.ring(|_| 9.0);
            assert!(ring.windows(2).all(|p| p[0].x < p[1].x + 1e-3), "from left to right: {turn}");
            assert!((ring[18].x - ring[0].x - 20.2).abs() < 1.1);
        }
    }
}
