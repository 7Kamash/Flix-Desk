//! What it has on its head that is no hat: the fur stands beside it.
use super::{Dress, Painter, WHITE};
use crate::body::shape::Limb;
use crate::body::wear::{ring, Round};
use crate::clothes::HatKind;
use crate::color::{hex, Ramp};
use crate::draw::painter::placed;
use crate::geom::{bounds, mix, smooth, v, V2};
use crate::look::EarShape;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;

/// From here on something beside the head is behind it, and not at its edge;
/// and a band over it goes down into the fur of the other side.
const BEHIND: f32 = -0.35;
const OVER: f32 = -0.48;
/// Of leaves and twigs.
const GREEN: Ramp = Ramp([hex(0x35592F), hex(0x4F7D3E), hex(0x6B9E4E), hex(0x8CBB64), hex(0xB4D88A)]);

/// So many units from a place on the head: to its right, up and ahead.
fn beside(r: &Round, at: V2, right: f32, up: f32, ahead: f32) -> V2 {
    at + r.side.flat() * right + r.up.flat() * up + r.front.flat() * ahead
}

/// The line around all of these, as a string around them would be, and
/// `round` further out.
pub(super) fn hull(points: &[V2], round: f32) -> Vec<V2> {
    (0..48).map(|i| {
        let (s, c) = (i as f32 / 48.0 * TAU).sin_cos();
        let way = v(c, s);
        points.iter().copied().max_by(|a, b| way.dot(*a).total_cmp(&way.dot(*b))).unwrap_or_default() + way * round
    }).collect()
}

/// A band along a line. At each of its ends it is round, or goes on behind the
/// head: there it gets thin.
struct Strip {
    line: Vec<V2>,
    goes_on: [bool; 2],
}

impl Strip {
    /// The line around it, `half` being half of its width.
    fn edge(&self, half: f32) -> Vec<V2> {
        let (line, last) = (&self.line, self.line.len() - 1);
        let mut far = vec![0.0f32];
        for w in line.windows(2) {
            far.push(far[far.len() - 1] + (w[1] - w[0]).len());
        }
        let thin = |to: f32, goes_on: bool| if goes_on { mix(0.12, 1.0, smooth(-2.0, 11.0, to)) } else { 1.0 };
        // Across it, to the right of where it goes.
        let side = |i: usize| (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).unit().side() * (half * thin(far[i], self.goes_on[0]).min(thin(far[last] - far[i], self.goes_on[1])));
        let end = |i: usize, from: V2| (1..6).map(move |k| from.turned(-PI * k as f32 / 6.0)).map(move |p| line[i] + p);
        (0..=last).map(|i| line[i] + side(i)).chain(end(last, side(last))).chain((0..=last).rev().map(|i| line[i] - side(i))).chain(end(0, -side(0))).collect()
    }
}

/// A band over the head from the one side to the other, as far as it is before
/// that. Behind it is all of it: the rest comes over that.
fn hoop(r: &Round, wide: f32, high: f32, before: bool) -> Vec<Strip> {
    let all: Vec<(V2, f32)> = (0..=44).map(|i| { let (s, c) = ((i as f32 / 22.0 - 1.0) * 1.60).sin_cos(); r.put(wide * s, high * c, 0.0) }).collect();
    let line = |part: &[(V2, f32)]| part.iter().map(|p| p.0).collect::<Vec<_>>();
    if !before {
        return if all.iter().any(|p| p.1 < OVER) { vec![Strip { line: line(&all), goes_on: [false; 2] }] } else { Vec::new() };
    }
    let mut to = 0;
    all.chunk_by(|a, b| (a.1 < OVER) == (b.1 < OVER)).filter_map(|part| {
        let from = to;
        to += part.len();
        (part[0].1 >= OVER && part.len() > 2).then(|| Strip { line: line(part), goes_on: [from > 0, to < all.len()] })
    }).collect()
}

/// Both sides, the one that is further away first.
fn far_first(r: &Round) -> [f32; 2] {
    if r.side.z > 0.0 { [-1.0, 1.0] } else { [1.0, -1.0] }
}

