//! Trousers and skirts.
use super::prints::{Fabric, Mark};
use super::tops::SIDES;
use super::{Dress, Painter, METAL, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{self, Torso, WAIST};
use crate::clothes::TrousersKind;
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;

/// From -PI to PI.
fn wrapped(way: f32) -> f32 {
    (way + PI).rem_euclid(TAU) - PI
}

/// The upper part of trousers: around the trunk, and a little thicker.
struct Hips {
    ball: Ball,
    turn: f32,
}

impl Hips {
    fn new(trunk: &Ball, turn: f32) -> Hips {
        Hips { ball: Ball { half: trunk.half + v(2.0, 1.4), ..*trunk }, turn: wrapped(turn) }
    }

    /// `x` is from its left to its right side, as it is seen. Lower in front,
    /// as all that goes around it.
    fn row(&self, y: f32, x: f32) -> V2 {
        let p = self.ball.at(v((1.0 - y * y).max(0.0).sqrt(), y)) - self.ball.middle;
        self.ball.middle + v(p.x * x, p.y + 3.0 * (1.0 - x * x))
    }

    /// What is printed on it goes straight down, as the legs do.
    fn cloth(&self) -> Fabric<'_> {
        let at = move |down: f32, way: f32| {
            let (s, c) = (self.turn + way).sin_cos();
            (v(self.ball.middle.x + self.ball.half.x * s, self.row(mix(WAIST, 1.0, down), s).y), c)
        };
        Fabric::new(at, 18.0, self.ball.half.x * TAU, -self.turn)
    }
}

/// A leg of them, which turns with the body.
fn wound(leg: &Limb, fat: f32, to: f32, turn: f32) -> Fabric<'_> {
    let at = move |down: f32, way: f32| {
        let t = to * down;
        let ((p, along), (s, c)) = (leg.at(t), (turn + way).sin_cos());
        (p - along.side() * (s * (leg.width(t) + fat)), c)
    };
    Fabric::new(at, leg.long() * to, (leg.width(0.5) + fat) * TAU, -turn)
}

/// Something sewn on it, by the places of its corners: how far down, and how
/// far around from its `middle`. None if it is behind.
fn patch(on: &Fabric, turn: f32, middle: f32, corners: &[(f32, f32)]) -> Option<Vec<V2>> {
    let to = wrapped(turn + middle);
    let seen = corners.iter().any(|(_, off)| (to + off).abs() < FRAC_PI_2 - 0.03);
    seen.then(|| corners.iter().map(|(down, off)| on.at(*down, (to + off).clamp(-FRAC_PI_2, FRAC_PI_2) - turn).0).collect())
}

/// The same colors, with less of its shadows.
fn ramp_lighter(ramp: &Ramp) -> [Rgb; 5] {
    std::array::from_fn(|i| ramp.at(0.30 + 0.175 * i as f32))
}

/// The same line with its end at its beginning.
fn closed(line: &[V2]) -> Vec<V2> {
    line.iter().chain(line.first()).copied().collect()
}

