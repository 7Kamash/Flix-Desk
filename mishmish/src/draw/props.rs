//! What is around it: its shadow, stars and hearts, what it eats and plays
//! with, and the cloud above it with what it thinks of. Sizes are in units,
//! places from between its feet.
use super::painter::{placed, stepped, Painter};
use super::things::HEART;
use crate::body::figure::HEAD;
use crate::body::motion::Sight;
use crate::body::moves::{long, BALL};
use crate::body::pose::Pose;
use crate::clothes::HandKind;
use crate::color::{hex, Rgb};
use crate::geom::{mix, smooth, v, V2};
use crate::look::Look;
use crate::mind::Thought;
use crate::wish::{Bin, Food, Show};
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

const DEEP: Rgb = hex(0x3A2014);
const NOTES: [Rgb; 3] = [hex(0x8C6FD6), hex(0x4FA6DC), hex(0xF2668B)];

/// What it thinks of, in a cloud above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bubble {
    pub what: Thought,
    /// From 0 to 1, as it comes and goes.
    pub shown: f32,
    /// From the middle of its head, in units.
    pub at: V2,
}

/// Where something is that is `at` on it, as it holds itself.
pub(super) fn borne(pose: &Pose, at: V2) -> V2 {
    at.times(pose.size).turned(pose.lean)
}

/// Where its head is.
fn head(pose: &Pose) -> V2 {
    HEAD.0 + pose.nod + v(0.0, -pose.up)
}

/// So that it comes at the beginning and goes at the end.
fn between(t: f32, long: f32, soft: f32) -> f32 {
    smooth(0.0, soft, t) * smooth(long, long - soft, t)
}

impl Painter {
    /// On what it stands on, softer the higher it is.
    pub fn shadow(&mut self, s: &Sight, view: &Matrix3x2) -> Result<()> {
        let Some(above) = s.above else { return Ok(()) };
        let near = stepped(smooth(70.0, 0.0, above - s.pose.ground));
        if near <= 0.0 {
            return Ok(());
        }
        unsafe { self.dc.SetTransform(view) };
        // Below all of it when it lies there.
        let lies = if s.pose.ground > 0.0 { s.pose.lean.sin().abs() } else { 0.0 };
        let wide = mix(mix(18.0, 33.0, near) * s.pose.size.x, 56.0, lies);
        let middle = borne(&s.pose, v(0.0, -48.0)).x * lies;
        self.glow(v(middle, above - 0.2), v(wide, mix(3.6, 4.2, lies)), &[(0.0, DEEP, 0.46 * near), (0.55, DEEP, 0.24 * near), (1.0, DEEP, 0.0)])
    }

    /// What is behind it.
    pub fn behind(&mut self, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        if let Some(balloon) = &s.balloon {
            self.balloon(balloon, s, look, view)?;
        }
        match (&s.chute, s.show) {
            (Some(chute), _) => self.chute(chute, s, look, false, view),
            (_, Some((Show::Rummage(bin), t))) => {
                if bin == Bin::Own {
                    self.basket(t, s, false, view)?;
                }
                self.papers(t, s, false, view)
            }
            _ => Ok(()),
        }
    }

