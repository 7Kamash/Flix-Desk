//! What the air fills above it when it falls from high up: a parachute, a wing,
//! a kite, an umbrella, a blanket and a leaf.
use super::chutes::{soft, Flight};
use super::painter::{placed, Painter};
use crate::body::shape::Limb;
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{FRAC_PI_2, PI};
use windows::core::Result;
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFFFF);
const CORD: Rgb = hex(0x6B5F6C);
const WOOD: Rgb = hex(0xB07A45);

/// A round sail from its top to its rim. From below one sees into it: then the
/// near side of its rim is higher than the far one, by `rim`.
#[derive(Clone, Copy)]
struct Canopy {
    half: V2,
    rim: f32,
    /// How far its hem goes up between two ribs.
    bow: f32,
    parts: usize,
}

impl Canopy {
    fn to(&self, o: &Canopy, t: f32) -> Canopy {
        Canopy { half: self.half.to(o.half, t), rim: mix(self.rim, o.rim, t), bow: mix(self.bow, o.bow, t), ..*self }
    }

    /// Where a rib of it is around it, or what is between two of them.
    fn way(&self, rib: f32) -> f32 {
        (rib / self.parts as f32 - 0.5) * PI
    }

    /// From its top (0) to its rim (1).
    fn at(&self, rib: f32, t: f32) -> V2 {
        let ((s, c), (far, up)) = (self.way(rib).sin_cos(), (t * FRAC_PI_2).sin_cos());
        v(self.half.x * s * far, -self.half.y * up - self.rim * c * far)
    }

    fn rib(&self, rib: f32, from: f32, to: f32) -> impl DoubleEndedIterator<Item = V2> + '_ {
        (0..=12).map(move |k| self.at(rib, mix(from, to, k as f32 / 12.0)))
    }

    /// The hem from one rib to the next, on the near side (1) or the far one.
    fn hem(&self, i: usize, side: f32) -> impl DoubleEndedIterator<Item = V2> + '_ {
        (0..=8).map(move |k| {
            let k = k as f32 / 8.0;
            let p = self.at(i as f32 + k, 1.0);
            v(p.x, p.y * side - self.bow * (1.0 - (k * 2.0 - 1.0).powi(2)))
        })
    }
}

/// The line around a part of a sheet, from one place across it to another, and
/// along it.
pub(super) fn piece(at: &dyn Fn(f32, f32) -> V2, (a, b): (f32, f32), (c, d): (f32, f32)) -> Vec<V2> {
    const N: usize = 9;
    let k = |i: usize, from: f32, to: f32| mix(from, to, i as f32 / N as f32);
    (0..N).map(|i| at(k(i, a, b), c)).chain((0..N).map(|i| at(b, k(i, c, d)))).chain((0..N).map(|i| at(k(i, b, a), d))).chain((0..N).map(|i| at(a, k(i, d, c)))).collect()
}

/// A place along a limb, and across it from -1 to 1.
fn across(limb: &Limb, t: f32, side: f32) -> V2 {
    let (at, way) = limb.at(t);
    at + way.side() * (side * limb.width(t))
}

impl Painter {
    /// What one sees of its inside.
    fn lining(&mut self, c: &Canopy, paint: &[Ramp; 2]) -> Result<()> {
        if c.rim < 0.5 {
            return Ok(());
        }
        for i in 0..c.parts {
            let part = self.corners(&c.hem(i, 1.0).chain(c.hem(i, -1.0).rev()).collect::<Vec<_>>(), true)?;
            unsafe {
                self.dc.DrawGeometry(&part, self.ink(paint[0].at(0.0).times(0.62), 1.0), 1.6, &self.round);
                self.dc.FillGeometry(&part, self.ink(paint[i % 2].at(0.05).times(0.80), 1.0), None);
            }
        }
        Ok(())
    }

