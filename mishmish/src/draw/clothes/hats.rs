//! Hats: all of them are round about an axis, and made of circles.
use super::{Dress, Painter, WHITE};
use crate::body::shape::Ball;
use crate::body::wear::Round;
use crate::clothes::HatKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, Stop};
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows_numerics::Matrix3x2;

/// How high a circle is, and how wide.
pub(super) type Circle = (f32, f32);

/// A line around a hat whose height and width go by the way around.
pub(super) type Edge<'a> = &'a dyn Fn(f32) -> Circle;

/// The circles of a hat that is round as the head is: `low` from its middle at
/// the edge and `high` on top. They go by the way from the top, in radians.
pub(super) fn dome(wide: f32, low: f32, high: f32) -> impl Fn(f32) -> Circle + Copy {
    move |a| { let out = mix(high, low, (a / wide).clamp(0.0, 1.0).powf(1.4)); (out * a.cos(), out * a.sin()) }
}

pub(super) fn circles(wide: f32, at: impl Fn(f32) -> Circle) -> Vec<Circle> {
    (0..=10).map(|i| at(wide * (1.0 - i as f32 / 10.0))).collect()
}

/// The same hat with more circles between those, so that its line is soft.
pub(super) fn finer(circles: &[Circle]) -> Vec<Circle> {
    let last = circles.len() as i32 - 1;
    let p = |i: i32| { let c = circles[i.clamp(0, last) as usize]; v(c.0, c.1) };
    let between = |i: i32, t: f32| {
        let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
    };
    (0..last).flat_map(|i| (0..4).map(move |k| (i, k as f32 / 4.0))).map(|(i, t)| between(i, t)).chain([p(last)]).map(|q| (q.x, q.y.max(0.0))).collect()
}

/// All that is seen of something round, down to the front of its lowest circle.
pub(super) fn shell(r: &Round, circles: &[Circle]) -> Vec<V2> {
    let mut line = r.over(circles, 28);
    line.extend(r.near(circles[0], FRAC_PI_2, 18));
    line
}

/// Between two circles, as far as it is before it.
pub(super) fn band(r: &Round, low: Circle, high: Circle) -> Vec<V2> {
    let mut line = r.near(low, FRAC_PI_2, 22);
    line.extend(r.near(high, FRAC_PI_2, 22).into_iter().rev());
    line
}

pub(super) fn all_around(r: &Round, c: Circle) -> Vec<V2> {
    let mut line = r.near(c, FRAC_PI_2, 26);
    line.extend(r.far(c, 26));
    line
}

/// The half of an edge that is before the hat, from the left to the right.
pub(super) fn near(r: &Round, edge: Edge) -> Vec<V2> {
    (0..=32).map(|i| { let way = r.nearest() + mix(-FRAC_PI_2, FRAC_PI_2, i as f32 / 32.0); r.at(edge(way), way).0 }).collect()
}

/// What is seen of a wall from the first of these circles up to an edge.
pub(super) fn wall(r: &Round, circles: &[Circle], edge: Edge) -> Vec<V2> {
    let side = |s: f32| circles[1..].iter().map(move |c| r.at(*c, r.nearest() + s * FRAC_PI_2).0);
    r.near(circles[0], FRAC_PI_2, 22).into_iter().chain(side(1.0)).chain(near(r, edge).into_iter().rev()).chain(side(-1.0).rev()).collect()
}

/// Lines from the edge of a hat to its top, where they are seen.
pub(super) fn seams(r: &Round, at: impl Fn(f32) -> Circle, count: usize, off: f32, (from, to): (f32, f32)) -> Vec<Vec<V2>> {
    (0..count).map(|i| {
        let way = (i as f32 + off) / count as f32 * TAU;
        (0..=8).filter_map(|k| { let (p, z) = r.at(at(mix(from, to, k as f32 / 8.0)), way); (z > 0.05).then_some(p) }).collect()
    }).collect()
}

/// A hat with a brim all around it.
struct Brimmed<'a> {
    brim: Circle,
    /// From where it begins to its top.
    body: &'a [Circle],
    ribbon: (Circle, Circle),
    /// Woven of straw, or of felt.
    woven: bool,
}