impl Painter {
    /// What is seen of it before the head, or behind that.
    pub(super) fn band_on_head(&mut self, d: &Dress, r: &Round, kind: HatKind, before: bool) -> Result<()> {
        let colors @ [ramp, second] = &d.doll.dye.worn.hat;
        match kind {
            HatKind::Space => self.bubble_of_glass(d, r, colors, before),
            HatKind::Halo => self.halo(d, r, colors, before),
            HatKind::Headphones => self.headphones(d, r, colors, before),
            HatKind::Earmuffs => self.band_hoop(d, r, second, 2.8, before),
            HatKind::Headband if before => self.headband(d, r, colors),
            HatKind::Flowers => self.wreath(d, r, colors, before),
            HatKind::Bow => {
                // On one side, and askew.
                let (at, z) = r.put(0.30, 1.16, 0.10);
                if (z > OVER) != before {
                    return Ok(());
                }
                let up = r.up.flat();
                let view = placed(at, up.x.atan2(-up.y) + 0.16 * r.side.x, v(1.0, 1.0), d.view);
                self.bow(&Dress { view: &view, ..*d }, v(0.0, 0.0), v(r.side.x.abs().max(0.46), 1.0) * 1.42, colors, true)?;
                unsafe { self.dc.SetTransform(d.view) };
                Ok(())
            }
            HatKind::Bunny => {
                self.long_ears(d, r, colors, before)?;
                self.band_hoop(d, r, ramp, 3.2, before)
            }
            HatKind::CatEars => {
                self.pointed_ears(d, r, colors, before)?;
                self.band_hoop(d, r, ramp, 2.6, before)
            }
            HatKind::Antlers => {
                self.antlers(d, r, ramp, before)?;
                self.band_hoop(d, r, second, 3.2, before)
            }
            _ => Ok(()),
        }
    }

    /// A band from ear to ear: flat, so that it is wider from the side.
    fn band_hoop(&mut self, d: &Dress, r: &Round, ramp: &Ramp, wide: f32, before: bool) -> Result<()> {
        hoop(r, 1.13, 1.20, before).iter().try_for_each(|strip| self.strip(strip, wide * mix(1.0, 1.7, r.side.z.abs()), ramp, d))
    }

