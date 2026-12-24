//! Small things: what it eats, its ball, and the little pictures it thinks and
//! dreams of. Each is about 20 wide and high, with its middle at 0, and has a
//! darker line around it, so that it shows on every background.
use super::painter::{placed, point, Painter};
use crate::color::{hex, Rgb};
use crate::geom::{mix, smooth, v, V2};
use crate::mind::Thought;
use crate::wish::Food;
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_FILL_MODE_WINDING, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{ID2D1Geometry, ID2D1Layer, ID2D1PathGeometry1, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_ROUNDED_RECT};
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFFFF);
const CLOUD: Rgb = hex(0xF7F9FF);
const EDGE: Rgb = hex(0x8FA3C4);
pub const STAR: Rgb = hex(0xFFD35C);
pub const HEART: Rgb = hex(0xF2668B);
const GREEN: Rgb = hex(0x6FAE55);
const INK: Rgb = hex(0x4A3A56);

/// The line around something round that was bitten so often: always from
/// above, where the mouth is.
fn bitten(r: f32, bites: u32) -> Vec<V2> {
    let all = [(v(-0.42 * r, -0.98 * r), 0.46 * r), (v(0.50 * r, -0.84 * r), 0.50 * r), (v(-0.02 * r, -0.42 * r), 0.58 * r), (v(-0.80 * r, -0.10 * r), 0.46 * r)];
    (0..72).map(|i| {
        let (s, c) = (i as f32 / 72.0 * TAU).sin_cos();
        let way = v(c, s);
        let far = all[..(bites as usize).min(all.len())].iter().fold(r, |far, (at, wide)| {
            let along = way.dot(*at);
            let off = wide * wide - (at.dot(*at) - along * along);
            if off > 0.0 && along > 0.0 { far.min((along - off.sqrt()).max(0.08 * r)) } else { far }
        });
        way * far
    }).collect()
}

fn arc(middle: V2, half: V2, from: f32, to: f32, steps: usize) -> impl Iterator<Item = V2> {
    (0..=steps).map(move |i| { let (s, c) = mix(from, to, i as f32 / steps as f32).sin_cos(); middle + v(c * half.x, s * half.y) })
}

/// What another circle leaves of the first one.
fn crescent(at: V2, big: f32, off: V2, small: f32) -> Vec<V2> {
    let (far, way) = (off.len(), off.y.atan2(off.x));
    let half = |r: f32, other: f32| ((r * r + far * far - other * other) / (2.0 * r * far)).clamp(-1.0, 1.0).acos();
    let (a, b) = (half(big, small), half(small, big));
    arc(at, v(big, big), way + a, way + TAU - a, 30).chain(arc(at + off, v(small, small), way + PI + b, way + PI - b, 22)).collect()
}

