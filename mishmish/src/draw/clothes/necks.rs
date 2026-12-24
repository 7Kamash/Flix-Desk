//! What it has around its neck: ties, scarves, and what hangs there.
use super::prints::{Fabric, Mark};
use super::tops::SIDES;
use super::{stitches, Dress, Painter, METAL, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{ring, Torso, HEM};
use crate::clothes::{ScarfKind, TieKind};
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, point};
use crate::geom::{bounds, mix, smooth, v, v3, V2, V3};
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows_numerics::Matrix3x2;

const DARK: Rgb = hex(0x1A1418);
const LEAF: Rgb = hex(0x6F9A4E);

/// Something that hangs around its neck, down on its breast: so far in front,
/// and `round` is 1 for what is pulled straight by something heavy.
struct Hanging<'a> {
    t: &'a Torso,
    low: f32,
    round: f32,
    wide: f32,
}

impl Hanging<'_> {
    /// `u` goes from -1 at one side of its neck to 1 at the other.
    fn place(&self, u: f32) -> (f32, f32) {
        (mix(0.02, self.low, 1.0 - u.abs().powf(self.round)), u * self.wide)
    }

    fn at(&self, u: f32) -> (V2, f32) {
        let (down, way) = self.place(u);
        self.t.seen(down, way)
    }

    /// What is seen of it.
    fn line(&self) -> Vec<V2> {
        (0..=48).map(|i| self.at(i as f32 / 24.0 - 1.0)).filter(|p| p.1 > 0.0).map(|p| p.0).collect()
    }

    /// Places from its middle to one end, each so far from the one before as
    /// `every` says for there. They are the same ones wherever it is turned.
    fn strung(&self, every: impl Fn(f32) -> f32) -> Vec<f32> {
        let solid = |u: f32| -> V3 {
            let ((down, way), t) = (self.place(u), self.t);
            let (front, wide) = (t.at(down, 0.0), t.at(down, 1.0).x - t.at(down, 0.0).x);
            v3(wide * way.sin(), front.y, wide * way.cos())
        };
        let (mut out, mut gone, mut last) = (vec![0.0], 0.0, solid(0.0));
        const STEPS: usize = 72;
        for i in 1..=STEPS {
            let u = i as f32 / STEPS as f32;
            let (p, far) = (solid(u), every(u));
            let step = (p - last).len();
            (gone, last) = (gone + step, p);
            if gone >= far {
                gone -= far;
                out.push(u - gone / step.max(1e-3) / STEPS as f32);
            }
        }
        out
    }
}

/// Lines from one edge of something long to the other and back, as a net has
/// them, each `every` units further.
fn net(limb: &Limb, wide: f32, (from, to): (f32, f32), every: f32, off: f32) -> Vec<Vec<V2>> {
    let count = (limb.long() * (to - from) / every) as i32;
    let at = |k: f32, across: f32| { let (p, way) = limb.at(mix(from, to, (k / count.max(1) as f32).clamp(0.0, 1.0))); p + way.side() * (across * wide) };
    (-1..=count).flat_map(|k| SIDES.map(|side| (0..=4).map(|i| { let s = i as f32 / 4.0; at(k as f32 + off + s * 1.6, side * (1.0 - s * 2.0)) }).collect())).collect()
}

impl Painter {
    /// A long one, down the front.
    pub(super) fn tie(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.tie;
        let kind = d.doll.look.clothes.tie.kind;
        let t = Torso::new(trunk, d.pose.turn, 3.0, HEM, 1.0);
        if t.seen(0.5, 0.0).1 < 0.06 {
            return Ok(());
        }
        let (thin, wide) = if kind == TieKind::Slim { (0.060, 0.105) } else { (0.085, 0.185) };
        let half = |down: f32| mix(thin, wide, smooth(0.28, 0.80, down));
        let edge = |side: f32| (0..=8).map(move |i| mix(0.27, 0.80, i as f32 / 8.0)).map(move |down| (down, side * half(down)));
        let corners: Vec<(f32, f32)> = edge(1.0).chain([(if kind == TieKind::Slim { 0.88 } else { 0.93 }, 0.0)]).chain(edge(-1.0).collect::<Vec<_>>().into_iter().rev()).collect();
        let Some(line) = t.patch(&corners) else { return Ok(()) };
        self.threads(&[line.iter().map(|p| *p + v(-0.6, 0.9)).collect()], DARK, 0.16, 2.2)?;
        let shape = self.cloth(&line, &ramp, d)?;
        let across = |down: f32, bend: f32| t.patch(&[(down + bend, -0.26), (down, 0.0), (down - bend, 0.26)]);
        self.within(&shape, bounds(&line), |me| match kind {
            TieKind::Dotted => {
                let on = Fabric::torso(&t, (0.0, 1.0));
                for (row, i) in (0..11).flat_map(|row| (-2..=2).map(move |i| (row, i))) {
                    if let Some(way) = on.spot(0.315 + row as f32 * 0.058, (i as f32 + (row % 2) as f32 * 0.5) * 0.118, 0.82) {
                        me.mark(Mark::Dot, None, second.at(0.5), &way, d);
                    }
                }
                Ok(())
            }
            // Smooth, but for a line across its end.
            TieKind::Slim => me.threads(&across(0.75, 0.0).into_iter().chain(across(0.775, 0.0)).collect::<Vec<_>>(), second.at(0.5), 1.0, 0.7),
            _ => {
                let stripes: Vec<Vec<V2>> = (0..6).filter_map(|i| across(0.30 + i as f32 * 0.125, 0.05)).collect();
                me.threads(&stripes, second.at(0.5), 1.0, 1.7)?;
                me.threads(&stripes.iter().map(|s| s.iter().map(|p| *p + v(0.0, 2.0)).collect()).collect::<Vec<_>>(), second.at(0.5), 0.7, 0.5)
            }
        })?;
        let wide = if kind == TieKind::Slim { 0.74 } else { 1.0 };
        if let Some(knot) = t.patch(&[(0.17, -0.13 * wide), (0.17, 0.0), (0.17, 0.13 * wide), (0.285, 0.10 * wide), (0.30, 0.0), (0.285, -0.10 * wide)]) {
            self.cloth(&knot, &ramp, d)?;
        }
        if kind == TieKind::Slim {
            // A clip holds it.
            if let Some(clip) = t.patch(&[(0.515, -0.125), (0.515, 0.10), (0.555, 0.10), (0.555, -0.125)]) {
                self.cloth(&clip, &second, d)?;
                self.threads(&[vec![clip[0].to(clip[3], 0.35), clip[1].to(clip[2], 0.35)]], WHITE, 0.55, 0.5)?;
            }
        }
        Ok(())
    }

