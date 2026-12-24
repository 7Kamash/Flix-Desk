//! Paper: what flies out of a bin, its own small basket, and what it folds.
use super::painter::{placed, stepped, Painter};
use super::props::borne;
use crate::body::figure::{figure, HEAD};
use crate::body::motion::{Balloon, Sight};
use crate::body::paper::{whereabouts, Where, DONE, FOLD, OUT, RUMMAGE};
use crate::color::{hex, Rgb};
use crate::geom::{mix, smooth, v, V2};
use crate::look::Look;
use crate::wish::Paper;
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFEFA);
const LINE: Rgb = hex(0x67758C);
const TEXT: Rgb = hex(0x9DB0CC);
const RED: Rgb = hex(0xF2647F);
const SEA: Rgb = hex(0x4FA6DC);

/// Half of a balloon.
pub(super) const BALL: V2 = v(16.5, 19.5);

/// The paper each of them is made of.
fn color(paper: Paper) -> Rgb {
    match paper {
        Paper::Plane | Paper::Hat | Paper::Boat => WHITE,
        Paper::Flower => hex(0xF77F9B),
        Paper::Bird => hex(0xFFD766),
        Paper::Heart => RED,
    }
}

/// In the shade of a fold: 0 is none.
fn shade(color: Rgb, much: f32) -> Rgb {
    color.to(color.times(0.62).to(hex(0x6E7FA8), 0.35), much)
}

/// From one time to another, 0 before and 1 after.
fn over(t: f32, from: f32, to: f32) -> f32 {
    smooth(from, to, t)
}

impl Painter {
    /// Flat pieces with one line around all of them.
    fn facets(&mut self, all: &[(Vec<V2>, Rgb)]) -> Result<()> {
        let shapes = all.iter().map(|(points, color)| Ok((self.corners(points, true)?, *color))).collect::<Result<Vec<_>>>()?;
        unsafe {
            for (shape, _) in &shapes {
                self.dc.DrawGeometry(shape, self.ink(LINE, 1.0), 1.5, &self.round);
            }
            for (shape, color) in &shapes {
                self.dc.FillGeometry(shape, self.ink(*color, 1.0), None);
                self.dc.DrawGeometry(shape, self.ink(shade(*color, 0.5), 1.0), 0.4, &self.round);
            }
        }
        Ok(())
    }

    pub(super) fn stroke(&self, points: &[V2], color: Rgb, alpha: f32, wide: f32) -> Result<()> {
        let line = if points.len() > 2 { self.through(points, false)? } else { self.corners(points, false)? };
        unsafe { self.dc.DrawGeometry(&line, self.ink(color, alpha), wide, &self.round) };
        Ok(())
    }

    /// One sheet, with something written on it.
    fn sheet(&mut self, color: Rgb, bends: f32) -> Result<()> {
        let b = 2.2 * bends;
        self.facets(&[(vec![v(-7.5, -9.5 + b), v(0.0, -9.5 - b), v(7.5, -9.5 + b), v(7.5, 9.5 + b), v(0.0, 9.5 - b), v(-7.5, 9.5 + b)], color)])?;
        for (n, end) in [(0, 5.0), (1, 5.4), (2, 3.6), (3, 5.2), (4, 1.0)] {
            let y = -5.6 + n as f32 * 2.7;
            self.stroke(&[v(-5.2, y + b * 0.6), v(0.0, y - b * 0.7), v(end, y + b * 0.5)], if color == WHITE { TEXT } else { shade(color, 0.6) }, 0.9, 0.75)?;
        }
        Ok(())
    }

    fn crumpled(&mut self, r: f32) -> Result<()> {
        const EDGE: [f32; 9] = [1.0, 0.86, 1.04, 0.90, 1.0, 0.84, 1.02, 0.92, 0.88];
        let points: Vec<V2> = EDGE.iter().enumerate().map(|(i, far)| { let (s, c) = (i as f32 / 9.0 * TAU).sin_cos(); v(c, s) * (far * r) }).collect();
        let middle = v(0.12 * r, -0.16 * r);
        let parts: Vec<(Vec<V2>, Rgb)> = (0..9).map(|i| {
            let (a, b) = (points[i], points[(i + 1) % 9]);
            // Lighter on the side of the light, and never evenly.
            let way = (a + b).unit();
            let dark = (0.34 - 0.30 * way.dot(v(0.5, -0.86)) + 0.16 * ((i * 5) % 4) as f32 * 0.5).clamp(0.0, 0.8);
            (vec![middle, a, b], shade(WHITE, dark))
        }).collect();
        self.facets(&parts)
    }