    /// Thick and round, with a dark line around it.
    fn strip(&mut self, strip: &Strip, wide: f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        let layers = d.layers();
        for i in 0..layers {
            let k = i as f32 / (layers - 1) as f32;
            let shape = self.corners(&strip.edge(wide * 0.5 * (1.0 - 0.80 * k)), true)?;
            unsafe {
                if i == 0 {
                    self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.8), 0.60), 0.9, &self.round);
                }
                self.dc.SetTransform(&placed(d.light.flat() * (wide * 0.38 * k), 0.0, v(1.0, 1.0), d.view));
                self.dc.FillGeometry(&shape, self.ink(ramp.at(mix(0.10, 0.72, k.powf(0.8))), 1.0), None);
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// A ball of glass around all of its head, on a ring at its neck.
    fn bubble_of_glass(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        const HALF: V2 = v(39.0, 36.5);
        /// Where the ball ends, down from its middle, in radians.
        const LOW: f32 = 0.66;
        let middle = r.ball.middle + v(0.0, -1.5);
        let around = |by: f32, from: f32, to: f32| (0..=30).map(|i| { let (s, c) = mix(from, to, i as f32 / 30.0).sin_cos(); middle + v(c, s).times(HALF) * by }).collect::<Vec<_>>();
        let at = ring(d.pose, HALF.x * LOW.cos() - 0.4, 0.6);
        let collar = |from: f32, to: f32| (0..=24).map(|i| at(mix(from, to, i as f32 / 24.0))).collect::<Vec<_>>();
        let line: Vec<V2> = around(1.0, LOW, -PI - LOW).into_iter().chain(collar(-FRAC_PI_2, FRAC_PI_2)).collect();
        let glass = self.corners(&line, true)?;
        if !before {
            unsafe { self.dc.FillGeometry(&glass, self.ink(second.at(0.30), 0.30), None) };
            // The ring, seen from inside.
            return self.cord(&collar(FRAC_PI_2, 3.0 * FRAC_PI_2), 5.0, &Ramp(ramp.0.map(|c| c.times(0.72))), d, false);
        }
        // Clear in its middle, and with more color where one looks along it.
        let tint = self.brush_at(middle, HALF, v(0.0, 0.0), &[(0.0, second.at(0.6), 0.03), (0.60, second.at(0.6), 0.06), (0.86, second.at(0.5), 0.22), (1.0, second.at(0.35), 0.52)])?;
        unsafe { self.dc.FillGeometry(&glass, &tint, None) };
        self.threads(&[around(1.0, LOW, -PI - LOW)], second.at(0.05), 0.75, 1.3)?;
        self.threads(&[around(0.972, LOW - 0.1, -PI - LOW + 0.1)], WHITE, 0.50, 0.8)?;
        // A window is seen in it, and light comes from below, too.
        let shine = |(from, to): (f32, f32), (out, wide): (f32, f32)| {
            let inner = (0..=30).map(move |i| { let k = i as f32 / 30.0; (mix(to, from, k), out - wide * (PI * k).sin().max(0.0).powf(0.7)) });
            around(out, from, to).into_iter().chain(inner.map(|(a, by)| { let (s, c) = a.sin_cos(); middle + v(c, s).times(HALF) * by })).collect::<Vec<_>>()
        };
        for (way, size, alpha) in [((-0.34f32, -1.18f32), (0.90f32, 0.14f32), 0.60f32), ((0.02, -0.22), (0.90, 0.05), 0.55), ((2.30, 2.95), (0.92, 0.06), 0.34)] {
            let shape = self.corners(&shine(way, size), true)?;
            unsafe { self.dc.FillGeometry(&shape, self.ink(WHITE, alpha), None) };
        }
        self.cast(&collar(-1.4, 1.4), 3.4, 1.0, d.deep, &r.ball)?;
        self.threads(&[collar(-FRAC_PI_2, FRAC_PI_2)], ramp.at(0.0).times(0.8), 0.75, 8.4)?;
        self.cord(&collar(-FRAC_PI_2, FRAC_PI_2), 7.4, ramp, d, true)?;
        // Small lights on it, that go around with the head.
        let turn = r.front.x.atan2(r.front.z);
        for i in 0..10 {
            let (s, c) = (i as f32 / 10.0 * TAU + turn).sin_cos();
            if c > 0.40 {
                let (p, by) = (at(s.atan2(c)) + v(0.0, 0.2), c.max(0.3));
                self.oval(p, v(1.75 * by, 1.75), ramp.at(0.0).times(0.85));
                self.glow_from(p, v(1.35 * by, 1.35), v(0.2, -0.4), &[(0.0, second.at(0.95), 1.0), (0.5, second.at(0.5), 1.0), (1.0, second.at(0.15), 1.0)])?;
            }
        }
        Ok(())
    }

    /// A ring of light that floats above it.
    fn halo(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        let up = r.up.flat();
        let (at, turn) = (r.ball.middle + up * 42.0, up.x.atan2(-up.y) + 0.10);
        // Between ears that stand there is less room.
        let wide = if matches!(d.doll.look.ears.shape, EarShape::None | EarShape::Floppy) { 16.5 } else { 12.0 };
        let half = v(wide, wide * (0.33 + 0.85 * r.up.z).clamp(0.18, 0.68));
        let around = |from: f32, to: f32| (0..=26).map(|i| { let (s, c) = mix(from, to, i as f32 / 26.0).sin_cos(); at + v(c, s).times(half).turned(turn) }).collect::<Vec<_>>();
        if !before {
            let light = second.at(0.5);
            self.glow(at, half + v(11.0, 10.0), &[(0.0, light, 0.30), (0.45, light, 0.52), (0.68, light, 0.26), (1.0, light, 0.0)])?;
        }
        // Its two halves meet at the sides, without an edge there.
        let line = if before { around(-0.05, PI + 0.05) } else { around(PI - 0.05, TAU + 0.05) };
        let edge = if before { around(0.24, PI - 0.24) } else { line.clone() };
        self.threads(&[edge], ramp.at(0.0), 0.62, 4.4)?;
        self.cord(&line, 3.6, ramp, d, false)?;
        self.threads(&[line.iter().map(|p| *p + v(0.2, -0.5)).collect()], second.at(0.7), 0.92, 1.0)
    }