    /// Around the neck; what is in front of the chin comes later.
    pub(super) fn scarf(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        match d.doll.look.clothes.scarf.kind {
            ScarfKind::Bow => {
                let line = around(d, (-1.75, 1.75), 21.0, 0.0);
                self.cast(&around(d, (-1.1, 1.1), 21.0, 0.0), 1.6, 0.5, d.deep, trunk)?;
                self.cord(&line, 3.2, &d.doll.dye.worn.scarf[0], d, true)
            }
            ScarfKind::Snood => self.snood(d, trunk),
            ScarfKind::Bandana => self.bandana(d, trunk),
            ScarfKind::Keffiyeh => self.keffiyeh(d, trunk),
            ScarfKind::Lei => self.lei(d, trunk),
            _ => self.long_scarf(d, trunk),
        }
    }

    fn long_scarf(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.scarf;
        const WIDE: f32 = 10.6;
        const FROM: f32 = 22.0;
        let at = ring(d.pose, FROM, 0.0);
        self.cast(&around(d, (-1.0, 1.0), FROM, 0.0), 5.0, 1.0, d.deep, trunk)?;
        let knot = 0.44 + d.pose.turn;
        let ahead = knot.cos();
        let root = at(knot.sin().asin());
        // What hangs down stays behind when it moves, and flies when it falls.
        let swing = swing(d);
        if ahead > 0.0 {
            // The shorter end is below the longer one.
            for (long, aside) in [(18.0f32, 0.46f32), (25.0, 0.04)] {
                let way = (v(aside + 0.10 * knot.sin(), 1.0) + d.pose.wind * 0.15).unit().turned(swing);
                let by = mix(0.55, 1.0, ahead);
                self.end_of_scarf(d, &falling(root, way, swing * 0.22, long, [3.0 * by, 4.2 * by, 4.6 * by, 4.7 * by]), &ramp, &second, trunk)?;
            }
        }
        self.threads(&[around(d, (-1.8, 1.8), FROM, 0.0)], ramp.at(0.0), 0.7, WIDE + 0.9)?;
        self.cord(&around(d, (-1.8, 1.8), FROM, 0.0), WIDE, &ramp, d, true)?;
        // Its stripes go around with it.
        const EVERY: f32 = 0.98;
        for k in -2..=2 {
            let from = k as f32 * EVERY + (d.pose.turn + 0.62).rem_euclid(EVERY);
            for (a, b) in [(0.0, 0.11), (0.19, 0.30)] {
                let (from, to) = ((from + a).clamp(-1.7, 1.7), (from + b).clamp(-1.7, 1.7));
                if to - from > 0.02 {
                    self.cord(&around(d, (from, to), FROM, 0.0), WIDE, &second, d, false)?;
                }
            }
        }
        let whole = Limb::new(&around(d, (-1.8, 1.8), FROM, 0.0), &[WIDE * 0.5; 17]);
        self.threads(&stitches(&whole, WIDE * 0.5, (0.03, 0.97), 2.5), ramp.at(0.0).times(0.8), 0.26, 0.6)?;
        if ahead > 0.0 {
            self.knot(d, root + v(0.2, 0.4), v(6.0 * mix(0.6, 1.0, ahead), 6.2), &ramp)?;
        }
        Ok(())
    }

    /// Cloth that is pulled together, with a fold or two.
    fn knot(&mut self, d: &Dress, p: V2, half: V2, ramp: &Ramp) -> Result<()> {
        self.glow(p + v(-0.3, 0.8), half + v(1.3, 1.1), &[(0.0, ramp.at(0.0), 0.7), (0.80, ramp.at(0.0), 0.6), (1.0, ramp.at(0.0), 0.0)])?;
        self.glow_from(p, half, d.light.flat() * 0.42, &[(0.0, ramp.at(0.76), 1.0), (0.45, ramp.at(0.56), 1.0), (1.0, ramp.at(0.16), 1.0)])?;
        let folds: Vec<Vec<V2>> = [-0.5f32, 0.0, 0.5].iter().map(|x| vec![p + v(x * 0.9, -0.74).times(half), p + v(x * 1.3, 0.0).times(half), p + v(x * 0.9, 0.74).times(half)]).collect();
        self.threads(&folds, ramp.at(0.0), 0.34, 0.6)
    }