    /// What flies out while it digs, `t` seconds after that began: some of it
    /// goes down behind it, and some in front.
    pub(super) fn papers(&mut self, t: f32, s: &Sight, ahead: bool, view: &Matrix3x2) -> Result<()> {
        let Some(mouth) = s.mouth else { return Ok(()) };
        // From high up it goes down out of sight.
        let (floor, side) = (s.above.unwrap_or(400.0), mouth.x.signum());
        let gone = over(t, RUMMAGE - 0.75, RUMMAGE - 0.1);
        for (n, (at, fast, whole)) in OUT.into_iter().enumerate() {
            let past = t - at;
            // Those that go over its head are behind that.
            if past <= 0.0 || gone >= 1.0 || ahead == (fast.x < 0.0) {
                continue;
            }
            // A sheet sails down, a ball falls.
            let fast = v(-fast.x * -side, fast.y);
            let (pull, most) = if whole { (260.0f32, 62.0f32) } else { (430.0, 999.0) };
            let turns = (most - fast.y) / pull;
            let falls = if past < turns { fast.y * past + 0.5 * pull * past * past } else { fast.y * turns + 0.5 * pull * turns * turns + most * (past - turns) };
            let lies = floor - if whole { 2.0 } else { 4.0 };
            let y = (mouth.y + falls).min(lies);
            // From when on it lies there it stays.
            let down = y >= lies;
            let deep = lies - mouth.y;
            let when = if whole { turns.max(0.0) + ((deep - (fast.y * turns + 0.5 * pull * turns * turns)) / most).max(0.0) } else { (-fast.y + (fast.y * fast.y + 2.0 * pull * deep).max(0.0).sqrt()) / pull };
            let flown = past.min(when);
            let sway = if whole { 9.0 * (flown * 4.6 + n as f32).sin() * over(flown, 0.2, 0.7) } else { 0.0 };
            let x = mouth.x + fast.x * (1.0 - (-1.1 * flown).exp()) / 1.1 + sway;
            let turn = if whole { 0.55 * (flown * 4.6 + 1.2 + n as f32).cos() } else { flown * (4.0 + n as f32) * if n % 2 == 0 { 1.0 } else { -1.0 } };
            let shown = stepped(over(past, 0.0, 0.08) * (1.0 - gone) * if s.above.is_none() { over(y, 64.0, 34.0) } else { 1.0 });
            if shown <= 0.0 {
                continue;
            }
            let flat = if whole { if down { 0.24 } else { 0.62 + 0.38 * (flown * 6.1 + n as f32).cos().abs() } } else { 1.0 };
            unsafe { self.dc.SetTransform(&placed(v(x, y), if whole && down { 0.0 } else { turn }, v(0.92, 0.92 * flat), view)) };
            self.faded(shown, v(16.0, 16.0), |me| if whole { me.sheet(WHITE, (flown * 5.0).sin() * 0.5) } else { me.crumpled(5.0 + (n % 3) as f32 * 0.7) })?;
        }
        // The one it was looking for.
        let has = over(t, 3.35, 3.5);
        if ahead && has > 0.0 {
            if let Some(hand) = figure(&Look::default(), &s.pose).hand(if side > 0.0 { 1 } else { 0 }) {
                let at = borne(&s.pose, hand + v(side * 2.0, -7.0));
                unsafe { self.dc.SetTransform(&placed(at, s.pose.lean + side * (0.16 + 0.10 * (t * 9.0).sin()), v(1.0, 1.0), view)) };
                self.faded(stepped(has), v(14.0, 14.0), |me| me.sheet(WHITE, 0.4 * (t * 9.0).sin()))?;
            }
        }
        Ok(())
    }

