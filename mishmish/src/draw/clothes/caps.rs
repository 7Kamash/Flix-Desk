//! More hats: caps and helmets, those with a brim that goes up and down, those
//! of far lands, and some out of tales.
use super::hats::{all_around, band, circles, dome, finer, near, seams, shell, wall, Circle, Edge};
use super::prints::{Fabric, Mark};
use super::{Dress, Painter, METAL, WHITE};
use crate::body::shape::Limb;
use crate::body::wear::Round;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, point};
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_FILL_MODE_WINDING};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

const GOLD: Rgb = hex(0xE8B84C);
const INK: Rgb = hex(0x24222A);

/// The circle that is so far along from the first of these to the last.
fn between(circles: &[Circle], t: f32) -> Circle {
    let at = t.clamp(0.0, 1.0) * (circles.len() - 1) as f32;
    let i = (at as usize).min(circles.len() - 2);
    let (a, b, k) = (circles[i], circles[i + 1], at - i as f32);
    (mix(a.0, b.0, k), mix(a.1, b.1, k))
}

/// What is printed on a hat between two places along its circles, the upper one
/// first.
fn fabric<'a>(r: &'a Round, circles: &'a [Circle], (from, to): (f32, f32)) -> Fabric<'a> {
    let place = |t: f32| { let c = between(circles, t); v(c.1 * r.ball.half.x, c.0 * r.ball.half.y) };
    let long = (0..8).map(|i| (place(mix(from, to, (i + 1) as f32 / 8.0)) - place(mix(from, to, i as f32 / 8.0))).len()).sum::<f32>();
    let around = place((from + to) * 0.5).x * TAU;
    Fabric::new(move |down, way| r.at(between(circles, mix(from, to, down)), way), long, around, r.nearest())
}

/// Where a dome has a place that is so far to the right of its top and ahead of
/// that, and how much of it is turned to you.
fn on_dome(r: &Round, at: &dyn Fn(f32) -> Circle, right: f32, ahead: f32) -> (V2, f32) {
    let (out, mut from, mut to) = (right.hypot(ahead), 0.0, r.wide);
    for _ in 0..12 {
        let middle = (from + to) * 0.5;
        if at(middle).1 < out { from = middle } else { to = middle }
    }
    r.at(at(from), right.atan2(ahead))
}

/// A strip over a dome, from its front to its back, as far as that is seen.
/// `high` is how much it stands out.
fn strip(r: &Round, at: &dyn Fn(f32) -> Circle, (from, to): (f32, f32), high: f32) -> Vec<V2> {
    let raised = |a: f32| { let c = at(a); (c.0 * high, c.1 * high) };
    let edge = |x: f32| {
        let far = ((raised(r.wide).1 * 0.995).powi(2) - x * x).max(0.0).sqrt();
        (0..=24).map(|i| on_dome(r, &raised, x, mix(far, -far, i as f32 / 24.0))).filter(|p| p.1 > 0.0).map(|p| p.0).collect::<Vec<_>>()
    };
    edge(from).into_iter().chain(edge(to).into_iter().rev()).collect()
}

/// A piece of a dome between two ways around it, as far as that is seen.
fn gore(r: &Round, at: &dyn Fn(f32) -> Circle, from: f32, to: f32) -> Option<Vec<V2>> {
    let (near, middle) = (r.nearest(), (from + to) * 0.5);
    // The same ways, but not more than half around from there.
    let by = (middle - near + PI).rem_euclid(TAU) - PI - (middle - near);
    let (from, to) = ((from + by).max(near - FRAC_PI_2), (to + by).min(near + FRAC_PI_2));
    if to - from < 0.02 {
        return None;
    }
    let up = |way: f32| (0..=10).map(move |i| r.at(at(r.wide * (1.0 - i as f32 / 10.0)), way).0);
    Some((0..6).map(|i| r.at(at(r.wide), mix(from, to, i as f32 / 6.0)).0).chain(up(to)).chain(up(from).rev()).collect())
}

/// A long soft point that stands on a circle and may bend over: the line around
/// it, and what goes through its middle. A place is to the right, up and ahead,
/// and half of its width in units.
fn peak(r: &Round, foot: Circle, places: &[[f32; 4]]) -> (Vec<V2>, Limb) {
    let limb = Limb::new(&places.iter().map(|p| r.put(p[0], p[1], p[2]).0).collect::<Vec<_>>(), &places.iter().map(|p| p[3]).collect::<Vec<_>>());
    let side = |s: f32| (3..=30).map(|i| i as f32 / 30.0).map(|t| { let (p, way) = limb.at(t); p + way.side() * (s * limb.width(t)) }).collect::<Vec<_>>();
    let line = r.near(foot, FRAC_PI_2, 22).into_iter().chain(side(1.0)).chain(side(-1.0).into_iter().rev()).collect();
    (line, limb)
}

/// The line around two circles and all that is between them.
fn ribbon((a, wa): (V2, f32), (b, wb): (V2, f32)) -> Vec<V2> {
    let (way, far) = (b - a, (b - a).len());
    let turn = way.y.atan2(way.x);
    // Up to there the line is on the second one: all around if the first is in it.
    let side = ((wa - wb) / far.max(1e-3)).clamp(-1.0, 1.0).acos();
    let arc = |p: V2, w: f32, from: f32, to: f32| {
        let count = ((to - from) / TAU * 48.0).ceil().max(1.0) as usize;
        (0..=count).map(move |i| { let (s, c) = (turn + mix(from, to, i as f32 / count as f32)).sin_cos(); p + v(c, s) * w })
    };
    arc(b, wb, -side, side).chain(arc(a, wa, side, TAU - side)).collect()
}

impl Painter {
    /// A brim between two edges: the half of it that is before the hat, or the
    /// one behind that. Where it is turned up one sees what is below it.
    fn brim(&mut self, d: &Dress, r: &Round, (inner, outer): (Edge, Edge), ramp: &Ramp, before: bool) -> Result<()> {
        const STEPS: usize = 34;
        let shade = Ramp(ramp.0.map(|c| c.times(0.78)));
        let from = r.nearest() + if before { -FRAC_PI_2 } else { FRAC_PI_2 };
        // A little more than half, so that the two are one.
        let place = |i: usize| { let way = from + mix(-0.05, PI + 0.05, i as f32 / STEPS as f32); (r.at(inner(way), way).0, r.at(outer(way), way).0) };
        let places: Vec<(V2, V2)> = (0..=STEPS).map(place).collect();
        let all = bounds(&(0..24).map(|i| { let way = i as f32 / 24.0 * TAU; r.at(outer(way), way).0 }).collect::<Vec<_>>());
        let above: Vec<bool> = places.windows(2).map(|w| {
            let (out, along) = (w[0].1 + w[1].1 - w[0].0 - w[1].0, w[1].0 + w[1].1 - w[0].0 - w[0].1);
            out.x * along.y < out.y * along.x
        }).collect();
        self.threads(&[places.iter().map(|p| p.1).collect()], ramp.at(0.0), 0.62, 1.1)?;
        for side in [false, true] {
            let mut i = 0;
            while i < STEPS {
                let to = (i..STEPS).find(|k| above[*k] != above[i]).unwrap_or(STEPS);
                if above[i] == side {
                    let line: Vec<V2> = places[i..=to].iter().map(|p| p.0).chain(places[i..=to].iter().rev().map(|p| p.1)).collect();
                    let shape = self.corners(&line, true)?;
                    self.lay(&shape, all, if side { ramp } else { &shade }, d)?;
                    // Where it turns over.
                    let turns = [i, to].into_iter().filter(|k| (1..STEPS).contains(k)).map(|k| vec![places[k].0, places[k].1]).collect::<Vec<_>>();
                    self.threads(&turns, ramp.at(0.0), 0.30, 0.6)?;
                }
                i = to;
            }
        }
        Ok(())
    }

    /// The button on top of a cap.
    fn knob(&mut self, r: &Round, high: f32, ramp: &Ramp) -> Result<()> {
        let (top, z) = r.at((high, 0.0), 0.0);
        if z <= -0.35 {
            return Ok(());
        }
        self.glow_from(top, v(2.6, 1.7), v(0.3, -0.4), &[(0.0, ramp.at(0.85), 1.0), (0.7, ramp.at(0.45), 1.0), (1.0, ramp.at(0.05), 1.0)])
    }