    fn end_of_scarf(&mut self, d: &Dress, end: &Limb, ramp: &Ramp, second: &Ramp, trunk: &Ball) -> Result<()> {
        let line = end.edge(0.0, 1.0);
        self.cast(&[end.at(0.2).0, end.at(0.6).0, end.at(1.0).0], 1.4, 1.5, d.deep, trunk)?;
        // Loose threads at its end.
        let ((p, way), wide) = (end.at(1.0), end.width(1.0));
        let loose = |off: f32| (0..5).map(|i| { let at = p + way.side() * (((i as f32 + off) / 2.5 - 1.0) * wide * 0.92) - way * 0.5; vec![at, at + way * 3.6 + v(0.25 * (i as f32 - 2.0), 0.0)] }).collect::<Vec<_>>();
        self.threads(&loose(0.0), ramp.at(0.05), 1.0, 1.5)?;
        self.threads(&loose(0.45), second.at(0.45), 1.0, 1.0)?;
        let shape = self.cloth(&line, ramp, d)?;
        if d.doll.look.clothes.scarf.kind == ScarfKind::Keffiyeh {
            return self.within(&shape, bounds(&line), |me| {
                me.threads(&net(end, wide * 1.05, (0.0, 0.84), 2.6, 0.0), second.at(0.5), 0.85, 0.6)?;
                me.threads(&[0.89f32, 0.95].map(|t| { let (p, way) = end.at(t); vec![p - way.side() * wide, p + way.side() * wide] }), second.at(0.5), 0.9, 0.7)
            });
        }
        for (from, to) in [(0.60, 0.68), (0.76, 0.84)] {
            let stripe = self.corners(&end.edge(from, to), true)?;
            self.lay(&stripe, bounds(&line), second, d)?;
        }
        self.threads(&stitches(end, wide, (0.10, 0.98), 2.5), ramp.at(0.0).times(0.8), 0.26, 0.6)
    }