    /// What is in front of it.
    pub fn around(&mut self, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        // Above its head, wherever that is.
        let top = borne(&s.pose, head(&s.pose) + v(0.0, -17.0));
        if let Some(t) = s.stars {
            // Whichever way up it is.
            let top = borne(&s.pose, head(&s.pose)) + v(0.0, -17.0);
            let shown = smooth(0.0, 0.25, t) * smooth(2.3, 1.9, t);
            for i in 0..3 {
                let (sin, cos) = (t * 4.6 + i as f32 / 3.0 * TAU).sin_cos();
                // The one that is behind is smaller.
                self.star(top + v(cos * 23.0, sin * 5.0 - 6.0), mix(3.0, 4.6, sin * 0.5 + 0.5), t * 3.0 + i as f32, shown * mix(0.55, 1.0, sin * 0.5 + 0.5), view)?;
            }
        }
        let love = if let Some((Show::Love, t)) = s.show { between(t, long(Show::Love), 0.4) } else { 0.0 };
        let hearts = s.hearts.max(love);
        if hearts > 0.05 {
            for i in 0..3 {
                let t = (s.clock / 1.7 + i as f32 / 3.0).fract();
                let x = [-15.0, 17.0, 3.0][i] + 3.0 * (t * 7.0 + i as f32).sin();
                self.heart(top + v(x, 4.0 - 34.0 * t), mix(2.2, 4.4, smooth(0.0, 0.4, t)), hearts * smooth(0.0, 0.2, t) * smooth(1.0, 0.6, t), view)?;
            }
        }
        if let Some(beat) = s.dance {
            for i in 0..2 {
                // Each goes up for four beats, on its own side.
                let t = beat / 4.0 + i as f32 * 0.5;
                let (n, t) = (t as usize * 2 + i, t.fract());
                let side = if i == 0 { -1.0 } else { 1.0 };
                let at = v(side * (34.0 + 5.0 * (t * 5.0).sin()), -62.0 - 40.0 * t);
                let shown = smooth(0.0, 0.15, t) * smooth(1.0, 0.70, t);
                unsafe { self.dc.SetTransform(&placed(at, 0.16 * (t * 8.0).sin(), v(0.72, 0.72), view)) };
                self.faded(shown, v(12.0, 12.0), |me| me.note(n % 3 == 1, NOTES[n % 3]))?;
            }
        }
        if s.cane > 0.0 && look.clothes.hand.kind == HandKind::None {
            self.cane(s.cane, s, look, view)?;
        }
        if let Some((show, t)) = s.show {
            self.with(show, t, s, look, view)?;
        }
        if let Some(chute) = &s.chute {
            self.chute(chute, s, look, true, view)?;
        }
        Ok(())
    }

    /// What belongs to something it shows, `t` seconds after that began.
    fn with(&mut self, show: Show, t: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        let all = long(show);
        match show {
            Show::Eat(food) => {
                // Between its hands, and a little up with every bite.
                let gone = ((t - 0.55) / (all - 1.35)).clamp(0.0, 1.0);
                let bite = if t < all - 0.6 { (t / 0.36 * TAU).sin().max(0.0) } else { 0.0 };
                let shown = smooth(0.12, 0.40, t) * if food == Food::Milk || food == Food::Candy { smooth(all - 0.25, all - 0.55, t) } else { smooth(all - 0.72, all - 0.86, t) };
                let low = match food { Food::Milk => -51.5, Food::Candy => -57.5, _ => -55.5 };
                let at = borne(&s.pose, v(s.pose.nod.x, low - s.pose.up - 2.2 * bite + 7.0 * (1.0 - smooth(0.12, 0.40, t))));
                if shown > 0.0 {
                    unsafe { self.dc.SetTransform(&placed(at, s.pose.lean + s.pose.tilt, v(0.86, 0.86) * mix(0.6, 1.0, shown), view)) };
                    self.faded(shown, v(16.0, 16.0), |me| me.food(food, gone))?;
                }
            }
            Show::Ball => {
                let k = between(t, all, 0.35);
                let p = (t * BALL).fract();
                let up = 1.0 - (p * 2.0 - 1.0).powi(2);
                let at = borne(&s.pose, v(1.5 * (t * 1.7).sin(), -60.0 - 46.0 * up * k));
                unsafe { self.dc.SetTransform(&placed(at, t * 2.6, v(1.0, 1.0), view)) };
                self.faded(k, v(10.0, 10.0), |me| me.ball(8.6))?;
                unsafe { self.dc.SetTransform(&placed(at, 0.0, v(1.0, 1.0), view)) };
                self.faded(k, v(10.0, 10.0), |me| me.shine(8.6))?;
            }
            Show::Wash => {
                let k = between(t, all, 0.6);
                unsafe { self.dc.SetTransform(&placed(borne(&s.pose, head(&s.pose) + v(0.0, -17.5)), s.pose.lean + s.pose.tilt, v(1.0, 1.0), view)) };
                self.foam(v(0.0, 0.0), 19.0, k);
                unsafe { self.dc.SetTransform(view) };
                for i in 0..7 {
                    let t = (t / 2.1 + i as f32 * 0.37).fract();
                    let side = [-1.0, 1.0][i % 2];
                    let at = v(side * (12.0 + 5.5 * i as f32) + 4.0 * (t * 6.0 + i as f32).sin(), -48.0 - 9.0 * (i % 3) as f32 - 46.0 * t);
                    self.soap(at, [3.4, 2.2, 4.4, 2.8, 3.8, 2.0, 3.0][i], stepped(k * smooth(0.0, 0.15, t) * smooth(1.0, 0.85, t)))?;
                }
            }
            Show::Knock => self.knocks(t, s, look, view)?,
            Show::Rummage(bin) => {
                if bin == Bin::Own {
                    self.basket(t, s, true, view)?;
                }
                self.papers(t, s, true, view)?;
            }
            Show::Fold(paper) => self.fold(paper, t, s, look, view)?,
            Show::Kiss => {
                let k = ((t - 1.05) / 1.15).clamp(0.0, 1.0);
                if k > 0.0 {
                    let at = borne(&s.pose, v(9.0 + 20.0 * k, head(&s.pose).y + 12.0 - 26.0 * (k * PI * 0.5).sin()));
                    self.heart(at, mix(2.0, 8.0, k), smooth(1.0, 0.65, k), view)?;
                }
            }
            _ => self.habit(show, t, s, look, view)?,
        }
        Ok(())
    }