    /// What carries it up to a bin that is too high, or what is left of that.
    pub(super) fn balloon(&mut self, b: &Balloon, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let Some(hand) = figure(look, &s.pose).hand(b.hand) else { return Ok(()) };
        if let Some(t) = b.gone {
            return self.bang(b.at, t, RED, view);
        }
        if b.size <= 0.02 {
            return Ok(());
        }
        // From the hand to its lower end; small, it is still in the hand.
        let hand = borne(&s.pose, hand);
        let turn = 0.10 * (s.clock * 1.7 + 0.8).sin() + (b.at.x - hand.x) * 0.006;
        let at = (hand + v(0.0, -19.0 * b.size)).to(b.at, smooth(0.55, 1.0, b.size));
        let end = at + v(0.0, (BALL.y + 2.6) * b.size).turned(turn);
        let hangs = v(3.0 * (s.clock * 2.3).sin() + (hand.x - end.x) * 0.12, 0.0);
        unsafe { self.dc.SetTransform(view) };
        self.stroke(&[end, end.to(hand, 0.5) + hangs, hand], hex(0x8A7F88), 1.0, 0.9)?;
        unsafe { self.dc.SetTransform(&placed(at, turn, v(b.size, b.size), view)) };
        self.rubber(RED)
    }

    /// A balloon about 0, with its knot below.
    pub(super) fn rubber(&mut self, color: Rgb) -> Result<()> {
        let knot = self.corners(&[v(0.0, BALL.y - 1.5), v(3.0, BALL.y + 3.2), v(-3.0, BALL.y + 3.2)], true)?;
        self.sticker(&knot, color.times(0.86), 1.0, 0.5);
        self.oval(v(0.0, 0.0), BALL + v(0.8, 0.8), color.times(0.62));
        self.oval(v(0.0, 0.0), BALL, color);
        let dark = color.times(0.42);
        self.glow_from(v(0.0, 0.0), BALL, v(0.36, -0.44), &[(0.0, WHITE, 0.62), (0.16, WHITE, 0.30), (0.42, WHITE, 0.0), (0.62, dark, 0.0), (1.0, dark, 0.34)])
    }

    /// It has burst `t` seconds ago: shreds fly, and small lines show where it
    /// was.
    pub(super) fn bang(&mut self, middle: V2, t: f32, color: Rgb, view: &Matrix3x2) -> Result<()> {
        let (far, shown) = (1.0 - (-t * 9.0).exp(), stepped(over(t, 0.42, 0.16)));
        if shown <= 0.0 {
            return Ok(());
        }
        for i in 0..9 {
            let (sin, cos) = (i as f32 / 9.0 * TAU + 0.3).sin_cos();
            let way = v(cos * 0.9, sin);
            unsafe { self.dc.SetTransform(view) };
            if t < 0.20 {
                self.stroke(&[middle + way * (19.0 + 12.0 * far), middle + way * (25.0 + 17.0 * far)], hex(0xFFC94D), shown, 1.7)?;
            }
            let at = middle + way * (12.0 + 21.0 * far) + v(0.0, 60.0 * t * t);
            let size = mix(4.4, 2.6, far) * if i % 2 == 0 { 1.0 } else { 0.75 };
            let shape = self.through(&[v(-1.0, -0.2), v(0.2, -0.9), v(1.0, 0.3), v(0.1, 0.35)], true)?;
            unsafe { self.dc.SetTransform(&placed(at, i as f32 * 1.7 + t * 14.0, v(size, size), view)) };
            self.sticker(&shape, color, shown, 0.16);
        }
        Ok(())
    }