impl Painter {
    /// The upper part of trousers, down to where the legs begin.
    pub(super) fn hips(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let c = &d.doll.look.clothes;
        let kind = c.trousers.kind;
        if wear::is_skirt(kind) {
            return self.skirt(d, trunk);
        }
        let [ramp, second] = d.doll.dye.worn.trousers;
        let h = Hips::new(trunk, d.pose.turn);
        let row = |y: f32, x: f32| h.row(y, x);
        let waist = |y: f32| (0..=16).map(|i| row(y, i as f32 / 8.0 - 1.0)).collect::<Vec<_>>();
        let edge = |i: usize, side: f32| { let (s, c) = mix(WAIST.asin(), PI * 0.5, i as f32 / 14.0).sin_cos(); h.ball.at(v(c * side, s)) };
        let line: Vec<V2> = waist(WAIST).into_iter().chain((1..=14).map(|i| edge(i, 1.0))).chain((1..14).rev().map(|i| edge(i, -1.0))).collect();
        let shape = self.corners(&line, true)?;
        // Dark lines only where the legs don't go on.
        let sides: Vec<Vec<V2>> = SIDES.iter().map(|side| (0..=7).map(|i| edge(i, *side)).collect()).collect();
        self.threads(&sides, ramp.at(0.0), 0.60, 1.0)?;
        let (low, high) = bounds(&line);
        let all = (low, high + v(0.0, 6.0));
        self.lay(&shape, all, &ramp, d)?;
        let dark = ramp.at(0.0).times(0.75);
        let (s, c_) = d.pose.turn.sin_cos();
        let on = h.cloth();
        self.within(&shape, (low, high), |me| {
            me.trouser_woven(&on, 3, d)?;
            // The seam between the legs.
            if c_.abs() > 0.2 {
                me.threads(&[vec![row(0.60, s), row(0.80, s), row(0.92, s), h.ball.at(v(s * 0.10, 0.99))]], dark, 0.40, 0.7)?;
            }
            match kind {
                TrousersKind::Ripped | TrousersKind::DenimShorts | TrousersKind::Overalls => me.trouser_pockets(&on, &h, all, d)?,
                TrousersKind::Cargo => for side in SIDES {
                    // A cut in front, and pockets with flaps behind and at the side.
                    me.cut(&on, side, d)?;
                    me.pouch(&on, h.turn, PI - side * 0.50, (0.34, 0.80), 0.30, all, d)?;
                    me.pouch(&on, h.turn, side * 1.52, (0.50, 1.0), 0.29, all, d)?;
                },
                TrousersKind::SportShorts => for side in SIDES {
                    me.stripe(&on, h.turn, side * FRAC_PI_2, 0.13, all, d)?;
                },
                _ => {}
            }
            if kind == TrousersKind::Ripped {
                me.torn(&on, (0.66, -0.42), v(3.6, 1.0), d)?;
            }
            Ok(())
        })?;
        if c.shirt.is_on() && !wear::tucked(&d.doll.look) {
            return Ok(());
        }
        // Its waist is seen.
        let belt = |me: &mut Self, ramp: &Ramp, high: f32| -> Result<()> {
            let points: Vec<V2> = waist(WAIST).into_iter().chain(waist(WAIST + high).into_iter().rev()).collect();
            me.sewn(&points, all, ramp, d)
        };
        // What holds a belt, or what gathers cloth.
        let ticks = |me: &mut Self, count: usize, high: f32, color: Rgb, alpha: f32, wide: f32| -> Result<()> {
            let lines: Vec<Vec<V2>> = (0..count).map(|i| h.turn + (i as f32 + 0.5) / count as f32 * TAU).filter(|a| a.cos() > 0.05).map(|a| [0.0, 0.5, 1.0].map(|k| row(WAIST + high * k, a.sin())).to_vec()).collect();
            me.threads(&lines, color, alpha, wide)
        };
        let middle = row(WAIST + 0.075, s);
        match kind {
            TrousersKind::Formal | TrousersKind::Jeans => {
                let color = if kind == TrousersKind::Formal { second } else { ramp };
                belt(self, &color, 0.15)?;
                if c_ > 0.15 {
                    let p = middle;
                    if kind == TrousersKind::Formal {
                        self.block((p.x - 2.6 * c_, p.y - 2.0, p.x + 2.6 * c_, p.y + 2.0), 0.7, hex(0xD9B45A), Some((hex(0x6B5120), 0.3)));
                        self.block((p.x - 1.4 * c_, p.y - 0.9, p.x + 1.4 * c_, p.y + 0.9), 0.3, color.at(0.3), None);
                    } else {
                        self.button(p, c_, 1.2, METAL)?;
                    }
                }
            }
            TrousersKind::Sport | TrousersKind::Shorts => {
                belt(self, &if kind == TrousersKind::Sport { ramp } else { second }, 0.13)?;
                self.string(middle, c_, second.at(0.55), ramp.at(0.0))?;
            }
            TrousersKind::Ripped | TrousersKind::DenimShorts | TrousersKind::Checked => {
                belt(self, &ramp, 0.15)?;
                if kind != TrousersKind::Checked {
                    self.threads(&[waist(WAIST + 0.13)], second.at(0.5), 0.75, 0.4)?;
                }
                ticks(self, 9, 0.17, ramp.at(0.0), 0.75, 2.0)?;
                ticks(self, 9, 0.17, ramp.at(0.60), 1.0, 1.3)?;
                self.button(middle, c_, 1.2, if kind == TrousersKind::Checked { second.at(0.5) } else { METAL })?;
            }
            TrousersKind::Cargo | TrousersKind::Camo => {
                // Woven, with a buckle of metal.
                belt(self, &second, 0.15)?;
                ticks(self, 9, 0.17, ramp.at(0.0), 0.8, 2.2)?;
                ticks(self, 9, 0.17, ramp.at(0.60), 1.0, 1.5)?;
                if c_ > 0.15 {
                    self.block((middle.x - 2.9 * c_, middle.y - 1.8, middle.x + 2.9 * c_, middle.y + 1.8), 0.5, METAL, Some((hex(0x565C68), 0.3)));
                    self.threads(&[vec![middle + v(-1.7 * c_, 0.0), middle + v(1.7 * c_, 0.0)]], hex(0x565C68), 0.8, 0.7)?;
                }
            }
            TrousersKind::Pajama | TrousersKind::SportShorts | TrousersKind::Swim => {
                let (band, tie) = match kind { TrousersKind::SportShorts => (second, ramp), TrousersKind::Swim => (ramp, second), _ => (second, second) };
                belt(self, &band, 0.15)?;
                ticks(self, 44, 0.15, band.at(0.0), 0.32, 0.5)?;
                self.string(middle, c_, tie.at(0.6), ramp.at(0.0).to(second.at(0.0), if kind == TrousersKind::SportShorts { 1.0 } else { 0.0 }))?;
            }
            TrousersKind::Overalls => return self.bib(d, trunk),
            _ => {}
        }
        Ok(())
    }

