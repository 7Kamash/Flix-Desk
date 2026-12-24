//! What carries it down and then goes its own way: balloons, a bubble, a cloud,
//! a carpet, a jetpack, a propeller and two birds.
use super::chutes::{soft, Flight};
use super::painter::{placed, stepped, Painter};
use super::paper::BALL;
use super::props::borne;
use super::sails::piece;
use crate::body::chutes::FLAPS;
use crate::body::figure::{HEAD, NECK};
use crate::body::wear::tall;
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFFFF);
const CORD: Rgb = hex(0x6B5F6C);
const WOOD: Rgb = hex(0xB07A45);
const INK: Rgb = hex(0x33283A);
const SMOKE: Rgb = hex(0xE9E6EC);
const FLAT: Matrix3x2 = Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 };

/// Points on a part of an oval, from one angle to another.
fn arc(middle: V2, half: V2, from: f32, to: f32) -> Vec<V2> {
    (0..=14).map(|i| { let (s, c) = mix(from, to, i as f32 / 14.0).sin_cos(); middle + v(c * half.x, s * half.y) }).collect()
}

impl Painter {
    /// Seven of them on strings, some in each hand. They fly on when it lets
    /// go, or burst one after the other.
    pub(super) fn balloons(&mut self, f: &Flight) -> Result<()> {
        // From between its hands, which of these has it, and its color: how
        // much of the second one, and how much lighter.
        const BUNCH: [(V2, usize, (f32, f32)); 7] = [
            (v(-19.0, -141.0), 0, (1.0, 0.0)),
            (v(21.0, -143.0), 1, (0.0, 0.0)),
            (v(-39.0, -109.0), 0, (0.0, 0.0)),
            (v(40.0, -111.0), 1, (1.0, 0.0)),
            (v(0.5, -113.0), 1, (0.5, 0.52)),
            (v(-21.0, -80.0), 0, (1.0, 0.44)),
            (v(21.0, -81.0), 1, (0.0, 0.44)),
        ];
        const BURSTS: [f32; 7] = [0.32, 0.58, 0.04, 0.45, 0.18, 0.70, 0.84];
        let (t, clock) = (f.down, f.s.clock);
        let shown = smooth(1.05, 0.55, t);
        if f.ahead || f.c.out <= 0.0 || shown <= 0.0 {
            return Ok(());
        }
        let (middle, turn) = (f.middle(), -0.40 * f.c.swing);
        let all: Vec<(V2, V2, f32, Rgb)> = BUNCH.iter().enumerate().map(|(i, (at, hand, (second, light)))| {
            let n = i as f32;
            let open = if f.failed > 0.0 { 1.0 } else { f.open };
            let size = ((open * 1.75 - n * 0.11).clamp(0.0, 1.0) * mix(1.0, open, 0.5)).max(0.16 * f.c.out);
            let sways = v(1.6 * (clock * 1.9 + n * 1.3).sin(), 1.4 * (clock * 2.3 + n * 1.7).sin());
            let flies = v(at.x * 0.45 * t, -(30.0 * t + 100.0 * t * t) * (1.0 + 0.10 * (n * 2.1).sin()));
            let place = middle + (v(n * 1.5 - 4.5, -14.0 - n).to(*at, smooth(0.16, 1.0, size)) + sways * size).turned(turn) + flies;
            (place, f.hands[*hand], size, f.dye[0].to(f.dye[1], *second).to(WHITE, *light))
        }).collect();
        unsafe { self.dc.SetTransform(&f.whole) };
        self.faded(stepped(shown), v(200.0, 420.0), |me| {
            for (i, (at, hand, size, _)) in all.iter().enumerate() {
                if f.failed > BURSTS[i] {
                    continue;
                }
                let low = *at + v(0.0, (BALL.y + 2.0) * size).turned(turn);
                // Loose, the string goes along.
                let end = hand.to(low + v(3.0 * (clock * 5.0 + i as f32).sin(), 40.0), smooth(0.0, 0.10, t));
                me.stroke(&[low, low.to(end, 0.5) + v(2.4 * (clock * 2.1 + i as f32).sin(), 0.0), end], CORD, 0.95, 0.85)?;
            }
            for (i, (at, _, size, color)) in all.iter().enumerate() {
                let bursts = f.failed - BURSTS[i];
                if f.failed > 0.0 && bursts > 0.0 {
                    me.bang(*at, bursts, *color, &f.whole)?;
                    continue;
                }
                let by = size * 1.06;
                unsafe { me.dc.SetTransform(&placed(*at, turn + 0.10 * (clock * 1.5 + i as f32 * 2.0).sin() + (at.x - middle.x) * 0.004, v(by, by), &f.whole)) };
                me.rubber(*color)?;
            }
            Ok(())
        })?;
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// A bubble of soap around all of it. The ground is too much for that.
    pub(super) fn around_it(&mut self, f: &Flight) -> Result<()> {
        const R: f32 = 65.0;
        let (clock, k, zero) = (f.s.clock, f.open, v(0.0, 0.0));
        if f.c.out <= 0.0 {
            return Ok(());
        }
        // Blown up from between its fingers.
        let r = mix(9.0 * f.c.out, R, k);
        let mut at = borne(&f.s.pose, (f.hands[1] + v(3.0, -9.0)).to(v(0.0, -47.0), smooth(0.0, 0.7, k)));
        let wobbles = 0.026 * (clock * 3.1).sin() + 0.05 * (1.0 - k.min(1.0)) * (clock * 17.0).sin();
        let mut half = v(r * (1.0 + wobbles), r * (1.0 - wobbles));
        if let Some(above) = f.s.above {
            // It stands on the ground, and gets wider.
            let flat = (at.y + half.y - above).clamp(0.0, half.y * 0.5);
            half = half + v(flat * 0.22, -flat * 0.5);
            at.y -= flat * 0.5;
        }
        let gone = if f.failed > 0.0 { f.failed } else if f.c.down.is_some() { f.down - 0.09 } else { -1.0 };
        if gone > 0.0 {
            return if f.ahead { self.pops(at, half, gone, f) } else { Ok(()) };
        }
        let there = placed(at, 0.0, v(half.x / R, half.y / R), f.view);
        unsafe { self.dc.SetTransform(&there) };
        let (color, second) = (f.paint[0], f.paint[1]);
        if !f.ahead {
            return self.glow(zero, v(R, R), &[(0.0, color.at(0.9), 0.10), (0.70, color.at(0.75), 0.16), (1.0, color.at(0.5), 0.30)]);
        }
        self.glow(zero, v(R, R), &[(0.0, WHITE, 0.03), (0.52, color.at(0.60), 0.05), (0.76, color.at(0.50), 0.18), (0.90, second.at(0.50), 0.44), (0.965, WHITE, 0.80), (1.0, color.at(0.35), 0.55)])?;
        unsafe { self.dc.SetTransform(&placed(zero, 0.30 * (clock * 0.8).sin(), v(1.0, 1.0), &there)) };
        // Its colors swim on it.
        for (ink, r, from, to, wide, alpha) in [(second.at(0.42), 58.0, 1.85, 3.25, 8.0, 0.30), (color.at(0.30), 59.0, 3.55, 4.30, 6.0, 0.34), (hex(0xFFF3A8), 59.5, 0.15, 0.95, 5.0, 0.42), (second.at(0.42), 60.0, 5.55, 6.15, 5.0, 0.34), (color.at(0.30), 57.0, 1.10, 1.75, 5.0, 0.26)] {
            self.stroke(&arc(zero, v(r, r), from, to), ink, alpha * 0.55, wide * 1.7)?;
            self.stroke(&arc(zero, v(r, r), from, to), ink, alpha, wide * 0.8)?;
        }
        unsafe { self.dc.SetTransform(&there) };
        // A window is seen in it, twice.
        let window: Vec<V2> = arc(zero, v(54.0, 54.0), -1.18, -0.52).into_iter().chain(arc(v(3.0, -3.0), v(41.0, 41.0), -0.56, -1.12)).collect();
        let window = self.through(&window, true)?;
        unsafe { self.dc.FillGeometry(&window, self.ink(WHITE, 0.72), None) };
        self.stroke(&arc(zero, v(52.0, 52.0), -0.36, -0.26), WHITE, 0.80, 5.0)?;
        self.stroke(&arc(zero, v(53.0, 53.0), 2.05, 2.62), WHITE, 0.55, 3.4)?;
        self.stroke(&arc(zero, v(R - 0.4, R - 0.4), 0.0, TAU), color.at(0.10), 0.55, 0.9)
    }

    /// What is left of a bubble: drops.
    fn pops(&mut self, at: V2, half: V2, t: f32, f: &Flight) -> Result<()> {
        let (far, shown) = (1.0 - (-t * 8.0).exp(), stepped(smooth(0.52, 0.22, t)));
        if shown <= 0.0 {
            return Ok(());
        }
        unsafe { self.dc.SetTransform(f.view) };
        for i in 0..18 {
            let angle = i as f32 / 18.0 * TAU + 0.2 * (i as f32 * 2.7).sin();
            let (s, c) = angle.sin_cos();
            if t < 0.16 {
                self.stroke(&arc(at, half * (1.0 + 0.10 * far), angle, angle + 0.16), WHITE, 0.9 * (1.0 - t / 0.16), 1.8)?;
            }
            let drop = at + v(c, s).times(half) * (0.97 + (0.18 + 0.10 * (i % 3) as f32) * far) + v(0.0, 95.0 * t * t);
            let r = [2.7, 1.7, 2.1][i % 3] * mix(1.0, 0.6, far);
            let color = f.paint[i % 2];
            self.oval_in(drop, v(r + 0.6, r + 0.6), color.at(0.05), 0.80 * shown);
            self.oval_in(drop, v(r, r), color.at(0.72), shown);
            self.oval_in(drop + v(0.3, -0.4) * r, v(r, r) * 0.34, WHITE, shown);
        }
        Ok(())
    }

    fn oval_in(&self, at: V2, half: V2, color: Rgb, alpha: f32) {
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: super::painter::point(at), radiusX: half.x, radiusY: half.y }, self.ink(color, alpha)) };
    }

    /// Something soft of many parts, with one line around all.
    fn puffs(&mut self, all: &[(V2, V2)], light: Rgb, shade: Rgb) -> Result<()> {
        for (at, half) in all {
            self.oval(*at, *half + v(1.0, 1.0), shade.times(0.70));
        }
        for (at, half) in all {
            self.glow_from(*at, *half, v(0.22, -0.46), &[(0.0, light, 1.0), (0.52, light, 1.0), (0.84, light.to(shade, 0.55), 1.0), (1.0, light.to(shade, 0.92), 1.0)])?;
        }
        Ok(())
    }

    /// It sits in it as in an armchair.
    pub(super) fn sky(&mut self, f: &Flight) -> Result<()> {
        const BEHIND: [(V2, V2); 7] = [(v(-24.0, -40.0), v(22.0, 18.0)), (v(25.0, -41.0), v(23.0, 18.0)), (v(0.0, -24.0), v(42.0, 26.0)), (v(-64.0, -5.0), v(17.0, 14.0)), (v(65.0, -6.0), v(16.0, 14.0)), (v(-45.0, -19.0), v(22.0, 18.0)), (v(46.0, -20.0), v(23.0, 18.0))];
        const AHEAD: [(V2, V2); 5] = [(v(-50.0, 6.0), v(20.0, 13.0)), (v(51.0, 5.0), v(20.0, 13.0)), (v(0.0, 12.0), v(25.0, 12.0)), (v(-27.0, 11.0), v(22.0, 13.5)), (v(28.0, 10.0), v(22.0, 13.0))];
        let (clock, t) = (f.s.clock, f.down.max(f.failed));
        let shown = if f.failed > 0.0 { smooth(0.50, 0.10, t) } else { smooth(0.95, 0.25, t) };
        // While it is small, all of it is in its hand.
        if f.c.out <= 0.0 || shown <= 0.0 || f.ahead && f.open < 0.15 && f.failed <= 0.0 {
            return Ok(());
        }
        let open = if f.failed > 0.0 { 1.0 } else { f.open };
        // On the ground it gets flat, and then it is only mist.
        let near = f.s.above.map_or(1.0, |above| (above / 24.0).clamp(0.0, 1.0));
        let low = mix(0.42, 1.0, near);
        let hand = f.hands[1] + v(4.0, -6.0);
        let puff = |i: usize, (at, half): (V2, V2)| {
            let n = i as f32;
            let size = (open * 1.7 - n * 0.07).clamp(0.0, 1.0) * mix(1.0, open, 0.6) * (1.0 + 0.025 * (clock * 2.2 + n * 1.9).sin());
            let flat = if at.y > 0.0 { low } else { 1.0 };
            let place = v(at.x * mix(1.18, 1.0, near) * (1.0 + 0.85 * t), at.y * flat + 0.8 * (clock * 1.8 + n * 1.3).sin());
            ((hand + at * 0.12).to(place, smooth(0.0, 0.5, size)), half.times(v(1.0 + 0.35 * t, flat * (1.0 - 0.30 * t))) * size.max(0.16 * f.c.out))
        };
        unsafe { self.dc.SetTransform(&f.whole) };
        let (light, shade) = (f.dye[0], f.dye[1]);
        if !f.ahead && open > 0.6 {
            // Wisps of it stay above.
            for i in 0..6 {
                let far = (clock / 1.5 + i as f32 * 0.38).fract();
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let at = v(side * (58.0 + 9.0 * ((i * 5) % 4) as f32 - 10.0 * far), 2.0 - 78.0 * far);
                let r = mix(6.5, 2.0, far);
                let alpha = 0.85 * shown * smooth(0.0, 0.15, far) * smooth(1.0, 0.55, far) * near;
                self.oval_in(at, v(r * 1.3 + 0.8, r + 0.8), shade.times(0.72), alpha * 0.6);
                self.oval_in(at, v(r * 1.3, r), light.to(shade, 0.12), alpha);
            }
        }
        let (part, first): (&[(V2, V2)], usize) = if f.ahead { (&AHEAD, 7) } else { (&BEHIND, 0) };
        let part: Vec<(V2, V2)> = part.iter().enumerate().map(|(i, p)| puff(i + first, *p)).collect();
        self.faded(stepped(shown), v(240.0, 160.0), |me| me.puffs(&part, light, shade))?;
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// Woven, with a border and with fringes, and it waves below its feet.
    pub(super) fn carpet(&mut self, f: &Flight) -> Result<()> {
        let (clock, t) = (f.s.clock, f.down);
        let k = if f.failed > 0.0 { 1.0 } else { f.open };
        let leaves = (t - 0.32).max(0.0);
        let shown = if f.failed > 0.0 { smooth(0.95, 0.45, f.failed) } else { smooth(1.20, 0.80, t) };
        if f.ahead || f.c.out <= 0.0 || shown <= 0.0 {
            return Ok(());
        }
        let hand = f.hands[1] + v(4.0, 4.0);
        // It is a roll at first, and lies flat on the ground.
        let near = f.s.above.map_or(1.0, |above| (above / 12.0).clamp(0.0, 1.0)).max(smooth(0.0, 0.25, leaves));
        let wide = mix(7.0, 76.0, k) * f.c.out;
        let deep = mix(0.5, 1.0, near) * mix(0.35, 1.0, k.min(1.0));
        let at = |p: f32, q: f32| {
            let side = p * 2.0 - 1.0;
            let far = side.abs();
            let waves = (5.4 * (p * 7.4 - clock * 6.6 + q * 0.7).sin() * (0.10 + 0.90 * far.powf(1.3)) - 5.0 * far * far) * near * k.min(1.0);
            v(side * wide * mix(0.95, 1.05, q), mix(-8.0, 11.0, q) * deep + waves)
        };
        let away = if f.failed > 0.0 { v(60.0 * f.failed, -260.0 * f.failed) } else { v(470.0 * leaves * leaves, -210.0 * leaves * leaves) };
        let turn = if f.failed > 0.0 { 3.4 * f.failed } else { -0.55 * leaves };
        unsafe { self.dc.SetTransform(&placed(hand.to(v(0.0, 1.5), smooth(0.0, 0.8, k)) + away, turn, v(1.0, 1.0), &f.whole)) };
        let (red, gold) = (f.paint[0], f.paint[1]);
        self.faded(stepped(shown), v(150.0, 90.0), |me| {
            let dark = red.at(0.0).times(0.62);
            // Fringes at both ends.
            let fringe: Vec<Vec<V2>> = (0..18).map(|i| {
                let (end, q) = ((i % 2) as f32, 0.04 + (i / 2) as f32 * 0.115);
                let (side, a, wave) = (end * 2.0 - 1.0, at(end, q), clock * 9.0 + q * 11.0);
                vec![a, a + v(side * 4.6, 0.6 + 1.2 * wave.sin()) * k.min(1.0), a + v(side * 8.2, 2.4 + 2.2 * (wave - 0.8).sin()) * k.min(1.0)]
            }).collect();
            me.threads(&fringe, gold.at(0.0).times(0.66), 1.0, 2.6)?;
            me.threads(&fringe, gold.at(0.60), 1.0, 1.5)?;
            // How thick it is.
            let whole = piece(&at, (0.0, 1.0), (0.0, 1.0));
            let near = |low: f32| (0..=16).map(move |i| (i as f32 / 16.0, low));
            let below: Vec<V2> = near(0.0).chain(near(3.0).rev()).map(|(p, low)| at(p, 1.0) + v(0.0, low)).collect();
            let (shape, below) = (me.corners(&whole, true)?, me.corners(&below, true)?);
            unsafe {
                me.dc.DrawGeometry(&below, me.ink(dark, 1.0), 2.0, &me.round);
                me.dc.DrawGeometry(&shape, me.ink(dark, 1.0), 2.0, &me.round);
                me.dc.FillGeometry(&below, me.ink(red.at(0.0).times(0.80), 1.0), None);
            }
            me.airy(&shape, bounds(&whole), &red)?;
            // A golden border, and one more line within.
            for (a, b, c, d, tone, alpha) in [(0.03, 0.97, 0.07, 0.19, 0.55, 1.0), (0.03, 0.97, 0.81, 0.93, 0.55, 1.0), (0.03, 0.055, 0.07, 0.93, 0.55, 1.0), (0.945, 0.97, 0.07, 0.93, 0.55, 1.0), (0.08, 0.92, 0.27, 0.31, 0.75, 0.75), (0.08, 0.92, 0.69, 0.73, 0.75, 0.75)] {
                let part = me.corners(&piece(&at, (a, b), (c, d)), true)?;
                unsafe { me.dc.FillGeometry(&part, me.ink(gold.at(tone), alpha), None) };
            }
            // Stars woven into it.
            for (p, r) in [(0.17, 0.045), (0.30, 0.055), (0.70, 0.055), (0.83, 0.045), (0.5, 0.10)] {
                for (by, color) in [(1.0, gold.at(0.60)), (0.62, red.at(0.20)), (0.30, gold.at(0.80))] {
                    let star: Vec<V2> = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)].iter().map(|(x, y)| at(p + x * r * by, 0.5 + y * 0.18 * by)).collect();
                    let star = me.corners(&star, true)?;
                    unsafe { me.dc.FillGeometry(&star, me.ink(color, 1.0), None) };
                }
            }
            let ends = me.along(at(0.0, 0.5), at(1.0, 0.5), &FLAT, &[(0.0, dark, 0.34), (0.30, dark, 0.0), (0.62, WHITE, 0.0), (0.84, WHITE, 0.16), (1.0, dark, 0.10)])?;
            unsafe { me.dc.FillGeometry(&shape, &ends, None) };
            Ok(())
        })?;
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// Colors of something round that stands upright, `half` wide.
    fn upright(&mut self, x: f32, half: f32, ramp: &Ramp) -> Result<windows::Win32::Graphics::Direct2D::ID2D1LinearGradientBrush> {
        self.along(v(x - half, 0.0), v(x + half, 0.0), &FLAT, &[(0.0, ramp.at(0.05), 1.0), (0.30, ramp.at(0.45), 1.0), (0.62, ramp.at(0.95), 1.0), (0.80, ramp.at(0.55), 1.0), (1.0, ramp.at(0.16), 1.0)])
    }

    /// Two tanks on its back, with fire below them, and straps in front.
    pub(super) fn jets(&mut self, f: &Flight) -> Result<()> {
        let (clock, k, up) = (f.s.clock, f.open.min(1.0), f.s.pose.up);
        let size = f.c.out * (1.0 - smooth(0.55, 1.05, f.down));
        if size <= 0.02 {
            return Ok(());
        }
        let (metal, red) = (f.paint[0], f.paint[1]);
        if f.ahead {
            // Over the shoulders and down to a belt with a buckle.
            unsafe { self.dc.SetTransform(&f.whole) };
            let shown = smooth(0.3, 0.9, size);
            let belt = [v(-25.0, -27.0), v(-13.0, -24.0), v(0.0, -23.0), v(13.0, -24.0), v(25.0, -27.0)].to_vec();
            let strap = |side: f32| vec![v(side * 17.5, -48.0), v(side * 19.4, -40.0), v(side * 18.4, -31.0), v(side * 13.0, -24.4)];
            for line in [strap(-1.0), strap(1.0), belt] {
                let line: Vec<V2> = line.into_iter().map(|p| p - v(0.0, up)).collect();
                self.stroke(&line, red.at(0.0).times(0.60), shown, 5.4)?;
                self.stroke(&line, red.at(0.46), shown, 3.8)?;
            }
            unsafe { self.dc.SetTransform(&placed(v(0.0, -23.0 - up), 0.0, v(shown, shown), &f.whole)) };
            self.block((-5.0, -4.2, 5.0, 4.2), 1.8, metal.at(0.62), Some((metal.at(0.0).times(0.55), 0.8)));
            self.block((-2.6, -1.9, 2.6, 1.9), 0.9, metal.at(0.10), None);
            unsafe { self.dc.SetTransform(f.view) };
            return Ok(());
        }
        // From its back, and back there again.
        unsafe { self.dc.SetTransform(&placed(v(0.0, -40.0 - up), 0.0, v(size, size), &f.whole)) };
        let burns = if f.failed > 0.0 { smooth(0.30, 0.0, f.failed) * (0.5 + 0.5 * (clock * 70.0).sin()).round() } else { k * smooth(0.12, 0.0, f.down) };
        for (n, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let x = side * 37.0;
            // Smoke stays behind: it goes up, now that all else goes down.
            for i in 0..5 {
                let far = (clock / 0.85 + i as f32 / 5.0 + n as f32 * 0.09).fract();
                let (tint, much, from) = if f.failed > 0.0 { (hex(0x5B5360), 1.0, -34.0) } else { (SMOKE, 0.75 * k * smooth(0.5, 0.2, f.down), 40.0) };
                let at = v(x + side * (5.0 + 17.0 * far) + 3.0 * (far * 7.0 + i as f32).sin(), from - 62.0 * far);
                let r = mix(3.0, 8.5, far);
                let alpha = much * smooth(0.0, 0.15, far) * smooth(1.0, 0.45, far);
                self.oval_in(at, v(r + 0.7, r + 0.7), tint.times(0.66), 0.55 * alpha);
                self.oval_in(at, v(r, r), tint, alpha);
                self.oval_in(at + v(0.25, -0.28) * r, v(r, r) * 0.55, tint.to(WHITE, 0.5), 0.6 * alpha);
            }
            if burns > 0.02 {
                let long = (30.0 + 6.0 * (clock * 31.0 + side).sin() + 4.0 * (clock * 47.0 + side * 2.0).sin()) * burns;
                for (by, wide, color, tip) in [(1.0, 7.4, hex(0xFF8A2E), hex(0xFF5A36)), (0.72, 5.0, hex(0xFFD04A), hex(0xFF9A30)), (0.42, 2.9, hex(0xFFFBE0), hex(0xFFE27A))] {
                    let sway = 2.0 * (clock * 23.0 + by * 5.0 + side).sin();
                    let flame = soft(&[v(x - wide * 0.72, 29.0), v(x - wide, 29.0 + long * by * 0.34), v(x + sway, 29.0 + long * by), v(x + wide, 29.0 + long * by * 0.34), v(x + wide * 0.72, 29.0)]);
                    let shape = self.corners(&flame, true)?;
                    let fire = self.along(v(x, 28.0), v(x, 29.0 + long * by), &FLAT, &[(0.0, color, 1.0), (0.55, color, 1.0), (1.0, tip, 0.35)])?;
                    unsafe { self.dc.FillGeometry(&shape, &fire, None) };
                }
            }
            // The nozzle, the tank, its round top and a band around it.
            let nozzle = self.corners(&[v(x - 4.6, 20.0), v(x + 4.6, 20.0), v(x + 7.0, 30.0), v(x - 7.0, 30.0)], true)?;
            let shade = metal.at(0.0).times(0.50);
            let brass = self.upright(x, 7.0, &Ramp::of(hex(0x7A7480)))?;
            unsafe {
                self.dc.DrawGeometry(&nozzle, self.ink(shade, 1.0), 2.0, &self.round);
                self.dc.FillGeometry(&nozzle, &brass, None);
            }
            let tank = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x - 10.5, top: -30.0, right: x + 10.5, bottom: 22.0 }, radiusX: 9.6, radiusY: 9.6 };
            let steel = self.upright(x, 10.5, &metal)?;
            unsafe {
                self.dc.DrawRoundedRectangle(&tank, self.ink(shade, 1.0), 2.2, None);
                self.dc.FillRoundedRectangle(&tank, &steel);
            }
            let cap: Vec<V2> = arc(v(x, -20.0), v(10.5, 13.0), PI, TAU).into_iter().chain(arc(v(x, -20.0), v(10.5, 2.4), 0.0, PI)).collect();
            let band: Vec<V2> = arc(v(x, 4.0), v(10.5, 2.4), PI, 0.0).into_iter().chain(arc(v(x, 10.5), v(10.5, 2.4), 0.0, PI)).collect();
            let paint = self.upright(x, 10.5, &red)?;
            for part in [cap, band] {
                let part = self.corners(&part, true)?;
                unsafe {
                    self.dc.DrawGeometry(&part, self.ink(red.at(0.0).times(0.60), 1.0), 1.2, &self.round);
                    self.dc.FillGeometry(&part, &paint, None);
                }
            }
        }
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// A cap with blades that go round.
    pub(super) fn blades(&mut self, f: &Flight) -> Result<()> {
        const LONG: f32 = 63.0;
        let (clock, pose, lost) = (f.s.clock, &f.s.pose, f.failed > 0.0);
        let away = smooth(0.74, 1.08, f.down);
        if f.c.out <= 0.0 || away >= 1.0 || !f.ahead {
            return Ok(());
        }
        let (paint, second) = (f.paint[0], f.paint[1]);
        // It goes along with the head, and from the hand to there and back.
        let neck = v(0.0, NECK - pose.up) + pose.nod * 0.5;
        let on_head = Matrix3x2 { M31: -neck.x, M32: -neck.y, ..FLAT } * placed(neck, pose.tilt, v(1.0, 1.0), &f.whole);
        let has_hat = f.look.clothes.hat.is_on();
        let worn = HEAD.0 + f.head() + v(0.0, if has_hat { 4.0 - tall(f.look) } else { -18.0 });
        let at = f.hands[1].to(worn, f.c.held * (1.0 - away)) + v(0.0, -16.0 * (away * PI).sin());
        let size = mix(0.30, 1.0, f.c.held) * f.c.out * mix(1.0, 0.25, away);
        let there = placed(at, 0.0, v(size, size), &on_head);
        unsafe { self.dc.SetTransform(&there) };
        let dark = paint.at(0.0).times(0.62);
        let top = if has_hat { 0.0 } else { -25.0 };
        // Its stick, and then the cap over that.
        for (wide, color) in [(4.2, second.at(0.0).times(0.55)), (2.6, hex(0xA9A4B0)), (0.9, WHITE)] {
            self.stroke(&[v(0.0, top + 3.0), v(0.0, top - 13.0)], color, 1.0, wide)?;
        }
        if has_hat {
            self.oval(v(0.0, 0.5), v(7.0, 3.0), second.at(0.0).times(0.6));
            self.oval(v(0.0, 0.0), v(6.0, 2.3), second.at(0.50));
        } else {
            let dome: Vec<V2> = arc(v(0.0, 1.5), v(31.0, 27.0), PI, TAU).into_iter().chain(arc(v(0.0, 1.5), v(31.0, 5.0), 0.0, PI)).collect();
            let shape = self.corners(&dome, true)?;
            unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.0, &self.round) };
            self.airy(&shape, bounds(&dome), &paint)?;
            // Sewn of parts, which turn with the head.
            let seams: Vec<Vec<V2>> = (0..6).filter_map(|i| {
                let (s, c) = (pose.turn + pose.head.x + i as f32 / 6.0 * TAU + 0.52).sin_cos();
                (c > 0.05).then(|| (0..=10).map(|n| { let (far, up) = (n as f32 / 10.0 * PI * 0.5).sin_cos(); v(31.0 * s * far, 1.5 - 27.0 * up + 5.0 * c * far) }).collect())
            }).collect();
            self.threads(&seams, dark, 0.55, 0.9)?;
            let rim = arc(v(0.0, 1.0), v(31.4, 5.4), 0.0, PI);
            self.stroke(&rim, second.at(0.0).times(0.62), 1.0, 7.2)?;
            self.stroke(&rim, second.at(0.46), 1.0, 5.6)?;
        }
        // They stop when it is down, and hang.
        let slows = f.down.min(0.80);
        let turns = 21.0 * (clock - f.down) + 21.0 * (slows - slows * slows / 1.6);
        let open = if lost { 1.0 } else { f.open.min(1.0) } * mix(1.0, 0.55, smooth(0.45, 0.80, f.down));
        let fast = open * smooth(0.55, 0.0, f.down) * if lost { smooth(0.5, 0.0, f.failed) } else { 1.0 };
        let hub = v(0.0, top - 14.0);
        if fast > 0.05 {
            // So fast that one sees a disc.
            let fast = stepped(fast);
            self.glow(hub, v(LONG + 1.5, (LONG + 1.5) * 0.24), &[(0.0, second.at(0.7), 0.34 * fast), (0.72, second.at(0.6), 0.20 * fast), (0.96, second.at(0.35), 0.40 * fast), (1.0, second.at(0.2), 0.0)])?;
        }
        let blade = |me: &mut Self, turn: f32, shown: f32| -> Result<()> {
            let (s, c) = turn.sin_cos();
            let way = v(c * mix(0.25, 1.0, open), s * 0.24 * open + 0.62 * (1.0 - open));
            // Its broad side is seen a little from below.
            let broad = v(-s * 0.35, mix(0.62, 0.95, s.abs()));
            let line = |side: f32| (0..=10).map(move |i| { let t = i as f32 / 10.0; hub + way * (LONG * mix(0.04, 1.0, t)) + broad * (side * 7.2 * (t.powf(0.6) * (1.0 - t.powi(5))).max(0.10)) });
            let points: Vec<V2> = line(-1.0).chain(line(1.0).rev()).collect();
            let shape = me.corners(&points, true)?;
            unsafe { me.dc.DrawGeometry(&shape, me.ink(second.at(0.0).times(0.62), shown), 1.8, &me.round) };
            let shown = stepped(shown);
            let light = me.along(hub, hub + way * LONG, &FLAT, &[(0.0, second.at(0.30), shown), (0.80, second.at(0.62), shown), (0.81, WHITE, shown), (1.0, WHITE, shown)])?;
            unsafe { me.dc.FillGeometry(&shape, &light, None) };
            Ok(())
        };
        // The one behind the stick comes first.
        let first = if turns.sin() < 0.0 { 0.0 } else { PI };
        for part in [first, PI - first] {
            if lost && part == 0.0 {
                // One is gone with the wind.
                let t = f.failed;
                unsafe { self.dc.SetTransform(&placed(v(70.0 * t, -150.0 * t), 4.0 * t, v(1.0, 1.0), &there)) };
                blade(self, 0.3, smooth(0.9, 0.5, t))?;
                unsafe { self.dc.SetTransform(&there) };
            } else {
                blade(self, turns + part, mix(1.0, 0.80, fast))?;
            }
            if part == first {
                self.oval(hub, v(4.4, 4.0), paint.at(0.0).times(0.55));
                self.glow_from(hub, v(3.6, 3.2), v(0.3, -0.4), &[(0.0, paint.at(0.95), 1.0), (0.6, paint.at(0.50), 1.0), (1.0, paint.at(0.15), 1.0)])?;
            }
        }
        if lost {
            for i in 0..4 {
                let far = (clock / 0.7 + i as f32 / 4.0).fract();
                let r = mix(2.0, 7.0, far);
                self.oval_in(hub + v(4.0 * (far * 6.0 + i as f32).sin(), -8.0 - 40.0 * far), v(r, r), hex(0x6B6370), 0.75 * smooth(0.0, 0.2, far) * smooth(1.0, 0.4, far));
            }
        }
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// They hold the ropes of a swing, and one of them has a hard time.
    pub(super) fn birds(&mut self, f: &Flight) -> Result<()> {
        let (clock, t) = (f.s.clock, f.down.max(f.failed));
        let shown = smooth(1.15, 0.65, t);
        if f.ahead || f.c.out <= 0.0 || shown <= 0.0 {
            return Ok(());
        }
        let k = if f.failed > 0.0 { 1.0 } else { f.open };
        let seat = v(0.0, -10.0 - f.s.pose.up);
        // The swing comes out of its hand, and is gone soon after.
        let (gone, taut) = (smooth(0.45, 0.10, f.down), smooth(0.15, 0.75, k) * smooth(0.08, 0.0, t));
        let bird = |i: usize| {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let flap = clock * FLAPS * TAU + i as f32 * 0.9;
            let comes = 1.0 - k.min(1.0);
            let off = v(side * (34.0 * t + 80.0 * t * t), -(if f.failed > 0.0 { 190.0 } else { 46.0 } * t + 110.0 * t * t));
            (v(side * (61.0 + 95.0 * comes), -153.0 - 34.0 * comes - 3.6 * flap.cos()) + off, side, flap)
        };
        unsafe { self.dc.SetTransform(&f.whole) };
        if gone > 0.0 {
            for i in 0..2 {
                let ((at, side, _), hand) = (bird(i), f.hands[i]);
                // Without a bird the rope is blown up, or falls down.
                let free = hand + if f.failed > 0.0 { v(side * 5.0 + 5.0 * (clock * 19.0 + side).sin(), -44.0) } else { v(side * 9.0, 22.0) };
                let from = free.to(at + v(-side * 2.0, 15.0), taut);
                let end = hand.to(v(side * 36.0, seat.y + 1.0), smooth(0.2, 0.8, k));
                for (color, wide) in [(WOOD.times(0.42), 2.7), (hex(0xD9BC8B), 1.5)] {
                    self.stroke(&[from, hand], color, gone * f.c.out, wide)?;
                    self.stroke(&[hand, end], color, gone * f.c.out, wide)?;
                }
            }
            let wide = mix(10.0, 41.0, k.min(1.0)) * f.c.out;
            unsafe { self.dc.SetTransform(&placed(f.hands[1].to(seat, smooth(0.0, 0.7, k)), 0.0, v(1.0, 1.0), &f.whole)) };
            self.faded(stepped(gone), v(60.0, 20.0), |me| {
                me.block((-wide, -1.0, wide, 5.0), 2.4, WOOD, Some((WOOD.times(0.45), 1.0)));
                me.stroke(&[v(-wide + 3.0, 0.8), v(wide - 3.0, 0.8)], WOOD.to(WHITE, 0.40), 0.9, 1.0)
            })?;
        }
        if k > 0.02 {
            for i in 0..2 {
                let (at, side, flap) = bird(i);
                // It looks at the creature, and away it goes with its beak
                // ahead.
                let to = if t > 0.12 { side } else { -side };
                let there = placed(at, 0.10 * side * (1.0 - t.min(1.0)) - 0.35 * to * smooth(0.12, 0.5, t), v(to, 1.0), &f.whole);
                unsafe { self.dc.SetTransform(&there) };
                self.faded(stepped(shown * smooth(0.02, 0.25, k)), v(60.0, 60.0), |me| me.bird(f, flap, i == 1 && t <= 0.12, &there))?;
            }
        }
        unsafe { self.dc.SetTransform(f.view) };
        Ok(())
    }

    /// Small and round, looking to the right, with its feet below; `flap` is
    /// where its wings are on their way around.
    fn bird(&mut self, f: &Flight, flap: f32, works: bool, view: &Matrix3x2) -> Result<()> {
        let (blue, gold) = (f.paint[0], f.paint[1]);
        let dark = blue.at(0.0).times(0.58);
        // From below to high up behind it, faster on the way down.
        let turn = mix(-0.55, 1.25, 0.5 + 0.5 * (flap + 0.35 * flap.cos()).sin());
        let wing = |me: &mut Self, at: V2, turn: f32, long: f32, tone: f32| -> Result<()> {
            let points = soft(&[v(3.0, 3.0), v(-2.0, -5.0), v(-13.0 * long, -8.0), v(-25.0 * long, -4.6), v(-29.0 * long, 0.4), v(-22.0 * long, 1.0), v(-23.0 * long, 4.6), v(-15.0 * long, 4.0), v(-15.0 * long, 7.6), v(-6.0, 6.4), v(3.0, 3.0)]);
            let shape = me.corners(&points, true)?;
            unsafe {
                me.dc.SetTransform(&placed(at, turn, v(1.0, 1.0), view));
                me.dc.DrawGeometry(&shape, me.ink(dark, 1.0), 1.8, &me.round);
            }
            let light = me.along(v(-26.0 * long, -4.0), v(2.0, 2.0), &FLAT, &[(0.0, blue.at(tone - 0.28), 1.0), (0.45, blue.at(tone), 1.0), (1.0, blue.at(tone + 0.16), 1.0)])?;
            unsafe { me.dc.FillGeometry(&shape, &light, None) };
            me.threads(&[vec![v(-8.0, 3.4), v(-20.0 * long, 0.6)], vec![v(-5.0, 5.4), v(-13.0 * long, 4.2)]], dark, 0.45, 0.8)?;
            unsafe { me.dc.SetTransform(view) };
            Ok(())
        };
        // The far wing, the tail, and its feet at the rope.
        wing(self, v(3.0, -5.0), turn * 0.92 + 0.22, 0.86, 0.34)?;
        for (y, tone) in [(3.4, 0.22), (-1.2, 0.36)] {
            let tail = self.corners(&soft(&[v(-9.0, 1.0), v(-19.0, y - 2.6), v(-27.0, y - 1.0), v(-25.0, y + 2.4), v(-10.0, 6.0)]), true)?;
            unsafe {
                self.dc.DrawGeometry(&tail, self.ink(dark, 1.0), 1.8, &self.round);
                self.dc.FillGeometry(&tail, self.ink(blue.at(tone), 1.0), None);
            }
        }
        for x in [-1.6, 3.2] {
            self.stroke(&[v(x, 9.0), v(x + 0.3, 15.0)], gold.at(0.0).times(0.62), 1.0, 2.6)?;
            self.stroke(&[v(x, 9.0), v(x + 0.3, 15.0)], gold.at(0.42), 1.0, 1.5)?;
        }
        // Three feathers on its head, and all of it in one round shape.
        for (a, b) in [(v(4.0, -17.0), v(-1.0, -23.6)), (v(6.0, -17.6), v(3.6, -25.6)), (v(8.0, -17.6), v(8.6, -23.8))] {
            self.stroke(&[a, b], dark, 1.0, 3.4)?;
            self.stroke(&[a, b], blue.at(0.52), 1.0, 1.9)?;
        }
        let beak = self.corners(&[v(15.4, -9.8), v(23.4, -5.8), v(15.0, -3.4)], true)?;
        self.sticker(&beak, gold.at(0.50), 1.0, 0.8);
        let body = soft(&[v(-13.0, 1.0), v(-9.0, -7.0), v(-2.0, -12.6), v(3.0, -17.4), v(9.6, -18.2), v(15.6, -13.8), v(17.0, -7.0), v(14.6, 1.0), v(9.0, 8.4), v(1.0, 11.0), v(-8.0, 8.4), v(-13.0, 1.0)]);
        let shape = self.corners(&body, true)?;
        unsafe { self.dc.DrawGeometry(&shape, self.ink(dark, 1.0), 2.0, &self.round) };
        self.airy(&shape, bounds(&body), &blue)?;
        // A light breast, a cheek, and an eye.
        let breast = self.corners(&soft(&[v(15.6, -4.0), v(14.0, 1.4), v(8.6, 7.6), v(1.0, 10.0), v(-3.0, 6.4), v(1.0, 0.0), v(8.0, -3.0), v(15.6, -4.0)]), true)?;
        unsafe { self.dc.FillGeometry(&breast, self.ink(gold.at(0.80).to(WHITE, 0.35), 0.95), None) };
        self.oval_in(v(9.4, -4.4), v(2.7, 1.9), hex(0xF58F7C), 0.75);
        if works {
            // It presses its eyes together, and drops fly.
            for line in [[v(7.6, -12.4), v(11.4, -10.2)], [v(11.4, -10.2), v(7.6, -8.0)]] {
                self.stroke(&line, INK, 1.0, 1.4)?;
            }
            for i in 0..3 {
                let far = (f.s.clock / 0.8 + i as f32 / 3.0).fract();
                let at = v(3.0, -16.0) + v([-9.0, 1.0, -15.0][i] * far, [-15.0, -19.0, -7.0][i] * far);
                let r = 1.8 * smooth(0.0, 0.2, far) * smooth(1.0, 0.6, far);
                if r > 0.1 {
                    self.oval(at, v(r + 0.6, r * 1.2 + 0.6), hex(0x3E86B8));
                    self.oval(at, v(r, r * 1.2), hex(0xBFE8FF));
                }
            }
        } else {
            self.oval(v(10.0, -10.4), v(2.4, 2.9), INK);
            self.oval(v(10.9, -11.5), v(0.9, 1.0), WHITE);
        }
        wing(self, v(-1.0, -3.0), turn, 1.0, 0.50)
    }
}