    /// Its own basket: what is behind its hands, and what is in front.
    pub(super) fn basket(&mut self, t: f32, s: &Sight, ahead: bool, view: &Matrix3x2) -> Result<()> {
        let Some(mouth) = s.mouth else { return Ok(()) };
        // It has it behind its back, where else.
        let (out, back) = (over(t, 0.10, 0.42), over(t, RUMMAGE - 0.55, RUMMAGE - 0.15));
        let there = out * (1.0 - back);
        if there <= 0.02 {
            return Ok(());
        }
        let side = mouth.x.signum();
        let at = v(side * 6.0, -30.0).to(mouth, there) + v(0.0, -22.0 * (there * PI).sin());
        if (there < 0.45) == ahead {
            return Ok(());
        }
        let size = mix(0.25, 1.0, there);
        let shakes = if there >= 1.0 { 0.05 * (t * 16.0).sin() * crate::body::paper::digs(t) } else { 0.0 };
        const METAL: Rgb = hex(0x6FA3D8);
        const DARK: Rgb = hex(0x34587F);
        // Turned about its bottom.
        let low = v(0.0, 29.0);
        let view = placed(at + low - low.turned(shakes), shakes, v(size, size), view);
        unsafe { self.dc.SetTransform(&view) };
        if !ahead || there < 0.45 {
            self.oval(v(0.0, 0.0), v(15.4, 4.6), DARK);
            self.oval(v(0.0, 0.0), v(14.0, 3.6), DARK.times(0.72));
            for (n, x) in [-7.5, 0.5, 7.0].into_iter().enumerate() {
                unsafe { self.dc.SetTransform(&placed(v(x, 0.5 - (n % 2) as f32), n as f32 * 1.3, v(1.0, 1.0), &view)) };
                self.crumpled(4.8)?;
            }
            unsafe { self.dc.SetTransform(&view) };
        }
        if ahead || there < 0.45 {
            let bend = |y: f32, wide: f32, deep: f32| -> Vec<V2> { (0..=8).map(|i| { let a = PI * i as f32 / 8.0; v(-a.cos() * wide, y + a.sin() * deep) }).collect() };
            let (rim, foot) = (bend(0.0, 14.6, 4.0), bend(25.8, 10.6, 3.0));
            let around: Vec<V2> = rim.iter().chain(foot.iter().rev()).copied().collect();
            let shape = self.corners(&around, true)?;
            let light = self.along(v(-14.0, 0.0), v(14.0, 0.0), &Matrix3x2::identity(), &[(0.0, METAL.times(0.72), 1.0), (0.62, METAL.to(WHITE, 0.42), 1.0), (1.0, METAL.times(0.86), 1.0)])?;
            unsafe {
                self.dc.DrawGeometry(&shape, self.ink(DARK, 1.0), 1.7, &self.round);
                self.dc.FillGeometry(&shape, &light, None);
            }
            for i in 1..8 {
                self.stroke(&[rim[i], foot[i]], DARK, 0.32, 0.7)?;
            }
            for y in [0.33f32, 0.66] {
                let ring: Vec<V2> = rim.iter().zip(&foot).map(|(a, b)| a.to(*b, y)).collect();
                self.stroke(&ring, DARK, 0.32, 0.7)?;
            }
            self.stroke(&rim, DARK, 1.0, 3.0)?;
            self.stroke(&rim, METAL.to(WHITE, 0.55), 1.0, 1.8)?;
        }
        Ok(())
    }