impl Painter {
    /// What is seen of a hat before the head, or behind it.
    pub(super) fn hat(&mut self, d: &Dress, head: &Ball, before: bool) -> Result<()> {
        let kind = d.doll.look.clothes.hat.kind;
        let Some(r) = Round::new(kind, head) else { return Ok(()) };
        let [ramp, second] = d.doll.dye.worn.hat;
        match kind {
            HatKind::Beanie if before => self.beanie(d, &r, &ramp),
            HatKind::Cap => self.cap(d, &r, &ramp, second.at(0.5), before),
            HatKind::Straw => {
                let body = [(0.59, 0.87), (0.84, 0.84), (1.06, 0.80), (1.21, 0.71), (1.28, 0.54), (1.305, 0.25)];
                self.brimmed(d, &r, &ramp, &second, before, &Brimmed { brim: (0.55, 1.32), body: &body, ribbon: ((0.60, 0.878), (0.80, 0.852)), woven: true })
            }
            HatKind::TopHat => {
                let body = [(0.64, 0.80), (0.90, 0.76), (1.25, 0.745), (1.60, 0.77), (1.80, 0.81), (1.84, 0.70)];
                self.brimmed(d, &r, &ramp, &second, before, &Brimmed { brim: (0.62, 1.12), body: &body, ribbon: ((0.65, 0.808), (0.90, 0.768)), woven: false })
            }
            HatKind::Fedora => {
                let body = [(0.60, 0.87), (0.86, 0.84), (1.10, 0.79), (1.30, 0.70), (1.40, 0.54), (1.41, 0.30)];
                self.brimmed(d, &r, &ramp, &second, before, &Brimmed { brim: (0.57, 1.24), body: &body, ribbon: ((0.61, 0.878), (0.83, 0.850)), woven: false })
            }
            HatKind::Beret if before => self.beret(d, &r, &ramp, &second),
            HatKind::Party if before => self.party(d, &r, &ramp, second.at(0.55)),
            HatKind::Crown => self.crown(d, &r, &ramp, second.at(0.5), before),
            HatKind::BackCap => self.back_cap(d, &r, &ramp, &second, before),
            HatKind::Visor => self.sun_visor(d, &r, &ramp, &second, before),
            HatKind::Propeller => self.propeller(d, &r, &ramp, &second, before),
            HatKind::Captain => self.captain(d, &r, &ramp, &second, before),
            HatKind::HardHat => self.hard_hat(d, &r, &ramp, &second, before),
            HatKind::Helmet if before => self.bike_helmet(d, &r, &ramp, &second),
            HatKind::Viking => self.viking(d, &r, &ramp, &second, before),
            HatKind::Bucket => self.bucket(d, &r, &ramp, &second, before),
            HatKind::Explorer => self.explorer(d, &r, &ramp, &second, before),
            HatKind::Sombrero => self.sombrero(d, &r, &ramp, &second, before),
            HatKind::Cowboy => self.cowboy(d, &r, &ramp, &second, before),
            HatKind::Pirate => self.pirate(d, &r, &ramp, &second, before),
            HatKind::Graduation => self.graduation(d, &r, &ramp, &second, before),
            HatKind::Shemagh | HatKind::Ghutra => self.headcloth(d, &r, &ramp, &second, kind == HatKind::Shemagh, before),
            HatKind::Fez if before => self.fez(d, &r, &ramp, &second),
            HatKind::Kufi if before => self.kufi(d, &r, &ramp, &second),
            HatKind::Turban if before => self.turban(d, &r, &ramp, &second),
            HatKind::Chef if before => self.chef(d, &r, &ramp, &second),
            HatKind::Wizard => self.wizard(d, &r, &ramp, &second, before),
            HatKind::Santa | HatKind::Nightcap => self.long_cap(d, &r, &ramp, &second, kind == HatKind::Santa, before),
            kind => self.band_on_head(d, &r, kind, before),
        }
    }