    /// A string tied in front, with two loops and two ends. `seen` is how much
    /// of that is turned to you.
    fn string(&self, at: V2, seen: f32, color: Rgb, dark: Rgb) -> Result<()> {
        if seen <= 0.12 {
            return Ok(());
        }
        let on = |points: &[(f32, f32)], side: f32| points.iter().map(|(x, y)| at + v(x * side * seen, *y)).collect::<Vec<_>>();
        let lines = [on(&[(0.0, 0.0), (1.7, -1.5), (3.5, -1.0), (3.2, 0.7), (1.5, 0.8), (0.0, 0.0)], 1.0), on(&[(0.0, 0.0), (1.7, -1.5), (3.5, -1.0), (3.2, 0.7), (1.5, 0.8), (0.0, 0.0)], -1.0), on(&[(0.0, 0.0), (1.1, 2.4), (1.4, 5.2)], -1.0), on(&[(0.0, 0.0), (1.3, 2.0), (2.1, 4.4)], 1.0)];
        for (color, alpha, wide) in [(dark, 0.55, 1.7), (color, 1.0, 0.95)] {
            for line in &lines {
                let line = self.through(line, false)?;
                unsafe { self.dc.DrawGeometry(&line, self.ink(color, alpha), wide, &self.round) };
            }
        }
        Ok(())
    }

    /// What some of them have all over.
    fn trouser_woven(&mut self, on: &Fabric, seed: u64, d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        match d.doll.look.clothes.trousers.kind {
            TrousersKind::Checked => [(ramp.at(0.0), 0.44, 3.0), (second.at(0.5), 0.90, 0.85)].into_iter().try_for_each(|(color, alpha, wide)| {
                self.rows(on, color, alpha, 7.2, wide)?;
                self.columns(on, color, alpha, 7.2, wide)
            }),
            TrousersKind::Camo => self.spots(on, &[second.at(0.5), ramp.at(0.90), second.at(0.22)], 3.2, seed),
            TrousersKind::Pajama => self.marks(on, &[(Mark::Star, second.at(0.6)), (Mark::Moon, second.at(0.6))], 1.7, v(8.0, 5.6), d),
            TrousersKind::Swim => self.marks(on, &[(Mark::Flower(ramp.at(0.18)), second.at(0.6)), (Mark::Leaf, second.at(0.35).to(hex(0x3E9C74), 0.72))], 2.5, v(8.6, 6.4), d),
            _ => Ok(()),
        }
    }

    /// A pocket in front, that is only a cut.
    fn cut(&mut self, on: &Fabric, side: f32, d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        let line: Vec<V2> = (0..=12).map(|i| (i as f32 / 12.0 * FRAC_PI_2).sin_cos()).map(|(s, c)| on.at(0.12 + 0.44 * s, side * (0.56 + 0.72 * (1.0 - c)))).filter(|p| p.1 > 0.03).map(|p| p.0).collect();
        self.threads(std::slice::from_ref(&line), ramp.at(0.0).times(0.7), 0.65, 0.7)?;
        self.threads(&[line.iter().map(|p| *p + v(0.0, 0.9)).collect()], second.at(0.5), 0.75, 0.4)
    }