    /// Lines drawn with a dark edge on something, `way` being how a unit there
    /// is seen.
    fn emblem(&mut self, d: &Dress, way: Option<Matrix3x2>, lines: &[Vec<V2>], wide: f32, color: Rgb) -> Result<()> {
        let Some(way) = way else { return Ok(()) };
        unsafe { self.dc.SetTransform(&(way * *d.view)) };
        self.threads(lines, color.times(0.42), 0.85, wide * 1.7)?;
        self.threads(lines, color, 1.0, wide)?;
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// A cord along a line, with many threads at its end that hang down.
    fn tassel(&mut self, d: &Dress, line: &[V2], long: f32, ramp: &Ramp) -> Result<()> {
        self.threads(&[line.to_vec()], ramp.at(0.0), 0.9, 1.9)?;
        self.threads(&[line.to_vec()], ramp.at(0.62), 1.0, 1.1)?;
        let n = line.len();
        let (end, way) = (line[n - 1], (line[n - 1] - line[n - 2]).unit());
        let place = |along: f32, across: f32| end + way * (along * long) + way.side() * across;
        self.cloth(&[place(0.0, -0.9), place(0.0, 0.9), place(0.35, 1.7), place(1.0, 2.1), place(1.06, 0.0), place(1.0, -2.1), place(0.35, -1.7)], ramp, d)?;
        self.threads(&[-1.2f32, -0.4, 0.4, 1.2].map(|x| vec![place(0.25, x), place(0.98, x * 1.3)]), ramp.at(0.0), 0.50, 0.4)?;
        self.glow_from(place(0.10, 0.0), v(1.6, 1.5), v(0.3, -0.4), &[(0.0, ramp.at(0.9), 1.0), (0.6, ramp.at(0.5), 1.0), (1.0, ramp.at(0.05), 1.0)])
    }

    /// Fluffy fur along a circle, as far as that is before the hat.
    fn fluff(&mut self, r: &Round, (high, wide): Circle, size: f32, ramp: &Ramp) -> Result<()> {
        const COUNT: usize = 28;
        let mut all: Vec<(f32, V2, usize)> = (0..COUNT).map(|i| { let (p, z) = r.at((high + [0.03, -0.03][i % 2], wide), i as f32 / COUNT as f32 * TAU); (z, p, i) }).filter(|p| p.0 > -0.14).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, p, _) in &all {
            self.oval(*p + v(0.0, 0.5), v(size + 0.7, size * 0.94 + 0.6), ramp.at(0.0));
        }
        for (_, p, i) in all {
            self.glow_from(p, v(size, size * 0.94), v(0.34, -0.46), &[(0.0, ramp.at(0.95), 1.0), (0.45, ramp.at(0.66), 1.0), (0.80, ramp.at(0.42), 1.0), (1.0, ramp.at(0.24), 1.0)])?;
            // Its hairs go out from its middle.
            let hairs = |off: f32| (0..9).map(|k| {
                let (s, c) = ((k as f32 + off + i as f32 * 0.37) / 9.0 * TAU).sin_cos();
                let way = v(c, s * 0.94) * size;
                vec![p + way * 0.55, p + way * 0.92 + way.side() * 0.10, p + way * 1.16 + way.side() * 0.26]
            }).collect::<Vec<_>>();
            self.threads(&hairs(0.0), ramp.at(0.30), 0.40, 0.5)?;
            self.threads(&hairs(0.5), ramp.at(1.0), 0.75, 0.6)?;
        }
        Ok(())
    }