    fn headphones(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        let flat = r.side.z.abs();
        for strip in hoop(r, 1.19, 1.27, before) {
            // Its pad is on the side of the head.
            let count = strip.line.len();
            let (from, to) = (if strip.goes_on[0] { 0 } else { count / 5 }, if strip.goes_on[1] { count } else { count - count / 5 });
            let pad = Strip { line: strip.line[from..to].iter().map(|p| p.to(r.ball.middle, 0.055)).collect(), goes_on: strip.goes_on };
            self.strip(&pad, mix(3.0, 6.0, flat), second, d)?;
            self.strip(&strip, mix(3.8, 7.4, flat), ramp, d)?;
        }
        for side in far_first(r) {
            let (at, z) = r.put(side * 1.07, -0.08, 0.02);
            if (z > BEHIND) != before {
                continue;
            }
            let n = r.side * side;
            let ring = |out: f32, wide: f32| (0..24).map(move |i| { let (s, c) = (i as f32 / 24.0 * TAU).sin_cos(); beside(r, at + n.flat() * out, 0.0, c * wide, s * wide) });
            let solid = |(from, to): (f32, f32), (a, b): (f32, f32), round: f32| hull(&ring(from, a).chain(ring(to, b)).collect::<Vec<_>>(), round);
            // What is nearer to you is drawn last.
            let pad = solid((-1.6, 2.2), (8.4, 8.8), 1.7);
            let shell = solid((3.4, 6.6), (8.0, 6.4), 1.4);
            let mut parts = [(pad, second), (shell, ramp)];
            if n.z < 0.0 {
                parts.reverse();
            }
            for (line, color) in &parts {
                self.cloth(line, color, d)?;
            }
            if n.z > 0.12 {
                // A ring on its outer side, and light in that.
                for (wide, color) in [(5.6f32, second.at(0.5)), (4.0, ramp.at(0.22)), (2.0, second.at(0.72))] {
                    let shape = self.corners(&ring(8.1, wide).collect::<Vec<_>>(), true)?;
                    unsafe { self.dc.FillGeometry(&shape, self.ink(color, 1.0), None) };
                }
            } else if n.z > -0.3 {
                let line = |out: f32| { let mut all: Vec<V2> = ring(out, 8.4).collect(); all.sort_by(|a, b| a.y.total_cmp(&b.y)); vec![all[0], all[23]] };
                self.threads(&[line(5.0)], second.at(0.55), 0.95, 1.1)?;
            }
        }
        Ok(())
    }