    /// As denim has them: two cuts, and two pockets sewn on behind.
    fn trouser_pockets(&mut self, on: &Fabric, h: &Hips, all: (V2, V2), d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        for side in SIDES {
            self.cut(on, side, d)?;
            if let Some(line) = patch(on, h.turn, PI + side * 0.47, &[(0.30, -0.27), (0.30, 0.27), (0.64, 0.25), (0.76, 0.0), (0.64, -0.25)]) {
                self.sewn(&line, all, &ramp, d)?;
                let middle = line.iter().fold(v(0.0, 0.0), |a, b| a + *b * 0.2);
                self.threads(&[closed(&line.iter().map(|p| p.to(middle, 0.14)).collect::<Vec<_>>())], second.at(0.5), 0.75, 0.4)?;
            }
        }
        Ok(())
    }

    /// A thick pocket with a flap in the second color, and a button on that.
    /// `half` is how far around it goes.
    #[allow(clippy::too_many_arguments)]
    fn pouch(&mut self, on: &Fabric, turn: f32, middle: f32, (from, to): (f32, f32), half: f32, all: (V2, V2), d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        let flap = mix(from, to, 0.42);
        if let Some(bag) = patch(on, turn, middle, &[(from, -half * 0.94), (from, half * 0.94), (to, half), (to, -half)]) {
            self.sewn(&bag, all, &ramp, d)?;
        }
        if let Some(line) = patch(on, turn, middle, &[(from - 0.02, -half * 1.08), (from - 0.02, half * 1.08), (flap, half * 1.08), (flap + 0.05, 0.0), (flap, -half * 1.08)]) {
            self.sewn(&line, all, &second, d)?;
            let (p, seen) = on.at(mix(from, flap, 0.62), wrapped(middle));
            self.button(p, seen, 0.95, METAL)?;
        }
        Ok(())
    }

    /// Down along its side, in the second color.
    fn stripe(&mut self, on: &Fabric, turn: f32, middle: f32, half: f32, all: (V2, V2), d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        let line: Vec<(f32, f32)> = (0..=6).map(|i| (i as f32 / 6.0, half)).chain((0..=6).rev().map(|i| (i as f32 / 6.0, -half))).collect();
        let Some(line) = patch(on, turn, middle, &line) else { return Ok(()) };
        let shape = self.corners(&line, true)?;
        self.lay(&shape, all, &second, d)?;
        self.threads(&[line[..7].to_vec(), line[7..].to_vec()], ramp.at(0.0), 0.30, 0.4)
    }

