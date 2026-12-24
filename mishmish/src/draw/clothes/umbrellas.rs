//! The umbrella in its hand.
use super::held::{gentle, within};
use super::prints::Mark;
use super::{Dress, Painter, WHITE};
use crate::body::figure::Hand;
use crate::body::shape::Limb;
use crate::body::wear;
use crate::clothes::UmbrellaKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::placed;
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::{FRAC_PI_2, PI};
use windows::core::Result;
use windows_numerics::Matrix3x2;

const WOOD: Rgb = hex(0x8A5A3C);
const BAMBOO: Rgb = hex(0xCFA763);
const INK: Rgb = hex(0x2B2228);
const BLUSH: Rgb = hex(0xF7A0A8);

/// How an umbrella is cut.
struct Cut {
    /// Half of how wide it is, and how high.
    wide: f32,
    high: f32,
    /// How much lower its rim is in front. If it is higher there, one sees
    /// into it from below.
    front: f32,
    /// How far the rim is cut in between two ribs.
    bow: f32,
    /// 1 is round as a ball, less is fuller, as a bell, and 2 is a cone.
    round: f32,
    /// How many parts of it are in front.
    parts: usize,
}

impl Cut {
    /// Folded it is long, and thin by how it is placed.
    fn new(kind: UmbrellaKind, open: f32) -> Cut {
        use UmbrellaKind::*;
        let (wide, high, front, bow, round, parts) = match kind {
            Rainbow => (46.0, 27.0, 5.0, 3.0, 1.0, 7),
            Clear => (38.0, 44.0, 6.0, 1.6, 0.72, 5),
            Paper => (50.0, 18.0, 6.0, 0.5, 1.7, 14),
            Beach => (54.0, 24.0, 6.0, 0.8, 1.1, 10),
            Cat | Frog => (45.0, 29.0, 5.0, 2.4, 0.94, 5),
            Mushroom => (43.0, 33.0, -8.0, 0.0, 0.90, 16),
            Melon => (46.0, 28.0, 5.0, 1.0, 1.0, 6),
            _ => (46.0, 27.0, 5.0, 4.0, 1.0, 5),
        };
        Cut { wide, high: mix(wide * 0.957, high, open), front, bow, round, parts }
    }

    /// `way` is around it, 0 being in front and 1.57 on the right, and `t` how
    /// far down from its top to its rim.
    fn at(&self, way: f32, t: f32) -> V2 {
        let ((s, c), (out, up)) = (way.sin_cos(), (t * FRAC_PI_2).sin_cos());
        let (out, up) = (out.max(0.0).powf(self.round), up.max(0.0).powf(self.round));
        v(self.wide * s * out, -self.high * up + self.front * c * out)
    }

    /// Where a rib is, the first one being on its left edge.
    fn way(&self, rib: usize) -> f32 {
        mix(-FRAC_PI_2, FRAC_PI_2, rib as f32 / self.parts as f32)
    }

    fn rib(&self, way: f32) -> Vec<V2> {
        (0..=10).map(|i| self.at(way, i as f32 / 10.0)).collect()
    }

    /// Around its front so far down, eight steps to a part. The cloth hangs
    /// between the ribs.
    fn row(&self, t: f32) -> Vec<V2> {
        let bow = 4.0 * self.bow * t.powi(5);
        (0..=self.parts * 8).map(|i| {
            let n = (i / 8).min(self.parts - 1);
            let k = (i - n * 8) as f32 / 8.0;
            self.at(self.way(n), t).to(self.at(self.way(n + 1), t), k) - v(0.0, bow * k * (1.0 - k))
        }).collect()
    }

    fn ring(&self, from: f32, to: f32) -> Vec<V2> {
        self.row(from).into_iter().chain(self.row(to).into_iter().rev()).collect()
    }

    /// One part of it, and the line around all of them.
    fn part(&self, n: usize) -> Vec<V2> {
        let rim = self.row(1.0)[n * 8..=n * 8 + 8].to_vec();
        self.rib(self.way(n)).into_iter().chain(rim).chain(self.rib(self.way(n + 1)).into_iter().rev()).collect()
    }

