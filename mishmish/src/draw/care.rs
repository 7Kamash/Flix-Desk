//! What its fur is cut with, the hair that falls, and the small things it has
//! with it when it plays on its own.
use super::painter::{placed, stepped, Painter};
use super::props::borne;
use crate::body::figure::figure;
use crate::body::habits::{self, Tool};
use crate::body::motion::Sight;
use crate::body::moves::long;
use crate::color::{hex, Rgb};
use crate::geom::{mix, smooth, v, Dice, V2};
use crate::look::Look;
use crate::wish::{Food, Show};
use std::f32::consts::PI;
use windows::core::Result;
use windows_numerics::Matrix3x2;

const STEEL: Rgb = hex(0xDCE4EC);
const LINE: Rgb = hex(0x3C4350);
const TUFTS: usize = 34;

impl Painter {
    pub(super) fn habit(&mut self, show: Show, t: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let all = long(show);
        let k = smooth(0.0, 0.35, t) * smooth(all, all - 0.35, t);
        match show {
            Show::Trim => {
                self.tufts(t, all, s, look, view)?;
                if let (Some((tool, e, there)), Some(hand)) = (habits::tool(t), figure(look, &s.pose).hand(1)) {
                    let at = borne(&s.pose, hand);
                    let turn = match tool { Tool::Comb => -1.35, Tool::Clipper => -0.62, Tool::Scissors => -1.05 };
                    unsafe { self.dc.SetTransform(&placed(at, turn + s.pose.lean, v(1.15, 1.15) * mix(0.4, 1.0, there), view)) };
                    self.faded(stepped(there), v(30.0, 30.0), |me| match tool {
                        Tool::Comb => me.comb_of_wood(),
                        Tool::Clipper => me.clipper(e),
                        Tool::Scissors => me.scissors(e),
                    })?;
                }
            }
            Show::Dust => {
                for i in 0..9 {
                    let e = t - 0.25 - i as f32 * 0.21;
                    if !(0.0..0.95).contains(&e) {
                        continue;
                    }
                    let side = [-1.0, 1.0][i % 2];
                    let at = borne(&s.pose, v(side * (13.0 + 20.0 * smooth(0.0, 0.9, e)), -30.0 - 3.0 * (i % 3) as f32 - 12.0 * e));
                    unsafe { self.dc.SetTransform(view) };
                    let r = 3.0 + 7.0 * smooth(0.0, 0.9, e);
                    let (dust, much) = (hex(0xA08C70), stepped(smooth(0.95, 0.2, e)));
                    self.glow(at, v(r, r * 0.8), &[(0.0, dust, 0.60 * much), (0.55, dust, 0.36 * much), (1.0, dust, 0.0)])?;
                }
            }
            Show::Butterfly => {
                let at = habits::butterfly(t);
                let sits = habits::sits(t);
                let at = if sits { borne(&s.pose, at + s.pose.nod + v(0.0, -s.pose.up)) } else { at };
                let beat = if sits { 0.62 + 0.38 * (t * 5.0).sin() } else { 0.55 + 0.45 * (t * 34.0).sin() };
                let shown = smooth(0.0, 0.5, t) * smooth(all, all - 0.5, t);
                unsafe { self.dc.SetTransform(&placed(at, 0.18 * (t * 2.3).sin(), v(1.0, 1.0), view)) };
                self.faded(stepped(shown), v(16.0, 14.0), |me| me.butterfly(beat.max(0.12)))?;
            }
            Show::Bubbles => {
                if let Some(hand) = figure(look, &s.pose).hand(1) {
                    let at = borne(&s.pose, hand);
                    unsafe { self.dc.SetTransform(&placed(at, -0.35, v(1.0, 1.0), view)) };
                    self.faded(stepped(k), v(14.0, 22.0), |me| {
                        me.stroke(&[v(0.0, 2.0), v(0.0, -6.5)], hex(0x2F6E94), 1.0, 2.6)?;
                        me.stroke(&[v(0.0, 2.0), v(0.0, -6.5)], hex(0x6CC4F0), 1.0, 1.5)?;
                        me.ring(v(0.0, -10.4), v(4.0, 4.0), hex(0x2F6E94), 1.0, 2.6);
                        me.ring(v(0.0, -10.4), v(4.0, 4.0), hex(0x6CC4F0), 1.0, 1.5);
                        Ok(())
                    })?;
                }
                unsafe { self.dc.SetTransform(view) };
                for i in 0..11 {
                    let born = if i < 5 { 0.85 + 0.22 * i as f32 } else { 3.15 + 0.20 * (i - 5) as f32 };
                    let (e, life) = (t - born, 1.9 + 0.13 * (i % 4) as f32);
                    if !(0.0..life).contains(&e) {
                        continue;
                    }
                    let aside = 13.0 + 7.0 * (i % 5) as f32;
                    let at = borne(&s.pose, v(17.0, -70.0)) + v(aside * (1.0 - (-e * 1.6).exp()) * 1.8 + 2.5 * (e * 3.0 + i as f32).sin(), -22.0 * e - 3.0 * (i % 3) as f32 * e);
                    let r = [3.6, 2.3, 4.8, 3.0, 5.4, 2.6][i % 6] * smooth(0.0, 0.35, e);
                    self.soap(at, r, stepped(smooth(0.0, 0.1, e) * smooth(life, life - 0.12, e) * k))?;
                }
            }
            Show::Juggle => {
                for n in 0..3 {
                    let (at, turn) = habits::thrown(n, t);
                    unsafe { self.dc.SetTransform(&placed(borne(&s.pose, at), turn, v(0.62, 0.62), view)) };
                    self.faded(stepped(k), v(16.0, 16.0), |me| me.food(Food::Apricot, 0.0))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The hair that comes off, down to the ground, where it lies for a while.
    fn tufts(&mut self, t: f32, all: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let fur = Rgb::read(&look.fur.color).unwrap_or(hex(0xEDAA7C));
        let floor = s.above.unwrap_or(0.0);
        let goes = smooth(all, all - 0.6, t);
        for i in 0..TUFTS {
            let part = i as f32 / TUFTS as f32;
            let born = if part < 0.66 { mix(3.15, 5.15, part / 0.66) } else { mix(5.85, 7.55, (part - 0.66) / 0.34) };
            let e = t - born;
            if e < 0.0 {
                continue;
            }
            let mut dice = Dice::new(i as u64 * 31 + 7);
            let from = habits::cuts(born) + v(dice.between(-7.0, 3.0), dice.between(-4.0, 4.0));
            let (rest, aside) = (floor - dice.between(0.5, 3.0), dice.between(-46.0, 22.0));
            // It is light: the air holds it.
            let fast = dice.between(46.0, 66.0);
            let falls = fast * (e - 0.22 * (1.0 - (-e / 0.22).exp()));
            let lands = (rest - from.y).max(1.0);
            let p = (falls / lands).min(1.0);
            let at = v(from.x + aside * p + 4.0 * (e * 4.4 + i as f32).sin() * (1.0 - p), from.y + lands * p);
            let turn = dice.between(-1.0, 1.0) + 2.6 * (e.min(lands / fast) * 2.1 + i as f32).sin() * (1.0 - 0.6 * p);
            let long = dice.between(2.6, 4.8);
            unsafe { self.dc.SetTransform(&placed(at, turn, v(1.0, 1.0), view)) };
            let shown = smooth(0.0, 0.06, e) * goes;
            // Hairs that come together at one end, and curl.
            for (off, by) in [(-1.7f32, 0.76f32), (1.5, 0.88), (-0.6, 1.0), (0.6, 1.08)] {
                self.stroke(&[v(-long, off), v(-0.2 * long, off * 0.7 - 1.3), v(long, 0.7)], fur.times(by), shown, 0.85)?;
            }
        }
        Ok(())
    }

    /// Its teeth are on the left, and the hand is at its middle.
    fn comb_of_wood(&mut self) -> Result<()> {
        let (wood, edge) = (hex(0xD9964F), hex(0x6E431F));
        for n in 0..11 {
            let x = -11.0 + n as f32 * 2.2;
            self.stroke(&[v(x, 0.0), v(x, -8.6)], edge, 1.0, 1.9)?;
        }
        self.block((-12.6, -1.6, 12.6, 3.4), 2.2, wood, Some((edge, 0.6)));
        for n in 0..11 {
            let x = -11.0 + n as f32 * 2.2;
            self.stroke(&[v(x, 0.4), v(x, -8.4)], wood, 1.0, 1.1)?;
        }
        self.stroke(&[v(-10.4, -0.4), v(10.4, -0.4)], hex(0xF3C48A), 1.0, 0.8)
    }

    /// Its blades are above, and shake.
    fn clipper(&mut self, t: f32) -> Result<()> {
        let shakes = 0.5 * (t * 47.0).sin();
        for n in 0..6 {
            let x = -4.2 + n as f32 * 1.7 + shakes;
            self.stroke(&[v(x, -11.0), v(x, -15.0)], LINE, 1.0, 1.7)?;
            self.stroke(&[v(x, -11.0), v(x, -14.8)], STEEL, 1.0, 1.0)?;
        }
        self.block((-5.6, -12.4, 5.6, -8.4), 0.9, STEEL, Some((LINE, 0.6)));
        self.block((-4.9, -9.2, 4.9, 12.0), 3.6, hex(0x3E7FB8), Some((LINE, 0.6)));
        self.block((-3.4, -7.4, -1.6, 9.6), 0.9, hex(0x7DB6E2), None);
        self.block((0.4, -4.6, 2.8, 0.4), 1.2, hex(0xF2C14E), Some((LINE, 0.3)));
        Ok(())
    }

    /// They open and close about the screw, and cut upwards.
    fn scissors(&mut self, t: f32) -> Result<()> {
        let open = 0.10 + 0.34 * (t * habits::SNIPS * PI).sin().abs();
        for side in [-1.0f32, 1.0] {
            let at = |p: V2| v(p.x * side, p.y).turned(open * side);
            let blade = self.corners(&[at(v(0.9, 1.0)), at(v(1.9, -3.0)), at(v(-0.2, -16.5)), at(v(-1.2, -2.0))], true)?;
            self.sticker(&blade, STEEL, 1.0, 0.5);
            let ring = at(v(-4.2, 9.2));
            self.stroke(&[at(v(0.0, 0.0)), at(v(-2.6, 5.4))], hex(0x8E2B35), 1.0, 3.2)?;
            self.stroke(&[at(v(0.0, 0.0)), at(v(-2.6, 5.4))], hex(0xE2535F), 1.0, 2.0)?;
            self.ring(ring, v(3.4, 4.0), hex(0x8E2B35), 1.0, 3.2);
            self.ring(ring, v(3.4, 4.0), hex(0xE2535F), 1.0, 2.0);
        }
        self.oval(v(0.0, 0.0), v(1.0, 1.0), LINE);
        Ok(())
    }

    fn butterfly(&mut self, open: f32) -> Result<()> {
        for side in [-1.0f32, 1.0] {
            let at = |p: V2| v(p.x * side * open, p.y);
            let wing = |me: &Self, a: V2, b: V2, c: V2, d: V2| me.through(&[at(a), at(b), at(c), at(d)], true);
            let (up, low) = (wing(self, v(0.4, -0.5), v(4.6, -8.2), v(10.4, -7.0), v(7.4, -0.4))?, wing(self, v(0.4, 0.2), v(6.4, 0.4), v(7.6, 5.4), v(2.8, 6.0))?);
            self.sticker(&low, hex(0xF7B344), 1.0, 0.5);
            self.sticker(&up, hex(0xF27FA8), 1.0, 0.5);
            self.oval(at(v(7.0, -5.0)), v(1.5 * open, 1.4), hex(0xFFE9F1));
            self.oval(at(v(4.8, 3.4)), v(1.0 * open, 1.0), hex(0xFFF3D6));
            self.stroke(&[v(0.0, -4.0), v(side * 1.4, -7.0), v(side * 3.0, -8.6)], LINE, 1.0, 0.6)?;
        }
        self.block((-0.9, -4.4, 0.9, 5.2), 0.9, LINE, None);
        Ok(())
    }

    /// What it leans on when it is old, from its hand to the ground.
    pub(super) fn cane(&mut self, much: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let Some(hand) = figure(look, &s.pose).hand(1) else { return Ok(()) };
        let (at, floor) = (borne(&s.pose, hand), s.above.unwrap_or(0.0));
        let tip = v(at.x + 3.0, floor - 0.4);
        unsafe { self.dc.SetTransform(view) };
        let hook = (0..=8).map(|i| { let (sin, cos) = (i as f32 / 8.0 * PI).sin_cos(); at + v(3.4 * cos - 3.4, -4.0 - 4.4 * sin) });
        // From the ground up, and around over the hand.
        let line: Vec<V2> = std::iter::once(tip).chain(hook).collect();
        self.stroke(&line, hex(0x4A2C17), stepped(much), 3.6)?;
        self.stroke(&line, hex(0xA9713F), stepped(much), 2.2)
    }
}