    /// The sheet in its hands, and what becomes of it.
    pub(super) fn fold(&mut self, paper: Paper, t: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let body = figure(look, &s.pose);
        let (Some(left), Some(right)) = (body.hand(0), body.hand(1)) else { return Ok(()) };
        let both = borne(&s.pose, (left + right) * 0.5 + v(0.0, -4.5));
        let ends = over(t, FOLD - 0.10, FOLD - 0.50);
        if t < DONE {
            let paint = color(paper);
            // It has it in one hand, and takes it into both.
            let at = borne(&s.pose, right + v(2.0, -7.0)).to(both, over(t, 0.05, 0.40));
            unsafe { self.dc.SetTransform(&placed(at, s.pose.lean + 0.10 * (t * 7.0).sin(), v(1.12, 1.12), view)) };
            return self.faded(stepped(over(t, 0.0, 0.06)), v(18.0, 18.0), |me| me.folding(paint, t));
        }
        // It pops up, a little too large at first.
        let new = t - DONE;
        let grown = 1.0 - (-new * 9.0).exp() * (new * 15.0).cos();
        let held = |i: usize, off: V2| borne(&s.pose, if i == 0 { left } else { right } + off);
        let floor = s.above.unwrap_or(0.0);
        match (paper, whereabouts(paper, t)) {
            (Paper::Plane, at) => {
                let (at, way, size) = match at {
                    Where::Free { at, way } => (at + v(0.0, floor), way, 1.25),
                    // It sticks in its fur, where it hit.
                    Where::Head => (self.on_head(s, v(-15.0, -20.5)), v(0.86, 0.50), 1.25),
                    Where::Hand(i) => (held(i, v(1.0, -6.0)), v(1.0, -0.12), 1.25 * grown),
                    Where::Hands => (both, v(1.0, -0.2), 1.25 * grown),
                };
                let leaves = stepped(ends);
                unsafe { self.dc.SetTransform(&heading(at, way, size, view)) };
                self.faded(leaves, v(18.0, 18.0), |me| me.plane())?;
            }
            (Paper::Flower, at) => {
                let (at, turn) = match at { Where::Hand(i) => (held(i, v(0.0, 1.0)), 0.10 + s.pose.lean), _ => (both + v(0.0, 4.0), 0.0) };
                unsafe { self.dc.SetTransform(&placed(at, turn, v(1.1, 1.1) * grown, view)) };
                self.faded(stepped(ends), v(18.0, 40.0), |me| me.rose())?;
                self.small_hearts(at + v(0.0, -30.0), t - 4.5, view)?;
            }
            (Paper::Boat, Where::Free { at, .. }) => {
                let sails = over(t, 3.65, 4.1);
                let rocks = 0.13 * (t * 4.2).sin() * sails;
                let at = at + v(0.0, floor - 8.0 + 1.2 * (t * 5.1).sin() * sails);
                let shown = stepped(over(t, 6.5, 5.9));
                unsafe { self.dc.SetTransform(&placed(at, rocks, v(1.15, 1.15), view)) };
                self.faded(shown, v(20.0, 20.0), |me| me.boat())?;
                // The sea it needs.
                let sea = shown * sails;
                for (n, (y, wide)) in [(6.4f32, 27.0f32), (9.6, 21.0)].into_iter().enumerate() {
                    let line: Vec<V2> = (0..=16).map(|i| { let x = (i as f32 / 8.0 - 1.0) * wide; v(at.x + x, at.y + y + 1.5 * (x * 0.42 + t * 6.0 + n as f32 * 1.7).sin()) }).collect();
                    unsafe { self.dc.SetTransform(view) };
                    self.stroke(&line, hex(0x2E6F9E), 0.55 * sea, 3.1)?;
                    self.stroke(&line, SEA.to(WHITE, 0.25 * n as f32), sea, 2.0)?;
                }
                // And the wind.
                let blows = over(t, 3.6, 3.8) * over(t, 4.95, 4.7);
                if blows > 0.0 {
                    let from = borne(&s.pose, HEAD.0 + s.pose.nod + v(24.0, 12.0));
                    for i in 0..3 {
                        let k = (t * 1.9 + i as f32 / 3.0).fract();
                        let a = from.to(at + v(-20.0, -12.0), k) + v(0.0, (i as f32 - 1.0) * 4.0);
                        let shown = blows * over(k, 0.0, 0.2) * over(k, 1.0, 0.7);
                        self.stroke(&[a, a + v(5.0, 1.6), a + v(10.0, 1.4)], hex(0x7FB2D6), shown, 1.5)?;
                    }
                }
            }
            (Paper::Boat, _) => {
                unsafe { self.dc.SetTransform(&placed(both, s.pose.lean * 0.4, v(1.15, 1.15) * grown, view)) };
                self.boat()?;
            }
            (Paper::Hat, _) => {
                // From its hands onto its head.
                let up = over(t, DONE + 0.22, DONE + 0.50);
                let at = both.to(self.on_head(s, v(0.0, -14.5)), up);
                let size = mix(0.62 * grown, 1.0, up);
                unsafe { self.dc.SetTransform(&placed(at, (s.pose.lean + s.pose.tilt) * up, v(size, size), view)) };
                self.faded(stepped(ends), v(32.0, 34.0), |me| me.paper_hat())?;
            }
            (Paper::Bird, at) => {
                let (at, way, fast) = match at { Where::Free { at, way } => (at + v(0.0, floor), way, 17.0), _ => (both + v(0.0, -3.0), v(1.0, 0.0), 8.5) };
                let gone = over(t, 5.80, 5.45);
                let flap = (t * fast).sin();
                let way = v(way.x.signum() * way.len().max(1.0), way.y * 0.45);
                unsafe { self.dc.SetTransform(&heading_flat(at + v(0.0, -1.6 * flap), way, 1.2 * grown, view)) };
                self.faded(stepped(gone), v(26.0, 26.0), |me| me.crane(flap))?;
            }
            (Paper::Heart, _) => {
                let gives = over(t, 3.6, 4.2);
                let beats = 1.0 + 0.07 * (t * TAU / 0.8).sin().max(0.0) * gives;
                let size = grown * mix(1.0, 1.28, gives) * beats;
                unsafe { self.dc.SetTransform(&placed(both + v(0.0, -2.0 - 3.0 * gives), s.pose.lean + 0.10 * (t * 1.9).sin(), v(size, size), view)) };
                self.faded(stepped(ends), v(16.0, 16.0), |me| me.paper_heart())?;
                self.small_hearts(both + v(0.0, -14.0), t - 4.2, view)?;
            }
        }
        // For a moment it shines.
        if new < 0.55 {
            for i in 0..5 {
                let (sin, cos) = (-PI * (0.12 + 0.19 * i as f32)).sin_cos();
                let far = 15.0 + 20.0 * (1.0 - (-new * 6.0).exp());
                self.star(both + v(cos, sin) * far, 3.4 * over(new, 0.55, 0.15), new * 3.0 + i as f32, over(new, 0.55, 0.25), view)?;
            }
        }
        Ok(())
    }