    fn whole(&self) -> Vec<V2> {
        self.rib(-FRAC_PI_2).into_iter().rev().chain(self.rib(FRAC_PI_2)).chain(self.row(1.0).into_iter().rev()).collect()
    }

    /// Something flat of so many units on it, as it is seen there.
    fn spot(&self, way: f32, t: f32, size: f32) -> Matrix3x2 {
        let (out, along) = (t * FRAC_PI_2).sin_cos();
        let p = self.at(way, t);
        let across = (self.at(way + 0.02, t) - self.at(way - 0.02, t)) * (size / (0.04 * self.wide * out.max(0.05).powf(self.round)));
        let down = (self.at(way, t + 0.01) - self.at(way, t - 0.01)) * (size / (0.02 * FRAC_PI_2 * (self.wide * along).hypot(self.high * out)));
        Matrix3x2 { M11: across.x, M12: across.y, M21: down.x, M22: down.y, M31: p.x, M32: p.y }
    }
}

/// A part of a rainbow that begins with this color.
fn rainbow(first: Rgb, n: usize) -> Ramp {
    let [light, strong, which] = first.lch();
    let way = which + [0.0, 34.0, 64.0, 116.0, 176.0, 228.0, 278.0][n % 7];
    // Yellow is the lightest.
    let bright = |way: f32| 0.25 * (way - 105.0).to_radians().cos().max(0.0);
    Ramp::of(Rgb::from_lch([(light + bright(way) - bright(which)).clamp(0.30, 0.92), strong.max(0.13), way]))
}

