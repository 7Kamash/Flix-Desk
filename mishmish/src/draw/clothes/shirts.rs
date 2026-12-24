//! What makes one shirt another: the picture, print or pattern on it, its
//! collar, belt and buttons, and the same on its sleeves.
use super::prints::{Fabric, Mark};
use super::tops::{knitted, SIDES};
use super::{stitches, Dress, Painter, WHITE};
use crate::body::shape::Limb;
use crate::body::wear::Torso;
use crate::clothes::ShirtKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::placed;
use crate::geom::{bounds, mix, smooth, v, Dice, V2};
use crate::wish::Food;
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;

const ROSE: Rgb = hex(0xF2668B);
/// The bands of a rainbow, from the outside.
const BOW: [Rgb; 5] = [hex(0xEE5D6C), hex(0xF7A04B), hex(0xFFDD66), hex(0x74C479), hex(0x8B7FD6)];

/// How far off the trunk a shirt is, and how much wider at its hem.
pub(super) fn cut(kind: ShirtKind) -> (f32, f32) {
    use ShirtKind::*;
    match kind {
        Sweater | Hoodie | Cable | Snow => (3.4, 0.5),
        Formal => (2.2, 0.4),
        Turtleneck | Hero => (2.2, 0.3),
        Tank | Basketball => (2.0, 1.4),
        _ => (2.4, 1.9),
    }
}

/// The way around to the middle of its back, on the side that is nearer.
fn behind(t: &Torso) -> f32 {
    if t.nearest() >= 0.0 { PI } else { -PI }
}

/// The cloth of a sleeve, from its round shoulder down to its edge.
fn sleeve_cloth(arm: &Limb, fat: f32, to: f32) -> Fabric<'_> {
    let (from, long) = (-arm.cap(), arm.long());
    let at = move |down: f32, way: f32| {
        let t = mix(from, to, down);
        let ((p, along), (s, c)) = (arm.at(t), way.sin_cos());
        (p + along * (t.min(0.0) * long) - along.side() * (s * (arm.width(t) + fat)), c)
    };
    Fabric::new(at, long * (to - from), (arm.width(0.4) + fat) * TAU, 0.0)
}

impl Painter {
    /// A flat picture on cloth, in units from the middle of that place.
    fn picture(&mut self, on: &Fabric, (down, way): (f32, f32), size: f32, d: &Dress, draw: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let Some(flat) = on.spot(down, way, size) else { return Ok(()) };
        unsafe { self.dc.SetTransform(&(flat * *d.view)) };
        let drawn = draw(self);
        unsafe { self.dc.SetTransform(d.view) };
        drawn
    }