    /// Somewhere on its head, `off` its middle.
    fn on_head(&self, s: &Sight, off: V2) -> V2 {
        borne(&s.pose, HEAD.0 + s.pose.nod + v(0.0, -s.pose.up) + off.turned(s.pose.tilt))
    }

    fn small_hearts(&mut self, at: V2, t: f32, view: &Matrix3x2) -> Result<()> {
        for i in 0..3 {
            let k = (t - i as f32 * 0.42) / 1.25;
            if (0.0..1.0).contains(&k) {
                let x = [-9.0, 10.0, 1.0][i] + 3.0 * (k * 6.0 + i as f32).sin();
                self.heart(at + v(x, -26.0 * k), mix(2.0, 4.6, over(k, 0.0, 0.4)), over(k, 1.0, 0.6), view)?;
            }
        }
        Ok(())
    }

    /// A sheet that gets smaller fold by fold.
    fn folding(&mut self, paint: Rgb, t: f32) -> Result<()> {
        let (half, roof, last) = (over(t, 0.62, 0.92), over(t, 1.12, 1.42), over(t, 1.62, 1.92));
        if half <= 0.0 {
            return self.sheet(paint, 0.25 * (t * 8.0).sin());
        }
        let (back, front) = (shade(paint, 0.42), paint);
        if roof <= 0.0 {
            // The right half goes over the left one.
            let x = mix(7.5, -7.3, half);
            let lifts = 2.6 * (half * PI).sin();
            return self.facets(&[(vec![v(-7.5, -9.5), v(0.0, -9.5), v(0.0, 9.5), v(-7.5, 9.5)], front), (vec![v(0.0, -9.5), v(x, -9.5 - lifts), v(x, 9.5 - lifts), v(0.0, 9.5)], if half < 0.5 { front } else { back })]);
        }
        if last <= 0.0 {
            // Its corners come down to the middle.
            let y = mix(-9.5, 0.5, roof);
            let x = mix(7.5, 1.0, roof);
            return self.facets(&[(vec![v(-7.5, mix(-9.5, -1.0, roof)), v(0.0, -9.5), v(7.5, mix(-9.5, -1.0, roof)), v(7.5, 7.0), v(-7.5, 7.0)], back), (vec![v(0.0, -9.5), v(-x, y), v(-7.5, -0.6)], front), (vec![v(0.0, -9.5), v(x, y), v(7.5, -0.6)], shade(front, 0.18))]);
        }
        let x = mix(7.5, 5.0, last);
        self.facets(&[(vec![v(-x, -0.6), v(0.0, -9.5), v(x, -0.6), v(x, mix(7.0, 3.5, last)), v(-x, mix(7.0, 3.5, last))], back), (vec![v(0.0, -9.5), v(-x, mix(-0.6, 3.0, last)), v(0.0, mix(0.5, 4.0, last))], front), (vec![v(0.0, -9.5), v(x, mix(-0.6, 3.0, last)), v(0.0, mix(0.5, 4.0, last))], shade(front, 0.22))])
    }