    /// Its parts, in both colors by turns.
    fn canopy(&mut self, c: &Canopy, paint: &[Ramp; 2]) -> Result<()> {
        let n = c.parts;
        let whole: Vec<V2> = c.rib(0.0, 0.0, 1.0).chain((0..n).flat_map(|i| c.hem(i, 1.0).collect::<Vec<_>>())).chain(c.rib(n as f32, 0.0, 1.0).rev()).collect();
        let (all, dark) = (bounds(&whole), paint[0].at(0.0).times(0.70));
        let shape = self.corners(&whole, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.2, &self.round) };
        for i in 0..n {
            let from = i as f32;
            let part = self.corners(&c.rib(from, 0.0, 1.0).chain(c.hem(i, 1.0)).chain(c.rib(from + 1.0, 0.0, 1.0).rev()).collect::<Vec<_>>(), true)?;
            self.airy(&part, all, &paint[i % 2])?;
            // Each of them is round for itself.
            let light = self.corners(&c.rib(from + 0.42, 0.10, 0.97).chain(c.rib(from + 0.78, 0.10, 0.97).rev()).collect::<Vec<_>>(), true)?;
            let shade = self.corners(&c.rib(from, 0.0, 1.0).chain(c.rib(from + 0.24, 0.0, 1.0).rev()).collect::<Vec<_>>(), true)?;
            unsafe {
                self.dc.FillGeometry(&light, self.ink(WHITE, 0.16), None);
                self.dc.FillGeometry(&shade, self.ink(paint[i % 2].at(0.0), 0.16), None);
            }
        }
        let ribs: Vec<Vec<V2>> = (1..n).map(|i| c.rib(i as f32, 0.0, 1.0).collect()).collect();
        self.threads(&ribs, dark, 0.65, 0.8)
    }

    /// Orange and white, with many cords.
    pub(super) fn parachute(&mut self, f: &Flight) -> Result<()> {
        if !f.is_cloth_here() {
            return Ok(());
        }
        let (out, k, on) = (f.c.out, f.open, f.on);
        let breath = 1.0 + 0.012 * (f.s.clock * 3.4).sin();
        let air = Canopy { half: v(mix(8.0, 66.0, k) * breath, mix(60.0, 47.0, k) * out), rim: mix(0.6, 12.0, k), bow: mix(0.3, 4.4, k), parts: 7 };
        let worn = Canopy { half: v(45.0, 46.0 * f.higher()), rim: mix(-8.0, 17.0, f.lifts), bow: mix(-1.6, 1.0, f.lifts), parts: 7 };
        let turn = (-0.30 * f.c.swing + (1.0 - k.min(1.0)) * 0.13 * (f.s.clock * 23.0).sin()) * (1.0 - on);
        let up = f.middle() + v(0.0, -mix(20.0, 88.0, k) * out).turned(turn);
        let at = up.to(v(0.0, -61.0 - 9.0 * f.lifts) + f.head(), on);
        let (sail, whole) = (air.to(&worn, on), f.put_by());
        let there = placed(at, turn, v(1.0, 1.0), &whole);
        // They hang from both sides of the rim, and lie there loose when it is
        // down.
        let ties = 1.0 - smooth(0.05, 0.40, f.down);
        let cord = |p: V2| {
            let (from, to) = (at + p.turned(turn), f.hands[(p.x > 0.0) as usize] + v(0.0, -3.0));
            soft(&[from, from.to(to, 0.55) + v(p.x.signum() * 16.0, 14.0) * on, to])
        };
        let near: Vec<Vec<V2>> = (0..=sail.parts).map(|i| cord(sail.at(i as f32, 1.0))).collect();
        let far: Vec<Vec<V2>> = (1..sail.parts).map(|i| { let p = sail.at(i as f32, 1.0); cord(v(p.x, -p.y)) }).collect();
        unsafe { self.dc.SetTransform(&there) };
        self.lining(&sail, &f.paint)?;
        if ties > 0.0 {
            unsafe { self.dc.SetTransform(&whole) };
            self.threads(&far, CORD, 0.62 * ties, 0.6)?;
            self.threads(&near, CORD, 0.95 * ties, 0.8)?;
        }
        unsafe { self.dc.SetTransform(&there) };
        self.canopy(&sail, &f.paint)?;
        // A small hole on top lets the air out.
        let top = sail.at(0.0, 0.0);
        self.oval(top + v(0.0, 1.4), v(6.4, 2.4) * mix(0.4, 1.0, k.min(1.0)), f.paint[0].at(0.0).times(0.55));
        self.oval(top + v(0.0, 2.0), v(5.0, 1.6) * mix(0.4, 1.0, k.min(1.0)), f.paint[1].at(0.30));
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// A long wing of many cells. When it is down it is pulled in.
    pub(super) fn glider(&mut self, f: &Flight) -> Result<()> {
        const WING: [(V2, f32); 7] = [(v(-95.0, -54.0), 5.4), (v(-75.0, -84.0), 10.0), (v(-39.0, -103.0), 13.4), (v(0.0, -109.0), 14.6), (v(39.0, -103.0), 13.4), (v(75.0, -84.0), 10.0), (v(95.0, -54.0), 5.4)];
        const DOWN: [(V2, f32); 7] = [(v(-64.0, -20.0), 6.0), (v(-52.0, -44.0), 11.0), (v(-27.0, -36.0), 12.0), (v(0.0, -58.0), 13.0), (v(27.0, -38.0), 12.0), (v(52.0, -46.0), 11.0), (v(64.0, -20.0), 6.0)];
        const CELLS: usize = 14;
        let (sinks, pulled) = (smooth(0.0, 0.42, f.down), smooth(0.40, 1.20, f.down));
        if f.ahead || f.c.out <= 0.0 || pulled >= 1.0 {
            return Ok(());
        }
        let (k, middle) = (f.open, f.middle());
        let turn = -0.35 * f.c.swing;
        let points: Vec<(V2, f32)> = (0..7).map(|i| {
            let far = i as f32 / 6.0;
            let strip = v(f.flutter(-100.0 * far) + 3.0 * (far * 9.0).sin(), -8.0 - 98.0 * far) * f.c.out;
            let air = middle + strip.to(WING[i].0 + v(0.0, 1.4 * (f.s.clock * 5.0 + i as f32 * 1.4).sin()), k).turned(turn);
            // To its back, a piece with each pull.
            let ground = DOWN[i].0.to(v(0.0, -42.0), pulled);
            (air.to(ground, sinks), mix(mix(1.5 + 5.0 * (far * PI).sin(), WING[i].1, k), DOWN[i].1, sinks) * mix(1.0, 0.45, pulled))
        }).collect();
        let wing = Limb::new(&points.iter().map(|p| p.0).collect::<Vec<_>>(), &points.iter().map(|p| p.1).collect::<Vec<_>>());
        unsafe { self.dc.SetTransform(&f.whole) };
        // Its cords go to two handles.
        let shown = (1.0 - sinks) * smooth(0.10, 0.45, k);
        if shown > 0.0 {
            let grip = |i: usize| f.hands[i] + v(0.0, -9.0);
            let lines: Vec<Vec<V2>> = (0..10).map(|i| { let t = 0.02 + i as f32 / 9.0 * 0.96; vec![across(&wing, t, 0.85), grip((i > 4) as usize)] }).collect();
            self.threads(&lines, CORD, 0.95 * shown, 0.75)?;
            for i in 0..2 {
                let hand = f.hands[i];
                self.stroke(&[grip(i), hand], f.paint[1].at(0.10).times(0.70), shown, 3.6)?;
                self.stroke(&[grip(i), hand], f.paint[1].at(0.55), shown, 2.2)?;
            }
        }
        // Both ends are round.
        let tip = |t: f32, out: f32| { let ((at, way), wide) = (wing.at(t), wing.width(t)); (0..=8).map(move |i| { let (s, c) = (i as f32 / 8.0 * PI).sin_cos(); at + way * (out * s * wide * 0.9) - way.side() * (c * out * wide) }) };
        let edge = |side: f32| (0..=36).map(move |i| i as f32 / 36.0).map(move |t| (t, side));
        let whole: Vec<V2> = edge(-1.0).map(|(t, s)| across(&wing, t, s)).chain(tip(1.0, 1.0)).chain(edge(1.0).rev().map(|(t, s)| across(&wing, t, s))).chain(tip(0.0, -1.0)).collect();
        let (all, dark) = (bounds(&whole), f.paint[0].at(0.0).times(0.72));
        let shape = self.corners(&whole, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.2, &self.round) };
        self.airy(&shape, all, &f.paint[0])?;
        let strip = |(a, b): (f32, f32), (c, d): (f32, f32)| piece(&|t, s| across(&wing, t, s), (a, b), (c, d));
        let cell = |i: usize| i as f32 / CELLS as f32;
        // The tips and an arrow in the middle have the second color.
        for (a, b, c, d) in [(cell(0), cell(2), -1.0, 1.0), (cell(12), cell(14), -1.0, 1.0), (cell(3), cell(11), -0.62, -0.18)] {
            let part = self.corners(&strip((a, b), (c, d)), true)?;
            self.airy(&part, all, &f.paint[1])?;
        }
        // Below it is in the shade, and each cell is open in front.
        let low = self.corners(&strip((0.0, 1.0), (0.30, 1.0)), true)?;
        let high = self.corners(&strip((0.03, 0.97), (-0.93, -0.72)), true)?;
        unsafe {
            self.dc.FillGeometry(&low, self.ink(dark.times(0.6), 0.26), None);
            self.dc.FillGeometry(&high, self.ink(WHITE, 0.28), None);
        }
        let ribs: Vec<Vec<V2>> = (1..CELLS).map(|i| (0..=4).map(|n| across(&wing, cell(i), n as f32 * 0.5 - 1.0)).collect()).collect();
        self.threads(&ribs, dark, 0.60, 0.8)?;
        let mouths: Vec<Vec<V2>> = (1..CELLS - 1).map(|i| [0.24, 0.5, 0.76].map(|k| across(&wing, mix(cell(i), cell(i + 1), k), 0.52)).to_vec()).collect();
        self.threads(&mouths, dark.times(0.5), 0.62 * k.min(1.0), 2.4)?;
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// Four fields on two sticks, with ribbons, and below it a bar.
    pub(super) fn kite(&mut self, f: &Flight) -> Result<()> {
        if f.ahead || f.c.out <= 0.0 {
            return Ok(());
        }
        // It flies on alone once it is down, and when its cords break.
        let alone = f.down.max(f.failed);
        let shown = if f.failed > 0.0 { smooth(1.1, 0.6, alone) } else { smooth(1.05, 0.50, alone) };
        if shown <= 0.0 {
            return Ok(());
        }
        let (k, middle) = (if f.failed > 0.0 { f.open.max(0.75) } else { f.open }, f.middle());
        let turn = -0.35 * f.c.swing + 0.06 * (f.s.clock * 3.1).sin() + alone * if f.failed > 0.0 { 5.0 } else { 0.7 };
        let off = if f.failed > 0.0 { v(26.0 * alone, -170.0 * alone) } else { v(20.0 * alone + 60.0 * alone * alone, -26.0 * alone - 88.0 * alone * alone) };
        let half = v(mix(6.0, 58.0, k), mix(40.0, 51.0, k) * f.c.out);
        let at = middle + v(0.0, -mix(44.0, 63.0, k) * f.c.out).turned(-0.35 * f.c.swing) + off;
        // The bar stays in its hands when the cords break.
        let bar = |x: f32| (middle + v(x, 0.0) + if f.failed > 0.0 { v(0.0, 0.0) } else { off } - at).turned(-turn);
        let there = placed(at, turn, v(1.0, 1.0), &f.whole);
        unsafe { self.dc.SetTransform(&there) };
        self.faded(shown, v(170.0, 170.0), |me| {
            let corner = [v(0.0, -half.y), v(half.x, -half.y * 0.14), v(0.0, half.y), v(-half.x, -half.y * 0.14)];
            let heart = v(0.0, -half.y * 0.14 - 4.0 * k);
            if f.failed <= 0.0 {
                let ends = [corner[3].to(corner[2], 0.35), corner[1].to(corner[2], 0.35)];
                me.threads(&[vec![ends[0], bar(-36.0)], vec![ends[1], bar(36.0)], vec![heart, bar(-36.0)], vec![heart, bar(36.0)]], CORD, 0.95, 0.8)?;
            }
            // Ribbons with bows, that the wind blows up.
            for (n, side) in [(3, -1.0f32), (1, 1.0)] {
                let ribbon: Vec<V2> = (0..=7).map(|i| { let i = i as f32; corner[n] + v(side * (2.6 * i + 3.4 * (f.s.clock * 9.0 + i * 1.15 + side).sin() * (i * 0.3).min(1.0)), -6.6 * i) * k.min(1.0) }).collect();
                me.stroke(&ribbon, f.paint[1].at(0.0).times(0.75), 1.0, 2.6)?;
                me.stroke(&ribbon, f.paint[1].at(0.55), 1.0, 1.4)?;
                for i in [2usize, 4, 6] {
                    let way = (ribbon[i + 1] - ribbon[i - 1]).unit().side();
                    let (p, up) = (ribbon[i], way.side());
                    let bow = me.corners(&[p, p + (way * 6.4 + up * 3.4) * k, p + (way * 6.4 - up * 3.4) * k, p, p - (way * 6.4 + up * 3.4) * k, p - (way * 6.4 - up * 3.4) * k], true)?;
                    me.sticker(&bow, f.paint[0].at(0.55), 1.0, 0.6);
                }
            }
            // Its edges are drawn in a little by the wind.
            let side = |a: V2, b: V2| (0..=8).map(move |i| { let t = i as f32 / 8.0; a.to(b, t) * (1.0 - 0.07 * (1.0 - (t * 2.0 - 1.0).powi(2))) });
            let whole: Vec<V2> = (0..4).flat_map(|i| side(corner[i], corner[(i + 1) % 4]).collect::<Vec<_>>()).collect();
            let (all, dark) = (bounds(&whole), f.paint[0].at(0.0).times(0.70));
            let shape = me.corners(&whole, true)?;
            unsafe { me.dc.DrawGeometry(&shape, me.ink(dark, 1.0), 2.4, &me.round) };
            for i in 0..4 {
                let field = me.corners(&std::iter::once(heart).chain(side(corner[i], corner[(i + 1) % 4])).collect::<Vec<_>>(), true)?;
                me.airy(&field, all, &f.paint[i % 2])?;
                // Those below look down.
                unsafe { me.dc.FillGeometry(&field, me.ink(dark.times(0.6), [0.0, 0.17, 0.24, 0.08][i]), None) };
            }
            for (wide, color) in [(2.9, WOOD.times(0.50)), (1.7, WOOD)] {
                me.stroke(&[corner[0], heart, corner[2]], color, 1.0, wide)?;
                me.stroke(&[corner[3], heart, corner[1]], color, 1.0, wide)?;
            }
            if f.failed <= 0.0 {
                me.bar(bar(-41.0), bar(41.0), f)?;
            }
            Ok(())
        })?;
        unsafe { self.dc.SetTransform(&f.whole) };
        if f.failed > 0.0 {
            // What is left of it.
            let loose = |x: f32| (0..=6).map(|i| { let i = i as f32; middle + v(x + 2.4 * (f.s.clock * 21.0 + i).sin() * i * 0.3, -5.0 * i) }).collect::<Vec<_>>();
            self.threads(&[loose(-36.0), loose(36.0)], CORD, 0.95, 0.8)?;
            self.bar(middle + v(-41.0, 0.0), middle + v(41.0, 0.0), f)?;
        }
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    fn bar(&mut self, from: V2, to: V2, f: &Flight) -> Result<()> {
        for (wide, color, a, b) in [(5.4, WOOD.times(0.48), 0.0, 1.0), (4.0, WOOD, 0.0, 1.0), (1.2, WOOD.to(WHITE, 0.45), 0.02, 0.98), (5.4, f.paint[0].at(0.05), 0.0, 0.07), (5.4, f.paint[0].at(0.05), 0.93, 1.0), (4.0, f.paint[0].at(0.55), 0.0, 0.07), (4.0, f.paint[0].at(0.55), 0.93, 1.0)] {
            self.stroke(&[from.to(to, a), from.to(to, b)], color, 1.0, wide)?;
        }
        Ok(())
    }

    /// One hand has it, and it stays upright when the creature swings. A gust
    /// can turn it over.
    pub(super) fn parasol(&mut self, f: &Flight) -> Result<()> {
        let (closes, away) = (smooth(0.35, 0.60, f.down), smooth(0.74, 1.04, f.down));
        if f.ahead || f.c.out <= 0.0 || away >= 1.0 {
            return Ok(());
        }
        let hand = f.hands[1];
        let k = if f.failed > 0.0 { f.open.max(0.92) } else { f.open } * (1.0 - closes);
        let turns_over = smooth(0.0, 0.16, f.failed);
        let shakes = if f.failed > 0.0 { 0.10 * (f.s.clock * 31.0).sin() } else { 0.0 };
        let turn = mix(-0.72 * f.s.pose.lean, 0.14, closes) + shakes;
        // In its hand, from the handle to the top.
        let there = placed(hand, turn, v(1.0, 1.0) * (f.c.out * mix(1.0, 0.35, away)), &f.whole);
        unsafe { self.dc.SetTransform(&there) };
        const LONG: f32 = 82.0;
        let sail = Canopy { half: v(mix(5.0, 62.0, k), mix(60.0, mix(34.0, -24.0, turns_over), k)), rim: mix(0.6, 8.0, k), bow: mix(0.2, 5.0, k), parts: 5 };
        let rim = v(0.0, -mix(LONG - 62.0, LONG - 36.0, k));
        let low = 11.0;
        let handle: Vec<V2> = (0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * PI).sin_cos(); v(4.2 - 4.2 * c, low + 4.2 * s) }).collect();
        let wood = f.paint[1];
        unsafe { self.dc.SetTransform(&placed(rim, 0.0, v(1.0, 1.0), &there)) };
        self.lining(&sail, &f.paint)?;
        unsafe { self.dc.SetTransform(&there) };
        for (wide, color) in [(3.0, wood.at(0.0).times(0.70)), (1.9, wood.at(0.42)), (0.6, wood.at(0.90))] {
            self.stroke(&[v(0.0, low), v(0.0, -LONG + 4.0)], color, 1.0, wide)?;
            self.stroke(&handle, color, 1.0, wide * 1.35)?;
        }
        unsafe { self.dc.SetTransform(&placed(rim, 0.0, v(1.0, 1.0), &there)) };
        self.canopy(&sail, &f.paint)?;
        for i in 0..=sail.parts {
            self.oval(sail.at(i as f32, 1.0) + v(0.0, 0.7), v(1.3, 1.3), wood.at(0.10).times(0.8));
        }
        let top = v(0.0, -sail.half.y.max(20.0) - 2.0);
        self.oval(top, v(1.9, 3.4), wood.at(0.0).times(0.7));
        self.oval(top + v(0.3, -0.3), v(1.1, 2.4), wood.at(0.60));
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// Checked, with fringes. It has two corners of it in its hands.
    pub(super) fn blanket(&mut self, f: &Flight) -> Result<()> {
        if !f.is_cloth_here() {
            return Ok(());
        }
        let (k, on, clock) = (f.open, f.on, f.s.clock);
        let ([left, right], middle) = (f.hands, f.middle());
        let turn = -0.42 * f.c.swing;
        let wide = (right - left).len() * 0.5;
        let hill = |p: f32| (1.0 - (p * 2.0 - 1.0).powi(2)).max(0.0);
        // Four lines, and what is between them follows. In the air the near one
        // goes from hand to hand; on the head it is the hem in front.
        let between = |n: &dyn Fn(f32) -> V2, o: &dyn Fn(f32) -> V2, bulge: &dyn Fn(f32) -> f32, p: f32, q: f32| {
            let (a, b, c, d) = (n(0.0), n(1.0), o(0.0), o(1.0));
            let side = |from: V2, to: V2, s: f32| from.to(to, q) + v(s * bulge(q), 0.0);
            n(p) * (1.0 - q) + o(p) * q + side(a, c, -1.0) * (1.0 - p) + side(b, d, 1.0) * p - a.to(b, p) * (1.0 - q) - c.to(d, p) * q
        };
        let ends = |p: f32| (p * 2.0 - 1.0) * wide;
        let near = |p: f32| v(ends(p) * mix(0.16, 1.0, k), -36.0 * k * hill(p).powf(0.62));
        let far = |p: f32| v((p * 2.0 - 1.0) * mix(9.0, 53.0, k), -mix(104.0, 102.0, k) - 11.0 * k * hill(p));
        let lifts = f.lifts;
        let front = |p: f32| v((p * 2.0 - 1.0) * 46.0, -45.0 - 13.0 * lifts + (mix(7.0, -24.0, lifts) + 1.6 * (p * 17.0).sin() * (1.0 - lifts)) * hill(p).sqrt());
        let top = |p: f32| v((p * 2.0 - 1.0) * 35.0, -93.0 - 15.0 * hill(p).sqrt() * f.higher() - 6.0 * lifts);
        let at = |p: f32, q: f32| {
            let wave = v(1.0 * (clock * 9.0 + p * 7.0 + q * 5.0).sin(), 1.3 * (clock * 8.0 + p * 9.0 - q * 4.0).sin());
            let air = between(&near, &far, &|q| 21.0 * k * (q * PI).sin().max(0.0).powf(0.8), p, q) + v(f.flutter(-100.0 * q) * (1.0 - k.min(1.0)), 0.0);
            let air = middle + (air * f.c.out + wave * k).turned(turn);
            air.to(between(&front, &top, &|q| 5.0 * (q * PI).sin(), p, q) + f.head(), on)
        };
        let whole = f.put_by();
        unsafe { self.dc.SetTransform(&whole) };
        let (all, dark) = (piece(&at, (0.0, 1.0), (0.0, 1.0)), f.paint[0].at(0.0).times(0.66));
        if f.c.down.is_none() && k > 0.05 {
            // Its other side, seen from below.
            let low: Vec<V2> = (0..=14).map(|i| at(i as f32 / 14.0, 0.0)).chain((0..=14).rev().map(|i| { let p = i as f32 / 14.0; left.to(right, p) + v(0.0, -9.0 * k * hill(p)) })).collect();
            let inside = self.corners(&low, true)?;
            unsafe { self.dc.FillGeometry(&inside, self.ink(f.paint[0].at(0.0).times(0.62), 1.0), None) };
        }
        // Fringes along the far edge; and along the hem, once that hangs.
        let fringe = |q: f32, long: f32| -> Vec<Vec<V2>> { (0..=20).map(|i| { let p = i as f32 / 20.0; let (a, b) = (at(p, q), at(p, 0.5)); let way = (a - b).unit(); vec![a, a + way * (long * 0.55) + v(0.5 * (clock * 13.0 + p * 21.0).sin(), 0.0), a + way * long + v(1.5 * (clock * 13.0 + p * 21.0 + 1.0).sin() * (1.0 - on), 0.0)] }).collect() };
        for (q, long) in [(1.0, 7.5 * (1.0 - on) * k.min(1.0)), (0.0, 6.5 * on)] {
            if long > 0.4 {
                let threads = fringe(q, long);
                self.threads(&threads, dark, 1.0, 2.8)?;
                self.threads(&threads, f.paint[1].at(0.55), 1.0, 1.6)?;
            }
        }
        let shape = self.corners(&all, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.2, &self.round) };
        let bounds = bounds(&all);
        self.airy(&shape, bounds, &f.paint[0])?;
        // Bands both ways: where they cross, both are seen.
        const BANDS: usize = 5;
        for i in 0..BANDS {
            let (a, b) = ((i as f32 + 0.27) / BANDS as f32, (i as f32 + 0.73) / BANDS as f32);
            for band in [piece(&at, (a, b), (0.0, 1.0)), piece(&at, (0.0, 1.0), (a, b))] {
                let band = self.corners(&band, true)?;
                unsafe { self.dc.FillGeometry(&band, self.ink(f.paint[1].at(0.55), 0.50), None) };
            }
        }
        let thin: Vec<Vec<V2>> = (0..BANDS).flat_map(|i| { let a = i as f32 / BANDS as f32; [(0..=9).map(|n| at(a, n as f32 / 9.0)).collect(), (0..=9).map(|n| at(n as f32 / 9.0, a)).collect::<Vec<_>>()] }).collect();
        self.threads(&thin, f.paint[1].at(0.55), 0.75, 0.9)?;
        let shade = self.along(v(bounds.1.x, bounds.0.y), v(bounds.0.x, bounds.1.y), &Matrix3x2::identity(), &[(0.0, WHITE, 0.16), (0.40, WHITE, 0.0), (0.55, dark, 0.0), (1.0, dark, 0.46)])?;
        unsafe {
            self.dc.FillGeometry(&shape, &shade, None);
            self.dc.SetTransform(f.view);
        }
        Ok(())
    }

    /// It is bent over it, with its stem in one hand and its tip in the other,
    /// and somebody small comes along.
    pub(super) fn leaf(&mut self, f: &Flight) -> Result<()> {
        if !f.is_cloth_here() {
            return Ok(());
        }
        const OPEN: [(V2, f32); 7] = [(v(-41.0, 0.0), 0.4), (v(-58.0, -36.0), 14.0), (v(-38.0, -72.0), 23.0), (v(0.0, -87.0), 26.0), (v(39.0, -73.0), 23.0), (v(60.0, -37.0), 13.0), (v(41.0, 0.0), 0.3)];
        const WORN: [(V2, f32); 7] = [(v(-52.0, -50.0), 0.4), (v(-48.0, -74.0), 13.0), (v(-28.0, -92.0), 20.0), (v(0.0, -96.0), 22.0), (v(28.0, -92.0), 20.0), (v(48.0, -73.0), 13.0), (v(54.0, -46.0), 0.3)];
        let (k, on, clock) = (f.open, f.on, f.s.clock);
        let (middle, turn) = (f.middle(), -0.30 * f.c.swing);
        let torn = smooth(0.0, 0.22, f.failed);
        let whole = f.put_by();
        unsafe { self.dc.SetTransform(&whole) };
        let points: Vec<(V2, f32)> = (0..7).map(|i| {
            let far = i as f32 / 6.0;
            let strip = v(f.flutter(-96.0 * far) + 2.0 * (far * 7.0).sin(), -96.0 * far) * f.c.out;
            let full = OPEN[i].0 + v(1.0, 1.4) * (clock * 6.0 + i as f32 * 1.7).sin() * (i % 6 != 0) as u8 as f32;
            // Its ends are in the hands, wherever those are.
            let air = if i == 0 { f.hands[1].to(f.hands[0], f.c.held * k.min(1.0)) } else if i == 6 { (middle + strip).to(f.hands[1], k.min(1.0)) } else { middle + strip.to(full, k).turned(turn) };
            let lies = v(WORN[i].0.x, -50.0 + (WORN[i].0.y + 50.0) * f.higher() - 15.0 * f.lifts * (1.0 - (far * 2.0 - 1.0).powi(2))) + f.head();
            (air.to(lies, on), mix(mix(0.4 + 6.0 * (far * PI).sin(), OPEN[i].1, k), WORN[i].1 * mix(1.0, 0.72, f.lifts), on))
        }).collect();
        if torn > 0.0 {
            // Half of it in each hand.
            for (i, side) in [(0usize, -1.0f32), (1, 1.0)] {
                let hand = f.hands[i];
                let half: Vec<(V2, f32)> = (0..4).map(|n| { let whole = points[if i == 0 { n } else { 6 - n }]; let far = n as f32 / 3.0; let up = hand + v(side * 9.0 * far + 4.0 * far * (clock * 24.0 + far * 4.0 + side).sin(), -58.0 * far); (whole.0.to(up, torn), whole.1 * mix(1.0, 0.62, torn)) }).collect();
                self.blade(&half, f, side, true)?;
            }
            return Ok(());
        }
        // The stem looks out of its hand.
        let (root, way) = (points[0].0, (points[0].0 - points[1].0).unit());
        let stem = [root - way * 5.0, root + way * 7.0, root + way * 13.0 + v(-4.0, 0.0)];
        self.stroke(&stem, f.paint[1].at(0.0).times(0.62), 1.0, 4.6)?;
        self.stroke(&stem, f.paint[1].at(0.45), 1.0, 3.0)?;
        self.blade(&points, f, 1.0, false)?;
        self.beetle(&points, f, &whole)?;
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// A leaf along these places; torn, it has no tip.
    fn blade(&mut self, points: &[(V2, f32)], f: &Flight, side: f32, torn: bool) -> Result<()> {
        let limb = Limb::new(&points.iter().map(|p| p.0).collect::<Vec<_>>(), &points.iter().map(|p| p.1).collect::<Vec<_>>());
        let edge = |s: f32| -> Vec<V2> { (0..=40).map(|i| { let t = i as f32 / 40.0; across(&limb, t, s * (1.0 + 0.035 * (t * 58.0).sin())) }).collect() };
        // Where it is torn it has teeth.
        let teeth = |from: f32, to: f32| -> Vec<V2> { if torn { (0..6).map(|i| { let s = mix(from, to, i as f32 / 5.0); across(&limb, 1.0, s) + limb.at(1.0).1 * if i % 2 == 0 { 4.0 } else { -4.0 } }).collect() } else { Vec::new() } };
        let rib: Vec<V2> = (0..=40).map(|i| limb.at(i as f32 / 40.0).0).collect();
        let whole: Vec<V2> = edge(-side).into_iter().chain(teeth(-side, side)).chain(edge(side).into_iter().rev()).collect();
        let (all, dark) = (bounds(&whole), f.paint[1].at(0.0).times(0.66));
        let shape = self.corners(&whole, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.4, &self.round) };
        self.airy(&shape, all, &f.paint[0])?;
        // The half that looks down is darker.
        let low = self.corners(&edge(side).into_iter().chain(rib.iter().rev().copied()).collect::<Vec<_>>(), true)?;
        unsafe { self.dc.FillGeometry(&low, self.ink(f.paint[1].at(0.10), 0.42), None) };
        let veins: Vec<Vec<V2>> = (1..9).flat_map(|i| [-1.0f32, 1.0].map(|s| {
            let t = i as f32 / 9.6;
            let (a, b) = (limb.at(t).0, across(&limb, (t + 0.085).min(0.99), s * 0.90));
            soft(&[a, across(&limb, t + 0.050, s * 0.42), b])
        })).collect();
        self.threads(&veins, f.paint[1].at(0.42), 0.80, 1.1)?;
        self.threads(&[rib.clone()], dark, 0.80, 3.0)?;
        self.threads(&[rib], f.paint[1].at(0.66), 1.0, 1.7)
    }

    /// Red, with dots. It holds on.
    fn beetle(&mut self, points: &[(V2, f32)], f: &Flight, whole: &Matrix3x2) -> Result<()> {
        let k = smooth(0.5, 1.0, f.open);
        if k <= 0.0 {
            return Ok(());
        }
        let limb = Limb::new(&points.iter().map(|p| p.0).collect::<Vec<_>>(), &points.iter().map(|p| p.1).collect::<Vec<_>>());
        let t = 0.60 + 0.03 * (f.s.clock * 0.7).sin();
        let ((_, way), at) = (limb.at(t), across(&limb, t, -0.55));
        const INK: Rgb = hex(0x2E2230);
        const RED: Rgb = hex(0xE23B32);
        unsafe { self.dc.SetTransform(&placed(at, way.y.atan2(way.x), v(k, k), whole)) };
        for x in [-2.6, 0.2, 3.0] {
            self.stroke(&[v(x, -3.4), v(x + 0.6, 3.4)], INK, 1.0, 0.7)?;
        }
        self.oval(v(4.4, 0.0), v(2.3, 2.5), INK);
        self.oval(v(0.0, 0.0), v(4.9, 4.0), INK);
        self.glow_from(v(0.0, 0.0), v(4.4, 3.5), v(0.2, -0.4), &[(0.0, RED.to(WHITE, 0.35), 1.0), (0.55, RED, 1.0), (1.0, RED.times(0.72), 1.0)])?;
        self.stroke(&[v(-4.2, 0.0), v(4.0, 0.0)], INK, 1.0, 0.6)?;
        for p in [v(-1.8, -1.7), v(1.4, -1.9), v(-1.5, 1.8), v(1.7, 1.7)] {
            self.oval(p, v(0.85, 0.75), INK);
        }
        self.oval(v(5.2, -0.9), v(0.6, 0.6), WHITE);
        self.oval(v(5.2, 0.9), v(0.6, 0.6), WHITE);
        Ok(())
    }
}
