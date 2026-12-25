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
            Show::Snow => self.snowballs(t, s, look, view)?,
            Show::Shiver => {
                // Its breath, which one can see.
                for born in [0.65, 1.85] {
                    let e = t - born;
                    if !(0.0..1.25).contains(&e) {
                        continue;
                    }
                    let shown = stepped(smooth(0.0, 0.15, e) * smooth(1.25, 0.35, e) * k);
                    unsafe { self.dc.SetTransform(view) };
                    for (i, (x, y, r)) in [(0.0f32, 0.0f32, 1.0f32), (6.0, -2.5, 0.75), (11.0, 0.5, 0.55)].into_iter().enumerate() {
                        let at = borne(&s.pose, v(7.0, -57.0)) + v((x + 24.0 * smooth(0.0, 1.25, e)) * smooth(-0.1, 0.5, e), y - 9.0 * e);
                        let r = r * (3.5 + 7.5 * smooth(0.0, 1.0, e)) + i as f32 * 0.4;
                        self.glow(at, v(r, r * 0.8), &[(0.0, hex(0xF4F8FC), 0.62 * shown), (0.6, hex(0xDCE8F2), 0.34 * shown), (1.0, hex(0xDCE8F2), 0.0)])?;
                    }
                }
            }
            Show::Fire => self.campfire(t, all, s, look, view)?,
            _ => {}
        }
        Ok(())
    }

    /// A ball of snow about 0, that is a little uneven.
    fn snowball(&mut self, r: f32) -> Result<()> {
        let edge = |by: f32| -> Vec<V2> { (0..14).map(|i| { let a = i as f32 / 14.0 * PI * 2.0; let (sin, cos) = a.sin_cos(); v(cos, sin) * (r * (1.0 + 0.035 * (a * 3.0 + 0.6).sin() + 0.02 * (a * 5.0).cos()) + by) }).collect() };
        let (line, body) = (self.through(&edge(0.5), true)?, self.through(&edge(0.0), true)?);
        unsafe {
            self.dc.FillGeometry(&line, self.ink(hex(0xA9BCCD), 1.0), None);
            self.dc.FillGeometry(&body, self.ink(hex(0xE3EAF0), 1.0), None);
        }
        self.glow(v(-0.22 * r, -0.26 * r), v(r, r) * 0.85, &[(0.0, hex(0xFFFFFF), 1.0), (0.55, hex(0xFBFDFE), 0.8), (1.0, hex(0xF2F6F9), 0.0)])
    }

    /// The balls it makes, those that fly, and what is left of them.
    fn snowballs(&mut self, t: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let floor = s.above.unwrap_or(0.0);
        let body = figure(look, &s.pose);
        if let (Some(r), Some(a), Some(b)) = (habits::packed(t), body.hand(0), body.hand(1)) {
            if r > 0.4 {
                let at = habits::held(borne(&s.pose, a.to(b, 0.5) + v(0.0, -0.35 * r)), t);
                unsafe { self.dc.SetTransform(&placed(at, 0.7 * t, v(1.0, 1.0), view)) };
                self.snowball(r)?;
            }
        }
        // Some of it falls out of its hands as it digs.
        unsafe { self.dc.SetTransform(view) };
        for i in 0..14 {
            let mut dice = Dice::new(i as u64 * 17 + 3);
            let born = if i < 9 { 0.45 + 0.14 * i as f32 } else { 3.35 + 0.13 * (i - 9) as f32 };
            let e = t - born;
            let life = dice.between(0.35, 0.55);
            if (0.0..life).contains(&e) {
                let at = v(dice.between(-13.0, 13.0) + dice.between(-30.0, 30.0) * e, floor - 9.0 - 62.0 * e + 175.0 * e * e);
                self.flake(v(at.x, at.y.min(floor - 0.6)), dice.between(0.7, 1.7), smooth(life, life - 0.15, e));
            }
        }
        if let Some(at) = habits::tossed(t, floor) {
            unsafe { self.dc.SetTransform(&placed(at, t * 6.0, v(1.0, 1.0), view)) };
            self.snowball(if t < habits::HITS[0] { 6.6 } else { 6.0 })?;
        }
        unsafe { self.dc.SetTransform(view) };
        for (n, hits) in habits::HITS.into_iter().enumerate() {
            let e = t - hits;
            if !(0.0..1.7).contains(&e) {
                continue;
            }
            let at = habits::hit(n, floor);
            let puff = smooth(0.42, 0.0, e);
            if puff > 0.0 {
                let r = 7.0 + 16.0 * smooth(0.0, 0.35, e);
                self.glow(at, v(r, r * 0.75), &[(0.0, hex(0xFFFFFF), 0.85 * puff), (0.5, hex(0xEAF1F7), 0.5 * puff), (1.0, hex(0xEAF1F7), 0.0)])?;
            }
            for i in 0..22 {
                let mut dice = Dice::new((n * 100 + i) as u64 * 13 + 5);
                let (way, fast) = (dice.between(-PI, 0.0), dice.between(18.0, 66.0));
                let e = e - dice.between(0.0, 0.03);
                let aside = way.cos() * fast * if n == 0 { 0.5 } else { 0.9 };
                let to = at + v(aside * (1.0 - (-e * 2.6).exp()) / 1.3, way.sin() * fast * e + 130.0 * e * e);
                let lies = to.y >= floor - 0.8;
                self.flake(v(to.x, to.y.min(floor - 0.8)), dice.between(0.8, 2.2), smooth(1.7, if lies { 0.9 } else { 1.3 }, e));
            }
        }
        // What stays on its head, until it laughs that off.
        let cap = smooth(habits::HITS[1], habits::HITS[1] + 0.06, t) * smooth(6.9, 6.4, t);
        if cap > 0.0 {
            let top = borne(&s.pose, crate::body::figure::HEAD.0 + s.pose.nod + v(0.0, -s.pose.up - 18.5));
            unsafe { self.dc.SetTransform(&placed(top, s.pose.lean + s.pose.tilt, v(1.0, 1.0), view)) };
            for (more, color) in [(0.5, hex(0xA9BCCD)), (0.0, hex(0xF6F9FB))] {
                for (x, y, r) in [(-6.5f32, 1.4f32, 3.2f32), (-1.5, -0.6, 4.6), (4.0, 0.2, 3.9), (8.0, 2.2, 2.3)] {
                    self.oval(v(x, y), v(r * 1.15, r) * cap + v(more, more), color);
                }
            }
        }
        Ok(())
    }

    /// A bit of snow.
    fn flake(&self, at: V2, r: f32, shown: f32) {
        use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
        for (more, color, much) in [(0.35, hex(0xA9BCCD), 0.55), (0.0, hex(0xF8FBFD), 1.0)] {
            unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: super::painter::point(at), radiusX: r + more, radiusY: r * 0.85 + more }, self.ink(color, much * stepped(shown))) };
        }
    }

    /// Three logs beside it, and what burns on them.
    fn campfire(&mut self, t: f32, all: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let floor = s.above.unwrap_or(0.0);
        let at = v(habits::HEARTH, floor);
        let (burns, goes) = (habits::burns(t), smooth(all, all - 0.55, t));
        let flicker = 1.0 + 0.07 * (t * 11.3).sin() + 0.05 * (t * 17.9 + 1.0).sin() + 0.04 * (t * 29.0).sin();
        unsafe { self.dc.SetTransform(view) };
        if burns > 0.01 {
            // Its light, on the ground and on who sits by it.
            let light = burns * flicker;
            self.glow(at + v(0.0, -15.0), v(56.0, 50.0), &[(0.0, hex(0xFFB347), 0.42 * light), (0.45, hex(0xFF8A30), 0.17 * light), (1.0, hex(0xFF7A20), 0.0)])?;
            self.glow(at + v(0.0, -1.0), v(44.0, 5.0), &[(0.0, hex(0xFFC36B), 0.55 * light), (1.0, hex(0xFF8A30), 0.0)])?;
        }
        // Smoke: first of the match, and most of it when the fire is out.
        for i in 0..5 {
            let e = (t / 2.6 + i as f32 / 5.0).fract();
            let much = (0.10 * burns + 0.26 * smooth(12.6, 13.6, t) * goes + 0.16 * smooth(2.2, 2.6, t) * smooth(4.2, 3.4, t)) * smooth(0.0, 0.2, e) * smooth(1.0, 0.4, e);
            if much > 0.004 {
                let r = 4.0 + 10.0 * e;
                self.glow(at + v(3.5 * (e * 5.0 + i as f32).sin() + 4.0 * e, -30.0 * burns - 8.0 - 62.0 * e), v(r, r), &[(0.0, hex(0xB9BDC2), much), (0.6, hex(0xB9BDC2), 0.5 * much), (1.0, hex(0xB9BDC2), 0.0)])?;
            }
        }
        // The one behind, the flames, and the two before them.
        let logs = [(v(-14.0, -3.4), v(12.0, -5.6)), (v(-15.0, -2.6), v(8.0, -8.4)), (v(15.0, -2.6), v(-7.0, -8.0))];
        for (n, (from, to)) in logs.into_iter().enumerate() {
            if n == 1 {
                self.flames(&placed(at + v(0.0, -4.0), 0.0, v(1.0, 1.0), view), t, burns, flicker)?;
            }
            let e = t - habits::LOGS[n];
            if e < -0.25 || goes <= 0.0 {
                continue;
            }
            // Out of its hand, and onto the ground.
            let falls = v(-10.0, -13.0) * smooth(0.0, -0.25, e).powi(2);
            unsafe { self.dc.SetTransform(&placed(at + falls, 0.0, v(1.0, 1.0), view)) };
            let shown = stepped(smooth(-0.25, -0.12, e) * goes);
            self.faded(shown, v(26.0, 20.0), |me| me.log(from, to, burns))?;
        }
        unsafe { self.dc.SetTransform(view) };
        // What still glows between them.
        let embers = smooth(2.6, 4.5, t) * goes * (0.75 + 0.25 * (t * 3.1).sin());
        if embers > 0.01 {
            self.glow(at + v(0.0, -4.5), v(11.0, 4.0), &[(0.0, hex(0xFFD071), 0.85 * embers), (0.5, hex(0xFF6A1F), 0.55 * embers), (1.0, hex(0xE0400A), 0.0)])?;
        }
        for i in 0..9 {
            let e = (t * (0.62 + 0.05 * (i % 4) as f32) + i as f32 * 0.37).fract();
            let shown = burns * smooth(0.0, 0.1, e) * smooth(1.0, 0.55, e);
            if shown > 0.02 {
                let x = 5.0 * ((i * 7 % 9) as f32 / 4.0 - 1.0) + 5.0 * (e * 6.0 + i as f32 * 1.7).sin();
                let r = 0.95 - 0.45 * e;
                self.glow(at + v(x, -14.0 - 50.0 * e), v(r, r) * 2.4, &[(0.0, hex(0xFFF0B0), shown), (0.45, hex(0xFFA63A), 0.8 * shown), (1.0, hex(0xFF7A20), 0.0)])?;
            }
        }
        // The match in its hand.
        let lit = smooth(1.72, 1.85, t) * smooth(2.75, 2.55, t);
        if let Some(hand) = figure(look, &s.pose).hand(1).filter(|_| lit > 0.0) {
            let from = borne(&s.pose, hand);
            let tip = from + v(6.5, 3.5);
            self.stroke(&[from, tip], hex(0x7A5230), lit, 1.5)?;
            self.glow(tip + v(0.2, -1.6), v(5.5, 6.5), &[(0.0, hex(0xFFE9A0), 0.9 * lit), (0.35, hex(0xFFAE3D), 0.6 * lit), (1.0, hex(0xFF8A30), 0.0)])?;
        }
        Ok(())
    }

    /// Bark, and the cut at both of its ends.
    fn log(&mut self, from: V2, to: V2, burns: f32) -> Result<()> {
        let (dark, bark, light) = (hex(0x3B2415), hex(0x7C5234), hex(0xA87449));
        self.stroke(&[from, to], dark, 1.0, 6.4)?;
        self.stroke(&[from, to], bark, 1.0, 5.2)?;
        let up = v(0.0, -1.3);
        self.stroke(&[from.to(to, 0.08) + up, from.to(to, 0.80) + up], light, 0.85, 0.9)?;
        self.stroke(&[from.to(to, 0.30) - up * 0.6, from.to(to, 0.62) - up * 0.6], dark, 0.55, 0.6)?;
        self.oval(from, v(2.0, 2.7), dark);
        self.oval(from, v(1.5, 2.2), hex(0xE2B77F));
        self.ring(from, v(0.75, 1.1), hex(0xA87449), 1.0, 0.45);
        // Black where the fire is.
        self.stroke(&[from.to(to, 0.72), to], hex(0x1E1410), 0.55 * burns, 5.0)
    }

    fn flames(&mut self, view: &Matrix3x2, t: f32, burns: f32, flicker: f32) -> Result<()> {
        if burns < 0.03 {
            return Ok(());
        }
        // Each: from the middle, how wide, how high, and its own time.
        const TONGUES: [(f32, f32, f32, f32); 3] = [(-5.2, 5.2, 21.0, 0.0), (5.4, 4.8, 18.5, 2.1), (0.0, 7.2, 32.0, 4.0)];
        for (size, low, color, alpha) in [(1.0f32, 0.0f32, hex(0xF2621B), 0.88f32), (0.74, 0.6, hex(0xFF9A2B), 0.92), (0.50, 1.0, hex(0xFFD257), 0.95), (0.27, 1.2, hex(0xFFF6D2), 0.95)] {
            for (x, wide, high, own) in TONGUES {
                let wave = |f: f32, y: f32| (t * f + own - y * 2.6).sin();
                let h = high * size * flicker * (0.90 + 0.12 * wave(7.7, 0.0)) * mix(0.25, 1.0, burns);
                let w = wide * size * mix(0.5, 1.0, burns);
                // It bends more the higher it is.
                let p = |side: f32, y: f32, out: f32| v(x * mix(0.6, 1.0, size) + side * w * out + (1.5 * wave(6.1, y) + 0.8 * wave(10.3, y * 1.7)) * y * y * 1.7, low - h * y);
                let line = self.through(&[p(0.0, -0.03, 0.0), p(-1.0, 0.10, 0.86), p(-1.0, 0.34, 0.90), p(-1.0, 0.66, 0.42), p(0.0, 1.0, 0.0), p(1.0, 0.62, 0.46), p(1.0, 0.32, 0.92), p(1.0, 0.10, 0.84)], true)?;
                unsafe {
                    self.dc.SetTransform(view);
                    self.dc.FillGeometry(&line, self.ink(color, alpha * stepped(smooth(0.0, 0.35, burns))), None);
                }
            }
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