    /// Its nose is on the right.
    fn plane(&mut self) -> Result<()> {
        let nose = v(14.0, 0.0);
        self.facets(&[
            (vec![nose, v(-4.2, -2.2), v(-14.0, -10.5)], shade(WHITE, 0.16)),
            (vec![nose, v(-4.2, -2.2), v(-7.0, 7.0)], shade(WHITE, 0.62)),
            (vec![nose, v(-2.6, 0.8), v(-13.0, 6.4)], WHITE),
        ])
    }

    /// Held by its stem, which goes a little below that.
    fn rose(&mut self) -> Result<()> {
        const GREEN: Rgb = hex(0x5FA354);
        let stem = [v(0.8, 8.0), v(-0.4, 0.0), v(0.0, -14.0)];
        self.stroke(&stem, GREEN.times(0.55), 1.0, 3.0)?;
        self.stroke(&stem, GREEN, 1.0, 1.8)?;
        self.facets(&[(vec![v(0.0, -4.0), v(5.0, -9.4), v(11.4, -9.0), v(6.0, -4.6)], GREEN), (vec![v(0.0, -4.0), v(5.0, -9.4), v(11.4, -9.0)], GREEN.to(WHITE, 0.28))])?;
        let paint = color(Paper::Flower);
        let middle = v(0.0, -21.0);
        let ring = |r: f32, from: f32, light: f32| -> Vec<(Vec<V2>, Rgb)> {
            (0..5).flat_map(|i| {
                let at = |k: f32, far: f32| { let (s, c) = ((i as f32 + k) / 5.0 * TAU + from).sin_cos(); middle + v(c, s) * (r * far) };
                // Each leaf of it has a light and a dark half.
                [(vec![middle, at(-0.5, 0.80), at(-0.22, 1.02), at(0.0, 0.96)], paint.to(WHITE, light)), (vec![middle, at(0.0, 0.96), at(0.22, 1.02), at(0.5, 0.80)], shade(paint, 0.30 - light * 0.5))]
            }).collect()
        };
        self.facets(&ring(11.0, 0.3, 0.12))?;
        self.facets(&ring(7.4, 0.95, 0.26))?;
        self.oval(middle, v(3.6, 3.5), shade(paint, 0.55));
        let turn: Vec<V2> = (0..=20).map(|i| { let k = i as f32 / 20.0; let (s, c) = (k * 9.5).sin_cos(); middle + v(c, s) * (3.2 * k) }).collect();
        self.stroke(&turn, paint.to(WHITE, 0.45), 1.0, 0.8)
    }

    /// Its water line is a little above its bottom, at 6.
    fn boat(&mut self) -> Result<()> {
        self.facets(&[
            (vec![v(-7.0, -2.4), v(0.0, -15.0), v(0.0, -2.0)], WHITE),
            (vec![v(7.0, -2.4), v(0.0, -15.0), v(0.0, -2.0)], shade(WHITE, 0.30)),
            (vec![v(-16.0, -6.0), v(0.0, -1.6), v(0.0, 7.0), v(-9.4, 7.0)], shade(WHITE, 0.10)),
            (vec![v(16.0, -6.0), v(0.0, -1.6), v(0.0, 7.0), v(9.4, 7.0)], shade(WHITE, 0.38)),
        ])?;
        self.stroke(&[v(-14.0, -3.2), v(-0.2, 0.6)], RED, 1.0, 1.7)?;
        self.stroke(&[v(14.0, -3.2), v(0.2, 0.6)], RED.times(0.86), 1.0, 1.7)
    }