impl Painter {
    pub(super) fn oval(&self, at: V2, half: V2, color: Rgb) {
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(at), radiusX: half.x, radiusY: half.y }, self.ink(color, 1.0)) };
    }

    pub(super) fn ring(&self, at: V2, half: V2, color: Rgb, alpha: f32, wide: f32) {
        unsafe { self.dc.DrawEllipse(&D2D1_ELLIPSE { point: point(at), radiusX: half.x, radiusY: half.y }, self.ink(color, alpha), wide, None) };
    }

    /// Straight from point to point.
    pub(super) fn corners(&self, points: &[V2], closed: bool) -> Result<ID2D1PathGeometry1> {
        self.path(|sink| unsafe {
            // One that goes over itself, seen from the side, has no hole.
            sink.SetFillMode(D2D1_FILL_MODE_WINDING);
            sink.BeginFigure(point(points[0]), if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            sink.AddLines(&points[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
            sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        })
    }

    fn shape(&mut self, points: &[V2], color: Rgb) -> Result<()> {
        let shape = self.corners(points, true)?;
        self.sticker(&shape, color, 1.0, 0.45);
        Ok(())
    }

    fn line(&self, points: &[V2], color: Rgb, wide: f32) -> Result<()> {
        let line = if points.len() > 2 { self.through(points, false)? } else { self.corners(points, false)? };
        unsafe { self.dc.DrawGeometry(&line, self.ink(color, 1.0), wide, &self.round) };
        Ok(())
    }

    pub(super) fn block(&self, (left, top, right, bottom): (f32, f32, f32, f32), r: f32, color: Rgb, edge: Option<(Rgb, f32)>) {
        let r = D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left, top, right, bottom }, radiusX: r, radiusY: r };
        unsafe {
            if let Some((edge, wide)) = edge {
                self.dc.DrawRoundedRectangle(&r, self.ink(edge, 1.0), wide * 2.0, None);
            }
            self.dc.FillRoundedRectangle(&r, self.ink(color, 1.0));
        }
    }

    /// Only so much of it is seen; `half` is how large it is at most.
    pub(super) fn faded(&mut self, alpha: f32, half: V2, draw: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        if alpha > 0.99 {
            return draw(self);
        }
        let layer = D2D1_LAYER_PARAMETERS1 {
            contentBounds: D2D_RECT_F { left: -half.x, top: -half.y, right: half.x, bottom: half.y },
            geometricMask: std::mem::ManuallyDrop::new(None::<ID2D1Geometry>),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: alpha.clamp(0.0, 1.0),
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe { self.dc.PushLayer(&layer, None::<&ID2D1Layer>) };
        let drawn = draw(self);
        unsafe { self.dc.PopLayer() };
        drawn
    }

    /// `gone` is how much of it is eaten: 0 is nothing yet.
    pub(super) fn food(&mut self, food: Food, gone: f32) -> Result<()> {
        let bites = (gone.clamp(0.0, 1.0) * 4.0) as u32;
        match food {
            Food::Apricot => {
                let edge = bitten(8.2, bites);
                let shape = self.through(&edge, true)?;
                self.sticker(&shape, hex(0xF39A4A), 1.0, 0.45);
                // Lighter where the light is, red on its cheek.
                let skin = self.brush_at(v(1.5, -1.0), v(10.5, 10.5), v(0.25, -0.35), &[(0.0, hex(0xFFD48C), 1.0), (0.45, hex(0xFBB05A), 1.0), (1.0, hex(0xE8743A), 1.0)])?;
                unsafe { self.dc.FillGeometry(&shape, &skin, None) };
                if bites == 0 {
                    self.line(&[v(0.4, -7.6), v(-1.8, -3.6), v(-1.9, 1.5), v(-0.6, 6.0)], hex(0xD0652F), 0.7)?;
                    self.line(&[v(0.4, -7.4), v(0.9, -10.2)], hex(0x7A5230), 1.3)?;
                    let leaf = self.through(&[v(1.0, -9.4), v(4.6, -12.4), v(9.4, -11.2), v(5.6, -8.6)], true)?;
                    self.sticker(&leaf, GREEN, 1.0, 0.4);
                } else {
                    unsafe { self.dc.DrawGeometry(&shape, self.ink(hex(0xFFE3AE), 0.55), 0.9, &self.round) };
                }
                Ok(())
            }
            Food::Cookie => {
                let edge = bitten(8.2, bites);
                let shape = self.through(&edge, true)?;
                self.sticker(&shape, hex(0xDCA465), 1.0, 0.5);
                let baked = self.brush_at(v(0.0, 0.0), v(8.4, 8.4), v(0.15, -0.2), &[(0.0, hex(0xEDBE80), 1.0), (0.7, hex(0xDCA465), 1.0), (1.0, hex(0xB87A41), 1.0)])?;
                unsafe { self.dc.FillGeometry(&shape, &baked, None) };
                for (at, r) in [(v(-3.6, 2.4), 1.5), (v(2.6, 4.2), 1.3), (v(4.6, -0.6), 1.4), (v(-0.4, -1.0), 1.2), (v(-4.6, -2.6), 1.2), (v(1.4, -4.8), 1.3)] {
                    let n = ((at.y.atan2(at.x).rem_euclid(TAU)) / TAU * edge.len() as f32) as usize % edge.len();
                    if at.len() + r < edge[n].len() {
                        self.oval(at, v(r, r * 0.9), hex(0x5E3420));
                        self.oval(at + v(0.35, -0.4), v(r * 0.35, r * 0.3), hex(0x8E5A3C));
                    }
                }
                Ok(())
            }
            Food::Milk => {
                // It goes down through the straw.
                self.line(&[v(2.4, 5.0), v(-0.4, -9.4), v(-3.4, -12.6)], hex(0x9E3D4C), 2.3)?;
                self.line(&[v(2.4, 5.0), v(-0.4, -9.4), v(-3.4, -12.6)], hex(0xF27A8A), 1.5)?;
                let glass = [v(-6.2, -7.4), v(6.2, -7.4), v(4.9, 8.4), v(-4.9, 8.4)];
                let level = mix(-5.2, 6.6, gone.clamp(0.0, 1.0));
                let at = |y: f32| mix(5.5, 4.4, (y + 7.4) / 15.8);
                let shape = self.corners(&glass, true)?;
                unsafe {
                    self.dc.FillGeometry(&shape, self.ink(hex(0xDCEBF7), 0.62), None);
                    let milk = self.corners(&[v(-at(level), level), v(at(level), level), v(4.4, 7.7), v(-4.4, 7.7)], true)?;
                    self.dc.FillGeometry(&milk, self.ink(hex(0xFFFDF5), 1.0), None);
                    self.dc.DrawGeometry(&shape, self.ink(hex(0x7E9DBA), 1.0), 0.9, &self.round);
                    self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(v(0.0, level)), radiusX: at(level), radiusY: 0.9 }, self.ink(hex(0xEDE6D6), 1.0));
                }
                self.line(&[v(-4.3, -4.8), v(-3.6, 4.6)], WHITE, 0.9)
            }
            Food::Candy => {
                self.line(&[v(0.0, 2.0), v(0.0, 13.0)], hex(0xB9A898), 2.1)?;
                self.line(&[v(0.0, 2.0), v(0.0, 13.0)], hex(0xFFF9F0), 1.3)?;
                let r = mix(7.2, 3.4, gone.clamp(0.0, 1.0));
                let round = self.through(&arc(v(0.0, -2.0), v(r, r), 0.0, TAU * 0.98, 26).collect::<Vec<_>>(), true)?;
                self.sticker(&round, hex(0xFF9FB6), 1.0, 0.5);
                let turn: Vec<V2> = (0..=30).map(|i| { let k = i as f32 / 30.0; let (s, c) = (k * 13.0).sin_cos(); v(0.0, -2.0) + v(c, s) * (r * 0.90 * k) }).collect();
                self.line(&turn, hex(0xFFF4F6), r * 0.17)?;
                self.oval(v(r * 0.36, -2.0 - r * 0.46), v(r * 0.20, r * 0.13), WHITE);
                Ok(())
            }
        }
    }

    pub(super) fn ball(&mut self, r: f32) -> Result<()> {
        self.ring(v(0.0, 0.0), v(r, r), hex(0x5C4650), 1.0, 0.9);
        for (i, color) in [0xF2606A, 0xFFF8EE, 0x4FA6DC, 0xFFF8EE, 0xFFC94D, 0xFFF8EE].into_iter().enumerate() {
            let (from, to) = (i as f32 / 6.0 * TAU, (i + 1) as f32 / 6.0 * TAU);
            // Each part begins beside the middle: one looks at it from the side.
            let points: Vec<V2> = std::iter::once(v(0.16 * r, -0.20 * r)).chain(arc(v(0.0, 0.0), v(r, r), from, to, 8)).collect();
            let part = self.corners(&points, true)?;
            unsafe { self.dc.FillGeometry(&part, self.ink(hex(color), 1.0), None) };
        }
        self.oval(v(0.16 * r, -0.20 * r), v(r * 0.17, r * 0.15), hex(0xFFF8EE));
        Ok(())
    }

    /// The light on it doesn't turn with it.
    pub(super) fn shine(&mut self, r: f32) -> Result<()> {
        let dark = hex(0x5A2A3A);
        self.glow_from(v(0.0, 0.0), v(r, r), v(0.3, -0.4), &[(0.0, WHITE, 0.55), (0.35, WHITE, 0.0), (0.62, dark, 0.0), (1.0, dark, 0.34)])
    }

    pub(super) fn star(&mut self, at: V2, r: f32, turn: f32, alpha: f32, view: &Matrix3x2) -> Result<()> {
        let points: Vec<V2> = (0..10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU).sin_cos(); v(s, -c) * if i % 2 == 0 { 1.0 } else { 0.50 } }).collect();
        let shape = self.through(&points, true)?;
        unsafe { self.dc.SetTransform(&placed(at, turn, v(r, r), view)) };
        self.sticker(&shape, STAR, alpha, 0.10);
        Ok(())
    }

    /// One that rises, or two that are bound together.
    pub(super) fn note(&mut self, two: bool, color: Rgb) -> Result<()> {
        let dark = color.times(0.55);
        for (color, more) in [(dark, 0.55), (color, 0.0)] {
            let head = |me: &Self, x: f32, y: f32| unsafe {
                me.dc.FillEllipse(&D2D1_ELLIPSE { point: point(v(x, y)), radiusX: 2.7 + more, radiusY: 2.1 + more }, me.ink(color, 1.0));
            };
            let stem = 1.25 + more * 2.0;
            if two {
                head(self, -5.0, 6.0);
                head(self, 5.0, 4.4);
                self.line(&[v(-2.9, 5.6), v(-2.9, -5.4)], color, stem)?;
                self.line(&[v(7.1, 4.0), v(7.1, -7.0)], color, stem)?;
                self.line(&[v(-2.9, -5.2), v(7.1, -6.8)], color, 2.9 + more * 2.0)?;
            } else {
                head(self, -1.8, 5.2);
                self.line(&[v(0.4, 4.8), v(0.4, -7.0)], color, stem)?;
                self.line(&[v(0.4, -7.0), v(2.2, -3.8), v(4.8, -2.4), v(4.4, 1.0)], color, stem * 1.15)?;
            }
        }
        Ok(())
    }

    /// A cloud with something in it, and two small ones on the way to it.
    pub(super) fn cloud(&mut self, what: Thought, trail: [V2; 2], view: &Matrix3x2) -> Result<()> {
        const PUFFS: [(V2, V2); 7] = [(v(0.0, 0.0), v(19.0, 12.5)), (v(-14.0, 1.5), v(9.5, 8.5)), (v(14.5, 1.0), v(9.5, 9.0)), (v(-7.0, -7.0), v(10.0, 8.0)), (v(6.5, -8.0), v(11.0, 8.5)), (v(-7.5, 7.5), v(10.5, 7.0)), (v(8.0, 7.5), v(10.0, 7.0))];
        unsafe { self.dc.SetTransform(view) };
        let far = [(trail[0], 1.9), (trail[1], 3.1)];
        for more in [0.75, 0.0] {
            for (at, r) in far {
                self.oval(at, v(r + more, r * 0.9 + more), if more > 0.0 { EDGE } else { CLOUD });
            }
            for (at, half) in PUFFS {
                self.oval(at, half + v(more, more), EDGE);
            }
        }
        // A little darker below, as a cloud is.
        let white = self.along(v(0.0, 5.0), v(0.0, 15.0), &Matrix3x2::identity(), &[(0.0, CLOUD, 1.0), (1.0, CLOUD.to(EDGE, 0.30), 1.0)])?;
        for (at, half) in PUFFS {
            unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(at), radiusX: half.x, radiusY: half.y }, &white) };
        }
        self.thing(what, view)
    }

    fn thing(&mut self, what: Thought, view: &Matrix3x2) -> Result<()> {
        let at = |p: V2, by: f32| placed(p, 0.0, v(by, by), view);
        let to = |me: &Self, m: Matrix3x2| unsafe { me.dc.SetTransform(&m) };
        to(self, *view);
        match what {
            Thought::Food(food) => {
                to(self, at(v(0.0, if food == Food::Candy { -1.5 } else { 1.0 }), 0.98));
                self.food(food, 0.0)
            }
            Thought::Ball => {
                self.ball(8.4)?;
                self.shine(8.4)
            }
            Thought::Heart => self.heart(v(0.0, 0.5), 9.0, 1.0, view),
            Thought::Music => {
                to(self, at(v(-1.0, 0.0), 1.05));
                self.note(true, hex(0x8C6FD6))
            }
            Thought::Stars => {
                self.star(v(-4.0, 1.5), 7.2, -0.12, 1.0, view)?;
                self.star(v(8.2, -5.0), 4.0, 0.25, 1.0, view)?;
                self.star(v(8.4, 6.4), 2.9, 0.0, 1.0, view)
            }
            Thought::Moon => {
                let moon = self.corners(&crescent(v(-1.0, 0.8), 9.4, v(4.9, -3.1), 7.7), true)?;
                self.sticker(&moon, hex(0xFFDC7A), 1.0, 0.45);
                self.star(v(6.6, -4.0), 3.2, 0.1, 1.0, view)
            }
            Thought::Flying => {
                // A plane of paper, and where it came from.
                for (i, r) in [(0, 0.55), (1, 0.75), (2, 0.95)] {
                    let t = i as f32;
                    self.oval(v(-13.0 + t * 3.2, 8.4 - t * t * 0.7), v(r, r), EDGE);
                }
                self.shape(&[v(12.0, -8.6), v(-3.4, 1.0), v(-1.0, 8.4)], hex(0xA9C6E8))?;
                self.shape(&[v(12.0, -8.6), v(-10.0, -3.6), v(-3.4, 1.0)], hex(0xF4F9FF))?;
                self.shape(&[v(12.0, -8.6), v(-0.2, 3.2), v(6.6, 6.6)], hex(0xDDEBFA))
            }
            Thought::Mountain => {
                to(self, at(v(0.0, 0.9), 0.94));
                self.shape(&[v(-1.0, 9.0), v(7.4, -2.6), v(14.0, 9.0)], hex(0x8FA9C9))?;
                self.shape(&[v(-13.6, 9.0), v(-3.6, -8.2), v(6.6, 9.0)], hex(0x7391B8))?;
                let snow = self.corners(&[v(-3.6, -8.2), v(-7.0, -2.4), v(-5.0, -3.4), v(-3.4, -1.6), v(-1.8, -3.6), v(-0.2, -2.4)], true)?;
                unsafe { self.dc.FillGeometry(&snow, self.ink(WHITE, 1.0), None) };
                self.line(&[v(-3.6, -8.2), v(-3.6, -13.4)], INK, 0.8)?;
                self.shape(&[v(-3.4, -13.6), v(1.6, -12.0), v(-3.4, -10.4)], hex(0xF2606A))
            }
            Thought::Game => {
                let body: Vec<V2> = [v(-6.5, -5.4), v(0.0, -4.8), v(6.5, -5.4), v(11.0, -2.0), v(12.6, 5.0), v(10.2, 7.8), v(6.6, 4.2), v(0.0, 3.2), v(-6.6, 4.2), v(-10.2, 7.8), v(-12.6, 5.0), v(-11.0, -2.0)].to_vec();
                let pad = self.through(&body, true)?;
                self.sticker(&pad, hex(0x6C7BD8), 1.0, 0.45);
                self.line(&[v(-8.6, -0.8), v(-3.8, -0.8)], WHITE, 1.7)?;
                self.line(&[v(-6.2, -3.2), v(-6.2, 1.6)], WHITE, 1.7)?;
                for (p, color) in [(v(6.2, -3.0), 0xFFD35C), (v(8.4, -0.8), 0xF2606A), (v(4.0, -0.8), 0x7FD6A0), (v(6.2, 1.4), 0x9FE0FF)] {
                    self.oval(p, v(1.15, 1.15), hex(color));
                }
                Ok(())
            }
            Thought::Letter => {
                self.block((-10.4, -6.6, 10.4, 7.4), 1.6, hex(0xFFFBF2), Some((hex(0x8C7A66), 0.45)));
                self.line(&[v(-9.8, -6.0), v(-3.0, 0.2), v(0.0, 1.6), v(3.0, 0.2), v(9.8, -6.0)], hex(0xB7A48C), 0.85)?;
                self.heart(v(0.0, 1.6), 2.7, 1.0, view)
            }
            Thought::Sheep => {
                for x in [-5.4, -2.2, 3.0, 6.0] {
                    self.line(&[v(x, 5.0), v(x, 9.4)], INK, 1.7)?;
                }
                const WOOL: [(V2, f32); 6] = [(v(0.6, 0.6), 7.0), (v(-5.6, -0.6), 4.7), (v(6.6, -0.4), 4.7), (v(-2.4, -4.6), 4.7), (v(3.6, -4.8), 4.7), (v(0.6, 3.6), 5.0)];
                for more in [0.6, 0.0] {
                    for (at, r) in WOOL {
                        self.oval(at, v(r + more, r * 0.92 + more), if more > 0.0 { hex(0xA9A3B8) } else { WHITE });
                    }
                }
                self.oval(v(-9.6, -1.6), v(3.6, 4.2), INK);
                self.oval(v(-6.2, -4.0), v(2.2, 1.0), INK);
                self.oval(v(-10.8, -2.4), v(0.8, 0.9), WHITE);
                Ok(())
            }
            Thought::Bath => {
                for (at, r) in [(v(-5.6, -2.8), 3.4), (v(-0.6, -4.4), 4.2), (v(4.8, -3.0), 3.6)] {
                    self.oval(at, v(r + 0.5, r + 0.5), hex(0x9CC4DE));
                }
                for (at, r) in [(v(-5.6, -2.8), 3.4), (v(-0.6, -4.4), 4.2), (v(4.8, -3.0), 3.6)] {
                    self.oval(at, v(r, r), WHITE);
                }
                let tub = self.through(&[v(-11.4, -1.6), v(0.0, -1.4), v(11.4, -1.6), v(9.6, 5.2), v(5.6, 7.6), v(-5.6, 7.6), v(-9.6, 5.2)], true)?;
                self.sticker(&tub, hex(0x77BFE8), 1.0, 0.45);
                self.line(&[v(-11.6, -1.6), v(11.6, -1.6)], hex(0xD8F0FC), 1.6)?;
                self.line(&[v(-6.0, 8.0), v(-6.8, 9.6)], hex(0x44758F), 1.7)?;
                self.line(&[v(6.0, 8.0), v(6.8, 9.6)], hex(0x44758F), 1.7)?;
                self.ring(v(8.6, -8.4), v(2.0, 2.0), hex(0x6FA9CC), 1.0, 0.7);
                self.ring(v(-9.6, -8.0), v(1.3, 1.3), hex(0x6FA9CC), 1.0, 0.6);
                Ok(())
            }
            Thought::Scissors => {
                let steel = hex(0xC9D3DE);
                for side in [-1.0f32, 1.0] {
                    let at = |x: f32, y: f32| v(x * side, y).turned(0.36 * side);
                    self.shape(&[at(0.9, 1.0), at(1.9, -3.0), at(-0.2, -11.5), at(-1.2, -2.0)], steel)?;
                    self.ring(at(-3.2, 7.2), v(2.9, 3.3), hex(0x8E2B35), 1.0, 2.8);
                    self.ring(at(-3.2, 7.2), v(2.9, 3.3), hex(0xEE5A66), 1.0, 1.7);
                }
                self.oval(v(0.0, 0.0), v(0.9, 0.9), INK);
                Ok(())
            }
            Thought::Battery => {
                self.block((10.6, -2.4, 12.8, 2.4), 0.9, INK, None);
                self.block((-11.0, -5.8, 10.0, 5.8), 2.0, WHITE, Some((INK, 0.75)));
                self.block((-9.2, -4.0, -5.4, 4.0), 0.9, hex(0xEE4B4B), None);
                self.shape(&[v(3.0, -4.0), v(-1.6, 0.8), v(1.0, 0.8), v(-0.4, 4.2), v(4.6, -0.8), v(1.8, -0.8)], hex(0xFFD35C))
            }
            Thought::Mosque => {
                let (wall, gold) = (hex(0xF6EAD2), hex(0xE9B44C));
                to(self, at(v(-0.3, 1.9), 0.9));
                // The tower, the house, the dome, and what is on top of them.
                self.block((7.0, -6.4, 10.4, 9.4), 0.3, wall, Some((wall.times(0.55), 0.45)));
                self.block((6.3, -4.4, 11.1, -3.0), 0.4, gold, Some((gold.times(0.55), 0.35)));
                let tip = self.corners(&[v(6.8, -6.6), v(8.7, -11.4), v(10.6, -6.6)], true)?;
                self.sticker(&tip, hex(0x3F9C94), 1.0, 0.45);
                self.block((-10.4, 1.0, 5.0, 9.4), 0.4, wall, Some((wall.times(0.55), 0.45)));
                let dome: Vec<V2> = vec![v(-8.8, 0.8), v(-9.4, -2.8), v(-6.8, -6.0), v(-2.7, -9.4), v(1.4, -6.0), v(4.0, -2.8), v(3.4, 0.8)];
                let dome = self.through(&dome, true)?;
                self.sticker(&dome, hex(0x3F9C94), 1.0, 0.45);
                self.line(&[v(-2.7, -9.6), v(-2.7, -11.2)], gold.times(0.8), 0.8)?;
                let moon = self.corners(&crescent(v(-2.7, -13.0), 2.1, v(0.75, -0.85), 1.6), true)?;
                self.sticker(&moon, gold, 1.0, 0.3);
                let door: Vec<V2> = [v(-4.9, 9.4), v(-4.9, 5.6)].into_iter().chain(arc(v(-2.7, 5.6), v(2.2, 2.6), PI, TAU, 10)).chain([v(-0.5, 5.6), v(-0.5, 9.4)]).collect();
                let door = self.corners(&door, true)?;
                unsafe { self.dc.FillGeometry(&door, self.ink(hex(0x8A6A3E), 1.0), None) };
                for x in [-8.4, 3.0] {
                    self.block((x - 0.9, 4.2, x + 0.9, 7.4), 0.9, hex(0xE9B44C), None);
                }
                Ok(())
            }
        }
    }

    /// A bubble of soap: a rim, and light in two places of it.
    pub(super) fn soap(&mut self, at: V2, r: f32, alpha: f32) -> Result<()> {
        let (blue, rose) = (hex(0x9FD8F5), hex(0xF3C6E4));
        self.glow(at, v(r, r), &[(0.0, WHITE, 0.10 * alpha), (0.62, blue, 0.16 * alpha), (0.86, rose, 0.42 * alpha), (0.96, WHITE, 0.85 * alpha), (1.0, blue, 0.25 * alpha)])?;
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(at + v(r * 0.36, -r * 0.42)), radiusX: r * 0.20, radiusY: r * 0.14 }, self.ink(WHITE, 0.95 * alpha)) };
        Ok(())
    }

    /// Foam that lies on it, `much` of it.
    pub(super) fn foam(&mut self, middle: V2, wide: f32, much: f32) {
        const HEAP: [(V2, f32); 9] = [(v(-0.82, 0.18), 0.24), (v(-0.52, 0.0), 0.33), (v(-0.14, -0.10), 0.38), (v(0.26, -0.08), 0.36), (v(0.62, 0.04), 0.30), (v(0.86, 0.22), 0.20), (v(-0.34, -0.36), 0.25), (v(0.08, -0.48), 0.28), (v(0.42, -0.34), 0.22)];
        for more in [0.55, 0.0] {
            for (at, r) in HEAP {
                let r = r * wide * smooth(0.0, 1.0, much);
                if r > 0.2 {
                    self.oval(middle + at * wide, v(r + more, r + more), if more > 0.0 { hex(0xB9D6E8) } else { hex(0xFDFEFF) });
                }
            }
        }
    }
}