    fn beanie(&mut self, d: &Dress, r: &Round, ramp: &Ramp) -> Result<()> {
        let at = dome(r.wide, 1.08, 1.40);
        let fold = |a: f32, out: f32| (out * a.cos(), out * a.sin());
        let (low, high) = (fold(r.wide + 0.05, 1.12), fold(r.wide - 0.31, 1.19));
        self.cast(&r.near(low, 1.4, 18), 1.0, 1.0, d.deep, &r.ball)?;
        self.cloth(&shell(r, &circles(r.wide, at)), ramp, d)?;
        // Knitted in ribs that meet on top.
        self.threads(&seams(r, at, 32, 0.0, (r.wide, 0.10)), ramp.at(0.0), 0.36, 0.8)?;
        self.threads(&seams(r, at, 32, 0.5, (r.wide, 0.14)), ramp.at(1.0), 0.30, 1.0)?;
        // Its lower part is turned up.
        self.threads(&[r.near(high, 1.40, 18).into_iter().map(|p| p + v(0.0, -0.9)).collect()], ramp.at(0.0), 0.35, 1.8)?;
        let line = band(r, low, high);
        let shape = self.corners(&line, true)?;
        // Thick, so its corners are round.
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.05), 1.0), 2.4, &self.round) };
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.34), 1.0), 1.5, &self.round) };
        self.lay(&shape, bounds(&line), ramp, d)?;
        let ribs = |off: f32| (0..44).filter_map(|i| {
            let way = (i as f32 + off) / 44.0 * TAU;
            let ((a, z), (b, _)) = (r.at(low, way), r.at(high, way));
            (z > 0.05).then(|| vec![a.to(b, 0.08), a.to(b, 0.92)])
        }).collect::<Vec<_>>();
        self.threads(&ribs(0.0), ramp.at(0.0), 0.42, 0.7)?;
        self.threads(&ribs(0.5), ramp.at(1.0), 0.36, 0.9)
    }

    fn cap(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: Rgb, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.07, 1.16);
        let rim = at(r.wide);
        // Its brim is behind the head when that looks away.
        let ahead = r.front.z > -0.05;
        if !before {
            return if ahead { Ok(()) } else { self.visor(d, r, rim, (0.62, 0.21), ramp) };
        }
        self.cast(&r.near(rim, 1.3, 16), 0.8, 0.9, d.deep, &r.ball)?;
        self.cloth(&shell(r, &circles(r.wide, at)), ramp, d)?;
        self.threads(&seams(r, at, 6, 0.0, (r.wide, 0.06)), ramp.at(0.0), 0.42, 0.6)?;
        let (top, z) = r.at((1.17, 0.0), 0.0);
        if z > -0.35 {
            self.glow_from(top, v(2.6, 1.7), v(0.3, -0.4), &[(0.0, ramp.at(0.85), 1.0), (0.7, ramp.at(0.45), 1.0), (1.0, ramp.at(0.05), 1.0)])?;
        }
        // Something on its front.
        let (p, z) = r.at(at(0.64), 0.0);
        if z > 0.34 {
            let heart = self.heart_line()?;
            let up = r.up.flat();
            unsafe {
                self.dc.SetTransform(&placed(p, up.x.atan2(-up.y), v(3.9 * z.min(0.75) / 0.75, 3.9), d.view));
                self.dc.FillGeometry(&heart, self.ink(second, 0.96), None);
                self.dc.SetTransform(d.view);
            }
        }
        if ahead { self.visor(d, r, rim, (0.62, 0.21), ramp) } else { Ok(()) }
    }

    /// What a cap has before its rim against the sun: it goes so far ahead of
    /// that, and so far down.
    pub(super) fn visor(&mut self, d: &Dress, r: &Round, rim: Circle, (long, down): (f32, f32), ramp: &Ramp) -> Result<()> {
        const HALF: f32 = 1.02;
        let inner = (0..=16).map(|i| r.at(rim, (i as f32 / 8.0 - 1.0) * HALF).0);
        // `by` of the way to its edge.
        let out = |k: f32, by: f32| {
            let ((s, c), far) = ((k * HALF).sin_cos(), (1.0 - k * k).max(0.0).sqrt() * by);
            r.put(rim.1 * s * (1.0 + 0.12 * far), rim.0 - 0.02 - down * far, rim.1 * c + long * far).0
        };
        let edge = |by: f32, wide: f32| (0..=20).map(|i| out((i as f32 / 10.0 - 1.0) * wide, by)).collect::<Vec<_>>();
        self.cast(&edge(1.0, 0.9), 1.0, 1.0, d.deep, &r.ball)?;
        let line: Vec<V2> = inner.chain(edge(1.0, 1.0).into_iter().rev()).collect();
        self.cloth(&line, ramp, d)?;
        // Sewn along its edge.
        self.threads(&[edge(0.86, 0.96), edge(0.70, 0.94)], ramp.at(0.0), 0.32, 0.5)
    }

    fn brimmed(&mut self, d: &Dress, r: &Round, ramp: &Ramp, ribbon: &Ramp, before: bool, hat: &Brimmed) -> Result<()> {
        let shade = Ramp(ramp.0.map(|c| c.times(0.80)));
        let foot = hat.body[0];
        let above = r.up.z >= 0.0;
        if !before {
            // From below its brim is seen on both sides of the head.
            return if above { Ok(()) } else { self.cloth(&all_around(r, hat.brim), &shade, d).map(|_| ()) };
        }
        let rings = [0.12f32, 0.37, 0.62, 0.87].map(|k| (mix(foot.0, hat.brim.0, k), mix(foot.1, hat.brim.1, k)));
        self.cast(&r.near(hat.brim, 1.2, 20), 1.6, 1.2, d.deep, &r.ball)?;
        if above {
            self.cloth(&all_around(r, hat.brim), ramp, d)?;
            if hat.woven {
                self.threads(&rings.map(|c| all_around(r, c)), ramp.at(0.0), 0.40, 0.5)?;
            } else {
                // Its edge is turned up a little.
                self.threads(&[r.near((hat.brim.0 + 0.02, hat.brim.1 * 0.97), 1.4, 24)], ramp.at(1.0), 0.40, 0.7)?;
            }
            self.threads(&[r.near(foot, 1.45, 18).into_iter().map(|p| p + v(0.0, 0.6)).collect()], ramp.at(0.0), 0.35, 1.8)?;
        }
        let line = shell(r, &finer(hat.body));
        let shape = self.cloth(&line, ramp, d)?;
        if hat.woven {
            let rows: Vec<Vec<V2>> = (1..=6).map(|i| {
                let t = i as f32 / 7.0 * (hat.body.len() - 1) as f32 + 0.6;
                let (a, b) = (hat.body[(t as usize).min(4)], hat.body[(t as usize + 1).min(5)]);
                r.near((mix(a.0, b.0, t.fract()), mix(a.1, b.1, t.fract())), 1.5, 18)
            }).collect();
            self.threads(&rows, ramp.at(0.0), 0.36, 0.5)?;
        } else if d.doll.look.clothes.hat.kind == HatKind::Fedora {
            // It is pressed in on top, and with two fingers at the front.
            self.within(&shape, bounds(&line), |me| {
                me.soft((r.put(0.0, 1.38, -0.52).0, r.put(0.0, 1.34, 0.60).0), v((r.put(0.0, 1.38, -0.52).0 - r.put(0.0, 1.34, 0.60).0).len() * 0.5 + 3.0, 3.4), ramp.at(0.0), 0.46, d)?;
                for way in [-0.50f32, 0.50] {
                    let ((a, _), (b, z)) = (r.at((1.32, 0.66), way), r.at((1.04, 0.80), way * 0.80));
                    if z > 0.05 {
                        me.soft((a, b), v((a - b).len() * 0.5 + 2.0, 2.8 * z.min(0.7) / 0.7), ramp.at(0.0), 0.26, d)?;
                    }
                }
                Ok(())
            })?;
        } else {
            // Silk shines.
            let way = r.nearest() + 0.55;
            self.threads(&[vec![r.at((1.02, 0.76), way).0, r.at((1.35, 0.75), way).0, r.at((1.68, 0.78), way).0]], WHITE, 0.20, 3.0)?;
            self.threads(&[r.near((1.80, 0.81), 1.5, 18)], ramp.at(1.0), 0.45, 0.6)?;
        }
        self.cloth(&band(r, hat.ribbon.0, hat.ribbon.1), ribbon, d)?;
        if hat.woven {
            self.flower(r.at((0.71, 0.90), 0.78))?;
        } else {
            // It is tied at the side.
            let (p, z) = r.at(((hat.ribbon.0.0 + hat.ribbon.1.0) * 0.5, hat.ribbon.0.1 + 0.01), 1.05);
            if z > 0.08 {
                let by = smooth(0.0, 0.7, z).max(0.35);
                for side in [-1.0f32, 1.0] {
                    self.cloth(&[p, p + v(3.4 * side * by, -2.4), p + v(4.0 * side * by, 0.0), p + v(3.4 * side * by, 2.4)], ribbon, d)?;
                }
                self.oval(p, v(1.2 * by, 1.5), ribbon.at(0.25));
            }
        }
        if !above {
            self.cloth(&band(r, foot, hat.brim), &shade, d)?;
            if hat.woven {
                self.threads(&rings.map(|c| r.near(c, 1.5, 22)), shade.at(0.0), 0.40, 0.5)?;
            }
        }
        Ok(())
    }

    pub(super) fn flower(&mut self, (p, z): (V2, f32)) -> Result<()> {
        if z > 0.1 {
            let by = smooth(0.05, 0.6, z);
            let petals = |more: f32, color: Rgb| for i in 0..6 {
                let (s, c) = (i as f32 / 6.0 * TAU + 0.3).sin_cos();
                self.oval(p + v(c * 2.5 * by, s * 2.5), v((1.75 + more) * mix(0.5, 1.0, by), 1.75 + more), color);
            };
            petals(0.35, hex(0xB9A68C));
            petals(0.0, WHITE);
            self.oval(p, v(1.7 * by, 1.7), hex(0xF5B83D));
        }
        Ok(())
    }

    /// Flat, wider than its band, and with a little tail on top.
    fn beret(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let rim = (0.655f32, 0.80f32);
        self.cast(&r.near(rim, 1.4, 18), 1.4, 1.0, d.deep, &r.ball)?;
        self.cloth(&band(r, rim, (0.80, 0.80)), second, d)?;
        let body = [(0.76, 0.80), (0.82, 0.98), (0.93, 1.09), (1.05, 1.08), (1.17, 0.92), (1.25, 0.66), (1.29, 0.36), (1.30, 0.10)];
        let line = shell(r, &finer(&body));
        let shape = self.corners(&line, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0), 0.6), 1.6, &self.round) };
        self.lay(&shape, bounds(&line), ramp, d)?;
        // It falls in soft folds.
        self.threads(&[r.near((0.98, 1.02), 1.1, 16), r.near((1.12, 0.86), 0.9, 14)], ramp.at(0.0), 0.14, 2.4)?;
        self.threads(&[r.near((1.10, 0.96), 1.0, 14)], ramp.at(1.0), 0.18, 2.2)?;
        let ((a, _), (b, _)) = (r.at((1.28, 0.0), 0.0), r.at((1.44, 0.03), 1.2));
        self.threads(&[vec![a, b]], ramp.at(0.0), 1.0, 2.4)?;
        self.threads(&[vec![a, b]], ramp.at(0.5), 1.0, 1.6)
    }

    fn party(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: Rgb) -> Result<()> {
        let (foot, tip): (Circle, Circle) = ((0.86, 0.54), (2.14, 0.02));
        self.cast(&r.near(foot, 1.3, 14), 1.2, 0.9, d.deep, &r.ball)?;
        self.cloth(&shell(r, &[foot, tip]), ramp, d)?;
        // Dots all around it, smaller above.
        for (row, (up, count, size)) in [(0.20f32, 7usize, 2.5f32), (0.44, 6, 2.1), (0.66, 4, 1.6)].into_iter().enumerate() {
            for i in 0..count {
                let way = (i as f32 + row as f32 * 0.5) / count as f32 * TAU;
                let ahead = (way - r.nearest()).cos();
                if ahead > 0.12 {
                    let (p, _) = r.at((mix(foot.0, tip.0, up), mix(foot.1, tip.1, up)), way);
                    self.oval(p, v(size * ahead, size), [second, hex(0xFFD35C)][(i + row) % 2]);
                }
            }
        }
        // Small soft balls along its edge.
        let edge = r.near(foot, 1.48, 9);
        for (more, color) in [(0.4, second.times(0.72)), (0.0, second)] {
            for p in &edge {
                self.oval(*p, v(2.1 + more, 2.0 + more), color);
            }
        }
        Ok(())
    }

    fn crown(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: Rgb, before: bool) -> Result<()> {
        const TIPS: usize = 8;
        let foot = (0.70f32, 0.72f32);
        // Its upper edge goes up and down, with a tip in front.
        let edge = |way: f32| {
            let k = (way / TAU * TIPS as f32 + 0.5).rem_euclid(1.0);
            let t = (1.0 - (k * 2.0 - 1.0).abs()).powf(1.3);
            r.at((mix(1.04, 1.42, t), mix(0.77, 0.84, t)), way).0
        };
        let from = r.nearest() + if before { -FRAC_PI_2 } else { FRAC_PI_2 };
        let mut line = if before { r.near(foot, FRAC_PI_2, 20) } else { r.far(foot, 20) };
        line.extend((0..=64).rev().map(|i| edge(from + i as f32 / 64.0 * PI)));
        if before {
            self.cast(&r.near(foot, 1.3, 14), 0.6, 0.9, d.deep, &r.ball)?;
        }
        let shape = self.corners(&line, true)?;
        let (low, high) = bounds(&line);
        // Metal has its light in stripes; inside there is little of it.
        let stops: Vec<Stop> = if before { vec![(0.0, ramp.at(0.10), 1.0), (0.20, ramp.at(0.55), 1.0), (0.38, ramp.at(0.42), 1.0), (0.62, ramp.at(1.0), 1.0), (0.74, ramp.at(0.66), 1.0), (1.0, ramp.at(0.18), 1.0)] } else { vec![(0.0, ramp.at(0.16), 1.0), (0.5, ramp.at(0.02), 1.0), (1.0, ramp.at(0.10), 1.0)] };
        let brush = self.along(v(low.x, 0.0), v(high.x, 0.0), &Matrix3x2::identity(), &stops)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.75), 0.9), 1.1, &self.round);
            self.dc.FillGeometry(&shape, &brush, None);
        }
        let ahead = |way: f32| (way - r.nearest()).cos();
        if before {
            self.threads(&[r.near((0.765, 0.733), 1.5, 18), r.near((0.985, 0.765), 1.5, 18)], ramp.at(1.0), 0.75, 0.6)?;
            for i in 0..TIPS {
                let way = i as f32 / TIPS as f32 * TAU;
                if ahead(way) > 0.15 {
                    let (p, _) = r.at((0.875, 0.752), way);
                    let color = [second, hex(0x4A8BE0), hex(0x3FB27F), hex(0x4A8BE0)][i % 4];
                    self.glow_from(p, v(2.1 * ahead(way), 2.4), v(0.25, -0.45), &[(0.0, color.to(WHITE, 0.75), 1.0), (0.4, color, 1.0), (0.88, color.times(0.62), 1.0), (1.0, color.times(0.4), 1.0)])?;
                }
            }
        }
        for i in 0..TIPS {
            let way = i as f32 / TIPS as f32 * TAU;
            if (ahead(way) > 0.0) == before {
                let (p, _) = r.at((1.47, 0.845), way);
                self.glow_from(p, v(2.2, 2.2), v(0.3, -0.4), &[(0.0, ramp.at(1.0), 1.0), (0.55, ramp.at(if before { 0.6 } else { 0.35 }), 1.0), (1.0, ramp.at(0.05), 1.0)])?;
            }
        }
        Ok(())
    }
}
