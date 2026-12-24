//! What it holds in its other hand. Each thing has its own place, with the hand
//! at 0 and up being up along it, and is drawn as it is seen on the right.
use super::prints::Mark;
use super::{Dress, Painter, WHITE};
use crate::body::figure::Hand;
use crate::body::wear;
use crate::clothes::HandKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, point};
use crate::geom::{bounds, mix, smooth, v, v3, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows_numerics::Matrix3x2;

const WOOD: Rgb = hex(0xD8B07C);
const GREEN: Rgb = hex(0x6FAE55);
const YELLOW: Rgb = hex(0xFFC94D);
const INK: Rgb = hex(0x35262B);
const COCOA: Rgb = hex(0x7A4A30);
const GLOW: Rgb = hex(0xFFD98A);

/// The same for something that is drawn in its own place: how far that leans,
/// and -1 if it is mirrored there.
pub(super) fn within<'a>(d: &Dress<'a>, view: &'a Matrix3x2, lean: f32, out: f32) -> Dress<'a> {
    let flat = d.light.flat().turned(-lean);
    Dress { doll: d.doll, pose: d.pose, light: v3(flat.x * out, flat.y, d.light.z), view, fine: d.fine, deep: d.deep }
}

/// What is nearly white has only light shadows, but for the line around it: it
/// is cloth and paper, not metal.
pub(super) fn gentle(ramp: &Ramp) -> Ramp {
    let own = ramp.at(0.5);
    let by = smooth(0.86, 0.98, own.lch()[0]);
    let mut out = *ramp;
    out.0[1] = out.0[1].to(own, 0.80 * by);
    out
}

/// The same in more light, `by` being how much: 0 is not at all.
fn lighter(ramp: &Ramp, by: f32) -> Ramp {
    Ramp([0.0, 0.25, 0.5, 0.75, 1.0].map(|tone| ramp.at(mix(tone, 1.0, by))))
}

fn arc(middle: V2, half: V2, from: f32, to: f32, steps: usize) -> Vec<V2> {
    (0..=steps).map(|i| { let (s, c) = mix(from, to, i as f32 / steps as f32).sin_cos(); middle + v(c, s).times(half) }).collect()
}

impl Painter {
    /// It is put away while the hand does something else.
    pub(super) fn held(&mut self, d: &Dress, h: &Hand) -> Result<()> {
        use HandKind::*;
        let (kind, there) = (d.doll.look.clothes.hand.kind, wear::free(d.pose, 1));
        if there < 0.02 {
            return Ok(());
        }
        // How far it leans to the side it is on, and to where one looks who
        // holds it. What hangs down or flies stays as it is, and swings.
        let hangs = matches!(kind, Balloon | HeartBalloon | Lantern | Teddy);
        let (aside, ahead) = match kind {
            _ if hangs => (0.0, 0.0),
            Cup => (0.04, 0.0),
            Flag => (0.10, 0.10),
            Diploma => (0.46, 0.40),
            _ => (0.27, 0.30),
        };
        let (s, c) = d.pose.turn.sin_cos();
        let swing = d.pose.curl.clamp(-0.8, 0.8);
        let out = if c < 0.0 { -1.0 } else { 1.0 };
        // One that is held by an arm hangs a little crooked.
        let lean = aside * c + ahead * s + if hangs { swing * 0.35 - d.pose.lean } else { 0.0 } + if kind == Teddy { 0.20 * out } else { 0.0 };
        let view = placed(h.at + h.way * 4.0, lean, v(there * out, there), d.view);
        let here = &within(d, &view, lean, out);
        let [ramp, second] = &d.doll.dye.worn.hand.map(|r| gentle(&r));
        let sway = swing * out;
        unsafe { self.dc.SetTransform(&view) };
        match kind {
            None => {}
            Balloon => self.held_balloon(here, ramp, second, sway, false)?,
            HeartBalloon => self.held_balloon(here, ramp, second, sway, true)?,
            Flower => self.held_flower(here, ramp, second)?,
            Bouquet => self.held_bouquet(here, ramp, second)?,
            Wand => self.held_wand(here, ramp, second, sway)?,
            Sword => self.held_sword(here, ramp, second)?,
            Flag => self.held_flag(here, ramp, second, c.abs().sqrt().max(0.5), sway)?,
            Lollipop => self.held_lollipop(here, ramp, second)?,
            IceCream => self.held_ice_cream(here, ramp, second)?,
            Cup => self.held_cup(here, ramp, second, sway)?,
            Lantern => self.held_lantern(here, ramp, second)?,
            Diploma => self.held_diploma(here, ramp, second)?,
            Teddy => self.held_teddy(here, ramp, second)?,
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Something small and round, with a dark line around it.
    pub(super) fn small_round(&mut self, at: V2, half: V2, ramp: &Ramp, d: &Dress) -> Result<()> {
        self.oval(at, half + v(0.5, 0.5), ramp.at(0.0));
        self.glow_from(at, half, d.light.flat() * 0.42, &[(0.0, ramp.at(0.86), 1.0), (0.45, ramp.at(0.60), 1.0), (0.80, ramp.at(0.38), 1.0), (1.0, ramp.at(0.18), 1.0)])
    }

    /// A round stick along a line.
    fn small_stick(&self, line: &[V2], wide: f32, ramp: &Ramp) -> Result<()> {
        for (by, tone) in [(1.0, 0.0), (0.68, 0.45), (0.24, 0.86)] {
            self.threads(&[line.to_vec()], ramp.at(tone), 1.0, wide * by)?;
        }
        Ok(())
    }

    /// The light on something smooth: where it is, and how long.
    fn small_shine(&mut self, at: V2, half: V2, turn: f32, alpha: f32, d: &Dress) {
        unsafe {
            self.dc.SetTransform(&placed(at, turn, half, d.view));
            self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(v(0.0, 0.0)), radiusX: 1.0, radiusY: 1.0 }, self.ink(WHITE, alpha));
            self.dc.SetTransform(d.view);
        }
    }

    /// A leaf from its stem to its tip, with the line along its middle.
    fn small_leaf(&mut self, from: V2, to: V2, wide: f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        let across = (to - from).side().unit() * wide;
        let edge = |side: f32| (0..=8).map(move |i| { let k = i as f32 / 8.0; from.to(to, k) + across * (side * (k.powf(0.8) * PI).sin()) }).collect::<Vec<_>>();
        self.cloth(&edge(1.0).into_iter().chain(edge(-1.0).into_iter().rev()).collect::<Vec<_>>(), ramp, d)?;
        self.threads(&[vec![from, from.to(to, 0.82)]], ramp.at(0.0), 0.6, 0.6)
    }

    /// A small bow with two ends that hang down.
    fn small_bow(&mut self, at: V2, by: f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        for side in [-1.0f32, 1.0] {
            let p = |x: f32, y: f32| at + v(x * side, y) * by;
            self.cloth(&[p(0.2, 0.0), p(5.0, 6.6), p(4.2, 9.6), p(2.6, 7.6), p(-0.6, 1.2)], ramp, d)?;
            let loops = [p(0.4, -0.8), p(4.0, -4.0), p(7.8, -3.8), p(8.4, -0.4), p(6.6, 2.4), p(3.0, 2.0), p(0.4, 0.9)];
            let shape = self.through(&loops, true)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, bounds(&loops), ramp, d)?;
            self.threads(&[vec![p(1.4, 0.0), p(4.6, -1.0)]], ramp.at(0.0), 0.5, 0.6)?;
        }
        self.small_round(at, v(1.9, 2.0) * by, ramp, d)
    }

    /// A rose: its petals from outside to inside, and the turn in its middle.
    fn small_rose(&mut self, at: V2, r: f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        let ramp = &lighter(ramp, 0.26);
        for (far, big, count, off, less) in [(0.52, 0.52, 5, 0.32, 0.88), (0.32, 0.46, 4, 0.95, 0.96), (0.13, 0.38, 3, 0.20, 1.0)] {
            let paint = Ramp(ramp.0.map(|c| c.times(less)));
            for i in 0..count {
                let (s, c) = (off + i as f32 / count as f32 * TAU).sin_cos();
                self.small_round(at + v(c, s * 0.92) * (far * r), v(big, big * 0.92) * r, &paint, d)?;
            }
        }
        let turn: Vec<V2> = (0..=26).map(|i| { let k = i as f32 / 26.0; let (s, c) = (0.6 + k * 10.5).sin_cos(); at + v(c, s * 0.92) * (r * (0.05 + 0.40 * k)) }).collect();
        self.threads(&[turn], ramp.at(0.0), 0.85, r * 0.085)
    }

    /// One with five petals and a yellow middle.
    fn small_blossom(&mut self, at: V2, r: f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        for i in 0..5 {
            let (s, c) = (0.3 + i as f32 / 5.0 * TAU).sin_cos();
            self.small_round(at + v(s, -c) * (0.56 * r), v(0.46, 0.46) * r, ramp, d)?;
        }
        self.small_round(at, v(0.32, 0.32) * r, &Ramp::of(YELLOW), d)
    }

    /// It flies beside the head on a ribbon.
    fn held_balloon(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp, sway: f32, heart: bool) -> Result<()> {
        let at = v(10.0 + sway * 12.0, -73.0);
        let (line, neck): (Vec<V2>, V2) = if heart {
            let line = (0..48).map(|i| { let a = i as f32 / 48.0 * TAU; at + v(16.4 * a.sin().powi(3), -(13.2 * a.cos() - 4.6 * (2.0 * a).cos() - 1.6 * (3.0 * a).cos() - 0.6 * (4.0 * a).cos()) * 1.04 - 1.0) }).collect();
            (line, at + v(0.0, 17.4))
        } else {
            // Longer below, where it gets narrow.
            let line = (0..44).map(|i| { let (s, c) = (i as f32 / 44.0 * TAU).sin_cos(); at + v(15.2 * s * (1.0 - 0.16 * (-c).max(0.0)), if c > 0.0 { -16.6 * c } else { -20.0 * c }) }).collect();
            (line, at + v(0.0, 20.6))
        };
        let wave = |from: V2, to: V2, high: f32, phase: f32| (0..=18).map(|i| { let k = i as f32 / 18.0; from.to(to, k) + v(high * (k * TAU + phase).sin() * (k * PI).sin().max(0.0).sqrt(), 0.0) }).collect::<Vec<V2>>();
        let ribbon = [wave(v(0.0, 2.0), neck, 2.4, 0.4), wave(v(0.0, 2.0), v(-1.6 - sway * 4.0, 17.0), 2.0, 3.0)];
        self.threads(&ribbon, second.at(0.0).times(0.86), 1.0, 1.9)?;
        self.threads(&ribbon, second.at(0.60), 1.0, 1.1)?;
        self.small_bow(neck + v(0.0, 1.6), 0.50, second, d)?;
        self.cloth(&[neck + v(-0.8, -2.6), neck + v(0.8, -2.6), neck + v(2.4, 1.2), neck + v(-2.4, 1.2)], ramp, d)?;
        self.cloth(&line, ramp, d)?;
        // Light goes through it to its other side, and shines on this one.
        let (low, high) = bounds(&line);
        let half = (high - low) * 0.5;
        self.glow(at + v(-half.x * 0.42, half.y * 0.44), v(6.5, 5.0), &[(0.0, ramp.at(0.88), 0.50), (0.5, ramp.at(0.88), 0.22), (1.0, ramp.at(0.88), 0.0)])?;
        let to = d.light.x.signum();
        let shine = if heart { v(to * 8.4, -8.4) } else { v(to * 6.6, -8.0) };
        self.small_shine(at + shine, v(2.5, 4.4), to * 0.62, 0.85, d);
        self.small_shine(at + shine + v(to * 3.0, 6.6), v(0.9, 1.3), to * 0.3, 0.75, d);
        Ok(())
    }

    fn held_flower(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let stem: Vec<V2> = (0..=12).map(|i| { let k = i as f32 / 12.0; v(1.6 * (k * PI * 1.3).sin() - 0.6, mix(13.0, -26.0, k)) }).collect();
        self.small_stick(&stem, 2.2, second)?;
        self.small_leaf(v(0.6, -8.0), v(-10.5, -14.0), 3.0, second, d)?;
        self.small_leaf(v(0.8, -12.0), v(11.0, -17.6), 3.0, second, d)?;
        let at = v(-0.6, -31.0);
        for (x, y) in [(-8.4, -20.6), (7.4, -20.8), (-0.6, -18.2)] {
            self.small_leaf(at + v(0.0, 4.0), v(x, y), 1.9, second, d)?;
        }
        self.small_rose(at, 10.4, ramp, d)
    }

    /// Many of them in paper, with a ribbon around it.
    fn held_bouquet(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        let green = Ramp::of(GREEN);
        // The inside of the paper is behind them.
        self.cloth(&[v(-2.8, 2.0), v(2.8, 2.0), v(16.0, -20.6), v(9.6, -27.0), v(0.0, -29.0), v(-9.6, -27.0), v(-16.0, -20.6)], &Ramp(second.0.map(|c| c.times(0.86))), d)?;
        for (x, y) in [(-17.5, -27.0), (17.5, -27.0), (-11.0, -39.0), (11.0, -39.0), (0.0, -43.0)] {
            self.small_leaf(v(x * 0.35, -18.0), v(x, y), 3.4, &green, d)?;
        }
        let light = Ramp::of(ramp.at(0.5).to(WHITE, 0.55));
        self.small_blossom(v(-4.8, -34.4), 6.0, &light, d)?;
        self.small_rose(v(5.6, -33.0), 6.6, ramp, d)?;
        self.small_rose(v(-11.0, -26.0), 6.4, ramp, d)?;
        self.small_blossom(v(12.4, -25.4), 6.0, &light, d)?;
        self.small_rose(v(0.6, -25.0), 7.0, ramp, d)?;
        self.small_blossom(v(-6.4, -19.4), 5.4, &light, d)?;
        self.small_blossom(v(7.6, -18.4), 5.0, &light, d)?;
        // The end of the paper below the hand, and one sheet over the other.
        self.cloth(&[v(-2.4, 0.0), v(2.4, 0.0), v(6.4, 13.4), v(3.0, 12.0), v(0.2, 14.2), v(-3.0, 12.0), v(-6.2, 13.6)], second, d)?;
        self.cloth(&[v(2.8, 3.0), v(-2.8, 3.0), v(-16.6, -21.6), v(-11.0, -17.0), v(-4.0, -16.4), v(1.0, -11.0), v(5.0, -8.0)], second, d)?;
        self.cloth(&[v(-2.8, 3.0), v(2.8, 3.0), v(16.6, -21.6), v(10.0, -17.6), v(3.0, -15.6), v(-3.6, -9.0)], second, d)?;
        self.threads(&[vec![v(-1.8, 0.0), v(-10.6, -15.0)], vec![v(0.6, 0.0), v(8.0, -14.6)], vec![v(1.8, 0.0), v(12.6, -17.6)]], second.at(0.0), 0.40, 0.6)?;
        self.small_bow(v(0.0, -5.6), 0.82, ramp, d)
    }

    fn held_wand(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp, sway: f32) -> Result<()> {
        self.small_stick(&[v(0.0, 13.0), v(0.0, -26.0)], 3.0, second)?;
        self.small_round(v(0.0, 13.4), v(2.1, 2.1), ramp, d)?;
        // Two ribbons that fly from the star.
        for (long, up) in [(17.0f32, 3.0f32), (13.0, -4.5)] {
            let line: Vec<V2> = (0..=14).map(|i| { let k = i as f32 / 14.0; v(k * long * (1.0 - sway * 0.4), -25.0 + 1.6 * up * k + 2.6 * (k * 6.6 + up).sin() * k.sqrt() + 7.0 * k * k) }).collect();
            self.threads(&[line.clone()], second.at(0.0), 1.0, 2.5)?;
            self.threads(&[line], second.at(0.72), 1.0, 1.5)?;
        }
        let at = v(0.0, -34.0);
        let star: Vec<V2> = (0..10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU).sin_cos(); at + v(s, -c) * if i % 2 == 0 { 10.4 } else { 5.0 } }).collect();
        let shape = self.corners(&star, true)?;
        // Its points are round.
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0), 1.0), 4.2, &self.round);
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.46), 1.0), 3.0, &self.round);
        }
        self.lay(&shape, bounds(&star), ramp, d)?;
        // A lighter half to each of its points.
        let folds: Vec<Vec<V2>> = (0..5).map(|i| vec![at, star[i * 2]]).collect();
        self.threads(&folds, ramp.at(1.0), 0.75, 0.8)?;
        for (p, r) in [(v(14.6, -43.0), 3.6), (v(-13.4, -45.0), 2.7), (v(-15.6, -28.0), 3.2), (v(3.6, -51.0), 2.2)] {
            self.small_sparkle(p, r, ramp)?;
        }
        Ok(())
    }

    /// A small light with four points.
    fn small_sparkle(&mut self, at: V2, r: f32, ramp: &Ramp) -> Result<()> {
        let line: Vec<V2> = (0..8).map(|i| { let (s, c) = (i as f32 / 8.0 * TAU).sin_cos(); at + v(s, -c) * if i % 2 == 0 { r } else { r * 0.34 } }).collect();
        let shape = self.corners(&line, true)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.04), 0.75), 1.2, &self.round);
            self.dc.FillGeometry(&shape, self.ink(ramp.at(0.85), 1.0), None);
        }
        self.oval(at, v(r * 0.24, r * 0.24), WHITE);
        Ok(())
    }

    /// Of wood, for playing.
    fn held_sword(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        const TIP: f32 = -50.0;
        let ramp = &lighter(ramp, 0.16);
        let blade = [v(-4.5, -7.0), v(-4.5, -41.0), v(-3.4, -46.0), v(0.0, TIP), v(3.4, -46.0), v(4.5, -41.0), v(4.5, -7.0)];
        self.cloth(&blade, ramp, d)?;
        // It is cut to both sides, and one sees the wood.
        let half = self.corners(&[v(0.0, -7.0), v(0.0, TIP + 1.4), v(-3.4, -45.4), v(-4.1, -41.0), v(-4.1, -7.0)], true)?;
        unsafe { self.dc.FillGeometry(&half, self.ink(ramp.at(0.10), 0.34), None) };
        self.threads(&[vec![v(0.0, -8.0), v(0.0, TIP + 1.6)]], ramp.at(0.0), 0.7, 0.7)?;
        self.threads(&[vec![v(1.9, -14.0), v(2.2, -22.0), v(1.8, -31.0)], vec![v(2.6, -26.0), v(2.5, -39.0)], vec![v(-2.0, -19.0), v(-1.8, -30.0), v(-2.2, -37.0)]], ramp.at(0.0), 0.32, 0.6)?;
        // The hilt, with a band around it.
        self.small_stick(&[v(0.0, 11.0), v(0.0, -6.0)], 4.4, second)?;
        self.small_round(v(0.0, 12.4), v(3.0, 2.8), ramp, d)?;
        self.threads(&[vec![v(-10.0, -6.8), v(0.0, -7.6), v(10.0, -6.8)]], second.at(0.0), 1.0, 5.4)?;
        self.cord(&[v(-10.0, -6.8), v(0.0, -7.6), v(10.0, -6.8)], 4.4, second, d, true)?;
        self.small_round(v(0.0, -7.5), v(2.0, 2.0), &Ramp::of(YELLOW), d)
    }

    /// `wide` is how much of it is seen from here.
    fn held_flag(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp, wide: f32, sway: f32) -> Result<()> {
        self.small_stick(&[v(0.0, 13.0), v(0.0, -48.0)], 2.6, &Ramp::of(WOOD))?;
        const LONG: f32 = 25.0;
        const HIGH: f32 = 17.0;
        // It is seen in waves, from the stick on.
        let at = |k: f32, y: f32| v((1.0 + LONG * k) * wide, -46.0 + HIGH * y + (2.3 * (k * 6.0 + 0.4 + sway * 5.0).sin() + 1.2) * k.min(0.4) * 2.5 + 2.0 * k);
        let edge = |y: f32| (0..=16).map(move |i| at(i as f32 / 16.0, y)).collect::<Vec<_>>();
        let strip = |from: f32, to: f32| edge(from).into_iter().chain(edge(to).into_iter().rev()).collect::<Vec<_>>();
        let whole = strip(0.0, 1.0);
        self.cloth(&whole, ramp, d)?;
        for (from, to) in [(0.0, 0.17), (0.83, 1.0)] {
            let shape = self.corners(&strip(from, to), true)?;
            self.lay(&shape, bounds(&whole), second, d)?;
        }
        let heart = self.mark_line(Mark::Heart)?;
        let (p, across) = (at(0.5, 0.5), at(0.62, 0.5) - at(0.38, 0.5));
        let way = across * (4.6 / (0.24 * LONG));
        self.mark(Mark::Heart, heart.as_ref(), second.at(0.58), &Matrix3x2 { M11: way.x, M12: way.y, M21: 0.0, M22: 4.6, M31: p.x, M32: p.y }, d);
        // Dark and light, as the waves go.
        for (k, color, alpha) in [(0.16, WHITE, 0.30), (0.42, ramp.at(0.0), 0.30), (0.68, WHITE, 0.26), (0.92, ramp.at(0.0), 0.26)] {
            let shape = self.corners(&[at(k - 0.07, 0.0), at(k + 0.07, 0.0), at(k + 0.05, 1.0), at(k - 0.09, 1.0)], true)?;
            unsafe { self.dc.FillGeometry(&shape, self.ink(color, alpha * 0.6), None) };
        }
        self.small_round(v(0.0, -49.4), v(2.3, 2.3), second, d)
    }

    fn held_lollipop(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        const R: f32 = 12.4;
        self.small_stick(&[v(0.0, 14.0), v(0.0, -24.0)], 2.5, second)?;
        let at = v(0.0, -34.0);
        self.oval(at, v(R + 0.6, R + 0.6), ramp.at(0.0));
        self.oval(at, v(R, R), second.at(0.55));
        // Both colors turn around its middle.
        const ARMS: usize = 6;
        for n in 0..ARMS {
            let turn = |r: f32| r * 2.9 - 0.4;
            let p = |r: f32, off: f32| { let (s, c) = (turn(r) + (n as f32 + off) / ARMS as f32 * TAU).sin_cos(); at + v(c, s) * (R * r) };
            let line: Vec<V2> = (0..=12).map(|i| p(i as f32 / 12.0, 0.0)).chain((1..6).map(|i| p(1.0, i as f32 / 12.0))).chain((0..=12).rev().map(|i| p(i as f32 / 12.0, 0.5))).collect();
            let shape = self.corners(&line, true)?;
            unsafe { self.dc.FillGeometry(&shape, self.ink(ramp.at(0.52), 1.0), None) };
        }
        // Round, and of sugar.
        let dark = ramp.at(0.0);
        self.glow_from(at, v(R, R), d.light.flat() * 0.4, &[(0.0, WHITE, 0.42), (0.40, WHITE, 0.0), (0.66, dark, 0.0), (1.0, dark, 0.42)])?;
        let to = d.light.x.signum();
        self.small_shine(at + v(to * 5.4, -6.6), v(1.7, 3.4), to * 0.85, 0.88, d);
        self.small_shine(at + v(to * 8.8, -2.2), v(0.9, 1.2), 0.0, 0.7, d);
        self.small_bow(v(0.0, -17.6), 0.80, ramp, d)
    }

    fn held_ice_cream(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        // The waffle, baked in checks.
        let (top, wide, tip) = (-12.6f32, 8.6f32, 13.0f32);
        let cone = [v(-wide, top), v(wide, top), v(1.2, tip - 1.0), v(0.0, tip), v(-1.2, tip - 1.0)];
        let shape = self.cloth(&cone, second, d)?;
        let lines: Vec<Vec<V2>> = (0..7).flat_map(|i| { let x = -wide * 2.0 + i as f32 * 5.0; [vec![v(x, top), v(x + 15.0, tip)], vec![v(-x, top), v(-x - 15.0, tip)]] }).collect();
        self.within(&shape, bounds(&cone), |me| me.threads(&lines, second.at(0.0), 0.62, 0.8))?;
        let pale = Ramp::of(ramp.at(0.5).to(hex(0xFFFAF0), 0.72));
        self.small_round(v(0.4, -33.0), v(8.0, 7.6), &pale, d)?;
        // It melts over the edge.
        for (x, y, r) in [(-7.6, -14.6, 2.7), (-3.4, -13.0, 3.2), (1.4, -13.8, 2.8), (5.4, -12.6, 3.0), (8.6, -15.0, 2.4)] {
            self.small_round(v(x, y), v(r, r * 1.15), ramp, d)?;
        }
        self.small_round(v(0.0, -21.6), v(9.9, 8.6), ramp, d)?;
        self.glow(v(0.0, -14.4), v(9.0, 2.6), &[(0.0, ramp.at(0.34), 0.9), (0.6, ramp.at(0.34), 0.5), (1.0, ramp.at(0.34), 0.0)])?;
        for (i, (x, y)) in [(-4.6, -24.4), (1.6, -22.0), (5.2, -25.6), (-1.4, -27.4), (-6.4, -19.6), (4.6, -18.8), (-3.0, -36.4), (3.6, -34.4), (-1.0, -32.0)].into_iter().enumerate() {
            let (s, c) = (i as f32 * 2.3).sin_cos();
            self.threads(&[vec![v(x, y) - v(c, s) * 0.9, v(x, y) + v(c, s) * 0.9]], [hex(0x4A8BE0), hex(0xFFC94D), hex(0x5CB57A)][i % 3], 1.0, 1.1)?;
        }
        self.threads(&[vec![v(0.6, -41.0), v(1.6, -46.0), v(4.4, -48.4)]], hex(0x6B8A3E), 1.0, 0.9)?;
        self.small_round(v(0.4, -41.4), v(3.0, 2.9), &Ramp::of(hex(0xD8324A)), d)?;
        self.small_shine(v(1.3, -42.6), v(0.8, 0.8), 0.0, 0.85, d);
        Ok(())
    }

    /// With something hot in it.
    fn held_cup(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp, sway: f32) -> Result<()> {
        const TOP: f32 = -18.0;
        for (x, phase, high) in [(-4.0f32, 0.0f32, 15.0f32), (0.4, 1.9, 20.0), (4.6, 3.4, 14.0)] {
            // It gets thinner on its way up, until it is gone.
            let at = |k: f32, side: f32| v(x + 2.4 * (k * 5.6 + phase).sin() * k.sqrt() - sway * 8.0 * k * k + side * 1.7 * (1.0 - k) * (k * 9.0).min(1.0), TOP - 2.6 - high * k);
            let line: Vec<V2> = (0..=18).map(|i| at(i as f32 / 18.0, 1.0)).chain((0..18).rev().map(|i| at(i as f32 / 18.0, -1.0))).collect();
            let shape = self.corners(&line, true)?;
            unsafe {
                self.dc.DrawGeometry(&shape, self.ink(hex(0x9FAABF), 0.55), 1.0, &self.round);
                self.dc.FillGeometry(&shape, self.ink(WHITE, 0.92), None);
            }
        }
        // The handle is on the side that is away from it.
        let ear = arc(v(8.0, -9.4), v(5.6, 5.4), -FRAC_PI_2, FRAC_PI_2, 12);
        self.threads(&[ear.clone()], ramp.at(0.0), 1.0, 3.6)?;
        self.threads(&[ear], ramp.at(0.52), 1.0, 2.4)?;
        let (wide, low) = (9.2f32, 8.0f32);
        let body: Vec<V2> = [v(wide, TOP)].into_iter().chain(arc(v(0.0, -1.2), v(low, 3.0), 0.0, PI, 14)).chain([v(-wide, TOP)]).collect();
        self.cloth(&body, ramp, d)?;
        let across = |y: f32| arc(v(0.0, y), v(mix(wide, low, (y - TOP) / 17.0) - 0.3, 2.7), 0.0, PI, 12);
        self.threads(&[across(-14.6)], second.at(0.5), 1.0, 1.7)?;
        let heart = self.mark_line(Mark::Heart)?;
        self.mark(Mark::Heart, heart.as_ref(), second.at(0.52), &Matrix3x2 { M11: 3.3, M12: 0.0, M21: 0.0, M22: 3.3, M31: 0.0, M32: -6.8 }, d);
        self.oval(v(0.0, TOP), v(wide + 0.5, 3.2), ramp.at(0.0));
        self.oval(v(0.0, TOP), v(wide, 2.8), ramp.at(0.80));
        self.oval(v(0.0, TOP + 0.3), v(wide - 1.2, 2.1), COCOA);
        self.oval(v(0.5, TOP + 0.5), v(wide - 3.0, 1.3), COCOA.to(WHITE, 0.22));
        for (x, y) in [(-3.0, 0.0), (1.0, 0.6), (3.9, -0.3)] {
            self.block((x - 1.6, TOP + y - 1.5, x + 1.6, TOP + y + 1.0), 0.8, hex(0xFFF8EE), Some((hex(0xB99A86), 0.35)));
        }
        Ok(())
    }

    /// Of metal and colored glass, with a light in it.
    fn held_lantern(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        const TOP: f32 = 13.6;
        const LOW: f32 = 28.6;
        self.glow(v(0.0, 21.0), v(27.0, 27.0), &[(0.0, GLOW, 0.62), (0.35, GLOW, 0.36), (0.7, GLOW, 0.10), (1.0, GLOW, 0.0)])?;
        self.small_stick(&arc(v(0.0, 9.6), v(5.8, 9.4), PI, TAU, 14), 2.0, ramp)?;
        // Its glass goes out in the middle: three sides of it are in front.
        let half = |k: f32| 6.4 + 2.7 * (k * PI).sin();
        let edge = |x: f32| (0..=10).map(move |i| { let k = i as f32 / 10.0; v(x * half(k), mix(TOP, LOW, k)) }).collect::<Vec<_>>();
        let glass: Vec<V2> = edge(-1.0).into_iter().chain(edge(1.0).into_iter().rev()).collect();
        let shape = self.corners(&glass, true)?;
        self.outlined(&shape, ramp);
        let light = self.brush_at(v(0.0, 21.4), v(9.8, 11.0), v(0.0, 0.0), &[(0.0, hex(0xFFFBE4), 1.0), (0.26, hex(0xFFE08A), 1.0), (0.62, second.at(0.62), 1.0), (1.0, second.at(0.30), 1.0)])?;
        unsafe { self.dc.FillGeometry(&shape, &light, None) };
        // A flame, and the bars before it.
        let flame = [v(0.0, 15.8), v(1.5, 19.0), v(2.3, 21.8), v(1.2, 24.4), v(0.0, 24.9), v(-1.2, 24.4), v(-2.3, 21.8), v(-1.5, 19.0)];
        let flame = self.through(&flame, true)?;
        unsafe { self.dc.FillGeometry(&flame, self.ink(WHITE, 0.95), None) };
        let bars = [edge(-1.0), edge(-0.46), edge(0.46), edge(1.0)];
        for (wide, tone) in [(1.9, 0.0), (1.2, 0.50)] {
            self.threads(&bars, ramp.at(tone), 1.0, wide)?;
        }
        let dome: Vec<V2> = [v(-8.0, TOP + 0.8), v(-7.6, TOP - 1.0), v(-6.4, TOP - 3.6), v(-3.0, TOP - 5.6), v(-1.1, TOP - 7.4), v(0.0, TOP - 9.4), v(1.1, TOP - 7.4), v(3.0, TOP - 5.6), v(6.4, TOP - 3.6), v(7.6, TOP - 1.0), v(8.0, TOP + 0.8)].to_vec();
        self.cloth(&dome, ramp, d)?;
        self.cloth(&[v(-7.4, LOW - 0.8), v(7.4, LOW - 0.8), v(8.8, LOW + 2.6), v(-8.8, LOW + 2.6)], ramp, d)?;
        // Small holes in the metal, through which it shines too.
        for x in [-4.2, 0.0, 4.2] {
            self.oval(v(x, TOP - 1.6 - (x == 0.0) as u8 as f32 * 0.6), v(0.9, 0.9), hex(0xFFF3BE));
        }
        self.threads(&[vec![v(-7.6, TOP + 0.6), v(7.6, TOP + 0.6)], vec![v(-8.2, LOW + 1.0), v(8.2, LOW + 1.0)]], ramp.at(1.0), 0.7, 0.6)
    }

    /// Rolled up, with a ribbon around it.
    fn held_diploma(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        const WIDE: f32 = 5.4;
        let (top, low) = (-27.0f32, 14.0f32);
        let end = |y: f32, from: f32, to: f32| arc(v(0.0, y), v(WIDE, 1.9), from, to, 12);
        let roll: Vec<V2> = end(top, PI, TAU).into_iter().chain(end(low, 0.0, PI)).collect();
        self.cloth(&roll, ramp, d)?;
        // Light from above to below, as on all that is round and long.
        let to = d.light.x.signum();
        self.threads(&[vec![v(to * 1.9, top + 3.0), v(to * 1.9, low)]], ramp.at(1.0), 0.75, 2.2)?;
        self.threads(&[vec![v(to * -3.4, top + 1.4), v(to * -3.4, low + 1.4)]], ramp.at(0.0), 0.55, 0.7)?;
        self.oval(v(0.0, top), v(WIDE + 0.45, 2.35), ramp.at(0.0));
        self.oval(v(0.0, top), v(WIDE, 1.9), ramp.at(0.34));
        let turn: Vec<V2> = (0..=26).map(|i| { let k = i as f32 / 26.0; let (s, c) = (k * 14.0).sin_cos(); v(c * WIDE, s * 1.9) * (0.92 * k) + v(0.0, top) }).collect();
        self.threads(&[turn], ramp.at(0.0).times(0.85), 0.85, 0.65)?;
        let band: Vec<V2> = end(-13.4, 0.0, PI).into_iter().chain(end(-9.4, 0.0, PI).into_iter().rev()).collect();
        self.cloth(&band, second, d)?;
        self.small_bow(v(0.0, -9.6), 1.0, second, d)
    }

    /// It is held by one of its arms.
    fn held_teddy(&mut self, d: &Dress, ramp: &Ramp, second: &Ramp) -> Result<()> {
        // Its short fur stands off at the edges.
        let plush = |me: &mut Self, at: V2, half: V2, turn: f32, ramp: &Ramp| -> Result<()> {
            let count = ((half.x + half.y) * 2.4) as usize * 2;
            let line: Vec<V2> = (0..count).map(|i| { let (s, c) = (i as f32 / count as f32 * TAU).sin_cos(); at + (v(c, s).times(half) * if i % 2 == 0 { 1.05 } else { 0.97 }).turned(turn) }).collect();
            let shape = me.corners(&line, true)?;
            unsafe { me.dc.DrawGeometry(&shape, me.ink(ramp.at(0.0), 0.85), 1.1, &me.round) };
            let big = half.x.max(half.y) * 1.06;
            let light = me.brush_at(at, v(big, big), d.light.flat() * 0.42, &[(0.0, ramp.at(0.84), 1.0), (0.45, ramp.at(0.60), 1.0), (0.80, ramp.at(0.40), 1.0), (1.0, ramp.at(0.20), 1.0)])?;
            unsafe { me.dc.FillGeometry(&shape, &light, None) };
            Ok(())
        };
        let (body, head) = (v(6.8, 28.4), v(8.2, 15.4));
        for side in [-1.0f32, 1.0] {
            plush(self, body + v(side * 4.6, 8.4), v(3.5, 4.8), side * -0.20, ramp)?;
            self.oval(body + v(side * 5.0, 11.0), v(2.1, 1.7), second.at(0.50));
        }
        plush(self, body + v(6.8, -1.6), v(2.5, 5.4), -0.50, ramp)?;
        plush(self, body, v(7.2, 8.4), 0.0, ramp)?;
        self.glow_from(body + v(0.0, 0.8), v(4.6, 5.8), d.light.flat() * 0.4, &[(0.0, second.at(0.70), 1.0), (0.7, second.at(0.52), 1.0), (1.0, second.at(0.36), 1.0)])?;
        for side in [-1.0f32, 1.0] {
            plush(self, head + v(side * 6.2, -5.8), v(3.3, 3.3), 0.0, ramp)?;
            self.oval(head + v(side * 6.2, -5.4), v(1.8, 1.8), second.at(0.44));
        }
        plush(self, head, v(8.6, 7.6), 0.0, ramp)?;
        self.glow_from(head + v(0.0, 2.6), v(4.2, 3.2), d.light.flat() * 0.4, &[(0.0, second.at(0.78), 1.0), (0.7, second.at(0.56), 1.0), (1.0, second.at(0.38), 1.0)])?;
        self.oval(head + v(0.0, 1.0), v(1.6, 1.15), INK);
        self.threads(&[vec![head + v(0.0, 1.4), head + v(0.0, 3.2)], arc(head + v(0.0, 2.6), v(1.7, 1.3), 0.3, PI - 0.3, 6)], INK, 1.0, 0.6)?;
        for side in [-1.0f32, 1.0] {
            self.oval(head + v(side * 3.8, -1.2), v(1.15, 1.25), INK);
            self.oval(head + v(side * 3.8 + 0.4, -1.7), v(0.40, 0.40), WHITE);
        }
        self.small_bow(head + v(0.0, 7.4), 0.62, &Ramp::of(hex(0xD8434F)), d)?;
        // The arm that is up, in the hand.
        plush(self, v(0.6, 11.2), v(2.7, 11.4), -0.09, ramp)
    }
}