    pub fn bubble(&mut self, b: &Bubble, s: &Sight, view: &Matrix3x2) -> Result<()> {
        if b.shown <= 0.01 {
            return Ok(());
        }
        let at = borne(&s.pose, head(&s.pose)) + b.at;
        // Two small ones lead to the edge of its head.
        let (way, far) = (-b.at.unit(), b.at.len());
        let far = far - 1.0 / (way.x / HEAD.1.x).hypot(way.y / HEAD.1.y);
        // It comes out of its head.
        let by = mix(0.55, 1.0, smooth(0.0, 1.0, b.shown));
        let view = placed(at, 0.0, v(by, by), view);
        unsafe { self.dc.SetTransform(&view) };
        self.faded(b.shown, v(34.0, 40.0), |me| me.cloud(b.what, [way * (far - 1.0), way * (far - 7.0)], &view))
    }

    /// Something with an edge of its own, darker color.
    pub(super) fn sticker(&mut self, shape: &ID2D1PathGeometry1, color: Rgb, alpha: f32, edge: f32) {
        unsafe {
            self.dc.DrawGeometry(shape, self.ink(color.times(0.55), alpha), edge * 2.0, &self.round);
            self.dc.FillGeometry(shape, self.ink(color, alpha), None);
        }
    }

    /// A heart that is 1 from its middle.
    pub(super) fn heart_line(&self) -> Result<ID2D1PathGeometry1> {
        self.path(|sink| unsafe {
            let p = |x: f32, y: f32| super::painter::point(v(x, y));
            sink.BeginFigure(p(0.0, 0.95), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(-1.5, -0.05), point2: p(-1.0, -1.25), point3: p(0.0, -0.45) });
            sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(1.0, -1.25), point2: p(1.5, -0.05), point3: p(0.0, 0.95) });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        })
    }

    pub(super) fn heart(&mut self, at: V2, r: f32, alpha: f32, view: &Matrix3x2) -> Result<()> {
        let shape = self.heart_line()?;
        unsafe { self.dc.SetTransform(&placed(at, 0.0, v(r, r), view)) };
        self.sticker(&shape, HEART, alpha, 0.09);
        Ok(())
    }
}