    /// For sports: of a thick soft cloth, with a stripe.
    fn headband(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2]) -> Result<()> {
        // It presses the fur down, but not all of it.
        let at = |high: f32| (high, (1.23 - high * high).sqrt());
        // Its sides go into the fur.
        let part = |low: f32, high: f32, half: f32| r.near(at(low), half, 22).into_iter().chain(r.near(at(high), half, 22).into_iter().rev()).collect::<Vec<_>>();
        self.cast(&r.near(at(0.44), 1.3, 18), 1.0, 1.0, d.deep, &r.ball)?;
        let line = part(0.47, 0.73, 1.36);
        let shape = self.corners(&line, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.02), 1.0), 4.0, &self.round) };
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.40), 1.0), 3.0, &self.round) };
        self.lay(&shape, bounds(&line), ramp, d)?;
        let stripe = self.corners(&part(0.545, 0.655, 1.40), true)?;
        self.lay(&stripe, bounds(&line), second, d)?;
        // Many small loops.
        let loops = |(from, to): (f32, f32), off: f32| (0..70).filter_map(|i| {
            let way = (i as f32 + off) / 70.0 * TAU;
            let ((a, z), (b, _)) = (r.at(at(from), way), r.at(at(to), way));
            (z > 0.24).then(|| vec![a, b])
        }).collect::<Vec<_>>();
        for part in [(0.45, 0.54), (0.665, 0.75)] {
            self.threads(&loops(part, 0.0), ramp.at(0.0), 0.26, 0.6)?;
            self.threads(&loops(part, 0.5), ramp.at(1.0), 0.30, 0.6)?;
        }
        self.threads(&loops((0.55, 0.65), 0.0), second.at(0.0), 0.22, 0.6)
    }

    /// Flowers in both colors around the head, and leaves between them.
    fn wreath(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        const COUNT: usize = 14;
        const RING: (f32, f32) = (0.62, 0.96);
        let mut all: Vec<(usize, V2, f32)> = (0..COUNT * 2).map(|i| { let (p, z) = r.at(RING, (i as f32 * 0.5) / COUNT as f32 * TAU); (i, p, z) }).filter(|f| (f.2 > -0.10) == before).collect();
        all.sort_by(|a, b| a.2.total_cmp(&b.2));
        let line = if before { r.near(RING, FRAC_PI_2, 24) } else { r.far(RING, 24) };
        if before {
            self.cast(&line, 4.2, 1.2, d.deep, &r.ball)?;
        }
        self.cord(&line, 2.2, &GREEN, d, false)?;
        // How wide something is there: at the sides it looks away.
        let by = |z: f32| mix(0.46, 1.0, smooth(-0.1, 0.8, z));
        for (i, p, z) in all.iter().filter(|f| f.0 % 2 == 1) {
            for (up, aside) in [(1.0f32, 0.35f32), (-0.85, -0.30)] {
                let tip = v(aside * if i % 4 == 1 { 1.0 } else { -1.0 } * by(*z), -up).unit() * 7.2;
                let wide = tip.side() * 0.30;
                let leaf = self.through(&[*p, *p + tip * 0.45 + wide, *p + tip, *p + tip * 0.45 - wide], true)?;
                unsafe {
                    self.dc.DrawGeometry(&leaf, self.ink(GREEN.at(0.0), 0.8), 0.9, &self.round);
                    self.dc.FillGeometry(&leaf, self.ink(GREEN.at(0.45 + 0.25 * up * 0.5), 1.0), None);
                }
                self.threads(&[vec![*p, *p + tip * 0.85]], GREEN.at(0.05), 0.5, 0.45)?;
            }
        }
        for (i, p, z) in all.iter().filter(|f| f.0 % 2 == 0) {
            let first = i / 2 % 2 == 0;
            self.band_blossom(*p, if first { 5.6 } else { 4.6 }, by(*z), *i as f32 * 0.9, if first { ramp } else { second })?;
        }
        Ok(())
    }

    /// Five round petals about a middle; `by` is how narrow it is.
    fn band_blossom(&mut self, at: V2, size: f32, by: f32, turn: f32, ramp: &Ramp) -> Result<()> {
        let petals: [V2; 5] = std::array::from_fn(|i| { let (s, c) = (i as f32 / 5.0 * TAU + turn).sin_cos(); v(s * by, -c) * size });
        for (more, tone) in [(0.5, 0.0), (0.0, 0.56)] {
            for p in petals {
                self.oval(at + p * 0.55, v((size * 0.44 + more) * mix(0.6, 1.0, by), size * 0.44 + more), ramp.at(tone));
            }
        }
        for p in petals {
            self.oval(at + p * 0.66 + v(0.2, -0.2), v(size * 0.25 * by, size * 0.25), ramp.at(0.86));
        }
        self.oval(at, v(size * 0.33 * by, size * 0.33), hex(0xA86A1C));
        self.glow_from(at, v(size * 0.28 * by, size * 0.28), v(0.25, -0.35), &[(0.0, hex(0xFFE58A), 1.0), (0.6, hex(0xF7BE3E), 1.0), (1.0, hex(0xDE9526), 1.0)])
    }

    /// Of a hare: the one stands, the other one is bent.
    fn long_ears(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        // They are flat, and look ahead.
        let (wide, ahead) = (r.side.x.hypot(0.42 * r.side.z), r.front.z);
        for side in far_first(r) {
            let (root, z) = r.put(side * 0.34, 1.02, 0.0);
            if (z > OVER) != before {
                continue;
            }
            // From its root to its tip, and how wide it is there.
            let all: [(f32, f32, f32); 7] = if side < 0.0 { [(0.0, 0.0, 3.6), (1.0, 7.0, 5.2), (1.8, 15.4, 6.6), (2.4, 23.0, 6.4), (2.8, 28.6, 4.9), (3.0, 32.2, 2.9), (3.1, 34.2, 0.5)] } else { [(0.0, 0.0, 3.6), (1.4, 7.6, 5.2), (3.0, 15.6, 6.5), (6.6, 22.0, 6.2), (12.6, 24.2, 5.2), (17.8, 21.4, 3.2), (20.0, 19.0, 0.5)] };
            let sway = |k: usize, p: V2| root + (p - root).turned(d.pose.curl * 0.16 * k as f32 / 6.0);
            let points: Vec<V2> = all.iter().enumerate().map(|(k, (x, y, _))| sway(k, beside(r, root, side * x, *y, 0.0))).collect();
            let limb = Limb::new(&points, &all.map(|p| p.2 * wide));
            self.tube(&limb, (0.0, 1.0), &|_| 0.0, ramp, d)?;
            if ahead > 0.20 {
                let shift = r.front.flat() * 1.6;
                let line: Vec<V2> = limb.edge_by(0.09, 0.93, |_, w| w * 0.54 * ahead.min(1.0)).into_iter().map(|p| p + shift).collect();
                let shape = self.corners(&line, true)?;
                unsafe { self.dc.DrawGeometry(&shape, self.ink(second.at(0.10), 0.55), 1.0, &self.round) };
                self.lay(&shape, bounds(&line), second, d)?;
            }
        }
        Ok(())
    }

    /// Of a cat: pointed, with soft hair inside.
    fn pointed_ears(&mut self, d: &Dress, r: &Round, [ramp, second]: &[Ramp; 2], before: bool) -> Result<()> {
        for side in far_first(r) {
            let (root, z) = r.put(side * 0.62, 0.86, 0.0);
            if (z > OVER) != before {
                continue;
            }
            // Its own axes: across it, along it and ahead.
            let at = |x: f32, y: f32, z: f32| { let (x, y) = (x * 0.89 + y * 0.45, y * 0.89 - x * 0.45); beside(r, root, side * x, y, z) };
            let rings = [(0.0f32, 9.4f32, 3.4f32), (6.0, 7.6, 2.6), (12.0, 4.4, 1.5), (17.0, 1.2, 0.3)];
            let all: Vec<V2> = rings.iter().flat_map(|(y, wide, deep)| (0..16).map(move |i| { let (s, c) = (i as f32 / 16.0 * TAU).sin_cos(); (c * wide, *y, s * deep) })).map(|(x, y, z)| at(x, y, z)).collect();
            let line = hull(&all, 1.0);
            self.cloth(&line, ramp, d)?;
            if r.front.z > 0.30 {
                let inner: Vec<V2> = [(-5.4, 3.0), (5.4, 3.0), (4.6, 6.6), (2.6, 10.6), (0.0, 14.0), (-2.6, 10.6), (-4.6, 6.6)].iter().map(|(x, y)| at(*x, *y, 3.0 * (1.0 - y / 18.0))).collect();
                self.sewn(&hull(&inner, 0.6), bounds(&line), second, d)?;
                let hairs: Vec<Vec<V2>> = [-3.4f32, -1.7, 0.0, 1.7, 3.4].iter().map(|x| vec![at(*x, 2.4, 3.2), at(x * 0.72, 7.6 - x.abs() * 0.5, 2.4)]).collect();
                self.threads(&hairs, second.at(1.0), 0.75, 0.8)?;
            }
        }
        Ok(())
    }

    /// Of felt, thick and round.
    fn antlers(&mut self, d: &Dress, r: &Round, ramp: &Ramp, before: bool) -> Result<()> {
        for side in far_first(r) {
            let (root, z) = r.put(side * 0.34, 1.14, 0.0);
            if (z > OVER) != before {
                continue;
            }
            let line = |points: &[(f32, f32, f32)]| points.iter().map(|(x, y, z)| beside(r, root, side * x, *y, *z)).collect::<Vec<_>>();
            // The one branch goes ahead, the other one back.
            let parts = [
                (line(&[(4.4, 7.2, -2.0), (0.6, 11.6, 4.0), (-0.6, 16.6, 8.0)]), 4.0f32),
                (line(&[(10.6, 12.8, -5.0), (17.0, 14.2, -9.0), (21.4, 18.2, -12.0)]), 4.0),
                (line(&[(0.0, 0.0, 0.0), (4.4, 7.2, -2.0), (10.6, 12.8, -5.0), (13.8, 20.2, -6.0), (12.8, 28.0, -2.0)]), 5.2),
            ];
            for (line, wide) in &parts {
                self.threads(std::slice::from_ref(line), ramp.at(0.0).times(0.8), 0.75, wide + 1.0)?;
            }
            for (line, wide) in &parts {
                self.cord(line, *wide, ramp, d, true)?;
            }
        }
        Ok(())
    }
}