    /// The cap the other way around: the strap is over its forehead.
    pub(super) fn back_cap(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.07, 1.16);
        let rim = at(r.wide);
        let turned = Round { side: r.side * -1.0, front: r.front * -1.0, ..*r };
        let near_you = turned.front.z > -0.05;
        if !before {
            return if near_you { Ok(()) } else { self.visor(d, &turned, rim, (0.62, 0.21), ramp) };
        }
        self.cast(&r.near(rim, 1.3, 16), 0.8, 0.9, d.deep, &r.ball)?;
        self.cloth(&shell(r, &circles(r.wide, at)), ramp, d)?;
        self.threads(&seams(r, at, 6, 0.0, (r.wide, 0.06)), ramp.at(0.0), 0.42, 0.6)?;
        self.knob(r, 1.17, second)?;
        if r.front.z > 0.10 {
            // Its fur looks out above the strap.
            const HALF: f32 = 0.50;
            let place = |k: f32, up: f32| r.at(at(r.wide - up), k * HALF).0;
            let arch = |more: f32| (0..=16).map(|i| { let k = i as f32 / 8.0 - 1.0; place(k * (1.0 + more), (0.40 + more) * (1.0 - k * k).max(0.0).sqrt()) }).collect::<Vec<_>>();
            let line: Vec<V2> = arch(0.0).into_iter().chain((0..=16).rev().map(|i| place(i as f32 / 8.0 - 1.0, 0.0))).collect();
            let hole = self.corners(&line, true)?;
            let fur = d.doll.dye.fur;
            self.lay(&hole, bounds(&line), &Ramp(fur.0.map(|c| c.times(0.86))), d)?;
            self.within(&hole, bounds(&line), |me| {
                let hairs = |off: f32| (0..15).map(|i| { let x = (i as f32 + off) / 7.5 - 1.0; vec![place(x * 0.7, 0.40), place(x * 0.95, 0.20), place(x * 1.15 + 0.05, 0.02)] }).collect::<Vec<_>>();
                me.threads(&hairs(0.0), fur.at(0.0), 0.45, 0.8)?;
                me.threads(&hairs(0.5), fur.at(0.85), 0.60, 0.8)
            })?;
            self.threads(&[arch(0.0)], ramp.at(0.0), 0.75, 1.0)?;
            self.threads(&[arch(0.07)], ramp.at(1.0), 0.45, 0.5)?;
            let strap: Vec<V2> = (0..=12).map(|i| place(i as f32 / 6.0 - 1.0, -0.02)).chain((0..=12).rev().map(|i| place(i as f32 / 6.0 - 1.0, 0.12))).collect();
            self.cloth(&strap, second, d)?;
            for k in [-0.60f32, -0.36, -0.12, 0.12, 0.36, 0.60] {
                self.oval(place(k, 0.05), v(0.55, 0.55), second.at(0.0).times(0.75));
            }
        }
        if near_you { self.visor(d, &turned, rim, (0.62, 0.21), ramp) } else { Ok(()) }
    }

    /// Only a band and what keeps the sun from its eyes: above it there is hair.
    pub(super) fn sun_visor(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let (low, high): (Circle, Circle) = ((0.58, 0.96), (0.86, 0.84));
        let ahead = r.front.z > -0.05;
        if before {
            self.cast(&r.near(low, 1.3, 16), 0.8, 0.9, d.deep, &r.ball)?;
            self.cloth(&band(r, low, high), ramp, d)?;
            self.threads(&[r.near((0.82, 0.858), 1.5, 20), r.near((0.63, 0.942), 1.5, 20)], ramp.at(0.0), 0.40, 0.5)?;
            self.threads(&[r.near((0.725, 0.902), 1.5, 20)], second.at(0.5), 1.0, 1.8)?;
        }
        if ahead == before { self.visor(d, r, low, (0.62, 0.13), second) } else { Ok(()) }
    }

    /// In pieces of both colors, and with a propeller on top.
    pub(super) fn propeller(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.07, 1.18);
        let ahead = r.front.z > -0.05;
        if before {
            self.cast(&r.near(at(r.wide), 1.3, 16), 0.8, 0.9, d.deep, &r.ball)?;
            let line = shell(r, &circles(r.wide, at));
            self.cloth(&line, ramp, d)?;
            for i in (0..8).step_by(2) {
                if let Some(piece) = gore(r, &at, i as f32 / 8.0 * TAU, (i + 1) as f32 / 8.0 * TAU) {
                    let shape = self.corners(&piece, true)?;
                    self.lay(&shape, bounds(&line), second, d)?;
                }
            }
            self.threads(&seams(r, at, 8, 0.0, (r.wide, 0.06)), INK, 0.35, 0.6)?;
        }
        if ahead == before {
            self.visor(d, r, at(r.wide), (0.46, 0.17), second)?;
        }
        if !before {
            return Ok(());
        }
        let metal = Ramp::of(METAL);
        self.cord(&[r.at((1.16, 0.0), 0.0).0, r.at((1.30, 0.0), 0.0).0, r.at((1.44, 0.0), 0.0).0], 2.0, &metal, d, true)?;
        // It turns a little when the head moves.
        let turn = 0.42 + d.pose.curl * 2.5;
        for (way, ramp) in [(turn, ramp), (turn + PI, second)] {
            let (s, c) = way.sin_cos();
            let blade: Vec<V2> = (0..18).map(|i| {
                let (y, x) = (i as f32 / 18.0 * TAU).sin_cos();
                let (along, across) = (0.40 + 0.34 * x, 0.13 * y * mix(0.7, 1.15, 0.5 + 0.5 * x));
                r.put(s * along + c * across, 1.44 + across * 0.75, c * along - s * across).0
            }).collect();
            self.cloth(&blade, ramp, d)?;
        }
        let (hub, _) = r.at((1.46, 0.0), 0.0);
        self.glow_from(hub, v(1.9, 1.7), v(0.3, -0.4), &[(0.0, metal.at(1.0), 1.0), (0.55, metal.at(0.55), 1.0), (1.0, metal.at(0.0), 1.0)])
    }

    /// White and wide on top, with an anchor.
    pub(super) fn captain(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let (low, high): (Circle, Circle) = ((0.46, 0.965), (0.78, 0.93));
        let ahead = r.front.z > -0.05;
        if before {
            self.cast(&r.near(low, 1.3, 16), 0.8, 0.9, d.deep, &r.ball)?;
            let body = [(0.74, 0.93), (0.90, 1.10), (1.03, 1.15), (1.14, 1.05), (1.21, 0.76), (1.245, 0.40), (1.25, 0.10)];
            let line = shell(r, &finer(&body));
            let top = self.cloth(&line, ramp, d)?;
            self.within(&top, bounds(&line), |me| {
                me.threads(&[r.near((0.98, 1.14), 1.5, 22)], ramp.at(0.0), 0.35, 2.6)?;
                me.threads(&[r.near((1.045, 1.146), 1.57, 24)], second.at(0.5), 0.9, 0.9)
            })?;
            self.cloth(&band(r, low, high), second, d)?;
            self.threads(&[r.near((0.74, 0.935), 1.5, 20)], GOLD, 1.0, 0.8)?;
            let on = Fabric::new(|down, way| r.at((mix(1.10, 0.50, down), 1.0), way), 13.5, 178.0, r.nearest());
            let ring = |i: usize| { let (s, c) = (i as f32 / 10.0 * TAU).sin_cos(); v(s * 0.20, -0.84 - c * 0.20) };
            let anchor = [
                (0..=10).map(ring).collect::<Vec<_>>(),
                vec![v(0.0, -0.62), v(0.0, 0.92)],
                vec![v(-0.42, -0.34), v(0.42, -0.34)],
                vec![v(-0.80, 0.22), v(-0.62, 0.62), v(-0.30, 0.86), v(0.0, 0.94), v(0.30, 0.86), v(0.62, 0.62), v(0.80, 0.22)],
            ];
            self.emblem(d, on.spot(0.36, 0.0, 4.4), &anchor, 0.24, GOLD)?;
        }
        if ahead == before {
            self.visor(d, r, low, (0.44, 0.15), second)?;
            if before {
                // The cord above it, with a button on each side.
                self.cord(&r.near((0.505, 0.985), 1.02, 12), 1.5, &Ramp::of(GOLD), d, true)?;
                for way in [-1.06f32, 1.06] {
                    let (p, z) = r.at((0.52, 0.98), way);
                    self.button(p, z, 1.5, GOLD)?;
                }
            }
        }
        Ok(())
    }

    /// Hard and yellow, for a builder.
    pub(super) fn hard_hat(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.12, 1.27);
        let rim = at(r.wide);
        // Its brim is longer ahead.
        let edge = |way: f32| { let ahead = way.cos().max(0.0).powi(2); (rim.0 - 0.05 - 0.13 * ahead, rim.1 + 0.11 + 0.32 * ahead) };
        if !before {
            return self.brim(d, r, (&|_| rim, &edge), ramp, false);
        }
        self.cast(&near(r, &edge), 1.4, 1.1, d.deep, &r.ball)?;
        let line = shell(r, &circles(r.wide, at));
        let shape = self.cloth(&line, ramp, d)?;
        let all = bounds(&line);
        self.within(&shape, all, |me| {
            // A band that shines at night.
            let stripe = band(r, at(r.wide - 0.05), at(r.wide - 0.20));
            me.sewn(&stripe, all, second, d)?;
            let way = r.nearest() + 0.62;
            me.soft((r.at(at(0.82), way).0, r.at(at(0.34), way).0), v(9.0, 3.6), WHITE, 0.50, d)
        })?;
        for (x, wide) in [(-0.40f32, 0.055f32), (0.40, 0.055), (0.0, 0.12)] {
            let line = strip(r, &at, (x - wide, x + wide), 1.035);
            if line.len() > 4 {
                self.sewn(&line, all, ramp, d)?;
            }
        }
        self.brim(d, r, (&|_| rim, &edge), ramp, true)?;
        self.threads(&[near(r, &|way| { let e = edge(way); (e.0 + 0.01, e.1 - 0.03) })], ramp.at(1.0), 0.45, 0.7)?;
        // An apricot on its front.
        let on = Fabric::new(|down, way| r.at(at(mix(0.2, r.wide, down)), way), 21.0, 170.0, r.nearest());
        if let Some(way) = on.spot(0.62, 0.0, 4.3) {
            self.mark(Mark::Dot, None, second.at(0.10), &way, d);
        }
        if let Some(way) = on.spot(0.615, 0.0, 3.9) {
            self.mark(Mark::Dot, None, second.at(0.55), &way, d);
        }
        let heart = self.mark_line(Mark::Heart)?;
        if let Some(way) = on.spot(0.62, 0.0, 2.3) {
            self.mark(Mark::Heart, heart.as_ref(), ramp.at(0.30), &way, d);
        }
        Ok(())
    }

    /// For riding a bike: light, with holes for the wind and a strap.
    pub(super) fn bike_helmet(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let at = dome(r.wide, 1.13, 1.36);
        for side in [-1.0f32, 1.0] {
            let strap = [[0.95, 0.56, 0.10], [0.97, 0.10, 0.30], [0.88, -0.40, 0.42], [0.54, -0.82, 0.46], [0.0, -0.99, 0.44]].map(|[x, y, z]| r.put(x * side, y, z));
            let seen: Vec<V2> = strap.iter().filter(|p| p.1 > 0.0).map(|p| p.0).collect();
            if seen.len() > 1 {
                let line = if seen.len() > 2 { self.through(&seen, false)? } else { self.corners(&seen, false)? };
                for (color, wide) in [(INK, 2.2), (hex(0x4A4856), 1.4)] {
                    unsafe { self.dc.DrawGeometry(&line, self.ink(color, 1.0), wide, &self.round) };
                }
            }
        }
        self.cast(&r.near(at(r.wide), 1.3, 16), 1.2, 1.0, d.deep, &r.ball)?;
        let line = shell(r, &circles(r.wide, at));
        let shape = self.cloth(&line, ramp, d)?;
        let all = bounds(&line);
        self.within(&shape, all, |me| {
            me.sewn(&band(r, at(r.wide), at(r.wide - 0.11)), all, &Ramp::of(INK), d)?;
            for x in [-0.30f32, 0.30] {
                let line = strip(r, &at, (x - 0.075, x + 0.075), 1.0);
                if line.len() > 4 {
                    me.sewn(&line, all, second, d)?;
                }
            }
            for (x, wide) in [(-0.62f32, 0.085f32), (0.62, 0.085), (0.0, 0.115)] {
                for (from, to) in [(0.80f32, 0.30f32), (0.16, -0.26), (-0.38, -0.80)] {
                    // Narrow at both ends, and those at the sides are bent.
                    let place = |t: f32, side: f32| { let ahead = mix(from, to, t); on_dome(r, &at, x * (1.0 - 0.28 * ahead * ahead) + side * wide * (t * PI).sin().max(0.0).sqrt(), ahead * if x == 0.0 { 1.0 } else { 0.86 }) };
                    if place(0.5, 0.0).1 > 0.06 {
                        let line: Vec<V2> = (0..=10).map(|i| place(i as f32 / 10.0, 1.0).0).chain((0..=10).rev().map(|i| place(i as f32 / 10.0, -1.0).0)).collect();
                        let hole = me.corners(&line, true)?;
                        unsafe {
                            me.dc.DrawGeometry(&hole, me.ink(ramp.at(1.0), 0.55), 1.2, &me.round);
                            me.dc.FillGeometry(&hole, me.ink(INK.to(ramp.at(0.0), 0.25), 1.0), None);
                        }
                    }
                }
            }
            let way = r.nearest() + 0.66;
            me.soft((r.at(at(0.86), way).0, r.at(at(0.42), way).0), v(7.5, 2.6), WHITE, 0.42, d)
        })
    }

    /// Of metal, and with two horns.
    pub(super) fn viking(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let horn = |me: &mut Self, side: f32| -> Result<()> {
            let places = [[0.62f32, 0.84f32], [0.98, 0.98], [1.27, 1.22], [1.38, 1.56], [1.27, 1.92]].map(|[x, y]| r.put(x * side, y, 0.0).0);
            let limb = Limb::new(&places, &[5.4, 5.2, 4.3, 2.8, 0.3]);
            me.tube(&limb, (0.0, 1.0), &|_| 0.0, second, d)?;
            // Rings that it has grown, and one of metal that holds it.
            let ring = |t: f32| { let ((p, way), w) = (limb.at(t), limb.width(t)); [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|x| p + way.side() * (x * w) + way * (0.9 * (1.0 - x * x))).to_vec() };
            me.threads(&[0.44f32, 0.54, 0.64].map(ring), second.at(0.0), 0.45, 0.7)?;
            me.cord(&ring(0.10), 3.0, &Ramp::of(GOLD), d, true)
        };
        let depth = |side: f32| r.put(side, 0.0, 0.0).1;
        for side in [-1.0f32, 1.0] {
            if before == (depth(side) > -0.30) && depth(side) <= 0.30 {
                horn(self, side)?;
            }
        }
        if !before {
            return Ok(());
        }
        let at = dome(r.wide, 1.09, 1.30);
        self.cast(&r.near(at(r.wide), 1.3, 16), 1.0, 1.0, d.deep, &r.ball)?;
        let line = shell(r, &circles(r.wide, at));
        let shape = self.cloth(&line, ramp, d)?;
        let all = bounds(&line);
        self.within(&shape, all, |me| {
            let way = r.nearest() + 0.60;
            me.soft((r.at(at(0.80), way).0, r.at(at(0.30), way).0), v(9.0, 3.0), WHITE, 0.62, d)?;
            // Beaten by hand.
            let on = Fabric::new(|down, way| r.at(at(mix(0.15, r.wide - 0.2, down)), way), 20.0, 150.0, r.nearest());
            me.marks(&on, &[(Mark::Dot, ramp.at(0.40))], 0.9, v(6.4, 5.0), d)
        })?;
        let gold = Ramp::of(GOLD);
        let ridge = strip(r, &at, (-0.09, 0.09), 1.035);
        if ridge.len() > 4 {
            self.sewn(&ridge, all, &gold, d)?;
        }
        let (low, high) = (at(r.wide + 0.02), at(r.wide - 0.23));
        let out = |c: Circle| (c.0, c.1 * 1.04);
        self.cloth(&band(r, out(low), out(high)), &gold, d)?;
        for i in 0..12 {
            let (p, z) = r.at(out(at(r.wide - 0.105)), (i as f32 + 0.5) / 12.0 * TAU);
            self.button(p, z, 1.25, METAL)?;
        }
        for side in [-1.0f32, 1.0] {
            if depth(side) > 0.30 {
                horn(self, side)?;
            }
        }
        Ok(())
    }

    /// Soft, with a brim that hangs down.
    pub(super) fn bucket(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let (foot, low): (Circle, Circle) = ((0.66, 0.90), (0.43, 1.17));
        if before {
            self.cast(&r.near(low, 1.3, 18), 1.6, 1.1, d.deep, &r.ball)?;
            let body = [foot, (0.94, 0.865), (1.14, 0.81), (1.215, 0.70), (1.245, 0.40), (1.25, 0.10)];
            self.cloth(&shell(r, &finer(&body)), ramp, d)?;
            self.threads(&[r.near((1.155, 0.80), 1.5, 20)], ramp.at(0.0), 0.50, 0.7)?;
            self.threads(&[r.near((1.12, 0.818), 1.5, 20)], ramp.at(1.0), 0.40, 0.5)?;
            self.cloth(&band(r, (0.68, 0.905), (0.86, 0.885)), second, d)?;
        }
        self.brim(d, r, (&|_| foot, &|_| low), ramp, before)?;
        if before {
            // Sewn around again and again.
            let rows = [0.16f32, 0.36, 0.56, 0.76, 0.92].map(|k| r.near((mix(foot.0, low.0, k), mix(foot.1, low.1, k)), 1.5, 22));
            self.threads(&rows, ramp.at(0.0), 0.42, 0.5)?;
        }
        Ok(())
    }

    /// Hard and light, against the sun of the desert.
    pub(super) fn explorer(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let foot: Circle = (0.62, 0.90);
        // Longer before its eyes and behind.
        let edge = |way: f32| (0.46 - 0.03 * way.cos().powi(2), 1.20 + 0.14 * way.cos().powi(2));
        if before {
            self.cast(&near(r, &edge), 1.8, 1.2, d.deep, &r.ball)?;
            let body = [foot, (0.86, 0.875), (1.08, 0.77), (1.25, 0.58), (1.35, 0.33), (1.38, 0.08)];
            let all = finer(&body);
            self.cloth(&shell(r, &all), ramp, d)?;
            self.threads(&seams(r, |t| between(&all, t), 6, 0.5, (0.0, 0.96)), ramp.at(0.0), 0.45, 0.6)?;
            self.knob(r, 1.395, second)?;
            self.cloth(&band(r, (0.64, 0.908), (0.86, 0.885)), second, d)?;
            self.threads(&[r.near((0.75, 0.905), 1.5, 20)], second.at(1.0), 0.35, 0.6)?;
            // Holes for the wind.
            for way in [-1.25f32, 1.25] {
                for off in [-0.09f32, 0.09] {
                    let (p, z) = r.at((1.02, 0.81), way + off);
                    self.button(p, z, 1.0, GOLD)?;
                }
            }
        }
        self.brim(d, r, (&|_| foot, &edge), ramp, before)?;
        if before {
            self.threads(&[near(r, &|way| { let e = edge(way); (mix(e.0, foot.0, 0.12), mix(e.1, foot.1, 0.12)) })], ramp.at(0.0), 0.40, 0.6)?;
        }
        Ok(())
    }

    /// Of straw, very wide, and turned up at its edge.
    pub(super) fn sombrero(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let (foot, flat, rim): (Circle, Circle, Circle) = ((0.64, 0.80), (0.54, 1.26), (0.83, 1.66));
        let on_rim = |k: f32| (mix(flat.0, rim.0, k), mix(flat.1, rim.1, k));
        let white = Ramp::of(WHITE);
        // A line that goes up and down, and small balls along the edge.
        let trim = |me: &mut Self| -> Result<()> {
            const TEETH: usize = 26;
            let half = r.nearest() + if before { 0.0 } else { PI };
            let teeth: Vec<V2> = (0..=TEETH).map(|i| (i, half + (i as f32 / TEETH as f32 - 0.5) * PI)).map(|(i, way)| r.at(on_rim([0.20, 0.74][i % 2]), way).0).collect();
            me.threads(&[teeth], second.at(0.5), 1.0, 1.3)?;
            for i in 0..36 {
                let (p, z) = r.at((rim.0 + 0.02, rim.1 + 0.02), (i as f32 + 0.5) / 36.0 * TAU);
                if (z > 0.0) == before {
                    let ramp = [second, &white][i % 2];
                    me.oval(p, v(2.1, 2.1), ramp.at(0.05));
                    me.glow_from(p, v(1.75, 1.75), v(0.3, -0.4), &[(0.0, ramp.at(0.9), 1.0), (0.6, ramp.at(0.5), 1.0), (1.0, ramp.at(0.25), 1.0)])?;
                }
            }
            Ok(())
        };
        if !before {
            self.brim(d, r, (&|_| flat, &|_| rim), ramp, false)?;
            trim(self)?;
            return self.brim(d, r, (&|_| foot, &|_| flat), ramp, false);
        }
        self.cast(&r.near(flat, 1.3, 18), 1.8, 1.2, d.deep, &r.ball)?;
        self.brim(d, r, (&|_| foot, &|_| flat), ramp, true)?;
        let body = finer(&[foot, (0.94, 0.68), (1.28, 0.52), (1.58, 0.38), (1.74, 0.24), (1.79, 0.06)]);
        self.cloth(&shell(r, &body), ramp, d)?;
        let rows: Vec<Vec<V2>> = (2..9).map(|i| r.near(between(&body, i as f32 / 9.0), 1.5, 16)).collect();
        self.threads(&rows, ramp.at(0.0), 0.34, 0.5)?;
        for (low, high) in [(0.16f32, 0.32f32), (0.62, 0.70)] {
            self.cloth(&band(r, between(&body, low), between(&body, high)), second, d)?;
        }
        let on = fabric(r, &body, (0.32, 0.16));
        let dots = [(Mark::Diamond, WHITE), (Mark::Diamond, hex(0xFFD35C))];
        self.marks(&on, &dots, 1.7, v(5.6, 9.0), d)?;
        self.brim(d, r, (&|_| flat, &|_| rim), ramp, true)?;
        self.threads(&[0.10f32, 0.88].map(|k| r.near(on_rim(k), 1.55, 30)), ramp.at(0.0), 0.40, 0.6)?;
        trim(self)
    }

    /// Its brim is rolled up at the sides, and it is pressed in on top.
    pub(super) fn cowboy(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let foot: Circle = (0.63, 0.85);
        let edge = |way: f32| { let side = way.sin().abs().powf(1.7); (0.54 + 0.44 * side, 1.46 - 0.10 * side) };
        if !before {
            return self.brim(d, r, (&|_| foot, &edge), ramp, false);
        }
        self.cast(&near(r, &|way| { let e = edge(way); (e.0, e.1 * 0.8) }), 1.6, 1.2, d.deep, &r.ball)?;
        // Higher at the sides than in its middle.
        let top = |way: f32| (1.34 + 0.20 * way.sin().abs().powf(1.4), 0.60 - 0.08 * way.sin().abs());
        let loop_: Vec<V2> = (0..40).map(|i| { let way = i as f32 / 40.0 * TAU; r.at(top(way), way).0 }).collect();
        let shade = Ramp(ramp.0.map(|c| c.times(0.72)));
        self.cloth(&loop_, &shade, d)?;
        let line = wall(r, &[foot, (0.90, 0.82), (1.15, 0.75), (1.36, 0.66)], &top);
        let shape = self.cloth(&line, ramp, d)?;
        self.within(&shape, bounds(&line), |me| {
            for way in [-0.62f32, 0.62, PI - 0.62, PI + 0.62] {
                let ((a, _), (b, z)) = (r.at((1.42, 0.60), way), r.at((1.00, 0.80), way * 0.92));
                if z > 0.05 {
                    me.soft((a, b), v((a - b).len() * 0.5 + 3.0, 4.2 * z.min(0.7) / 0.7), ramp.at(0.0), 0.42, d)?;
                }
            }
            Ok(())
        })?;
        self.threads(&[near(r, &top)], ramp.at(1.0), 0.40, 0.8)?;
        self.cloth(&band(r, (0.65, 0.858), (0.83, 0.842)), second, d)?;
        self.threads(&[r.near((0.74, 0.858), 1.5, 20)], second.at(1.0), 0.45, 0.5)?;
        self.brim(d, r, (&|_| foot, &edge), ramp, true)?;
        self.threads(&[near(r, &|way| { let e = edge(way); (e.0 + 0.005, e.1 - 0.05) })], second.at(0.5), 0.85, 0.7)?;
        // A star of metal in front.
        let on = Fabric::new(|down, way| r.at((mix(1.0, 0.5, down), 0.87), way), 11.2, 156.0, r.nearest());
        let star = self.mark_line(Mark::Star)?;
        for (size, color) in [(3.3f32, GOLD.times(0.45)), (2.7, GOLD)] {
            if let Some(way) = on.spot(0.52, 0.0, size) {
                self.mark(Mark::Star, star.as_ref(), color, &way, d);
            }
        }
        Ok(())
    }

    /// Turned up before and behind, with a point on each side.
    pub(super) fn pirate(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let foot: Circle = (0.52, 0.96);
        let edge = |way: f32| { let (s, c) = way.sin_cos(); (0.74 + if c > 0.0 { 0.84 } else { 0.66 } * c.abs().powf(1.2), 1.04 + 0.40 * s.abs().powi(3)) };
        let trim = |me: &mut Self, before: bool| -> Result<()> {
            let half = r.nearest() + if before { 0.0 } else { PI };
            let line: Vec<V2> = (0..=36).map(|i| half + (i as f32 / 36.0 - 0.5) * PI).map(|way| r.at(edge(way), way).0).collect();
            me.threads(std::slice::from_ref(&line), second.at(0.0).times(0.6), 0.9, 3.0)?;
            me.threads(&[line], second.at(if before { 0.5 } else { 0.2 }), 1.0, 2.1)
        };
        if !before {
            self.brim(d, r, (&|_| foot, &edge), ramp, false)?;
            return trim(self, false);
        }
        self.cast(&r.near(foot, 1.3, 18), 1.2, 1.1, d.deep, &r.ball)?;
        let body = [foot, (0.80, 0.92), (1.05, 0.80), (1.22, 0.56), (1.29, 0.28), (1.30, 0.06)];
        self.cloth(&shell(r, &finer(&body)), ramp, d)?;
        self.brim(d, r, (&|_| foot, &edge), ramp, true)?;
        trim(self, true)?;
        self.threads(&[r.near((0.555, 0.965), 1.55, 24)], ramp.at(1.0), 0.35, 0.7)?;
        // A skull and two bones, as it would draw them itself.
        let on = Fabric::new(|down, way| r.at((mix(1.52, 0.52, down), mix(1.05, 0.97, down)), way), 22.5, 184.0, r.nearest());
        let Some(way) = on.spot(0.58, 0.0, 6.2) else { return Ok(()) };
        let (bone, dark) = (second.at(0.55), ramp.at(0.0).times(0.8));
        unsafe { self.dc.SetTransform(&(way * *d.view)) };
        for s in [-1.0f32, 1.0] {
            self.threads(&[vec![v(-1.12 * s, -0.12), v(1.12 * s, 0.98)]], bone, 1.0, 0.24)?;
            for (x, y) in [(-1.12f32, -0.12f32), (1.12, 0.98)] {
                for (dx, dy) in [(0.10f32, -0.12f32), (-0.10, 0.12)] {
                    self.oval(v((x + dx * x.signum() * y.signum()) * s, y + dy), v(0.17, 0.17), bone);
                }
            }
        }
        self.oval(v(0.0, -0.10), v(0.90, 0.82), dark);
        self.oval(v(0.0, 0.52), v(0.58, 0.46), dark);
        self.oval(v(0.0, -0.12), v(0.76, 0.68), bone);
        self.oval(v(0.0, 0.48), v(0.44, 0.34), bone);
        for s in [-1.0f32, 1.0] {
            self.oval(v(0.31 * s, 0.0), v(0.20, 0.23), dark);
            self.threads(&[vec![v(0.14 * s, 0.56), v(0.14 * s, 0.80)]], dark, 1.0, 0.08)?;
        }
        self.oval(v(0.0, 0.27), v(0.08, 0.09), dark);
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// A flat board on a cap, with a tassel.
    pub(super) fn graduation(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        const HIGH: f32 = 1.10;
        let corner = |i: usize, high: f32| r.at((high, 1.36), i as f32 * FRAC_PI_2);
        let from = r.at((HIGH + 0.02, 0.0), 0.0).0;
        // Over the edge that is to the right of its front.
        let side = |high: f32| r.put(1.36 * 0.60, high, 1.36 * 0.40);
        let (edge, z) = side(HIGH + 0.01);
        let line = [edge, side(HIGH - 0.30).0, side(HIGH - 0.52).0];
        if !before {
            return if z > 0.0 { Ok(()) } else { self.tassel(d, &line, 7.0, second) };
        }
        let body = [(0.44, 0.97), (0.72, 0.90), (0.96, 0.78), (1.08, 0.70)];
        self.cast(&r.near(body[0], 1.3, 16), 1.0, 1.0, d.deep, &r.ball)?;
        let cap = shell(r, &body);
        let shape = self.cloth(&cap, ramp, d)?;
        // The board keeps the light from it.
        self.within(&shape, bounds(&cap), |me| me.threads(&[r.near((0.94, 0.80), 1.57, 20)], ramp.at(0.0).times(0.6), 0.55, 7.0))?;
        self.threads(&[r.near((0.50, 0.965), 1.5, 20)], second.at(0.5), 0.9, 0.9)?;
        let shade = Ramp(ramp.0.map(|c| c.times(0.70)));
        for i in 0..4 {
            let ((a, za), (b, zb)) = (corner(i, HIGH), corner((i + 1) % 4, HIGH));
            if za + zb > 0.0 {
                self.cloth(&[a, b, corner((i + 1) % 4, HIGH - 0.075).0, corner(i, HIGH - 0.075).0], &shade, d)?;
            }
        }
        let above = r.up.z > 0.0;
        let board: Vec<V2> = (0..4).map(|i| corner(i, if above { HIGH } else { HIGH - 0.075 }).0).collect();
        self.cloth(&board, if above { ramp } else { &shade }, d)?;
        if above {
            let inner: Vec<V2> = (0..=4).map(|i| { let p = corner(i % 4, HIGH).0; from.to(p, 0.90) }).collect();
            self.threads(&[inner], ramp.at(1.0), 0.40, 0.5)?;
        }
        if z > 0.0 {
            self.tassel(d, &line, 7.0, second)?;
        }
        if above {
            self.threads(&[vec![from, edge]], second.at(0.0), 0.9, 1.9)?;
            self.threads(&[vec![from, edge]], second.at(0.62), 1.0, 1.1)?;
            self.glow_from(from, v(2.0, 1.2), v(0.3, -0.4), &[(0.0, second.at(0.95), 1.0), (0.6, second.at(0.5), 1.0), (1.0, second.at(0.05), 1.0)])?;
        }
        Ok(())
    }

    /// Cloth over its head and down to its shoulders, held by two cords.
    pub(super) fn headcloth(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, woven: bool, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.10, 1.17);
        let rim = at(r.wide);
        // Its face looks out in front. It is a square: a corner of it hangs down
        // on each side and one behind.
        let open = |t: f32| 0.82 + 0.17 * (t * PI).sin();
        let hang = |way: f32, t: f32| {
            let (aside, fold) = (((way + PI).rem_euclid(TAU) - PI).abs(), 0.026 * t * (way * 9.0).sin());
            let low = -1.32 - 0.34 * smooth(1.45, 0.82, aside) - 0.46 * smooth(1.9, PI, aside);
            (mix(rim.0, low, t) + fold, mix(rim.1, 1.17 - 0.08 * smooth(1.6, PI, aside), smooth(0.0, 0.8, t).powf(0.7)) + fold)
        };
        // The parts of it on this side: where each begins and ends, by how far
        // down that is.
        let near = r.nearest().rem_euclid(TAU) + if before { 0.0 } else { PI };
        let parts: Vec<[f32; 2]> = [-TAU, 0.0, TAU].into_iter().filter(|by| (near + FRAC_PI_2).min(TAU - open(1.0) + by) - (near - FRAC_PI_2).max(open(1.0) + by) > 0.02).map(|by| [by, near]).collect();
        let ends = |[by, near]: [f32; 2], t: f32| { let (a, b) = ((near - FRAC_PI_2).max(open(t) + by), (near + FRAC_PI_2).min(TAU - open(t) + by)); (a, b.max(a)) };
        let to = if before { 1.0 } else { 0.80 };
        // Inside it is in the shadow, and the threads are seen as one color.
        let shade = Ramp(std::array::from_fn(|i| ramp.0[i].to(second.0[i], if woven { 0.30 } else { 0.0 }).times(0.84)));
        let inside = if before { ramp } else { &shade };
        // Behind its neck nothing is seen of it.
        let hang = |way: f32, t: f32| { let c = hang(way, t); if before { c } else { (c.0.max(-0.90 - 0.50 * way.cos().max(0.0)), c.1) } };
        let mut sheets: Vec<Vec<V2>> = Vec::new();
        for part in &parts {
            let along = |end: usize| (0..=14).map(move |i| i as f32 / 14.0 * to).map(|t| { let e = ends(*part, t); let way = [e.0, e.1][end]; r.at(hang(way, t), way).0 }).collect::<Vec<_>>();
            let across = |t: f32| { let (a, b) = ends(*part, t); (0..=40).map(|i| mix(a, b, i as f32 / 40.0)).map(|way| r.at(hang(way, t), way).0).collect::<Vec<_>>() };
            let (left, right) = (along(0), along(1));
            sheets.push(across(0.0).into_iter().chain(right).chain(across(to).into_iter().rev()).chain(left.into_iter().rev()).collect());
        }
        let all = bounds(&sheets.iter().flatten().copied().collect::<Vec<_>>());
        for (sheet, part) in sheets.iter().zip(&parts) {
            if before {
                self.cast(sheet, 1.2, 1.2, d.deep, &r.ball)?;
            }
            let shape = self.corners(sheet, true)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, all, inside, d)?;
            if !before {
                continue;
            }
            self.within(&shape, all, |me| {
                if woven {
                    // Threads that cross each other.
                    const COUNT: usize = 60;
                    let net = |s: f32| (0..COUNT).map(|i| i as f32 / COUNT as f32 * TAU + part[1] - PI).map(|way| (0..=16).map(|i| i as f32 / 16.0).filter_map(|t| {
                        let way = part[1] + (way + s * t * 1.40 - part[1] + PI).rem_euclid(TAU) - PI;
                        ((way - part[1]).abs() < FRAC_PI_2).then(|| r.at(hang(way, t), way).0)
                    }).collect()).collect::<Vec<Vec<V2>>>();
                    me.threads(&net(1.0), second.at(0.5), 0.95, 0.75)?;
                    me.threads(&net(-1.0), second.at(0.5), 0.95, 0.75)?;
                }
                // It falls in folds.
                for i in 0..18 {
                    let way = (i as f32 + 0.5) / 18.0 * TAU + part[0];
                    let seen = (way - part[1]).cos();
                    if seen > 0.05 {
                        let ends = (r.at(hang(way, 0.16), way).0, r.at(hang(way, 1.0), way).0);
                        let half = v((ends.1 - ends.0).len() * 0.52, 2.4 * seen.max(0.3));
                        me.soft(ends, half, if i % 2 == 0 { ramp.at(0.0).times(0.80) } else { WHITE }, if i % 2 == 0 { 0.30 } else { 0.40 }, d)?;
                    }
                }
                // Along its lower edge.
                let edge = |t: f32| { let (a, b) = ends(*part, t); (0..=40).map(|i| mix(a, b, i as f32 / 40.0)).map(|way| r.at(hang(way, t), way).0).collect::<Vec<_>>() };
                let color = if woven { second.at(0.5) } else { ramp.at(0.0) };
                me.threads(&[edge(0.97), edge(0.925)], color, if woven { 1.0 } else { 0.35 }, if woven { 1.0 } else { 0.6 })
            })?;
        }
        if !before {
            return Ok(());
        }
        self.cast(&r.near(rim, 0.86, 16), 1.0, 1.0, d.deep, &r.ball)?;
        let line = shell(r, &circles(r.wide, at));
        // Only its front has an edge there: at the sides it goes on.
        let shape = self.corners(&line, true)?;
        self.threads(&[r.over(&circles(r.wide, at), 28)], ramp.at(0.0), 0.6, 1.0)?;
        self.threads(&[(0..=16).map(|i| mix(-open(0.0), open(0.0), i as f32 / 16.0)).map(|way| r.at(rim, way)).filter(|p| p.1 > 0.0).map(|p| p.0).collect()], ramp.at(0.0), 0.6, 1.2)?;
        self.lay(&shape, bounds(&line), ramp, d)?;
        if woven {
            self.within(&shape, bounds(&line), |me| {
                // The cloth is flat there: a place goes by how far from its top
                // it is, and which way.
                let net = |s: f32| (-11..=11).map(|i| i as f32 * 0.112).map(|x| (0..=28).map(|k| k as f32 / 28.0 * 2.4 - 1.2).filter_map(|y| {
                    let (right, ahead) = ((x + s * y) * FRAC_1_SQRT_2, (y - s * x) * FRAC_1_SQRT_2);
                    let far = right.hypot(ahead);
                    let (p, z) = r.at(at(far.min(r.wide)), right.atan2(ahead));
                    (far < r.wide + 0.08 && z > 0.0).then_some(p)
                }).collect()).collect::<Vec<Vec<V2>>>();
                me.threads(&net(1.0), second.at(0.5), 0.95, 0.75)?;
                me.threads(&net(-1.0), second.at(0.5), 0.95, 0.75)
            })?;
        }
        // The cords, and what hangs from them behind.
        let cords = if woven { Ramp::of(INK) } else { *second };
        for way in [PI - 0.16, PI + 0.16] {
            let line = [(0.70f32, 1.02f32), (0.30, 1.13), (-0.10, 1.17), (-0.42, 1.19)].map(|c| r.at(c, way));
            if line[0].1 > 0.0 {
                self.tassel(d, &line.map(|p| p.0), 6.0, &cords)?;
            }
        }
        for c in [at(0.90), at(0.76)] {
            self.cast(&r.near((c.0, c.1 * 1.03), 1.5, 20), 1.4, 0.7, ramp.at(0.0).times(0.7), &r.ball)?;
            self.cord(&r.near((c.0, c.1 * 1.03), 1.56, 22), 3.1, &cords, d, false)?;
            // It is twisted.
            let twist: Vec<Vec<V2>> = (0..64).filter_map(|i| { let way = i as f32 / 64.0 * TAU; let ((a, z), (b, _)) = (r.at((c.0 - 0.05, c.1 * 1.03), way), r.at((c.0 + 0.05, c.1 * 1.03), way + 0.05)); (z > 0.08).then(|| vec![a, b]) }).collect();
            self.threads(&twist, cords.at(1.0), 0.35, 0.5)?;
        }
        Ok(())
    }

    /// Red, and narrower on top.
    pub(super) fn fez(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let (foot, top): (Circle, Circle) = ((0.70, 0.66), (1.56, 0.54));
        self.cast(&r.near(foot, 1.3, 14), 1.2, 0.9, d.deep, &r.ball)?;
        self.cloth(&shell(r, &[foot, (1.13, 0.605), top]), ramp, d)?;
        self.threads(&[r.near((0.745, 0.655), 1.5, 18)], ramp.at(0.0), 0.40, 0.6)?;
        if r.up.z > 0.0 {
            self.cloth(&all_around(r, top), &Ramp(ramp.0.map(|c| c.to(WHITE, 0.10))), d)?;
        }
        let from = r.at((top.0 + 0.02, 0.0), 0.0).0;
        let side = |high: f32, wide: f32| r.at((high, wide), 0.98);
        let line = [from, side(top.0 + 0.02, 0.40).0, side(1.50, 0.59).0, side(1.30, 0.63).0, side(1.12, 0.66).0];
        if side(1.3, 0.6).1 > 0.0 {
            self.tassel(d, if r.up.z > 0.0 { &line } else { &line[2..] }, 6.5, second)?;
        } else if r.up.z > 0.0 {
            // Over its other side one sees only where it begins.
            self.threads(&[line[..3].to_vec()], second.at(0.3), 1.0, 1.2)?;
        }
        if r.up.z > 0.0 {
            self.glow_from(from, v(1.7, 1.1), v(0.3, -0.4), &[(0.0, second.at(0.95), 1.0), (0.6, second.at(0.5), 1.0), (1.0, second.at(0.05), 1.0)])?;
        }
        Ok(())
    }

    /// Low and round, with embroidery.
    pub(super) fn kufi(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let body = finer(&[(0.58, 0.83), (0.86, 0.82), (1.08, 0.77), (1.19, 0.60), (1.235, 0.32), (1.245, 0.06)]);
        self.cast(&r.near((0.58, 0.83), 1.3, 16), 1.0, 0.9, d.deep, &r.ball)?;
        let line = shell(r, &body);
        let shape = self.cloth(&line, ramp, d)?;
        self.within(&shape, bounds(&line), |me| {
            let color = second.at(0.45);
            let around = |high: f32| r.near((high, 0.835), 1.57, 24);
            me.threads(&[around(0.63), around(0.67), around(1.03), around(0.99)], color, 1.0, 0.6)?;
            // Two lines that cross each other, and a diamond in each field.
            const FIELDS: usize = 16;
            for s in [-1.0f32, 1.0] {
                let wave = |i: usize| { let way = r.nearest() + (i as f32 / 60.0 - 0.5) * PI; r.at((0.83 + 0.13 * s * (way * FIELDS as f32 * 0.5).sin(), 0.832), way).0 };
                me.threads(&[(0..=60).map(wave).collect()], color, 1.0, 0.7)?;
            }
            let on = Fabric::new(|down, way| r.at((mix(1.0, 0.66, down), 0.832), way), 7.6, 149.0, r.nearest());
            let diamond = me.mark_line(Mark::Diamond)?;
            for i in 0..FIELDS {
                if let Some(way) = on.spot(0.5, (i as f32 + 0.5) / FIELDS as f32 * TAU, 1.7) {
                    me.mark(Mark::Diamond, diamond.as_ref(), color, &way, d);
                }
            }
            // A star of lines on top.
            me.threads(&seams(r, |t| between(&body, t), FIELDS, 0.0, (0.56, 0.98)), color, 0.9, 0.6)?;
            me.threads(&[r.near(between(&body, 0.74), 1.57, 20)], color, 0.9, 0.6)
        })
    }

    /// Long cloth, around and around, with a jewel.
    pub(super) fn turban(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let body = finer(&[(0.44, 0.97), (0.66, 1.13), (0.92, 1.18), (1.17, 1.08), (1.35, 0.86), (1.41, 0.64)]);
        let cap = finer(&[(1.32, 0.60), (1.52, 0.46), (1.63, 0.25), (1.66, 0.05)]);
        self.cast(&r.near(body[0], 1.4, 18), 1.4, 1.1, d.deep, &r.ball)?;
        // The end of another cloth looks out on top.
        self.cloth(&shell(r, &cap), second, d)?;
        self.threads(&seams(r, |t| between(&cap, t), 10, 0.0, (0.0, 0.95)), second.at(0.0), 0.40, 0.7)?;
        let line = shell(r, &body);
        let shape = self.corners(&{
            // Its upper edge is a circle, not its top.
            let mut line = r.near(body[0], FRAC_PI_2, 22);
            let side = |s: f32| body[1..].iter().map(move |c| r.at(*c, r.nearest() + s * FRAC_PI_2).0).collect::<Vec<_>>();
            line.extend(side(1.0));
            line.extend(r.near(*body.last().unwrap(), FRAC_PI_2, 22).into_iter().rev());
            line.extend(side(-1.0).into_iter().rev());
            line
        }, true)?;
        self.outlined(&shape, ramp);
        self.lay(&shape, bounds(&line), ramp, d)?;
        self.within(&shape, bounds(&line), |me| {
            // From the jewel in front it opens to the sides, and goes on behind.
            let fold = |k: f32, off: f32| (0..=30).filter_map(|i| {
                let way = r.nearest() + mix(-1.57, 1.57, i as f32 / 30.0);
                let from_front = ((way + PI).rem_euclid(TAU) - PI).abs();
                let t = 0.52 + k * mix(0.05, 0.150, smooth(0.0, 1.25, from_front)) + off;
                (0.0..=1.0).contains(&t).then(|| r.at(between(&body, t), way).0)
            }).collect::<Vec<V2>>();
            for k in -3..=3 {
                let k = k as f32;
                me.threads(&[fold(k, -0.030)], ramp.at(0.0), 0.16, 3.4)?;
                me.threads(&[fold(k, -0.008)], ramp.at(0.0), 0.60, 1.0)?;
                me.threads(&[fold(k, 0.030)], ramp.at(1.0), 0.55, 1.3)?;
            }
            Ok(())
        })?;
        let (p, z) = r.at(between(&body, 0.52), 0.0);
        if z > 0.15 {
            let by = z.min(0.8) / 0.8;
            // A piece over all of them, and the jewel on it.
            let at = |i: usize, side: f32| { let t = i as f32 / 12.0; r.at(between(&body, mix(0.03, 0.99, t)), side * mix(0.07, 0.15, (t * PI).sin())).0 };
            self.cloth(&(0..=12).map(|i| at(i, -1.0)).chain((0..=12).rev().map(|i| at(i, 1.0))).collect::<Vec<_>>(), ramp, d)?;
            self.oval(p, v(4.3 * by, 5.1), GOLD.times(0.55));
            self.glow_from(p, v(3.8 * by, 4.6), v(0.3, -0.4), &[(0.0, GOLD.to(WHITE, 0.6), 1.0), (0.6, GOLD, 1.0), (1.0, GOLD.times(0.7), 1.0)])?;
            self.glow_from(p, v(2.6 * by, 3.3), v(0.25, -0.45), &[(0.0, second.at(0.5).to(WHITE, 0.8), 1.0), (0.4, second.at(0.5), 1.0), (0.88, second.at(0.2), 1.0), (1.0, second.at(0.0), 1.0)])?;
        }
        Ok(())
    }

    /// High and full of folds, for who cooks.
    pub(super) fn chef(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let (low, high): (Circle, Circle) = ((0.56, 0.90), (1.00, 0.86));
        self.cast(&r.near(low, 1.3, 16), 1.2, 1.0, d.deep, &r.ball)?;
        let puff = finer(&[(0.94, 0.84), (1.12, 1.04), (1.36, 1.14), (1.60, 1.08), (1.78, 0.84), (1.86, 0.48), (1.88, 0.10)]);
        // Its edge goes in between the folds.
        let over = r.over(&puff, 72);
        let middle = r.at((1.36, 0.0), 0.0).0;
        let count = over.len();
        let line: Vec<V2> = over.into_iter().enumerate().map(|(i, p)| p + (p - middle).unit() * (1.9 * (i as f32 / (count - 1) as f32 * PI * 7.0).sin().abs().sqrt() - 0.9)).chain(r.near(puff[0], FRAC_PI_2, 16)).collect();
        let shape = self.cloth(&line, ramp, d)?;
        let all = bounds(&line);
        self.within(&shape, all, |me| {
            for i in 0..14 {
                let way = i as f32 / 14.0 * TAU;
                let ((a, z), (b, _)) = (r.at(between(&puff, 0.02), way), r.at(between(&puff, 0.62), way));
                if z > 0.02 {
                    me.soft((a, b), v((a - b).len() * 0.62, 2.7 * z.max(0.35)), second.at(0.10), 0.62, d)?;
                }
            }
            me.threads(&seams(r, |t| between(&puff, t), 14, 0.0, (0.0, 0.44)), second.at(0.0), 0.50, 0.7)
        })?;
        self.cloth(&band(r, low, high), ramp, d)?;
        self.threads(&seams(r, |t| (mix(low.0, high.0, t), mix(low.1, high.1, t)), 28, 0.0, (0.06, 0.94)), second.at(0.10), 0.55, 0.6)?;
        self.threads(&[r.near((0.61, 0.898), 1.52, 20), r.near((0.95, 0.868), 1.52, 20)], second.at(0.25), 0.9, 0.8)
    }

    /// Pointed and bent, with stars on it.
    pub(super) fn wizard(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, before: bool) -> Result<()> {
        let foot: Circle = (0.62, 0.84);
        let edge = |way: f32| (0.56 + 0.07 * (way * 2.0 + 0.7).sin() + 0.03 * (way * 3.0).cos(), 1.44);
        if !before {
            return self.brim(d, r, (&|_| foot, &edge), ramp, false);
        }
        self.cast(&near(r, &|way| (edge(way).0, 1.12)), 1.8, 1.2, d.deep, &r.ball)?;
        if r.up.z > 0.0 {
            self.brim(d, r, (&|_| foot, &edge), ramp, true)?;
        }
        let places = [[0.0, 0.62, 0.0, 24.0], [0.0, 1.06, 0.0, 17.4], [0.03, 1.46, -0.02, 11.4], [0.14, 1.84, -0.05, 6.8], [0.40, 2.12, -0.08, 3.4], [0.70, 2.12, -0.10, 0.4]];
        let (line, limb) = peak(r, foot, &places);
        let shape = self.cloth(&line, ramp, d)?;
        let facing = r.nearest();
        let on = Fabric::new(|down, way| { let (t, (s, c)) = (1.0 - down, (way - facing).sin_cos()); let (p, along) = limb.at(t); (p + along.side() * (s * limb.width(t)) - along * (c * limb.width(t) * 0.16), c) }, limb.long(), 13.0 * TAU, facing);
        self.within(&shape, bounds(&line), |me| {
            // It has bent there before.
            for (t, s) in [(0.44f32, 1.0f32), (0.66, 1.0), (0.80, 1.0)] {
                let ((p, way), w) = (limb.at(t), limb.width(t));
                let side = way.side() * (w * s);
                me.soft((p + side * 1.1, p - side * 0.5), v(w * 0.95, 1.9), ramp.at(0.0), 0.60, d)?;
            }
            let lines = [Mark::Star, Mark::Moon].map(|m| me.mark_line(m));
            let [star, moon] = lines;
            let (star, moon) = (star?, moon?);
            for (down, way, size, is_star) in [(0.70f32, 0.25f32, 4.2f32, true), (0.55, -0.75, 2.4, true), (0.70, 1.55, 3.6, false), (0.50, 1.0, 2.0, true), (0.72, 2.8, 4.2, true), (0.55, 3.6, 2.6, true), (0.70, -1.35, 3.2, false), (0.38, 0.1, 1.9, true), (0.40, 3.0, 1.9, true)] {
                if let Some(at) = on.spot(down, way, size).filter(|_| on.at(down, way).1 > 0.30) {
                    me.mark(if is_star { Mark::Star } else { Mark::Moon }, if is_star { star.as_ref() } else { moon.as_ref() }, second.at(0.55), &at, d);
                }
            }
            Ok(())
        })?;
        self.cloth(&band(r, (0.64, 0.845), (0.84, 0.75)), second, d)?;
        // Its buckle.
        let (p, z) = r.at((0.74, 0.81), 0.0);
        if z > 0.12 {
            let by = z.min(0.75) / 0.75;
            let up = r.up.flat().unit();
            let frame = |x: f32, y: f32| [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| p + up.side() * (a * x * by) + up * (b * y)).to_vec();
            self.threads(&[frame(3.6, 3.0)], ramp.at(0.0).times(0.6), 1.0, 2.6)?;
            self.threads(&[frame(3.6, 3.0)], METAL, 1.0, 1.5)?;
        }
        if r.up.z > 0.0 {
            Ok(())
        } else {
            self.brim(d, r, (&|_| foot, &edge), ramp, true)
        }
    }

    /// A long one that hangs down on one side: in winter with white fur around
    /// it, or for the night, with stars.
    pub(super) fn long_cap(&mut self, d: &Dress, r: &Round, ramp: &Ramp, second: &Ramp, winter: bool, before: bool) -> Result<()> {
        let at = dome(r.wide, 1.10, 1.24);
        // What hangs down begins on top of it: to the right, up, ahead, and
        // half of its width in units.
        let places: [[f32; 4]; 6] = if winter {
            [[0.0, 1.12, 0.0, 12.0], [0.26, 1.25, 0.0, 12.4], [0.60, 1.29, 0.02, 9.8], [0.92, 1.13, 0.05, 7.2], [1.10, 0.84, 0.09, 5.2], [1.17, 0.52, 0.12, 3.4]]
        } else {
            [[0.0, 1.12, 0.0, 12.0], [-0.27, 1.25, 0.0, 12.2], [-0.64, 1.27, 0.02, 9.6], [-0.98, 1.05, 0.05, 7.2], [-1.18, 0.64, 0.09, 5.2], [-1.26, 0.18, 0.12, 3.2]]
        };
        let limb = Limb::new(&places.map(|p| r.put(p[0], p[1], p[2]).0), &places.map(|p| p[3]));
        // On the far side it hangs behind the head.
        let far = r.put(places[5][0], places[5][1], places[5][2]).1 < -0.30;
        let line = shell(r, &circles(r.wide, at));
        let all = bounds(&line.iter().copied().chain(limb.edge(0.0, 1.0)).collect::<Vec<_>>());
        if before != far {
            // Its root is one with the rest.
            let root = self.cap_rounded(&limb, (0.0, 1.0))?;
            self.outlined(&root, ramp);
            if far {
                return self.lay(&root, all, ramp, d);
            }
        }
        if !before {
            return Ok(());
        }
        self.cast(&r.near(at(r.wide), 1.4, 18), 1.6, 1.2, d.deep, &r.ball)?;
        let cap = self.corners(&line, true)?;
        self.outlined(&cap, ramp);
        let top = self.cap_rounded(&limb, (0.0, if far { 0.30 } else { 0.46 }))?;
        if far {
            self.outlined(&top, ramp);
        }
        self.lay(&cap, all, ramp, d)?;
        self.lay(&top, all, ramp, d)?;
        let side = if winter { 1.0f32 } else { -1.0 };
        // Folds where it bends.
        let fold = |me: &mut Self, t: f32, long: f32| -> Result<()> {
            let ((p, way), w) = (limb.at(t), limb.width(t));
            let out = way.side() * (w * side);
            me.soft((p + out * 1.1, p - out * long), v(w * (1.1 + long) * 0.62, 1.7), ramp.at(0.0), 0.30, d)
        };
        self.within(&top, all, |me| { fold(me, 0.12, 0.2)?; fold(me, 0.27, 0.1) })?;
        if !far {
            // It has an edge where it hangs, but none where it begins.
            let tail = self.cap_rounded(&limb, (0.40, 1.0))?;
            self.outlined(&tail, ramp);
            self.lay(&top, all, ramp, d)?;
            self.lay(&tail, all, ramp, d)?;
            self.within(&tail, all, |me| [0.50f32, 0.64, 0.80].into_iter().try_for_each(|t| fold(me, t, 0.0)))?;
        }
        if winter {
            return self.fluff(r, (0.52, 1.02), 4.6, second);
        }
        let (star, moon) = (self.mark_line(Mark::Star)?, self.mark_line(Mark::Moon)?);
        let on = Fabric::new(|down, way| r.at(at(mix(0.0, r.wide, down)), way), 28.0, 150.0, r.nearest());
        for (i, (down, way, size)) in [(0.60f32, 0.35f32, 2.9f32), (0.58, 1.35, 2.7), (0.60, 2.3, 2.8), (0.58, 3.3, 2.9), (0.60, 4.3, 2.7), (0.60, 5.4, 2.8), (0.30, 0.9, 2.2), (0.30, 2.9, 2.2), (0.30, 4.8, 2.2)].into_iter().enumerate() {
            if let Some(at) = on.spot(down, way, size).filter(|_| on.at(down, way).1 > 0.25) {
                let (mark, line) = if i % 3 == 0 { (Mark::Moon, moon.as_ref()) } else { (Mark::Star, star.as_ref()) };
                self.mark(mark, line, second.at(0.5), &at, d);
            }
        }
        if !far {
            for (t, size) in [(0.47f32, 2.2f32), (0.70, 1.7), (0.86, 1.4)] {
                self.mark(Mark::Star, star.as_ref(), second.at(0.5), &placed(limb.at(t).0, t * 5.0, v(size, size), &Matrix3x2::identity()), d);
            }
        }
        // Its lower part is turned up.
        let (low, high): (Circle, Circle) = ((0.40, 1.03), (0.70, 1.02));
        self.threads(&[r.near(high, 1.50, 18).into_iter().map(|p| p + v(0.0, -0.8)).collect()], ramp.at(0.0), 0.35, 1.8)?;
        let line = band(r, low, high);
        let shape = self.corners(&line, true)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(second.at(0.0), 1.0), 2.4, &self.round);
            self.dc.DrawGeometry(&shape, self.ink(second.at(0.34), 1.0), 1.5, &self.round);
        }
        self.lay(&shape, bounds(&line), second, d)?;
        self.threads(&[r.near((0.47, 1.035), 1.52, 20), r.near((0.63, 1.03), 1.52, 20)], second.at(0.0), 0.40, 0.6)
    }

    /// All of something round along a limb, also where that points to you: from
    /// one place on it to another.
    fn cap_rounded(&self, limb: &Limb, (from, to): (f32, f32)) -> Result<ID2D1PathGeometry1> {
        let count = (limb.long() * (to - from) / 3.5).ceil().max(4.0) as usize;
        let round = |t: f32| (limb.at(t).0, limb.width(t));
        // A ribbon around each two circles that follow each other.
        let all = self.path(|sink| unsafe {
            sink.SetFillMode(D2D1_FILL_MODE_WINDING);
            for i in 0..count {
                let [a, b] = [i, i + 1].map(|i| round(mix(from, to, i as f32 / count as f32)));
                let line = ribbon(a, b);
                sink.BeginFigure(point(line[0]), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLines(&line[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }
        })?;
        // It is drawn several times, and what lies on itself is slow: so only
        // the line around all of them.
        let mut done = Ok(());
        let line = self.path(|sink| done = unsafe { all.Outline(None, 0.02, sink) })?;
        done.map(|()| line)
    }
}