impl Painter {
    /// Open above it, with its handle in the hand.
    pub(super) fn umbrella(&mut self, d: &Dress, h: &Hand) -> Result<()> {
        use UmbrellaKind::*;
        let Some((rim, up, open)) = wear::umbrella(d.pose, h) else { return Ok(()) };
        let kind = d.doll.look.clothes.umbrella.kind;
        let [ramp, second] = d.doll.dye.worn.umbrella.map(|r| gentle(&r));
        let cut = Cut::new(kind, open);
        // In the middle of its rim, `up` being up; it is folded when it closes.
        let lean = up.x.atan2(-up.y);
        let view = placed(rim, lean, v(mix(0.10, 1.0, open), 1.0), d.view);
        let here = &within(d, &view, lean, 1.0);
        let wood = match kind { Striped => Ramp::of(WOOD), Paper => Ramp::of(BAMBOO), Cat | Frog => ramp, _ => second };
        if kind == Mushroom {
            unsafe { self.dc.SetTransform(&view) };
            self.umbrella_gills(&cut, &second)?;
            unsafe { self.dc.SetTransform(d.view) };
        }
        let top = if kind == Clear { cut.high } else { 8.0 };
        self.umbrella_handle(d, kind, h.at + h.way * 4.0, rim + up * top, up, &wood)?;
        unsafe { self.dc.SetTransform(&view) };
        match kind {
            Clear => self.umbrella_film(here, &cut, &ramp, &second)?,
            Mushroom => self.umbrella_mushroom(here, &cut, &ramp, &second)?,
            Melon => self.umbrella_melon(here, &cut, &ramp, &second)?,
            _ => {
                match kind { Cat => self.umbrella_ears(here, &cut, &ramp, &second)?, Frog => self.umbrella_eyes(here, &cut, &ramp, &second)?, _ => {} }
                let whole = cut.whole();
                let shape = self.corners(&whole, true)?;
                self.outlined(&shape, &ramp);
                for n in 0..cut.parts {
                    let paint = match kind {
                        Rainbow => rainbow(ramp.at(0.5), n),
                        Striped | Beach if n % 2 == 1 => second,
                        _ if n % 2 == 1 => Ramp(ramp.0.map(|c| c.times(0.93))),
                        _ => ramp,
                    };
                    let shape = self.corners(&cut.part(n), true)?;
                    self.lay(&shape, bounds(&whole), &paint, here)?;
                }
                let ribs: Vec<Vec<V2>> = (1..cut.parts).map(|n| cut.rib(cut.way(n))).collect();
                self.threads(&ribs, ramp.at(0.0), if kind == Paper { 0.40 } else { 0.55 }, 0.7)?;
                match kind {
                    Dots => self.umbrella_dots(here, &cut, &second),
                    Paper => self.umbrella_paper(here, &cut, &ramp, &second)?,
                    Beach => self.umbrella_fringe(&cut, &ramp, &second)?,
                    Cat => self.umbrella_cat(here, &cut, &second)?,
                    Frog => self.umbrella_frog(here, &cut, &ramp)?,
                    _ => {}
                }
            }
        }
        unsafe { self.dc.SetTransform(&view) };
        // The ends of the ribs, and its tip.
        if !matches!(kind, Mushroom | Melon | Beach) {
            for n in (0..=cut.parts).step_by(if kind == Paper { 2 } else { 1 }) {
                self.oval(cut.at(cut.way(n), 1.0) + v(0.0, 0.6), v(0.9, 0.9), wood.at(0.4));
            }
        }
        match kind {
            Cat | Frog | Mushroom => {}
            Beach => self.small_round(v(0.0, -cut.high - 1.6), v(2.9, 2.9), &second, here)?,
            Paper => self.small_round(v(0.0, -cut.high - 0.2), v(3.4, 2.6), &second, here)?,
            _ => {
                self.oval(v(0.0, -cut.high - 1.6), v(1.5, 2.4), wood.at(0.1));
                self.oval(v(0.3, -cut.high - 1.9), v(0.9, 1.6), wood.at(0.55));
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Four on each part.
    fn umbrella_dots(&mut self, d: &Dress, cut: &Cut, second: &Ramp) {
        for n in 0..cut.parts {
            let way = (cut.way(n) + cut.way(n + 1)) * 0.5;
            for (off, t) in [(0.0, 0.40), (-0.16, 0.63), (0.16, 0.63), (0.0, 0.82)] {
                self.mark(Mark::Dot, None, second.at(0.60), &cut.spot(way + off, t, 3.0), d);
            }
        }
    }

    /// The stick through the hand, and what one holds it by.
    fn umbrella_handle(&mut self, d: &Dress, kind: UmbrellaKind, hand: V2, top: V2, up: V2, wood: &Ramp) -> Result<()> {
        use UmbrellaKind::*;
        let low = hand - up * 12.0;
        if kind == Mushroom {
            // A thick white stem, with the ring that mushrooms have.
            self.tube(&Limb::new(&[low, hand, top], &[2.6, 1.9, 3.4]), (-1.0, 1.0), &|_| 0.0, wood, d)?;
            let ring = top.to(hand, 0.30);
            let line: Vec<V2> = [v(-2.2, -1.2), v(2.2, -1.2), v(5.6, 2.6), v(2.9, 1.9), v(0.0, 3.0), v(-2.9, 1.9), v(-5.6, 2.6)].iter().map(|p| ring + p.turned(up.x.atan2(-up.y))).collect();
            self.cloth(&line, wood, d)?;
            return Ok(());
        }
        let mut lines = vec![vec![top, low]];
        if !matches!(kind, Paper | Beach) {
            let side = up.side();
            lines.push((0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * PI).sin_cos(); low + side * (3.4 - 3.4 * c) - up * (3.4 * s) }).collect());
        }
        let by = match kind { Beach => 1.4, Paper => 1.25, _ => 1.0 };
        for (wide, tone) in [(2.6, 0.0), (1.8, 0.45), (0.6, 0.85)] {
            self.threads(&lines, wood.at(tone), 1.0, wide * by)?;
        }
        if kind == Paper {
            // The knots of bamboo.
            let knots: Vec<Vec<V2>> = (0..6).map(|i| { let p = low + up * (2.0 + 11.0 * i as f32); vec![p - up.side() * 1.5, p + up.side() * 1.5] }).collect();
            self.threads(&knots, wood.at(0.0), 1.0, 0.8)?;
        }
        Ok(())
    }

    /// One sees through it: its far ribs, and the light on it.
    fn umbrella_film(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let far: Vec<Vec<V2>> = (1..cut.parts).map(|n| cut.rib(cut.way(n) + PI)).collect();
        self.threads(&far, second.at(0.0), 0.45, 0.7)?;
        self.threads(&[(0..=24).map(|i| cut.at(FRAC_PI_2 + PI * i as f32 / 24.0, 1.0)).collect()], ramp.at(0.15), 0.60, 1.4)?;
        let whole = cut.whole();
        let shape = self.corners(&whole, true)?;
        let (low, high) = bounds(&whole);
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5);
        let film = self.brush_at(middle + v(half.x * 0.12, half.y * 0.20), half * 1.24, v(0.0, 0.0), &[(0.0, ramp.at(0.85), 0.18), (0.55, ramp.at(0.70), 0.28), (0.82, ramp.at(0.52), 0.48), (1.0, ramp.at(0.34), 0.66)])?;
        unsafe {
            self.dc.FillGeometry(&shape, &film, None);
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0), 0.65), 1.0, &self.round);
        }
        self.threads(&(1..cut.parts).map(|n| cut.rib(cut.way(n))).collect::<Vec<_>>(), second.at(0.0), 0.75, 0.8)?;
        // Its rim is bound with a band.
        for (color, alpha, wide) in [(ramp.at(0.0), 0.75, 3.4), (ramp.at(0.42), 1.0, 2.4), (ramp.at(0.9), 0.9, 0.7)] {
            self.threads(&[cut.row(0.985)], color, alpha, wide)?;
        }
        // What shines on it is bent as it is.
        for (way, wide, from, to, alpha) in [(0.86f32, 0.15f32, 0.24, 0.84, 0.72), (0.52, 0.045, 0.34, 0.70, 0.55), (-0.98, 0.08, 0.40, 0.86, 0.45)] {
            let edge = |side: f32| (0..=10).map(move |i| { let k = i as f32 / 10.0; cut.at(way + side * wide * (k * PI).sin().max(0.0).sqrt(), mix(from, to, k)) }).collect::<Vec<_>>();
            let shape = self.corners(&edge(-1.0).into_iter().chain(edge(1.0).into_iter().rev()).collect::<Vec<_>>(), true)?;
            unsafe { self.dc.FillGeometry(&shape, self.ink(WHITE, alpha), None) };
        }
        self.threads(&[(0..=10).map(|i| cut.at(d.light.x.signum() * 1.30, mix(0.30, 0.80, i as f32 / 10.0))).collect()], WHITE, 0.6, 0.8)
    }

    /// A few blossoms between two rings, and the ribs of bamboo below.
    fn umbrella_paper(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let whole = bounds(&cut.whole());
        for (from, to) in [(0.0, 0.17), (0.87, 1.0)] {
            let shape = self.corners(&cut.ring(from, to), true)?;
            self.lay(&shape, whole, second, d)?;
        }
        self.threads(&[cut.row(0.80), cut.row(0.25)], second.at(0.40), 1.0, 0.8)?;
        for (way, t) in [(-1.22, 0.58), (-0.72, 0.50), (-0.25, 0.60), (0.25, 0.47), (0.74, 0.60), (1.20, 0.50)] {
            self.mark(Mark::Flower(second.at(0.55)), None, second.at(0.18), &cut.spot(way, t, 4.2), d);
            self.mark(Mark::Flower(second.at(0.55)), None, ramp.at(1.0).to(WHITE, 0.55), &cut.spot(way, t, 3.6), d);
        }
        let ribs: Vec<Vec<V2>> = (1..cut.parts).map(|n| cut.rib(cut.way(n))).collect();
        self.threads(&ribs, second.at(0.0), 0.28, 0.6)
    }

    /// A strip that hangs down from its rim, and threads from that.
    fn umbrella_fringe(&mut self, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        const COUNT: usize = 58;
        let hangs: Vec<(V2, usize)> = (0..=COUNT).map(|i| (cut.at(mix(-1.55, 1.55, i as f32 / COUNT as f32), 1.0), i)).collect();
        let threads = |off: usize, long: f32| hangs.iter().filter(|h| h.1 % 2 == off).map(|(p, i)| vec![*p + v(0.0, 0.4), *p + v(0.16 * ((*i * 7 % 5) as f32 - 2.0), long)]).collect::<Vec<_>>();
        self.threads(&threads(0, 6.6), ramp.at(0.05), 1.0, 1.9)?;
        self.threads(&threads(1, 6.6), ramp.at(0.05), 1.0, 1.9)?;
        self.threads(&threads(0, 6.4), second.at(0.55), 1.0, 1.1)?;
        self.threads(&threads(1, 6.4), ramp.at(0.55), 1.0, 1.1)?;
        for (color, wide) in [(ramp.at(0.0), 3.0), (second.at(0.45), 2.0)] {
            self.threads(&[cut.row(1.0)], color, 1.0, wide)?;
        }
        Ok(())
    }

    /// Two pointed ears on its top corners, lighter inside.
    fn umbrella_ears(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        for side in [-1.0f32, 1.0] {
            let (a, b) = (cut.at(side * FRAC_PI_2, 0.16), cut.at(side * FRAC_PI_2, 0.60));
            let ear = |by: f32, down: f32| {
                let (middle, tip) = (a.to(b, 0.5), v(side * 27.0, -cut.high - 16.0));
                [a, a.to(tip, 0.55) + v(-side * 0.8, -1.2), tip, b.to(tip, 0.50) + v(side * 1.8, -0.6), b].map(|p| middle.to(p, by) + v(0.0, down))
            };
            self.cloth(&ear(1.0, 0.0), ramp, d)?;
            self.cloth(&ear(0.62, 0.4), second, d)?;
        }
        Ok(())
    }

    /// Closed eyes, a nose and whiskers, in its second color.
    fn umbrella_cat(&mut self, d: &Dress, cut: &Cut, second: &Ramp) -> Result<()> {
        let at = |x: f32, y: f32| cut.at(x, y);
        let mut lines: Vec<Vec<V2>> = Vec::new();
        for side in [-1.0f32, 1.0] {
            let eye = at(side * 0.44, 0.58);
            lines.push((0..=8).map(|i| { let (s, c) = (PI + PI * i as f32 / 8.0).sin_cos(); eye + v(3.9 * c, 3.4 * s) }).collect());
            let lip = at(side * 0.055, 0.80);
            lines.push((0..=6).map(|i| { let (s, c) = (PI * i as f32 / 6.0).sin_cos(); lip + v(2.2 * c, 1.9 * s) }).collect());
            for (up, tip) in [(-1.6f32, -3.6f32), (1.0, 0.4), (3.6, 4.4)] {
                let from = at(side * 0.80, 0.70) + v(0.0, up);
                lines.push(vec![from, from + v(side * 8.6, tip - up + 2.6)]);
            }
        }
        self.threads(&lines, second.at(0.55), 1.0, 1.4)?;
        let nose = at(0.0, 0.74);
        self.cloth(&[nose + v(-2.0, -1.3), nose + v(2.0, -1.3), nose + v(0.0, 1.2)], second, d)?;
        Ok(())
    }

    /// It looks up from the top, as frogs do.
    fn umbrella_eyes(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        for side in [-1.0f32, 1.0] {
            let at = v(side * 16.0, -cut.high - 1.6);
            self.small_round(at, v(9.8, 9.6), ramp, d)?;
            self.small_round(at + v(0.0, -1.0), v(6.9, 6.9), second, d)?;
            self.oval(at + v(-side * 0.8, -0.6), v(3.9, 4.3), INK);
            self.oval(at + v(-side * 0.8 + 1.2, -2.2), v(1.4, 1.5), WHITE);
        }
        Ok(())
    }

    fn umbrella_frog(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp) -> Result<()> {
        let smile: Vec<V2> = (0..=16).map(|i| { let k = i as f32 / 8.0 - 1.0; cut.at(k * 0.70, 0.80 - 0.20 * k * k) }).collect();
        self.threads(&[smile.clone()], ramp.at(0.0).times(0.72), 1.0, 1.7)?;
        for (side, end) in [(-1.0f32, smile[0]), (1.0, smile[16])] {
            self.mark(Mark::Dot, None, BLUSH, &cut.spot(side * 0.98, 0.64, 4.0), d);
            self.threads(&[vec![end + v(side * -0.6, -1.5), end + v(side * 1.0, 0.2)]], ramp.at(0.0).times(0.72), 1.0, 1.5)?;
            self.oval(cut.at(side * 0.10, 0.50), v(0.9, 0.7), ramp.at(0.0).times(0.72));
        }
        Ok(())
    }

    /// Smooth, with white spots of many sizes.
    fn umbrella_mushroom(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        self.cloth(&cut.whole(), ramp, d)?;
        self.threads(&[cut.row(0.985)], ramp.at(0.05), 0.5, 1.6)?;
        for (way, t, size) in [(0.10, 0.42, 6.4), (-0.80, 0.50, 5.6), (0.86, 0.46, 5.0), (-0.32, 0.78, 4.6), (0.40, 0.80, 3.8), (1.16, 0.76, 5.4), (-1.18, 0.82, 4.4), (-0.4, 0.17, 3.6), (0.78, 0.94, 2.4), (-0.76, 0.96, 2.4)] {
            self.mark(Mark::Dot, None, ramp.at(0.10), &cut.spot(way, t, size + 0.55), d);
            self.mark(Mark::Dot, None, second.at(0.56), &cut.spot(way, t, size), d);
        }
        Ok(())
    }

    /// What one sees of a mushroom from below.
    fn umbrella_gills(&mut self, cut: &Cut, second: &Ramp) -> Result<()> {
        let half = v(cut.wide, -cut.front);
        // Its shadow is warm, as that of a real one.
        let dark = |by: f32| second.at(0.5).to(hex(0xC39A78), by);
        self.oval(v(0.0, 0.0), half + v(0.5, 0.5), dark(1.0));
        self.glow(v(0.0, 0.0), half, &[(0.0, dark(0.90), 1.0), (0.45, dark(0.50), 1.0), (1.0, dark(0.12), 1.0)])?;
        let lines: Vec<Vec<V2>> = (0..52).map(|i| { let (s, c) = (i as f32 / 52.0 * 2.0 * PI).sin_cos(); [0.12, 0.98].map(|r| v(s, c).times(half) * r).to_vec() }).collect();
        self.threads(&lines, dark(1.0).times(0.9), 0.50, 0.5)
    }

    /// Red, with its seeds, and the green skin at the rim.
    fn umbrella_melon(&mut self, d: &Dress, cut: &Cut, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let whole = cut.whole();
        let all = bounds(&whole);
        self.cloth(&whole, ramp, d)?;
        self.threads(&(1..cut.parts).map(|n| cut.rib(cut.way(n))).collect::<Vec<_>>(), ramp.at(0.0), 0.35, 0.7)?;
        let pale = Ramp::of(second.at(0.9).to(hex(0xFBFFE8), 0.65));
        for (from, to, paint) in [(0.76, 1.0, &pale), (0.835, 1.0, second)] {
            let shape = self.corners(&cut.ring(from, to), true)?;
            self.lay(&shape, all, paint, d)?;
        }
        // Dark stripes on the skin.
        let stripes: Vec<Vec<V2>> = (0..17).map(|i| { let way = mix(-1.48, 1.48, i as f32 / 16.0); [(0.0, 0.85), (0.035, 0.90), (-0.02, 0.94), (0.02, 0.985)].map(|(off, t)| cut.at(way + off, t)).to_vec() }).collect();
        self.threads(&stripes, second.at(0.02), 0.9, 1.3)?;
        let seed = self.mark_line(Mark::Leaf)?;
        for (way, t) in [(-1.10, 0.38), (-0.38, 0.36), (0.38, 0.36), (1.10, 0.38), (-1.28, 0.63), (-0.80, 0.60), (-0.27, 0.62), (0.27, 0.62), (0.80, 0.60), (1.28, 0.63)] {
            self.mark(Mark::Leaf, seed.as_ref(), INK, &cut.spot(way, t, 3.4), d);
            self.mark(Mark::Dot, None, WHITE, &(Matrix3x2 { M11: 0.16, M12: 0.0, M21: 0.0, M22: 0.22, M31: 0.12, M32: -0.10 } * cut.spot(way, t, 3.4)), d);
        }
        Ok(())
    }
}