    /// Of a newspaper; 0 is the middle of its lower edge.
    fn paper_hat(&mut self) -> Result<()> {
        self.facets(&[(vec![v(-24.0, 0.0), v(0.0, -25.0), v(0.0, 0.0)], WHITE), (vec![v(24.0, 0.0), v(0.0, -25.0), v(0.0, 0.0)], shade(WHITE, 0.24))])?;
        for (y, a, b) in [(-17.0, -5.4, -1.2), (-14.0, -8.4, -1.2), (-11.0, -11.2, -1.2), (-17.0, 1.2, 5.4), (-14.0, 1.2, 8.4), (-11.0, 1.2, 11.2)] {
            self.stroke(&[v(a, y), v(b, y)], TEXT, 0.9, 0.9)?;
        }
        self.facets(&[(vec![v(-27.0, 1.6), v(-22.0, -7.4), v(22.0, -7.4), v(27.0, 1.6)], shade(WHITE, 0.07))])?;
        for (y, a, b) in [(-4.6, -19.0, -3.0), (-4.6, 1.0, 19.0), (-1.6, -21.0, 6.0), (-1.6, 10.0, 21.0)] {
            self.stroke(&[v(a, y), v(b, y)], TEXT, 0.9, 1.0)?;
        }
        Ok(())
    }

    /// A crane that looks to the right; `flap` is from -1 to 1.
    fn crane(&mut self, flap: f32) -> Result<()> {
        let paint = color(Paper::Bird);
        let tip = mix(4.0, -17.0, flap * 0.5 + 0.5);
        self.facets(&[
            (vec![v(-3.0, -0.5), v(8.0, 0.0), v(4.0, tip * 0.92 - 1.0)], shade(paint, 0.52)),
            (vec![v(-5.0, 3.0), v(-19.0, -8.0), v(-8.0, 0.0)], shade(paint, 0.24)),
            (vec![v(4.0, 4.0), v(15.4, -11.0), v(8.4, 0.0)], shade(paint, 0.12)),
            (vec![v(15.4, -11.0), v(21.4, -7.2), v(14.2, -8.0)], shade(paint, 0.40)),
            (vec![v(-8.0, 0.0), v(8.4, 0.0), v(1.0, 8.0)], shade(paint, 0.34)),
            (vec![v(-8.0, 0.2), v(5.6, 1.0), v(-3.4, tip)], paint),
        ])
    }

    fn paper_heart(&mut self) -> Result<()> {
        let half = |side: f32| vec![v(0.0, -5.0), v(side * 4.6, -10.4), v(side * 10.4, -10.4), v(side * 13.4, -6.0), v(side * 13.0, -0.6), v(0.0, 12.6)];
        self.facets(&[(half(-1.0), RED.to(WHITE, 0.16)), (half(1.0), shade(RED, 0.18)), (vec![v(-4.6, -10.4), v(-10.4, -10.4), v(-13.4, -6.0), v(-6.8, -5.2)], RED.to(WHITE, 0.38)), (vec![v(4.6, -10.4), v(10.4, -10.4), v(13.4, -6.0), v(6.8, -5.2)], RED.to(WHITE, 0.10))])
    }
}

/// So that what looks to the right goes that way, and never upside down.
fn heading(at: V2, way: V2, size: f32, view: &Matrix3x2) -> Matrix3x2 {
    let angle = way.y.atan2(way.x);
    // Over the top of a loop it is on its back; else its belly is below.
    if way.x < 0.0 { placed(at, angle - PI, v(-size, size), view) } else { placed(at, angle, v(size, size), view) }
}

fn heading_flat(at: V2, way: V2, size: f32, view: &Matrix3x2) -> Matrix3x2 {
    heading(at, v(way.x, way.y.clamp(-way.x.abs() * 0.5, way.x.abs() * 0.5)), size, view)
}