    /// A star with soft corners.
    fn soft_star(&mut self, at: V2, r: f32, turn: f32, ramp: &Ramp) -> Result<()> {
        let line: Vec<V2> = (0..10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU + turn).sin_cos(); at + v(s, -c) * if i % 2 == 0 { r * 0.90 } else { r * 0.47 } }).collect();
        let shape = self.corners(&line, true)?;
        let light = self.brush_at(at + v(r * 0.2, r * -0.3), v(r * 1.35, r * 1.35), v(0.0, 0.0), &[(0.0, ramp.at(0.84), 1.0), (0.5, ramp.at(0.56), 1.0), (1.0, ramp.at(0.30), 1.0)])?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0), 1.0), r * 0.22 + 0.9, &self.round);
            self.dc.DrawGeometry(&shape, &light, r * 0.22, &self.round);
            self.dc.FillGeometry(&shape, &light, None);
        }
        Ok(())
    }

    fn disc(&mut self, at: V2, r: f32, ramp: &Ramp) -> Result<()> {
        self.oval(at, v(r + 0.5, r + 0.5), ramp.at(0.0));
        self.glow_from(at, v(r, r), v(0.25, -0.35), &[(0.0, ramp.at(0.84), 1.0), (0.55, ramp.at(0.54), 1.0), (1.0, ramp.at(0.28), 1.0)])
    }

    /// What is printed is as round as the cloth: darker to its edges.
    fn rounded(&mut self, shape: &ID2D1PathGeometry1, (low, high): (V2, V2), dark: Rgb) -> Result<()> {
        let half = (high - low) * 0.5;
        let brush = self.brush_at((low + high) * 0.5, v(half.x * 1.06, half.y * 1.30), v(0.12, -0.16), &[(0.0, dark, 0.0), (0.58, dark, 0.0), (0.80, dark, 0.10), (1.0, dark, 0.36)])?;
        unsafe { self.dc.FillGeometry(shape, &brush, None) };
        Ok(())
    }

    /// Flowers with leaves, turned every way.
    fn blossoms(&mut self, on: &Fabric, (long, around): (f32, f32), [ramp, second]: &[Ramp; 2], d: &Dress) -> Result<()> {
        let mut dice = Dice::new(12);
        let (rows, count) = ((long / 8.0).round().max(2.0) as usize, (around / 11.6).round().max(3.0) as usize);
        let leaf = self.mark_line(Mark::Leaf)?;
        let flowers = [(second.at(0.62), second.at(0.5).to(ROSE, 0.85)), (second.at(0.5).to(ROSE, 0.62), second.at(0.7))];
        for (row, i) in (0..rows).flat_map(|row| (0..count).map(move |i| (row, i))) {
            let place = ((row as f32 + 0.5 + dice.about() * 0.16) / rows as f32, (i as f32 + (row % 2) as f32 * 0.5 + dice.about() * 0.12) / count as f32 * TAU);
            let (turn, size) = (dice.between(0.0, TAU), dice.between(0.88, 1.12));
            let Some(flat) = on.spot(place.0, place.1, size) else { continue };
            for (way, color) in [(turn + 0.7, ramp.at(0.0)), (turn + 2.6, ramp.at(0.06)), (turn - 1.5, ramp.at(0.98))] {
                let (s, c) = way.sin_cos();
                self.mark(Mark::Leaf, leaf.as_ref(), color, &placed(v(s, -c) * 4.0, way, v(1.9, 2.3), &flat), d);
            }
            let (petals, middle) = flowers[(i + row) % 2];
            self.mark(Mark::Flower(middle), None, petals, &placed(v(0.0, 0.0), turn, v(3.1, 3.1), &flat), d);
        }
        Ok(())
    }

    /// A braid knitted down cloth: one strand after the other goes over it.
    fn braid(&mut self, on: &Fabric, long: f32, way: f32, half: f32, ramp: &Ramp) -> Result<()> {
        let seen = on.at(0.5, way).1;
        if seen < 0.14 {
            return Ok(());
        }
        let count = (long / (half * 1.12)) as usize;
        let by = mix(0.6, 1.0, seen);
        for i in 0..count {
            let side = if i % 2 == 0 { half } else { -half };
            let at = |x: f32, y: f32| on.beside(((i as f32 + 0.4) / count as f32, way), v(x * side, y * half)).0;
            let strand = self.through(&[at(0.74, -1.05), at(0.86, -0.30), at(0.42, 0.52), at(-0.42, 1.02)], false)?;
            for (color, wide) in [(ramp.at(0.0), 1.02), (ramp.at(0.48), 0.72), (ramp.at(0.94), 0.26)] {
                unsafe { self.dc.DrawGeometry(&strand, self.ink(color, 1.0), wide * half * by, &self.round) };
            }
        }
        Ok(())
    }

    /// What is printed on a shirt or knitted into it. Its folds go over that.
    pub(super) fn printed(&mut self, d: &Dress, t: &Torso, kind: ShirtKind, shape: &ID2D1PathGeometry1, all: (V2, V2)) -> Result<()> {
        let colors = d.doll.dye.worn.shirt;
        let [ramp, second] = colors;
        let (on, size) = (Fabric::torso(t, (0.0, 1.0)), t.size());
        let round = (size.0, size.1 * TAU);
        let band = |me: &mut Self, from: f32, to: f32, ramp: &Ramp| -> Result<()> { let shape = me.corners(&t.band(from, to), true)?; me.lay(&shape, all, ramp, d) };
        const BREAST: (f32, f32) = (0.60, 0.0);
        self.within(shape, all, |me| {
            match kind {
                ShirtKind::Star => {
                    band(me, 0.94, 1.0, &second)?;
                    me.picture(&on, BREAST, 1.08, d, |me| {
                        for (at, r) in [(v(-11.6, -4.0), 2.3), (v(11.2, -6.4), 2.8), (v(10.6, 5.0), 1.9)] {
                            me.soft_star(at, r, 0.3, &second)?;
                        }
                        me.soft_star(v(0.0, 0.0), 9.6, -0.10, &second)
                    })?;
                }
                ShirtKind::Smile => {
                    band(me, 0.94, 1.0, &second)?;
                    me.picture(&on, (0.63, 0.0), 1.0, d, |me| {
                        me.disc(v(0.0, 0.0), 9.0, &second)?;
                        let ink = second.at(0.3).to(hex(0x2A1C1A), 0.88);
                        for side in SIDES {
                            me.oval(v(side * 5.9, 1.5), v(1.7, 1.1), second.at(0.55).to(ROSE, 0.42));
                            me.oval(v(side * 3.2, -2.3), v(1.25, 1.95), ink);
                            me.oval(v(side * 3.2 + 0.4, -3.1), v(0.45, 0.55), WHITE);
                        }
                        let mouth: Vec<V2> = (0..=12).map(|i| { let (s, c) = mix(0.30, PI - 0.30, i as f32 / 12.0).sin_cos(); v(c * 4.6, 0.9 + s * 4.3) }).collect();
                        me.threads(&[mouth], ink, 1.0, 1.35)
                    })?;
                }
                ShirtKind::Apricot => {
                    band(me, 0.94, 1.0, &second)?;
                    me.picture(&on, (0.67, 0.0), 0.98, d, |me| me.food(Food::Apricot, 0.0))?;
                }
                ShirtKind::Rainbow => {
                    band(me, 0.94, 1.0, &second)?;
                    me.picture(&on, (0.64, 0.0), 1.16, d, |me| {
                        for (i, color) in BOW.iter().enumerate() {
                            let r = 12.6 - i as f32 * 1.7;
                            me.threads(&[(0..=24).map(|k| { let (s, c) = (PI + PI * k as f32 / 24.0).sin_cos(); v(c * r, 5.0 + s * r) }).collect()], *color, 1.0, 1.85)?;
                        }
                        for (edge, color) in [(0.6, second.at(0.35).to(ramp.at(0.1), 0.65)), (0.0, second.at(0.62))] {
                            for side in SIDES {
                                for (at, half) in [(v(-3.4, 0.9), v(2.4, 2.1)), (v(0.2, -0.9), v(3.2, 3.1)), (v(3.5, 0.8), v(2.5, 2.2)), (v(0.0, 1.5), v(4.6, 1.6))] {
                                    me.oval(v(side * 9.3, 5.2) + at, half + v(edge, edge), color);
                                }
                            }
                        }
                        Ok(())
                    })?;
                }
                ShirtKind::Dots => me.marks(&on, &[(Mark::Dot, second.at(0.60))], 2.3, v(9.6, 7.4), d)?,
                ShirtKind::Camo => me.spots(&on, &[second.at(0.42), ramp.at(0.84), second.at(0.5).to(ramp.at(0.1), 0.55), second.at(0.10)], 4.4, 11)?,
                ShirtKind::Raglan => {
                    // The color of its sleeves goes up to the neck.
                    for (middle, side) in [(0.0, -1.0), (0.0, 1.0), (behind(t), -1.0), (behind(t), 1.0)] {
                        if let Some(shoulder) = t.patch(&[(0.0, 0.26), (0.16, 0.40), (0.30, 0.62), (0.42, 0.98), (0.47, 1.57), (0.0, 1.57)].map(|(down, way)| (down, middle + side * way))) {
                            me.sewn(&shoulder, all, &second, d)?;
                        }
                    }
                    me.letters(&on, "M", (0.60, 0.0), 11.0, second.at(0.52), Some(second.at(0.0)))?;
                    // And a line below it, as if written in one go.
                    me.picture(&on, (0.60, 0.0), 1.0, d, |me| {
                        let line = |down: f32| (0..=10).map(move |i| { let k = i as f32 / 10.0; v(mix(-8.6, 9.4, k), 10.0 - 1.5 * (k * 2.2).sin() + down * (0.2 + 1.9 * k)) });
                        let tail = me.corners(&line(0.0).chain(line(1.0).rev()).collect::<Vec<_>>(), true)?;
                        unsafe {
                            me.dc.DrawGeometry(&tail, me.ink(second.at(0.0), 1.0), 0.9, &me.round);
                            me.dc.FillGeometry(&tail, me.ink(second.at(0.52), 1.0), None);
                        }
                        Ok(())
                    })?;
                    band(me, 0.955, 1.0, &second)?;
                }
                ShirtKind::Hawaii => me.blossoms(&on, round, &colors, d)?,
                ShirtKind::Football => {
                    me.columns(&on, ramp.at(0.14), 0.55, 9.2, 4.6)?;
                    for way in [1.02, 1.17, PI - 1.17, PI - 1.02] {
                        me.threads(&SIDES.map(|side| on.column(side * way)), second.at(0.55), 1.0, 1.3)?;
                    }
                    for (down, middle) in [(0.68, 0.0), (0.58, PI)] {
                        me.letters(&on, "10", (down, middle), 12.4, second.at(0.60), Some(ramp.at(0.0)))?;
                    }
                    band(me, 0.95, 1.0, &second)?;
                }
                ShirtKind::Basketball => {
                    for (middle, side) in [(0.0, -1.0), (0.0, 1.0), (behind(t), -1.0), (behind(t), 1.0)] {
                        let edge = |way: f32| (0..=8).map(move |i| (i as f32 / 8.0, middle + side * way));
                        if let Some(panel) = t.patch(&edge(1.06).chain(edge(1.57).rev()).collect::<Vec<_>>()) {
                            let shape = me.corners(&panel, true)?;
                            me.lay(&shape, all, &second, d)?;
                            me.threads(&[panel[..9].to_vec()], WHITE, 0.9, 0.9)?;
                        }
                    }
                    for (down, middle) in [(0.665, 0.0), (0.56, PI)] {
                        me.letters(&on, "7", (down, middle), 13.0, second.at(0.45), Some(WHITE))?;
                    }
                    band(me, 0.91, 1.0, &second)?;
                    me.threads(&[t.row(0.905, -1.0, 1.0)], WHITE, 0.9, 0.9)?;
                }
                ShirtKind::Hero => {
                    band(me, 0.80, 0.92, &second)?;
                    me.threads(&[t.row(0.80, -1.0, 1.0), t.row(0.92, -1.0, 1.0)], second.at(0.0), 0.75, 0.7)?;
                    me.picture(&on, (0.50, 0.0), 1.0, d, |me| {
                        me.disc(v(0.0, 0.0), 8.8, &second)?;
                        me.disc(v(0.0, 0.0), 7.0, &ramp)?;
                        me.soft_star(v(0.0, 0.3), 6.2, 0.0, &second)
                    })?;
                    me.picture(&on, (0.86, 0.0), 1.0, d, |me| {
                        me.disc(v(0.0, 0.0), 3.7, &second)?;
                        me.disc(v(0.0, 0.0), 1.8, &ramp)
                    })?;
                }
                ShirtKind::Sailor => me.threads(&[t.row(0.89, -1.0, 1.0), t.row(0.95, -1.0, 1.0)], second.at(0.45), 1.0, 1.1)?,
                ShirtKind::Checked => me.checks(&on, second.at(0.30), ramp.at(1.0).to(WHITE, 0.5), 9.0)?,
                ShirtKind::Cable => {
                    let ribs = Fabric::torso(t, (0.0, 0.90));
                    me.columns(&ribs, ramp.at(0.0), 0.30, 3.2, 0.8)?;
                    for i in 0..10 {
                        let (way, half) = (i as f32 / 10.0 * TAU, if i % 2 == 0 { 4.3 } else { 2.7 });
                        me.braid(&ribs, size.0 * 0.90, way, half, &ramp)?;
                    }
                }
                ShirtKind::Snow => {
                    let white = second.at(0.62);
                    let flake = me.mark_line(Mark::Flake)?;
                    for i in 0..16 {
                        let way = i as f32 / 16.0 * TAU;
                        if i % 2 == 0 {
                            if let Some(flat) = on.spot(0.54, way, 5.2) {
                                me.mark(Mark::Flake, flake.as_ref(), white, &flat, d);
                            }
                        } else {
                            for (down, r) in [(0.45, 0.8), (0.54, 1.3), (0.63, 0.8)] {
                                if let Some(flat) = on.spot(down, way, r) {
                                    me.mark(Mark::Dot, None, white, &flat, d);
                                }
                            }
                        }
                    }
                    // Mountains above and below them.
                    for (down, high) in [(0.345, 0.022), (0.735, -0.022)] {
                        let place = |i: usize| on.at(down + [high, -high][i % 2], i as f32 / 64.0 * TAU);
                        let lines: Vec<Vec<V2>> = (0..64).map(|i| [place(i), place(i + 1)]).filter(|l| l[0].1 > 0.0 && l[1].1 > 0.0).map(|l| vec![l[0].0, l[1].0]).collect();
                        me.threads(&lines, white, 1.0, 1.0)?;
                    }
                    for (i, down) in (0..80).map(|i| (i, if i % 2 == 0 { 0.81 } else { 0.86 })) {
                        if let Some(flat) = on.spot(down, i as f32 / 80.0 * TAU, 0.7) {
                            me.mark(Mark::Dot, None, white, &flat, d);
                        }
                    }
                    me.threads(&knitted(t, (0.14, 0.92), 12, 30), ramp.at(0.0).times(0.8), 0.24, 0.55)?;
                }
                ShirtKind::Turtleneck => me.columns(&on, ramp.at(0.0).times(0.8), 0.55, 4.2, 0.9)?,
                ShirtKind::Pajama => me.marks(&on, &[(Mark::Moon, second.at(0.58)), (Mark::Star, second.at(0.58))], 2.4, v(10.4, 8.4), d)?,
                ShirtKind::Dress => {
                    // It is gathered at the waist.
                    let (waist, count) = (t.like(0.66), 16);
                    for i in 0..count {
                        let way = (i as f32 + 0.5) / count as f32 * TAU;
                        let seen = t.seen(0.9, way).1;
                        if seen > 0.05 {
                            let line = (t.seen(mix(waist, 1.0, if i % 2 == 0 { 0.02 } else { 0.18 }), way).0, t.seen(1.0, way).0);
                            let long = (line.1 - line.0).len() * 0.5;
                            me.soft(line, v(long, 2.6 * mix(0.4, 1.0, seen)), ramp.at(0.0), 0.44, d)?;
                            let beside = v(3.0 * mix(0.3, 1.0, seen), 0.0);
                            me.soft((line.0 + beside * 0.4, line.1 + beside), v(long * 0.95, 1.9), ramp.at(1.0), 0.40, d)?;
                        }
                    }
                    band(me, 0.94, 1.0, &second)?;
                    // Its edge is scalloped.
                    for i in 0..36 {
                        if let Some(flat) = on.spot(0.94, i as f32 / 36.0 * TAU, 1.0) {
                            unsafe { me.dc.SetTransform(&(flat * *d.view)) };
                            me.oval(v(0.0, 0.0), v(3.1, 2.0), second.at(0.52));
                            me.oval(v(0.0, -0.1), v(0.7, 0.7), ramp.at(0.45));
                            unsafe { me.dc.SetTransform(d.view) };
                        }
                    }
                }
                ShirtKind::Thobe => {
                    // Long folds, the deepest at its hem.
                    for (x, from) in [(-0.74f32, 0.50f32), (-0.40, 0.62), (0.10, 0.66), (0.46, 0.54), (0.80, 0.46)] {
                        let top = t.at(from, x * 0.94);
                        let line = (top, top + (t.at(1.0, x) - top) * 1.7);
                        let long = (line.1 - line.0).len() * 0.5;
                        me.soft(line, v(long, 2.7), ramp.at(0.0).times(0.85), 0.22, d)?;
                        me.soft((line.0 + v(3.4, 0.0), line.1 + v(3.4, 0.0)), v(long, 2.2), ramp.at(1.0).to(WHITE, 0.5), 0.34, d)?;
                    }
                    me.threads(&[t.row(0.965, -1.0, 1.0)], second.at(0.25), 0.9, 0.7)?;
                }
                _ => {}
            }
            me.rounded(shape, all, ramp.at(0.0).times(0.55))
        })
    }

    /// Two flaps of a collar, the one the mirror of the other. `edge` is a line
    /// inside of theirs, in another color. Those of soft cloth are round.
    fn flaps(&mut self, d: &Dress, t: &Torso, all: (V2, V2), (ramp, edge): (&Ramp, Option<Rgb>), corners: &[(f32, f32)], soft: bool) -> Result<()> {
        for side in SIDES {
            let Some(flap) = t.patch(&corners.iter().map(|(down, way)| (t.like(*down), side * way)).collect::<Vec<_>>()) else { continue };
            self.threads(&[flap.iter().map(|p| *p + v(-0.5, 1.1)).collect()], hex(0x1A1418), 0.12, 1.8)?;
            let line = |me: &Self, points: &[V2]| if soft { me.through(points, true) } else { me.corners(points, true) };
            let shape = line(self, &flap)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, all, ramp, d)?;
            if let Some(color) = edge {
                let middle = flap.iter().fold(v(0.0, 0.0), |sum, p| sum + *p) * (1.0 / flap.len() as f32);
                let inner = line(self, &flap.iter().map(|p| p.to(middle, 0.17)).collect::<Vec<_>>())?;
                unsafe { self.dc.DrawGeometry(&inner, self.ink(color, 1.0), 0.75, &self.round) };
            }
        }
        Ok(())
    }

    /// The fur of its breast looks out of the neck of a shirt, down to `line`,
    /// which has a band along it.
    fn neckline(&mut self, d: &Dress, t: &Torso, (cloth, all): (&ID2D1PathGeometry1, (V2, V2)), line: &[(f32, f32)], ramp: &Ramp, wide: f32) -> Result<()> {
        // Only what is seen of it, up to the edge.
        let fine = line.windows(2).flat_map(|l| (0..6).map(move |i| (mix(l[0].0, l[1].0, i as f32 / 6.0), mix(l[0].1, l[1].1, i as f32 / 6.0)))).chain(line.last().copied());
        let edge: Vec<V2> = fine.map(|(down, way)| (down, way - t.nearest())).filter(|p| p.1.cos() > -0.20).map(|(down, way)| t.at(down, if way.cos() > 0.0 { way.sin() } else { way.sin().signum() })).collect();
        if edge.len() < 4 {
            return Ok(());
        }
        let (shape, fur) = (self.corners(&edge, true)?, d.doll.dye.fur);
        let (low, high) = bounds(&edge);
        self.within(cloth, all, |me| {
            unsafe { me.dc.FillGeometry(&shape, me.ink(fur.at(0.20), 1.0), None) };
            me.within(&shape, (low, high), |me| {
                let mut dice = Dice::new(3);
                for (tone, alpha, thick) in [(0.02, 0.45, 1.5), (0.34, 0.60, 1.5), (0.50, 0.55, 1.0), (0.10, 0.35, 0.8)] {
                    let hairs: Vec<Vec<V2>> = (0..11).map(|i| {
                        let x = (i as f32 + 0.5 + dice.about() * 0.5) / 11.0;
                        let p = v(mix(low.x, high.x, x), mix(low.y, high.y, dice.between(0.15, 0.80)));
                        let way = v((x - 0.5) * 2.6 + dice.about() * 0.7, dice.between(2.6, 4.4));
                        vec![p, p + way * 0.55 + v(0.2, 0.0), p + way]
                    }).collect();
                    me.threads(&hairs, fur.at(tone), alpha, thick)?;
                }
                Ok(())
            })?;
            let line = me.through(&edge, false)?;
            unsafe {
                me.dc.DrawGeometry(&line, me.ink(ramp.at(0.0), 0.7), wide + 0.9, &me.round);
                me.dc.DrawGeometry(&line, me.ink(ramp.at(0.50), 1.0), wide, &me.round);
                me.dc.DrawGeometry(&line, me.ink(ramp.at(0.80), 0.5), wide * 0.40, &me.round);
            }
            Ok(())
        })
    }

    /// Lines beside the buttons down its front, and those.
    fn buttoned(&mut self, t: &Torso, half: f32, (from, to): (f32, f32), line: (Rgb, f32), places: &[f32], button: (f32, Rgb)) -> Result<()> {
        self.threads(&SIDES.map(|side| t.opening(side, |_| half, (t.like(from), t.like(to)))), line.0, line.1, 0.55)?;
        places.iter().try_for_each(|down| { let (p, seen) = t.seen(t.like(*down), 0.0); self.button(p, seen, button.0, button.1) })
    }

    /// What is sewn on a shirt, over its folds: collars, belts and buttons.
    pub(super) fn trimmed(&mut self, d: &Dress, t: &Torso, kind: ShirtKind, shape: &ID2D1PathGeometry1, all: (V2, V2)) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.shirt;
        let pale = Ramp(ramp.0.map(|c| c.to(ramp.at(1.0), 0.35)));
        let on = (shape, all);
        // Around the neck, as far as it is seen below the chin.
        const ROUND: [(f32, f32); 7] = [(0.08, -0.80), (0.23, -0.58), (0.315, -0.30), (0.34, 0.0), (0.315, 0.30), (0.23, 0.58), (0.08, 0.80)];
        const LOW: [(f32, f32); 7] = [(0.08, -0.80), (0.28, -0.56), (0.375, -0.28), (0.40, 0.0), (0.375, 0.28), (0.28, 0.56), (0.08, 0.80)];
        const POINTED: [(f32, f32); 5] = [(0.10, -0.62), (0.27, -0.32), (0.43, 0.0), (0.27, 0.32), (0.10, 0.62)];
        const COLLAR: [(f32, f32); 5] = [(0.12, 0.02), (0.30, 0.02), (0.50, 0.30), (0.34, 0.62), (0.12, 0.70)];
        match kind {
            ShirtKind::Star | ShirtKind::Smile | ShirtKind::Apricot | ShirtKind::Rainbow | ShirtKind::Dots | ShirtKind::Camo | ShirtKind::Raglan => self.neckline(d, t, on, &ROUND, &second, 2.2),
            ShirtKind::Football => self.neckline(d, t, on, &POINTED, &second, 2.4),
            ShirtKind::Basketball => self.neckline(d, t, on, &LOW, &second, 2.8),
            ShirtKind::Polo => {
                if let Some(front) = t.patch(&[(0.17, -0.11), (0.17, 0.11), (0.58, 0.11), (0.58, -0.11)]) {
                    self.sewn(&front, all, &pale, d)?;
                }
                self.buttoned(t, 0.08, (0.2, 0.57), (ramp.at(0.0), 0.35), &[0.40, 0.51], (1.15, second.at(0.55)))?;
                self.flaps(d, t, all, (&second, Some(ramp.at(0.45))), &COLLAR, false)
            }
            ShirtKind::Hawaii => {
                self.buttoned(t, 0.12, (0.44, 1.0), (ramp.at(0.0), 0.55), &[0.56, 0.71, 0.86], (1.15, second.at(0.55)))?;
                self.neckline(d, t, on, &POINTED, &ramp, 1.0)?;
                self.flaps(d, t, all, (&pale, Some(second.at(0.55))), &[(0.10, 0.32), (0.28, 0.20), (0.47, 0.02), (0.50, 0.22), (0.42, 0.40), (0.46, 0.52), (0.32, 0.76), (0.10, 0.82)], false)
            }
            ShirtKind::Checked => {
                self.buttoned(t, 0.13, (0.24, 1.0), (ramp.at(0.0), 0.7), &[0.47, 0.60, 0.73, 0.86], (1.1, WHITE.to(ramp.at(0.9), 0.2)))?;
                for side in SIDES {
                    if let Some(flap) = t.patch(&[(0.50, side * 0.36), (0.50, side * 0.76), (0.555, side * 0.76), (0.585, side * 0.56), (0.555, side * 0.36)]) {
                        self.sewn(&flap, all, &pale, d)?;
                        let (p, seen) = t.seen(0.555, side * 0.56);
                        self.button(p, seen, 0.8, WHITE.to(ramp.at(0.9), 0.2))?;
                    }
                }
                self.flaps(d, t, all, (&ramp, Some(second.at(0.35))), &COLLAR, false)
            }
            ShirtKind::Pajama => {
                let line = second.at(0.55);
                self.threads(&[t.opening(1.0, |_| 0.12, (0.30, 1.0)), t.row(0.955, -1.0, 1.0)], line, 1.0, 0.9)?;
                self.buttoned(t, 0.12, (0.42, 1.0), (ramp.at(0.0), 0.25), &[0.56, 0.71, 0.86], (1.25, line))?;
                if let Some(pocket) = t.patch(&[(0.55, 0.40), (0.55, 0.82), (0.72, 0.80), (0.75, 0.61), (0.72, 0.42)]) {
                    self.sewn(&pocket, all, &pale, d)?;
                    self.threads(&[pocket[..2].to_vec()], line, 1.0, 1.2)?;
                }
                self.flaps(d, t, all, (&pale, Some(line)), &[(0.12, 0.02), (0.34, 0.03), (0.47, 0.14), (0.49, 0.36), (0.42, 0.58), (0.30, 0.76), (0.12, 0.80)], true)
            }
            ShirtKind::Sailor => self.sailor(d, t, all),
            ShirtKind::Cable => {
                self.hem(t, &ramp, d, all)?;
                self.threads(&[t.row(0.935, -1.0, 1.0), t.row(0.972, -1.0, 1.0)], second.at(0.45), 1.0, 1.1)?;
                self.neck(d, &ramp, 19.5, -0.4, 7.8, true)
            }
            ShirtKind::Snow => {
                self.hem(t, &ramp, d, all)?;
                self.neck(d, &ramp, 19.5, -0.6, 7.6, true)
            }
            ShirtKind::Turtleneck => {
                self.hem(t, &second, d, all)?;
                self.neck(d, &second, 18.6, -1.6, 8.4, true)?;
                self.neck(d, &second, 19.6, 2.0, 4.6, true)
            }
            ShirtKind::Dress => {
                let (from, to) = (t.like(0.62), t.like(0.72));
                self.sewn(&t.band(from, to), all, &second, d)?;
                self.flaps(d, t, all, (&second, None), &[(0.10, 0.02), (0.30, 0.02), (0.41, 0.12), (0.45, 0.30), (0.42, 0.50), (0.34, 0.68), (0.21, 0.82), (0.10, 0.86)], true)?;
                let (p, seen) = t.seen(mix(from, to, 0.5), 0.0);
                if seen > 0.15 {
                    self.bow(d, p, v(seen.max(0.3), 1.0) * 0.60, &[second, ramp], true)?;
                }
                Ok(())
            }
            ShirtKind::Thobe => self.thobe(d, t, all),
            _ => Ok(()),
        }
    }

    /// A wide collar: a square behind, and in front down to a knot.
    fn sailor(&mut self, d: &Dress, t: &Torso, all: (V2, V2)) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.shirt;
        let (white, back) = (ramp.at(0.60), behind(t));
        let square = |by: f32| {
            let (wide, low) = (0.84 - 0.085 * by, 0.60 - 0.045 * by);
            t.patch(&std::iter::once((0.0, -wide)).chain((0..=10).map(|i| (low, mix(-wide, wide, i as f32 / 10.0)))).chain([(0.0, wide)]).map(|(down, way)| (down, back + way)).collect::<Vec<_>>())
        };
        if let Some(cloth) = square(0.0) {
            self.threads(&[cloth.iter().map(|p| *p + v(-0.5, 1.2)).collect()], hex(0x1A1418), 0.14, 2.2)?;
            self.sewn(&cloth, all, &second, d)?;
            self.threads(&[square(1.0), square(1.9)].into_iter().flatten().collect::<Vec<_>>(), white, 1.0, 0.85)?;
        }
        for side in SIDES {
            let line = |corners: &[(f32, f32)]| t.patch(&corners.iter().map(|(down, way)| (*down, side * way)).collect::<Vec<_>>());
            let Some(flap) = line(&[(0.08, 0.46), (0.28, 0.26), (0.53, 0.02), (0.57, 0.16), (0.50, 0.52), (0.42, 0.84), (0.30, 1.14), (0.08, 1.30)]) else { continue };
            self.threads(&[flap.iter().map(|p| *p + v(-0.5, 1.2)).collect()], hex(0x1A1418), 0.12, 2.0)?;
            self.sewn(&flap, all, &second, d)?;
            let lines = [[(0.53, 0.14), (0.465, 0.48), (0.385, 0.77), (0.27, 1.05), (0.08, 1.20)], [(0.495, 0.13), (0.43, 0.43), (0.35, 0.69), (0.24, 0.96), (0.08, 1.10)]].iter().filter_map(|l| line(l)).collect::<Vec<_>>();
            self.threads(&lines, white, 1.0, 0.85)?;
        }
        let (p, seen) = t.seen(0.545, 0.0);
        if seen > 0.12 {
            self.bow(d, p, v(seen.max(0.25), 1.0) * 0.62, &[second, second], true)?;
        }
        Ok(())
    }

    /// A small collar that stands, and embroidery down to its breast.
    fn thobe(&mut self, d: &Dress, t: &Torso, all: (V2, V2)) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.shirt;
        let (low, thread) = (t.like(0.86), second.at(0.32));
        if let Some(front) = t.patch(&[(t.like(0.17), -0.12), (t.like(0.17), 0.12), (low - 0.02, 0.12), (low + 0.02, 0.0), (low - 0.02, -0.12)]) {
            self.sewn(&front, all, &Ramp(ramp.0.map(|c| c.to(WHITE, 0.30))), d)?;
        }
        for side in SIDES {
            let edge = t.opening(side, |_| 0.19, (t.like(0.24), low));
            self.threads(std::slice::from_ref(&edge), thread, 1.0, 0.8)?;
            // Small loops along it.
            for i in 0..11 {
                let (p, seen) = t.seen(mix(t.like(0.30), low - 0.01, i as f32 / 10.0), side * 0.245);
                if seen > 0.10 {
                    unsafe { self.dc.DrawEllipse(&windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE { point: crate::draw::painter::point(p), radiusX: 0.85 * seen.max(0.3), radiusY: 0.95 }, self.ink(thread, 1.0), 0.5, None) };
                }
            }
        }
        for down in [0.42, 0.56, 0.70] {
            let (p, seen) = t.seen(t.like(down), 0.0);
            self.button(p, seen, 1.1, second.at(0.45))?;
        }
        if let Some(pocket) = t.patch(&[(0.40, 0.46), (0.40, 0.80), (0.50, 0.78), (0.52, 0.62), (0.50, 0.47)]) {
            self.threads(&[pocket], ramp.at(0.0), 0.55, 0.55)?;
        }
        self.neck(d, &ramp, 18.8, -0.4, 6.6, false)
    }

    /// A sleeve of a shirt: what is printed on that goes on on it, and each
    /// ends in its own way.
    pub(super) fn sleeve_of(&mut self, d: &Dress, arm: &Limb, kind: ShirtKind, to: f32) -> Result<()> {
        let colors = d.doll.dye.worn.shirt;
        let [ramp, second] = colors;
        let main = if kind == ShirtKind::Raglan { second } else { ramp };
        let flat = match kind { ShirtKind::Cable | ShirtKind::Snow => 2.9, ShirtKind::Turtleneck | ShirtKind::Hero => 2.0, _ => 2.3 };
        // Those of a dress are puffed, those of a thobe wide at the hand.
        let fat = |t: f32| match kind {
            ShirtKind::Dress => 1.7 + 3.4 * (PI * ((t + 0.12) / (to + 0.12)).clamp(0.0, 1.0)).sin().max(0.0).powf(0.7),
            ShirtKind::Thobe => 2.0 + 1.5 * smooth(0.3, 1.0, t),
            _ => flat,
        };
        self.tube(arm, (-1.0, to), &fat, &main, d)?;
        let printed = matches!(kind, ShirtKind::Dots | ShirtKind::Camo | ShirtKind::Hawaii | ShirtKind::Checked | ShirtKind::Pajama | ShirtKind::Snow | ShirtKind::Cable | ShirtKind::Turtleneck);
        if printed {
            let on = sleeve_cloth(arm, flat, to);
            let round = (arm.long() * (to + arm.cap()), (arm.width(0.4) + flat) * TAU);
            let edge = arm.edge_by(-1.0, to, |t, w| if t < 0.0 { w * (1.0 + flat / arm.width(0.0)) } else { w + flat });
            let shape = self.corners(&edge, true)?;
            self.within(&shape, bounds(&edge), |me| {
                match kind {
                    ShirtKind::Dots => me.marks(&on, &[(Mark::Dot, second.at(0.60))], 2.3, v(9.6, 7.4), d)?,
                    ShirtKind::Camo => me.spots(&on, &[second.at(0.42), ramp.at(0.84), second.at(0.5).to(ramp.at(0.1), 0.55), second.at(0.10)], 4.2, 5)?,
                    ShirtKind::Hawaii => me.blossoms(&on, round, &colors, d)?,
                    ShirtKind::Checked => me.checks(&on, second.at(0.30), ramp.at(1.0).to(WHITE, 0.5), 8.0)?,
                    ShirtKind::Pajama => me.marks(&on, &[(Mark::Star, second.at(0.58)), (Mark::Moon, second.at(0.58))], 2.2, v(10.4, 8.0), d)?,
                    ShirtKind::Cable => {
                        me.columns(&on, ramp.at(0.0), 0.30, 3.2, 0.8)?;
                        me.braid(&on, round.0, 0.0, 3.6, &ramp)?;
                    }
                    ShirtKind::Turtleneck => me.columns(&on, ramp.at(0.0).times(0.8), 0.55, 4.2, 0.9)?,
                    ShirtKind::Snow => {
                        let flake = me.mark_line(Mark::Flake)?;
                        for (down, way, r) in [(0.52, 0.0, 4.4), (0.52, 1.25, 4.4), (0.52, -1.25, 4.4)] {
                            if let Some(flat) = on.spot(down, way, r) {
                                me.mark(Mark::Flake, flake.as_ref(), second.at(0.62), &flat, d);
                            }
                        }
                        me.threads(&[on.row(0.36), on.row(0.68)], second.at(0.62), 1.0, 1.0)?;
                        me.threads(&stitches(arm, arm.width(0.5) + 2.0, (0.02, 0.86), 2.6), ramp.at(0.0).times(0.8), 0.24, 0.55)?;
                    }
                    _ => {}
                }
                // As round as the arm in it.
                for i in 0..7 {
                    unsafe { me.dc.DrawGeometry(&shape, me.ink(ramp.at(0.0).times(0.55), 0.03 + i as f32 * 0.006), 7.0 * (1.0 - i as f32 / 7.6), &me.round) };
                }
                Ok(())
            })?;
        }
        let edge = |me: &mut Self, from: f32, ramp: &Ramp| me.tube(arm, (from, to), &|t| fat(t) + 0.3, ramp, d);
        let across = |t: f32| { let (p, way) = arm.at(t); let side = way.side() * (arm.width(t) + fat(t)); vec![p - side, p - side * 0.4 + way * 0.8, p + side * 0.4 + way * 0.8, p + side] };
        match kind {
            ShirtKind::Star | ShirtKind::Smile | ShirtKind::Apricot | ShirtKind::Rainbow | ShirtKind::Dots => edge(self, to - 0.06, &second),
            ShirtKind::Camo | ShirtKind::Hawaii => self.threads(&[across(to - 0.05)], ramp.at(0.0), 0.6, 0.6),
            ShirtKind::Raglan => edge(self, to - 0.09, &ramp),
            ShirtKind::Polo => {
                self.rib(d, arm, (to - 0.10, to), &second)?;
                self.threads(&[across(to - 0.05)], ramp.at(0.45), 1.0, 0.8)
            }
            ShirtKind::Football => {
                edge(self, to - 0.10, &second)?;
                self.threads(&[across(to - 0.17)], second.at(0.5), 1.0, 1.0)
            }
            ShirtKind::Hero => {
                self.tube(arm, (to - 0.16, to), &|t| 2.0 + 1.3 * smooth(to, to - 0.16, t), &second, d)?;
                self.threads(&[across(to - 0.13)], second.at(0.0), 0.5, 0.6)
            }
            ShirtKind::Sailor => {
                edge(self, to - 0.17, &second)?;
                self.threads(&[across(to - 0.12), across(to - 0.05)], ramp.at(0.6), 1.0, 0.85)
            }
            ShirtKind::Checked => {
                let pale = Ramp(ramp.0.map(|c| c.to(ramp.at(1.0), 0.35)));
                edge(self, 0.86, &pale)?;
                let (p, way) = arm.at(0.915);
                self.button(p + way.side() * (arm.width(0.915) * 0.45), 1.0, 0.85, WHITE.to(ramp.at(0.9), 0.2))
            }
            ShirtKind::Cable => {
                self.rib(d, arm, (0.86, to), &ramp)?;
                self.threads(&[across(0.895), across(0.935)], second.at(0.45), 1.0, 1.0)
            }
            ShirtKind::Snow => self.rib(d, arm, (0.87, to), &ramp),
            ShirtKind::Turtleneck => self.rib(d, arm, (0.86, to), &second),
            ShirtKind::Pajama => {
                edge(self, 0.86, &Ramp(ramp.0.map(|c| c.to(ramp.at(1.0), 0.35))))?;
                self.threads(&[across(0.86)], second.at(0.55), 1.0, 0.9)
            }
            ShirtKind::Dress => self.tube(arm, (to - 0.07, to + 0.01), &|_| 1.9, &second, d),
            ShirtKind::Thobe => self.threads(&[across(0.86), across(0.90)], second.at(0.32), 0.9, 0.6),
            _ => Ok(()),
        }
    }
}