    /// Thick and knitted, twice around the neck and without an end.
    fn snood(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.scarf;
        const THICK: f32 = 11.0;
        self.cast(&around(d, (-1.1, 1.1), 24.0, 3.4), 5.4, 1.2, d.deep, trunk)?;
        for (n, (wide, low)) in [(24.0f32, 3.4f32), (22.4, -2.8)].into_iter().enumerate() {
            let line = around(d, (-1.8, 1.8), wide, low);
            self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.75, THICK + 0.9)?;
            self.cord(&line, THICK, &ramp, d, true)?;
            if n == 0 {
                // Two stripes go around with it.
                for (off, thick) in [(0.2, 1.9), (3.0, 1.3)] {
                    self.cord(&around(d, (-1.7, 1.7), wide, low + off), thick, &second, d, true)?;
                }
            }
            let whole = Limb::new(&line, &[THICK * 0.5; 17]);
            self.threads(&stitches(&whole, THICK * 0.5, (0.02, 0.98), 3.3), ramp.at(0.0).times(0.8), 0.34, 0.75)?;
            // The shadow of the upper one on the lower one.
            if n == 0 {
                self.threads(&[around(d, (-1.7, 1.7), 23.2, 0.2)], ramp.at(0.0).times(0.7), 0.35, 4.0)?;
            }
        }
        Ok(())
    }

    /// A square cloth, folded to a triangle that hangs in front: its edges from
    /// one side of the neck to the other.
    fn triangle(&self, t: &Torso, low: f32, wide: f32) -> Option<Vec<V2>> {
        let side = |s: f32| (0..=12).map(move |i| { let k = i as f32 / 12.0; (mix(0.04, low, k.powf(1.12)), s * wide * (1.0 - k)) });
        t.patch(&side(-1.0).chain(side(1.0).collect::<Vec<_>>().into_iter().rev()).collect::<Vec<_>>())
    }

    fn bandana(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.scarf;
        let t = Torso::new(trunk, d.pose.turn, 4.6, HEM, 1.0);
        let on = Fabric::torso(&t, (0.0, 1.0));
        const LOW: f32 = 0.74;
        if let Some(line) = self.triangle(&t, LOW, 1.30) {
            self.cast(&line, 1.6, 0.8, d.deep, trunk)?;
            let shape = self.cloth(&line, &ramp, d)?;
            let marks = [Mark::Leaf, Mark::Dot].map(|m| self.mark_line(m));
            self.within(&shape, bounds(&line), |me| {
                // A line along its edge, and dots within that.
                for (less, wide) in [(0.055, 1.0), (0.095, 0.5)] {
                    me.threads(&me.triangle(&t, LOW - less * 1.5, 1.30 - less * 2.6).into_iter().collect::<Vec<_>>(), second.at(0.5), 0.95, wide)?;
                }
                let inside = |down: f32, way: f32| way.abs() < 1.02 * (1.0 - ((down - 0.02) / (LOW - 0.17)).max(0.0));
                for (row, i) in (0..6).flat_map(|row| (-4..=4).map(move |i| (row, i))) {
                    let (down, way) = (0.24 + row as f32 * 0.072, (i as f32 + (row % 2) as f32 * 0.5) * 0.19);
                    if let (true, Some(at)) = (inside(down, way), on.spot(down, way, 0.75)) {
                        me.mark(Mark::Dot, None, second.at(0.5), &at, d);
                    }
                }
                // Leaves around its lowest corner.
                for (down, way, turn) in [(0.555f32, 0.0f32, 0.0f32)] {
                    if let (Some(at), Ok(line)) = (on.spot(down, way, 1.5), &marks[0]) {
                        me.mark(Mark::Leaf, line.as_ref(), second.at(0.5), &placed(v(0.0, 0.0), turn, v(1.0, 1.0), &at), d);
                    }
                }
                // Folds from both sides of the neck.
                let dark = ramp.at(0.0).times(0.7);
                for (side, (from, to)) in SIDES.into_iter().flat_map(|s| [((0.10, 0.95), (0.42, 0.34)), ((0.10, 0.62), (0.34, 0.16))].map(|l: ((f32, f32), (f32, f32))| (s, l))) {
                    let (a, b) = (t.seen(from.0, side * from.1), t.seen(to.0, side * to.1));
                    if a.1.min(b.1) > 0.1 {
                        me.soft((a.0, b.0), v((b.0 - a.0).len() * 0.6, 1.7), dark, 0.34, d)?;
                    }
                }
                Ok(())
            })?;
        }
        // It is rolled around the neck, and tied behind.
        self.tails(d, &ramp, None, trunk)?;
        let line = around(d, (-1.8, 1.8), 21.6, 0.4);
        self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.75, 7.1)?;
        self.cord(&line, 6.2, &ramp, d, true)?;
        let twist: Vec<Vec<V2>> = net(&Limb::new(&line, &[3.1; 17]), 3.0, (0.02, 0.98), 5.2, 0.0).into_iter().step_by(2).collect();
        self.threads(&twist, ramp.at(0.0), 0.35, 0.8)?;
        let behind = d.pose.turn + PI;
        if behind.cos() > 0.0 {
            self.knot(d, ring(d.pose, 21.6, 0.4)(behind.sin().asin()) + v(0.0, 0.6), v(mix(2.6, 4.3, behind.cos()), 4.4), &ramp)?;
        }
        Ok(())
    }

    /// The two ends of a cloth that is tied behind its neck. Those of the
    /// second kind have fringes.
    fn tails(&mut self, d: &Dress, ramp: &Ramp, fringes: Option<&Ramp>, trunk: &Ball) -> Result<()> {
        let behind = d.pose.turn + PI;
        let ahead = behind.cos();
        if ahead < 0.0 {
            return Ok(());
        }
        let (root, swing) = (ring(d.pose, 21.6, 0.4)(behind.sin().asin()), swing(d));
        for side in SIDES {
            let way = (v(side * mix(0.20, 0.52, ahead) + 0.3 * behind.sin(), 1.0) + d.pose.wind * 0.15).unit().turned(swing);
            let by = mix(0.6, 1.0, ahead);
            match fringes {
                Some(second) => self.end_of_scarf(d, &falling(root, way, swing * 0.2, 19.0, [3.0 * by, 5.0 * by, 6.0 * by, 6.6 * by]), ramp, second, trunk)?,
                None => {
                    let (across, end) = (way.side() * (3.6 * by), way * 12.5);
                    let line = [root + across * 0.4, root + way * 6.0 + across * 1.1, root + end + across * 0.3, root + end * 0.9 - across * 0.8, root - across * 0.4];
                    self.cast(&line[1..4], 1.4, 0.8, d.deep, trunk)?;
                    self.cloth(&line, ramp, d)?;
                }
            }
        }
        Ok(())
    }

    /// Large and draped, with a net of thin lines and fringes.
    fn keffiyeh(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.scarf;
        let t = Torso::new(trunk, d.pose.turn, 5.0, HEM, 1.5);
        const LOW: f32 = 0.93;
        const WIDE: f32 = 1.42;
        if let Some(line) = self.triangle(&t, LOW, WIDE) {
            // Fringes all along both edges.
            let fringe = |off: f32| -> Vec<Vec<V2>> {
                (0..26).flat_map(|i| SIDES.map(|side| { let k = (i as f32 + off) / 26.0; (side, k, mix(0.04, LOW, k.powf(1.12)), side * WIDE * (1.0 - k)) })).filter(|p| p.1 > 0.10 && t.seen(p.2, p.3).1 > 0.0).map(|(side, k, down, way)| {
                    let p = t.seen(down, way).0;
                    vec![p, p + v(side * 1.5 * (1.0 - k), 3.6) + d.pose.wind * 0.2]
                }).collect()
            };
            self.cast(&line, 2.4, 0.9, d.deep, trunk)?;
            self.threads(&fringe(0.0), ramp.at(0.0), 1.0, 1.5)?;
            self.threads(&fringe(0.0), ramp.at(0.6), 1.0, 0.9)?;
            self.threads(&fringe(0.5), second.at(0.5), 0.8, 0.6)?;
            let shape = self.cloth(&line, &ramp, d)?;
            self.within(&shape, bounds(&line), |me| {
                let ink = second.at(0.5);
                let lines: Vec<Vec<V2>> = (-13..=13).flat_map(|i| SIDES.map(|side| (0..=10).map(|k| { let s = k as f32 / 10.0; t.seen(s, i as f32 * 0.175 + side * s * 1.35) }).filter(|p| p.1 > 0.02).map(|p| p.0).collect::<Vec<V2>>())).collect();
                me.threads(&lines, ink, 0.80, 0.55)?;
                // Along its edge it is white, with two dark lines.
                for (less, color, alpha, wide) in [(0.030, ramp.at(0.62), 1.0, 5.4), (0.062, ink, 0.95, 1.1), (0.020, ink, 0.90, 0.6)] {
                    me.threads(&me.triangle(&t, LOW - less * 1.5, WIDE - less * 2.4).into_iter().collect::<Vec<_>>(), color, alpha, wide)?;
                }
                let dark = ramp.at(0.0).times(0.75);
                for (side, (from, to)) in SIDES.into_iter().flat_map(|s| [((0.12, 1.10), (0.55, 0.40)), ((0.12, 0.70), (0.56, 0.14)), ((0.12, 0.36), (0.40, 0.05))].map(|l: ((f32, f32), (f32, f32))| (s, l))) {
                    let (a, b) = (t.seen(from.0, side * from.1), t.seen(to.0, side * to.1));
                    if a.1.min(b.1) > 0.1 {
                        me.soft((a.0, b.0), v((b.0 - a.0).len() * 0.6, 2.2), dark, 0.40, d)?;
                    }
                }
                Ok(())
            })?;
        }
        self.tails(d, &ramp, Some(&second), trunk)?;
        // Loosely around the neck, one turn over the other.
        for (n, (wide, low, thick)) in [(23.4f32, 2.2f32, 8.6f32), (21.8, -2.4, 8.2)].into_iter().enumerate() {
            let line = around(d, (-1.8, 1.8), wide, low);
            self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.75, thick + 0.9)?;
            self.cord(&line, thick, &ramp, d, true)?;
            let whole = Limb::new(&line, &[thick * 0.5; 17]);
            // The net goes around with it.
            self.threads(&net(&whole, thick * 0.46, (0.0, 1.0), 3.4, (d.pose.turn * wide / 3.4).rem_euclid(1.0)), second.at(0.5), 0.80, 0.55)?;
            if n == 0 {
                self.threads(&[around(d, (-1.7, 1.7), 22.8, 0.0)], ramp.at(0.0).times(0.7), 0.40, 2.6)?;
            }
        }
        Ok(())
    }

    /// Flowers all around, in both colors.
    fn lei(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.scarf;
        self.cast(&around(d, (-1.1, 1.1), 23.0, 5.0), 4.0, 1.0, d.deep, trunk)?;
        const COUNT: usize = 22;
        let at = ring(d.pose, 22.6, 1.6);
        // From behind to the front. It hangs lower on its breast.
        let mut all: Vec<(usize, f32, V2)> = (0..COUNT).map(|i| {
            let own = i as f32 / COUNT as f32 * TAU;
            let a = own + d.pose.turn;
            (i, a.cos(), at(a) + v(0.0, 4.4 * own.cos().max(0.0).powi(2)))
        }).filter(|f| f.1 > -0.15).collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        let leaf = Ramp::of(LEAF);
        for (i, near, p) in &all {
            // Leaves look out below and above.
            let turn = d.pose.turn + *i as f32 / COUNT as f32 * TAU;
            for up in [-1.0f32, 1.0] {
                let way = v(turn.sin() * 0.7 + 0.35 * up, up * mix(0.5, 1.0, near.max(0.0))).unit();
                let (tip, side) = (*p + way * 6.6, way.side() * 1.5);
                self.cloth(&[*p, *p + way * 4.0 + side, tip, *p + way * 4.0 - side], &leaf, d)?;
            }
        }
        for (i, near, p) in &all {
            let (petals, heart) = if i % 2 == 0 { (&ramp, second.at(0.55)) } else { (&second, ramp.at(0.5)) };
            self.blossom(*p, 4.9, v(mix(0.62, 1.0, near.max(0.0)), 1.0), *i as f32 * 1.9, petals, heart)?;
        }
        Ok(())
    }

    /// A flower with five petals, `r` large, `by` being how it is seen.
    pub(super) fn blossom(&mut self, at: V2, r: f32, by: V2, turn: f32, ramp: &Ramp, heart: Rgb) -> Result<()> {
        let petals: Vec<V2> = (0..5).map(|i| { let (s, c) = (turn + i as f32 / 5.0 * TAU).sin_cos(); v(s, -c) }).collect();
        for way in &petals {
            self.oval(at + way.times(by) * (r * 0.55), by * (r * 0.52), ramp.at(0.0));
        }
        for way in &petals {
            self.glow_from(at + way.times(by) * (r * 0.55), by * (r * 0.45), *way * -0.7, &[(0.0, ramp.at(0.26), 1.0), (0.45, ramp.at(0.54), 1.0), (1.0, ramp.at(0.84), 1.0)])?;
        }
        self.oval(at, by * (r * 0.27), heart.times(0.62));
        self.oval(at + v(0.12, -0.18), by * (r * 0.21), heart);
        Ok(())
    }

    /// The bow of a scarf, or the small stiff one of a shirt.
    pub(super) fn bows(&mut self, d: &Dress) -> Result<()> {
        let c = &d.doll.look.clothes;
        let (s, front) = d.pose.turn.sin_cos();
        if front < 0.05 {
            return Ok(());
        }
        let at = ring(d.pose, 21.0, 0.0)(0.0) + v(17.0 * s, 0.8 - 3.0 * (1.0 - front));
        let worn = d.doll.dye.worn;
        if c.tie.kind == TieKind::BowTie {
            self.bow(d, at + v(0.0, -0.4), v(front.max(0.2), 1.0) * 0.72, &worn.tie, false)?;
        }
        if c.scarf.kind == ScarfKind::Bow {
            self.bow(d, at, v(front.max(0.2), 1.0), &worn.scarf, true)?;
        }
        Ok(())
    }

    pub(super) fn bow(&mut self, d: &Dress, at: V2, by: V2, [ramp, second]: &[Ramp; 2], soft: bool) -> Result<()> {
        unsafe { self.dc.SetTransform(&placed(at, 0.0, by, d.view)) };
        self.glow(v(0.0, 1.8), v(14.5, 8.5), &[(0.0, d.deep, 0.30), (0.6, d.deep, 0.20), (1.0, d.deep, 0.0)])?;
        if soft {
            // Its two ends, cut as a swallow's tail.
            let falls = (v(0.0, 1.0) + d.pose.wind * 0.15).unit().turned(swing(d));
            for side in [-1.0f32, 1.0] {
                let way = falls.turned(-0.42 * side);
                let (across, end) = (way.side() * 2.5, way * 12.5);
                self.cloth(&[across * 0.4, end + across, end - way * 2.4, end - across, across * -0.4], ramp, d)?;
            }
        }
        for side in [-1.0f32, 1.0] {
            let half = if soft { [v(0.6, -1.4), v(4.6, -5.4), v(9.6, -6.6), v(12.2, -3.4), v(12.0, 1.6), v(9.4, 4.9), v(4.8, 3.9), v(0.6, 1.5)] } else { [v(0.6, -1.8), v(4.6, -4.6), v(9.6, -6.0), v(12.4, -5.0), v(12.4, 5.0), v(9.6, 6.0), v(4.6, 4.6), v(0.6, 1.8)] }.map(|p| v(p.x * side, p.y));
            let shape = self.through(&half, true)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, bounds(&half), ramp, d)?;
            if soft {
                for (p, r) in [(v(5.4, -2.9), 0.85), (v(8.9, -4.3), 0.95), (v(9.7, -0.6), 0.95), (v(6.3, 1.0), 0.85), (v(8.6, 2.9), 0.80)] {
                    self.oval(v(p.x * side, p.y), v(r, r), second.at(0.55));
                }
            }
            // The cloth is gathered at the knot.
            self.threads(&[vec![v(1.6 * side, -0.9), v(4.4 * side, -2.0), v(6.4 * side, -2.2)], vec![v(1.6 * side, 0.6), v(4.0 * side, 0.9), v(5.6 * side, 0.6)]], ramp.at(0.0), 0.50, 0.7)?;
        }
        let knot = if soft { ramp } else { second };
        self.glow(v(0.0, 0.2), v(3.9, 4.2), &[(0.0, ramp.at(0.0), 0.8), (0.82, ramp.at(0.0), 0.7), (1.0, ramp.at(0.0), 0.0)])?;
        self.glow_from(v(0.0, 0.0), v(3.1, 3.5), d.light.flat() * 0.4, &[(0.0, knot.at(0.82), 1.0), (0.5, knot.at(0.58), 1.0), (1.0, knot.at(0.18), 1.0)])?;
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// What hangs on its breast, over all it wears.
    pub(super) fn necklace(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let c = &d.doll.look.clothes;
        let [ramp, second] = d.doll.dye.worn.tie;
        let t = Torso::new(trunk, d.pose.turn, if c.jacket.is_on() { 4.8 } else { 3.0 }, HEM, 1.0);
        match c.tie.kind {
            TieKind::Medal => {
                // A ribbon on each side, with a light line along it.
                let [out, inside, middle] = [(0.50, 1.24), (0.33, 0.94), (0.415, 1.09)].map(|(low, wide)| Hanging { t: &t, low, round: 1.2, wide });
                for side in SIDES {
                    let line: Vec<(f32, f32)> = (0..=10).map(|i| out.place(side * (1.0 - i as f32 / 10.0))).chain((0..=10).map(|i| inside.place(side * i as f32 / 10.0))).collect();
                    let Some(line) = t.patch(&line) else { continue };
                    self.threads(&[line.iter().map(|p| *p + v(-0.5, 0.8)).collect()], DARK, 0.14, 1.8)?;
                    self.cloth(&line, &second, d)?;
                    let light: Vec<V2> = (0..=10).map(|i| middle.at(side * i as f32 / 10.0)).filter(|p| p.1 > 0.0).map(|p| p.0).collect();
                    self.threads(&[light], second.at(1.0).to(WHITE, 0.5), 0.95, 1.1)?;
                }
                self.on_breast(d, &t, 0.46, |me, d| {
                    let (at, r) = (v(0.0, 8.6), 6.6);
                    me.shadow_of(at, r);
                    me.hoop(v(0.0, 1.0), v(1.7, 1.7), &ramp, 1.0);
                    me.oval(at, v(r + 0.5, r + 0.5), ramp.at(0.0));
                    me.glow_from(at, v(r, r), d.light.flat() * 0.45, &[(0.0, ramp.at(1.0), 1.0), (0.40, ramp.at(0.72), 1.0), (0.80, ramp.at(0.46), 1.0), (1.0, ramp.at(0.22), 1.0)])?;
                    me.hoop(at, v(r * 0.80, r * 0.80), &ramp, 0.45);
                    let star = me.mark_line(Mark::Star)?;
                    for (off, size, color) in [(v(-0.25, 0.35), 3.7, ramp.at(0.05)), (v(0.0, 0.0), 3.5, ramp.at(0.95))] {
                        me.mark(Mark::Star, star.as_ref(), color, &placed(at + off, 0.0, v(size, size), &Matrix3x2::identity()), d);
                    }
                    Ok(())
                })
            }
            TieKind::Chain => {
                let hanging = Hanging { t: &t, low: 0.58, round: 1.9, wide: 1.26 };
                let line = hanging.line();
                self.threads(&[line.iter().map(|p| *p + v(-0.5, 1.4)).collect()], DARK, 0.18, 3.4)?;
                let places = hanging.strung(|u| mix(3.1, 2.5, u));
                // One is seen from the front, and the next one from its side.
                for flat in [false, true] {
                    for (n, u) in places.iter().enumerate().rev().filter(|(n, _)| (n % 2 == 0) == flat) {
                        for side in if n == 0 { &SIDES[..1] } else { &SIDES[..] } {
                            let (p, seen) = hanging.at(u * side);
                            if seen < 0.02 {
                                continue;
                            }
                            let way = (hanging.at(u * side + 0.02).0 - hanging.at(u * side - 0.02).0).unit();
                            let by = mix(1.0, 0.82, *u);
                            unsafe { self.dc.SetTransform(&placed(p, way.y.atan2(way.x), v(seen.max(0.35), 1.0) * by, d.view)) };
                            if flat {
                                self.hoop(v(0.0, 0.0), v(2.7, 1.9), &ramp, 1.35);
                            } else {
                                for (wide, color) in [(2.1, second.at(0.0)), (1.4, second.at(0.45)), (0.5, second.at(0.95))] {
                                    self.threads(&[vec![v(-1.5, 0.0), v(1.5, 0.0)]], color, 1.0, wide)?;
                                }
                            }
                        }
                    }
                }
                unsafe { self.dc.SetTransform(d.view) };
                Ok(())
            }
            TieKind::Pearls => {
                let hanging = Hanging { t: &t, low: 0.50, round: 1.8, wide: 1.26 };
                let size = |u: f32| mix(2.7, 1.8, u);
                let places = hanging.strung(|u| size(u) * 2.0 + 0.5);
                self.threads(&[hanging.line().iter().map(|p| *p + v(-0.5, 1.6)).collect()], DARK, 0.16, 4.0)?;
                for (n, u) in places.iter().enumerate().rev() {
                    for side in if n == 0 { &SIDES[..1] } else { &SIDES[..] } {
                        let ((p, seen), (q, _)) = (hanging.at(u * side), hanging.at((u + 0.5 * (u - places[n.max(1) - 1]).max(0.02)) * side));
                        if seen > 0.0 {
                            self.pearl(q, 0.95, &second)?;
                            self.pearl(p, size(*u), &ramp)?;
                        }
                    }
                }
                // The largest one hangs in the middle.
                self.on_breast(d, &t, 0.50, |me, _| {
                    me.pearl(v(0.0, 3.4), 1.3, &second)?;
                    me.pearl(v(0.0, 7.4), 3.4, &ramp)
                })
            }
            TieKind::Locket => {
                let hanging = Hanging { t: &t, low: 0.46, round: 1.45, wide: 1.26 };
                let line = [hanging.line()];
                self.threads(&[line[0].iter().map(|p| *p + v(-0.4, 0.9)).collect()], DARK, 0.18, 1.6)?;
                self.threads(&line, second.at(0.0), 1.0, 1.7)?;
                self.threads(&line, second.at(0.60), 1.0, 1.0)?;
                for (n, u) in hanging.strung(|_| 1.9).iter().enumerate() {
                    for side in if n == 0 { &SIDES[..1] } else { &SIDES[..] } {
                        let (p, seen) = hanging.at(u * side);
                        if seen > 0.0 {
                            self.oval(p + v(0.1, -0.2), v(0.45, 0.45), second.at(1.0));
                        }
                    }
                }
                self.on_breast(d, &t, 0.46, |me, d| {
                    let (at, heart) = (v(0.0, 8.2), me.heart_line()?);
                    me.shadow_of(at, 6.4);
                    me.hoop(v(0.0, 1.0), v(1.5, 1.5), &second, 0.9);
                    let mut put = |size: f32, off: V2, ramp: &Ramp, line: bool| -> Result<()> {
                        let view = placed(at + off, 0.0, v(size, size), d.view);
                        let own = Dress { view: &view, ..*d };
                        unsafe { me.dc.SetTransform(&view) };
                        if line { unsafe { me.dc.DrawGeometry(&heart, me.ink(ramp.at(0.0), 0.8), 0.16, &me.round) } }
                        me.lay(&heart, (v(-1.1, -1.0), v(1.1, 1.0)), ramp, &own)
                    };
                    put(7.0, v(0.0, 0.0), &second, true)?;
                    put(5.5, v(0.0, -0.1), &ramp, true)?;
                    unsafe { me.dc.SetTransform(d.view) };
                    me.glow(at + v(2.4, -2.9), v(1.5, 1.1), &[(0.0, WHITE, 0.95), (0.5, WHITE, 0.55), (1.0, WHITE, 0.0)])?;
                    me.oval(at + v(-2.6, -2.4), v(0.6, 0.6), WHITE);
                    Ok(())
                })
            }
            TieKind::Bell => {
                // A band all around the neck, and the bell at the throat.
                let line = around(d, (-1.8, 1.8), 17.5, 2.4);
                self.cast(&around(d, (-1.1, 1.1), 17.5, 2.4), 3.0, 0.7, d.deep, trunk)?;
                self.threads(std::slice::from_ref(&line), second.at(0.0), 0.8, 6.5)?;
                self.cord(&line, 5.6, &second, d, true)?;
                for off in [-1.7, 1.7] {
                    self.threads(&[around(d, (-1.75, 1.75), 17.5, 2.4 + off)], second.at(1.0), 0.55, 0.45)?;
                }
                let (s, front) = d.pose.turn.sin_cos();
                if front < -0.05 {
                    return Ok(());
                }
                let (at, r) = (ring(d.pose, 17.5, 2.4)(d.pose.turn) + v(s * 1.5, 7.0), 6.0);
                self.glow(at + v(-0.8, 1.4), v(r + 1.6, r + 1.4), &[(0.0, DARK, 0.35), (0.7, DARK, 0.22), (1.0, DARK, 0.0)])?;
                self.hoop(at + v(0.0, -r - 0.5), v(1.6, 1.8), &ramp, 1.0);
                self.oval(at, v(r + 0.5, r + 0.5), ramp.at(0.0));
                self.glow_from(at, v(r, r), d.light.flat() * 0.5, &[(0.0, ramp.at(1.0), 1.0), (0.32, ramp.at(0.76), 1.0), (0.74, ramp.at(0.44), 1.0), (1.0, ramp.at(0.18), 1.0)])?;
                // Its slit, and a ring around its middle.
                let belt = |y: f32| (0..=8).map(|i| { let x = i as f32 / 4.0 - 1.0; at + v(x * r * 0.97, y + 1.7 * (1.0 - x * x)) }).collect::<Vec<_>>();
                self.threads(&[belt(-1.3), belt(0.3)], ramp.at(0.0), 0.75, 0.55)?;
                let x = s * 3.0;
                self.threads(&[vec![at + v(x, 2.9), at + v(x * 0.9, 5.0)]], DARK, 0.85, 1.1)?;
                self.oval(at + v(x, 2.8), v(1.1, 1.1), DARK.to(ramp.at(0.0), 0.2));
                self.glow(at + v(2.0, -2.8), v(1.7, 1.2), &[(0.0, WHITE, 0.9), (0.5, WHITE, 0.45), (1.0, WHITE, 0.0)])
            }
            TieKind::Badge => {
                let hanging = Hanging { t: &t, low: 0.42, round: 1.15, wide: 1.16 };
                let line = [hanging.line()];
                self.threads(&[line[0].iter().map(|p| *p + v(-0.5, 0.8)).collect()], DARK, 0.16, 2.6)?;
                self.threads(&line, second.at(0.0), 0.9, 3.1)?;
                self.threads(&line, second.at(0.48), 1.0, 2.3)?;
                self.threads(&line, second.at(1.0), 0.6, 0.5)?;
                self.on_breast(d, &t, 0.42, |me, d| {
                    let (left, top, right, bottom) = (-7.0f32, 4.0f32, 7.0f32, 21.0f32);
                    me.glow(v(-0.8, 13.8), v(9.6, 11.0), &[(0.0, DARK, 0.30), (0.72, DARK, 0.20), (1.0, DARK, 0.0)])?;
                    me.block((left, top, right, bottom), 1.7, ramp.at(0.55), Some((ramp.at(0.0).times(0.8), 0.45)));
                    let card = me.corners(&[v(left + 0.7, top + 0.3), v(right - 0.7, top + 0.3), v(right, top + 1.2), v(right, top + 4.6), v(left, top + 4.6), v(left, top + 1.2)], true)?;
                    me.lay(&card, (v(left, top), v(right, top + 4.6)), &second, d)?;
                    me.block((-2.2, top + 1.2, 2.2, top + 2.2), 0.5, second.at(0.0), None);
                    me.block((-1.3, -0.4, 1.3, 4.9), 0.8, METAL, Some((METAL.times(0.45), 0.35)));
                    // Itself, as on a photograph.
                    let (at, fur, eye) = (v(0.0, 12.9), &d.doll.dye.fur, DARK);
                    me.oval(at, v(3.9, 3.8), second.at(0.92).to(WHITE, 0.35));
                    me.oval(at + v(0.0, 0.3), v(3.2, 2.8), fur.at(0.10));
                    me.oval(at + v(0.0, 0.3), v(2.9, 2.5), fur.at(0.52));
                    me.oval(at + v(0.0, 0.8), v(2.1, 1.6), d.doll.dye.skin.at(0.60));
                    for side in SIDES {
                        me.oval(at + v(side * 0.95, 0.6), v(0.36, 0.42), eye);
                    }
                    me.threads(&[vec![at + v(-0.45, 1.35), at + v(0.0, 1.6), at + v(0.45, 1.35)]], eye, 0.9, 0.25)?;
                    me.threads(&[vec![v(-4.2, 18.0), v(4.2, 18.0)], vec![v(-2.8, 19.5), v(2.8, 19.5)]], ramp.at(0.0).times(0.55), 0.75, 0.6)
                })
            }
            _ => Ok(()),
        }
    }

    /// Something that hangs on the breast from so far down there, and swings a
    /// little. Down is down, and it is narrow when it is seen from the side.
    fn on_breast(&mut self, d: &Dress, t: &Torso, down: f32, draw: impl FnOnce(&mut Self, &Dress) -> Result<()>) -> Result<()> {
        let (p, seen) = t.seen(down, 0.0);
        if seen < 0.03 {
            return Ok(());
        }
        let view = placed(p + v(0.8 * d.pose.turn.sin(), 0.0), swing(d).clamp(-0.8, 0.8) * 0.7, v(seen.max(0.26), 1.0), d.view);
        unsafe { self.dc.SetTransform(&view) };
        draw(self, &Dress { view: &view, ..*d })?;
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// The soft shadow below something round.
    fn shadow_of(&mut self, at: V2, r: f32) {
        let _ = self.glow(at + v(-0.8, 1.2), v(r + 2.0, r + 1.8), &[(0.0, DARK, 0.34), (0.70, DARK, 0.24), (1.0, DARK, 0.0)]);
    }

    /// A ring of metal, `half` of it from its middle.
    pub(super) fn hoop(&self, at: V2, half: V2, ramp: &Ramp, wide: f32) {
        let ring = |off: V2| D2D1_ELLIPSE { point: point(at + off), radiusX: half.x, radiusY: half.y };
        unsafe {
            self.dc.DrawEllipse(&ring(v(0.0, 0.0)), self.ink(ramp.at(0.0), 1.0), wide + 0.7, None);
            self.dc.DrawEllipse(&ring(v(0.0, 0.0)), self.ink(ramp.at(0.48), 1.0), wide, None);
            self.dc.DrawEllipse(&ring(v(0.12, -0.22) * wide), self.ink(ramp.at(0.95), 1.0), wide * 0.34, None);
        }
    }

    /// A small shiny ball.
    pub(super) fn pearl(&mut self, at: V2, r: f32, ramp: &Ramp) -> Result<()> {
        self.oval(at, v(r + 0.32, r + 0.32), ramp.at(0.0).times(0.82));
        self.glow_from(at, v(r, r), v(0.30, -0.42), &[(0.0, ramp.at(1.0), 1.0), (0.42, ramp.at(0.68), 1.0), (0.80, ramp.at(0.38), 1.0), (1.0, ramp.at(0.12), 1.0)])?;
        self.oval(at + v(0.30, -0.40) * r, v(0.22, 0.18) * r, WHITE);
        Ok(())
    }
}

/// Around the neck, from one way to another: 0 is towards you.
fn around(d: &Dress, (from, to): (f32, f32), wide: f32, low: f32) -> Vec<V2> {
    let at = ring(d.pose, wide, low);
    (0..=16).map(|i| at(mix(from, to, i as f32 / 16.0))).collect()
}

/// How far what hangs down is turned: it stays behind when it moves.
fn swing(d: &Dress) -> f32 {
    (d.pose.curl * 0.5).clamp(-0.9, 0.9) - d.pose.lean
}

/// An end that hangs down from `root`, and is bent a little further at each
/// step.
fn falling(root: V2, way: V2, bend: f32, long: f32, wide: [f32; 4]) -> Limb {
    let mut points = [root; 4];
    for i in 1..4 {
        points[i] = points[i - 1] + way.turned(bend * (i - 1) as f32) * (long / 3.0);
    }
    Limb::new(&points, &wide)
}