    /// A tear with fur behind it, and the threads that are left. `half` is of
    /// it, in units.
    fn torn(&mut self, on: &Fabric, place: (f32, f32), half: V2, d: &Dress) -> Result<()> {
        if on.at(place.0, place.1).1 < 0.15 {
            return Ok(());
        }
        let (fur, thread) = (d.doll.dye.fur, d.doll.dye.worn.trousers[1].at(0.6));
        let at = |x: f32, y: f32| on.beside(place, v(x * half.x, y * half.y)).0;
        const JAGS: [f32; 11] = [0.0, 0.60, 0.80, 1.0, 0.82, 1.08, 0.86, 1.0, 0.74, 0.52, 0.0];
        let x = |i: usize| i as f32 / 5.0 - 1.0;
        let hole: Vec<V2> = (0..11).map(|i| at(x(i), -JAGS[i])).chain((1..10).rev().map(|i| at(x(i), JAGS[10 - i]))).collect();
        let shape = self.corners(&hole, true)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(thread, 0.85), 1.1, &self.round);
            self.dc.FillGeometry(&shape, self.ink(fur.at(0.30), 1.0), None);
        }
        let rows = (half.y * 1.5).round().max(1.0) as usize;
        let across: Vec<Vec<V2>> = (0..rows).map(|n| (n as f32 + 0.5) / rows as f32 * 1.7 - 0.85).map(|y| {
            let wide = (1.0 - y * y).sqrt().min(0.96);
            (0..=4).map(|i| { let x = i as f32 / 2.0 - 1.0; at(x * wide, y + 0.10 * (1.0 - x * x)) }).collect()
        }).collect();
        self.threads(&across, thread, 0.95, 0.5)
    }

    /// What goes up over the shirt: with a pocket in front, low behind, and two
    /// straps that cross there.
    fn bib(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        let t = Torso::new(trunk, d.pose.turn, 3.6, WAIST + 0.08, 0.0);
        let turn = wrapped(d.pose.turn);
        // Behind is on the shorter way around.
        let back = if turn > 0.0 { -PI } else { PI };
        let all = bounds(&t.outline());
        let both = |half: &[(f32, f32)], middle: f32| half.iter().map(|(down, off)| (*down, middle + off)).chain(half.iter().rev().map(|(down, off)| (*down, middle - off))).collect::<Vec<_>>();
        for side in SIDES {
            let ahead = |down: f32| side * mix(0.56, 0.36, down / 0.46);
            let behind = |down: f32| back + side * mix(0.62, -0.10, down / 0.86);
            for (to, way) in [(0.50f32, &ahead as &dyn Fn(f32) -> f32), (0.88, &behind)] {
                let strap: Vec<(f32, f32)> = (0..=6).map(|i| i as f32 / 6.0 * to).map(|down| (down, way(down) + 0.075)).chain((0..=6).rev().map(|i| i as f32 / 6.0 * to).map(|down| (down, way(down) - 0.075))).collect();
                if let Some(line) = t.patch(&strap) {
                    self.sewn(&line, all, &ramp, d)?;
                    self.threads(&[line[..7].iter().zip(line[7..].iter().rev()).map(|(a, b)| a.to(*b, 0.5)).collect()], second.at(0.5), 0.55, 0.4)?;
                }
            }
        }
        for line in [t.patch(&both(&[(0.43, 0.42), (0.64, 0.47), (0.80, 0.66), (0.92, 1.02), (1.0, 1.50)], 0.0)), t.patch(&both(&[(0.80, 0.22), (0.86, 0.50), (0.94, 0.90), (1.0, 1.50)], back))].into_iter().flatten() {
            self.sewn(&line, all, &ramp, d)?;
            // Below it is the same cloth.
            let shape = self.corners(&line, true)?;
            self.within(&shape, bounds(&line), |me| me.threads(&[closed(&line)], second.at(0.5), 0.75, 1.5))?;
            self.within(&shape, bounds(&line), |me| me.threads(&[closed(&line)], ramp.at(0.46), 1.0, 0.8))?;
        }
        if let Some(pocket) = t.patch(&[(0.56, -0.25), (0.56, 0.0), (0.56, 0.25), (0.78, 0.25), (0.84, 0.0), (0.78, -0.25)]) {
            self.sewn(&pocket, all, &ramp, d)?;
            let middle = pocket.iter().fold(v(0.0, 0.0), |a, b| a + *b * (1.0 / 6.0));
            self.threads(&[closed(&pocket.iter().map(|p| p.to(middle, 0.12)).collect::<Vec<_>>())], second.at(0.5), 0.75, 0.4)?;
        }
        for side in SIDES {
            let (p, seen) = t.seen(0.47, side * 0.355);
            self.button(p, seen, 1.45, second.at(0.5))?;
        }
        Ok(())
    }

    /// Skirts: in pleats, or of many thin layers.
    fn skirt(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let kind = d.doll.look.clothes.trousers.kind;
        let Some(low) = wear::skirt(kind) else { return Ok(()) };
        let [ramp, second] = d.doll.dye.worn.trousers;
        let t = Torso::skirt(trunk, d.pose, 3.0, low);
        if kind == TrousersKind::Tutu {
            return self.tutu(d, &t);
        }
        // Each pleat lies over the one on its right, so its hem goes in steps.
        const PLEATS: usize = 24;
        let step = TAU / PLEATS as f32;
        let turn = wrapped(d.pose.turn);
        let first = turn.rem_euclid(step) - (FRAC_PI_2 / step).ceil() * step;
        let folds: Vec<f32> = (0..PLEATS).map(|i| first + i as f32 * step).filter(|a| a.abs() < FRAC_PI_2 - 0.02).collect();
        let at = |up: f32, a: f32, by: f32| t.at(1.0 - up, a.sin()) + v(0.0, by * a.cos());
        let hem = |up: f32| {
            let mut line = vec![at(up, -FRAC_PI_2, 0.0)];
            for a in &folds {
                line.extend([at(up, *a, 0.9), at(up, *a, -0.5)]);
            }
            line.push(at(up, FRAC_PI_2, 0.0));
            line
        };
        let side = |x: f32| (0..=12).map(|i| t.at(i as f32 / 12.0, x)).collect::<Vec<_>>();
        let line: Vec<V2> = side(-1.0).into_iter().chain(hem(0.0)).chain(side(1.0).into_iter().rev()).chain(t.row(0.0, 1.0, -1.0)).collect();
        let all = bounds(&line);
        self.cast(&t.row(1.0, -0.85, 0.85), 0.9, 0.9, d.deep, trunk)?;
        let shape = self.cloth(&line, &ramp, d)?;
        let plaid = kind == TrousersKind::PlaidSkirt;
        self.within(&shape, all, |me| {
            if plaid {
                me.checks(&Fabric::torso(&t, (0.12, 1.0)), second.at(0.45), WHITE, 6.6)?;
            }
            // Light where a pleat comes out, dark in its fold.
            let strip = |a: f32, b: f32| { let edge = |a: f32| (0..=8).map(move |i| (mix(0.10, 1.04, i as f32 / 8.0), a.clamp(-FRAC_PI_2, FRAC_PI_2))).collect::<Vec<_>>(); edge(a).into_iter().chain(edge(b).into_iter().rev()).map(|(down, a)| t.at(down, a.sin()) + v(0.0, if down > 1.0 { 1.5 } else { 0.0 })).collect::<Vec<_>>() };
            let pleats = |me: &mut Self, ramp: &Ramp, by: f32| -> Result<()> {
                let dark = ramp.at(0.0).times(0.8);
                for (a, (to, color, alpha)) in folds.iter().flat_map(|a| [(0.55, dark, 0.14), (0.26, dark, 0.20), (-0.42, ramp.at(1.0), 0.20)].map(|s| (a, s))) {
                    let shape = me.corners(&strip(*a, a + to * step), true)?;
                    unsafe { me.dc.FillGeometry(&shape, me.ink(color, alpha * by), None) };
                }
                me.threads(&folds.iter().map(|a| (0..=8).map(|i| t.at(mix(0.12, 1.0, i as f32 / 8.0), a.sin())).collect()).collect::<Vec<_>>(), dark, 0.62 * by, 0.55)
            };
            pleats(me, &ramp, 1.0)?;
            if !plaid {
                // A ribbon along its hem.
                let band: Vec<V2> = hem(0.09).into_iter().chain(hem(0.27).into_iter().rev()).collect();
                let shape = me.corners(&band, true)?;
                me.lay(&shape, all, &Ramp(ramp_lighter(&second)), d)?;
                me.within(&shape, all, |me| pleats(me, &second, 0.8))?;
            }
            Ok(())
        })?;
        let band = if plaid { second } else { ramp };
        self.sewn(&t.band(0.0, 0.17), all, &band, d)?;
        if plaid {
            // Two buckles at its side.
            for down in [0.27, 0.44] {
                if let Some(strap) = t.patch(&[(down - 0.045, 0.50), (down - 0.045, 0.86), (down + 0.045, 0.86), (down + 0.045, 0.50)]) {
                    self.sewn(&strap, all, &second, d)?;
                    let (p, seen) = t.seen(down, 0.60);
                    self.button(p, seen, 1.3, METAL)?;
                }
            }
        } else {
            let (p, seen) = t.seen(0.085, 0.72);
            self.button(p, seen, 1.0, second.at(0.5))?;
        }
        Ok(())
    }

    /// Thin layers that stand off all around, one below the other, each with
    /// waves at its edge.
    fn tutu(&mut self, d: &Dress, t: &Torso) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.trousers;
        let turn = wrapped(d.pose.turn);
        const LAYERS: usize = 5;
        let (waist, low) = (t.at(0.10, 0.0), t.at(1.0, 0.0));
        let (inner, outer) = (t.at(0.10, 1.0).x - waist.x, t.at(1.0, 1.0).x - low.x);
        // The lowest one first.
        for n in 0..LAYERS {
            let k = n as f32 / (LAYERS - 1) as f32;
            let (wide, rim, waves) = (outer * mix(0.90, 1.0, k), low.y + mix(0.4, -5.6, k), 15.0 + n as f32);
            // It goes out first, and then down; one looks at it a little from
            // above. `a` is the way around, 0 being towards you.
            let place = |out: f32, a: f32| {
                let (s, c) = a.sin_cos();
                v(waist.x + mix(inner, wide, out) * s, mix(waist.y - 1.0 + 1.0 * c, rim - 4.4 * (1.0 - c), out.powf(1.9)))
            };
            let wave = |a: f32| ((a - turn) * waves + n as f32 * 1.7).cos();
            let edge: Vec<V2> = (0..=96).map(|i| mix(-1.0, 1.0, i as f32 / 96.0) * (FRAC_PI_2 + 0.22)).map(|a| place(1.0 + 0.012 * wave(a), a) + v(0.0, wave(a) * mix(0.35, 0.80, a.cos().max(0.0)))).collect();
            let side = |x: f32| (0..=8).map(|i| place(i as f32 / 8.0, x * (FRAC_PI_2 + 0.22 * i as f32 / 8.0))).collect::<Vec<_>>();
            let line: Vec<V2> = side(-1.0).into_iter().chain(edge.iter().copied()).chain(side(1.0).into_iter().rev()).chain(t.row(0.10, 1.0, -1.0)).collect();
            let shape = self.corners(&line, true)?;
            let (lowest, highest) = bounds(&line);
            let (middle, half) = ((lowest + highest) * 0.5, (highest - lowest) * 0.5);
            let brush = self.brush_at(v(middle.x, waist.y), v(half.x * 1.05, half.y * 2.3), v(0.10, 0.0), &[(0.0, ramp.at(mix(0.10, 0.34, k)), 0.96), (0.45, ramp.at(mix(0.28, 0.60, k)), 0.90), (1.0, ramp.at(mix(0.40, 0.86, k)), 0.66)])?;
            unsafe { self.dc.FillGeometry(&shape, &brush, None) };
            // Its folds go out from the waist, one light and one dark.
            for (off, color, alpha, wide) in [(0.0, ramp.at(1.0), 0.60, 1.0), (PI, ramp.at(0.0), 0.36, 0.7)] {
                let folds: Vec<Vec<V2>> = (0..2 * waves as usize).map(|i| wrapped(((i as f32 + 0.5) * PI + off * 0.5 - n as f32 * 1.7) / waves + turn)).filter(|a| a.abs() < FRAC_PI_2 + 0.1).map(|a| (1..=8).map(|i| place(i as f32 / 8.0, a)).collect()).collect();
                self.threads(&folds, color, alpha, wide)?;
            }
            self.threads(std::slice::from_ref(&edge), second.at(0.6), 0.92, 0.70)?;
            if n == LAYERS - 1 {
                // It glitters a little.
                let on = Fabric::new(|down, way| (place(down, turn + way), (turn + way).cos()), 12.0, 36.0 * TAU, -turn);
                self.marks(&Fabric::new(|down, way| on.at(mix(0.35, 0.95, down), way), 9.0, 36.0 * TAU, -turn), &[(Mark::Star, second.at(0.7)), (Mark::Dot, second.at(0.7))], 0.85, v(13.0, 4.5), d)?;
            }
        }
        let all = bounds(&t.band(0.0, 1.0));
        self.sewn(&t.band(0.0, 0.20), all, &ramp, d)?;
        self.threads(&[t.row(0.06, -0.96, 0.96)], ramp.at(1.0), 0.45, 0.6)?;
        let (p, seen) = t.seen(0.12, 0.0);
        if seen > 0.08 {
            self.bow(d, p, v(seen.max(0.2), 1.0) * 0.46, &[second, ramp], false)?;
        }
        Ok(())
    }

    /// One leg of them; 0 is the left one on the screen.
    pub(super) fn trouser(&mut self, d: &Dress, leg: &Limb, i: usize) -> Result<()> {
        let kind = d.doll.look.clothes.trousers.kind;
        let [ramp, second] = d.doll.dye.worn.trousers;
        let to = wear::trousers(&d.doll.look);
        let side = SIDES[i];
        let turn = wrapped(d.pose.turn);
        let (s, c) = turn.sin_cos();
        let fat = match kind { TrousersKind::Shorts | TrousersKind::Swim => 2.4, TrousersKind::SportShorts => 2.8, TrousersKind::Cargo | TrousersKind::Camo | TrousersKind::Pajama | TrousersKind::DenimShorts => 2.1, _ => 1.7 };
        // Above that it is one with the other.
        self.tube(leg, (0.0, to), &|_| fat, &ramp, d)?;
        let on = wound(leg, fat, to, turn);
        let line = leg.edge_by(0.0, to, |_, w| w + fat);
        let all = bounds(&line);
        // Along it, `across` being where on it that is seen.
        let down = |across: f32, from: f32| (0..=6).map(|i| { let t = mix(from, to - 0.02, i as f32 / 6.0); let (p, way) = leg.at(t); p - way.side() * (across * (leg.width(t) + fat)) }).collect::<Vec<_>>();
        match kind {
            TrousersKind::Formal if c > -0.1 => return self.threads(&[down(s, 0.1)], ramp.at(1.0), 0.35, 0.7),
            TrousersKind::Jeans => {
                // Turned up at the foot.
                if to > 0.9 {
                    let light = Ramp(ramp.0.map(|c| c.to(WHITE, 0.35)));
                    self.tube(leg, (to - 0.20, to), &|_| fat + 0.6, &light, d)?;
                }
                return if side * s < 0.3 { self.threads(&[down(side * c * 0.92, 0.0)], second.at(0.5), 0.8, 0.5) } else { Ok(()) };
            }
            TrousersKind::Sport if side * s < 0.35 => return self.threads(&[down(side * c * 0.90, 0.0), down(side * c * 0.90 - 0.24 * (side * c).signum(), 0.0)], second.at(0.5), 1.0, 1.0),
            TrousersKind::Shorts => return self.tube(leg, (to - 0.12, to), &|_| fat, &second, d),
            _ => {}
        }
        let shape = self.corners(&line, true)?;
        self.within(&shape, all, |me| {
            me.trouser_woven(&on, 11 + i as u64, d)?;
            if matches!(kind, TrousersKind::Checked | TrousersKind::Camo | TrousersKind::Pajama | TrousersKind::Swim) {
                // What is printed on it is round as well.
                for (wide, dark) in [(5.0, 0.07), (2.6, 0.09)] {
                    me.threads(&[line[..line.len() / 2].to_vec(), line[line.len() / 2..].to_vec()], ramp.at(0.0).times(0.7), dark, wide)?;
                }
            }
            match kind {
                TrousersKind::SportShorts => me.stripe(&on, turn, side * FRAC_PI_2, 0.36, all, d),
                TrousersKind::Ripped => {
                    if i == 0 {
                        me.torn(&on, (0.76, 0.10), v(5.6, 1.7), d)
                    } else {
                        me.torn(&on, (0.62, 0.28), v(4.2, 0.9), d)?;
                        me.torn(&on, (0.84, -0.22), v(3.8, 0.9), d)
                    }
                }
                _ => Ok(()),
            }
        })?;
        match kind {
            TrousersKind::Cargo => {
                self.pouch(&wound(leg, fat + 1.3, to, turn), turn, side * 1.25, (0.34, 0.90), 0.62, all, d)?;
                self.threads(&[on.row(0.94)], ramp.at(0.0), 0.45, 0.5)
            }
            TrousersKind::Overalls if to > 0.9 => {
                let light = Ramp(ramp.0.map(|c| c.to(WHITE, 0.35)));
                self.tube(leg, (to - 0.20, to), &|_| fat + 0.6, &light, d)?;
                self.threads(&[on.row(0.84)], second.at(0.5), 0.8, 0.45)
            }
            // Turned up, and sewn there.
            TrousersKind::DenimShorts => {
                self.tube(leg, (to - 0.27, to), &|_| fat + 0.8, &second, d)?;
                self.threads(&[wound(leg, fat + 0.8, to, turn).row(0.72)], ramp.at(0.35), 0.75, 0.45)
            }
            TrousersKind::Ripped => {
                // Its lower edge is only threads.
                let ends: Vec<Vec<V2>> = (0..34).map(|n| n as f32 / 34.0 * TAU).filter(|way| on.at(1.0, *way).1 > 0.05).enumerate().map(|(n, way)| { let p = on.at(1.0, way).0; vec![p + v(0.0, -1.0), p + v(if n % 2 == 0 { 0.4 } else { -0.3 }, [1.3, 0.7, 1.6, 0.9][n % 4])] }).collect();
                self.threads(&ends, second.at(0.6), 0.9, 0.55)
            }
            TrousersKind::Pajama => {
                self.tube(leg, (to - 0.17, to), &|_| fat - 0.2, &second, d)?;
                self.threads(&super::ribs(leg, leg.width(1.0) + fat - 0.4, (to - 0.16, to), 16, 0.5), second.at(0.0), 0.35, 0.5)
            }
            TrousersKind::Swim | TrousersKind::SportShorts => self.tube(leg, (to - 0.09, to), &|_| fat, &second, d),
            TrousersKind::Checked | TrousersKind::Camo => self.threads(&[on.row(0.90)], ramp.at(0.0), 0.5, 0.5),
            _ => Ok(()),
        }
    }
}
