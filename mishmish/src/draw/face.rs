//! The bare face in the opening of the fur, and on it eyes that open, close
//! and look somewhere, cheeks, a nose and a mouth. All of it lies on the round
//! head and turns with it. Sizes are in units, as seen from the front.
use super::painter::{point, stepped, Doll, Painter};
use crate::body::figure::face_edge;
use crate::body::pose::{Mouth, Pose};
use crate::body::shape::Ball;
use crate::color::{hex, Rgb};
use crate::geom::{bounds, mix, smooth, v, V2, V3};
use crate::look::EyeShape;
use windows::core::{Interface, Result};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{ID2D1Geometry, ID2D1Layer, ID2D1PathGeometry1, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ELLIPSE, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1};
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFFFF);
/// The hair of old age.
const SNOW: Rgb = hex(0xF4F2EF);
const DARK: Rgb = hex(0x1E1310);
const LINE: Rgb = hex(0x4E2A1C);
/// Inside the mouth.
const RED: Rgb = hex(0x8A3A34);
const TONGUE: Rgb = hex(0xF58F84);

/// Where things are on the head: right and down of its front, in radians.
pub const EYES: V2 = v(0.402, 0.150);
const NOSE: f32 = 0.235;
const MOUTH: f32 = 0.455;
const CHEEKS: V2 = v(0.615, 0.425);

/// Something flat on the head: a unit there as it is seen. It stays more
/// upright than the skin does, or it would look askance.
pub(super) fn on(head: &Ball, right: f32, down: f32, view: &Matrix3x2) -> Option<Matrix3x2> {
    head.front(right, down).map(|(at, across, along)| Matrix3x2 { M11: across.x, M12: across.y * 0.35, M21: along.x * 0.35, M22: along.y, M31: at.x, M32: at.y } * *view)
}

impl Painter {
    pub(super) fn face(&mut self, doll: &Doll, head: &Ball, pose: &Pose, light: V3, view: &Matrix3x2) -> Result<()> {
        let Some(edge) = face_edge(head, 40) else { return Ok(()) };
        self.skin(doll, &edge, light)?;
        self.cheeks(doll, head, pose, view)?;

        let face = &pose.face;
        // They go a little further than the skin does, towards what it sees.
        let aside = face.gaze.times(v(0.045, 0.03));
        let by = doll.look.eyes.size.clamp(60, 160) as f32 / 100.0;
        let old = doll.look.lived.much().2;
        let half = match doll.look.eyes.shape { EyeShape::Bead => v(3.45, 3.42), EyeShape::Oval => v(3.0, 4.1), EyeShape::Bright => v(4.2, 4.2) } * by;
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let Some(way) = on(head, side * EYES.x + aside.x, EYES.y + aside.y, view) else { continue };
            unsafe { self.dc.SetTransform(&way) };
            self.eye(doll, half, face.open[i], pose)?;
            if old > 0.15 {
                self.wrinkles(doll, half, side, old)?;
            }
            // With the years its brows are white and bushy, and always there.
            if old > 0.25 {
                let (lift, slant) = (half.y * 1.2 + 1.2 + face.brows.x * 1.8, face.brows.y * 1.5);
                let (inner, outer) = (v(-side * 2.6, -lift - slant), v(side * 3.4, -lift + slant * 0.5 + 1.2 * old));
                let line = self.through(&[inner, inner.to(outer, 0.5) + v(0.0, -1.1), outer], false)?;
                let much = smooth(0.25, 0.7, old);
                unsafe {
                    self.dc.DrawGeometry(&line, self.ink(LINE, 0.45 * much), 1.4 + 1.5 * much, &self.round);
                    self.dc.DrawGeometry(&line, self.ink(SNOW, 1.0), 0.6 + 1.5 * much, &self.round);
                }
            } else if face.brows.x.abs() + face.brows.y.abs() > 0.03 {
                let (lift, slant) = (half.y * 1.2 + 2.0 + face.brows.x * 1.8, face.brows.y * 1.5);
                // The inner end goes up with worry, and down with anger.
                let (inner, outer) = (v(-side * 2.2, -lift - slant), v(side * 2.4, -lift + slant * 0.5));
                let line = self.through(&[inner, inner.to(outer, 0.5) + v(0.0, -0.7), outer], false)?;
                unsafe { self.dc.DrawGeometry(&line, self.ink(doll.dye.fur.at(0.0).to(LINE, 0.4), 0.85), 1.0, &self.round) };
            }
        }
        if let Some(way) = on(head, aside.x * 0.8, MOUTH + aside.y * 0.8, view) {
            unsafe { self.dc.SetTransform(&way) };
            // A little white beard below its mouth.
            if old > 0.6 {
                let grown = smooth(0.6, 1.0, old);
                let low = 6.0 + 4.0 * grown + face.mouth.open * 8.0;
                let top = low - 2.0 - 2.5 * grown;
                self.snow(&[v(-3.6, top), v(0.0, top + 0.9), v(3.6, top), v(2.2, low - 0.8), v(0.0, low + 0.8), v(-2.2, low - 0.8)])?;
            }
            self.mouth(&face.mouth)?;
        }
        if doll.look.nose.on {
            if let Some(way) = on(head, aside.x * 1.2, NOSE + aside.y, view) {
                unsafe { self.dc.SetTransform(&way) };
                let c = doll.dye.nose;
                self.glow(v(0.0, 0.5), v(3.3, 2.3), &[(0.0, doll.dye.skin.at(0.0), 0.40), (0.6, doll.dye.skin.at(0.0), 0.28), (1.0, doll.dye.skin.at(0.0), 0.0)])?;
                self.glow_from(v(0.0, 0.0), v(2.55, 1.62), v(0.22, -0.42), &[(0.0, c.at(0.92), 1.0), (0.35, c.at(0.58), 1.0), (0.82, c.at(0.36), 1.0), (1.0, c.at(0.20), 1.0)])?;
            }
        }
        // A white moustache that hangs on both sides of its nose.
        if old > 0.4 {
            if let Some(way) = on(head, aside.x, NOSE + aside.y, view) {
                unsafe { self.dc.SetTransform(&way) };
                let long = 0.55 + 0.25 * smooth(0.4, 0.9, old);
                for side in [-1.0f32, 1.0] {
                    let p = |x: f32, y: f32| v(side * x * long, 1.3 + y * long * 0.75);
                    self.snow(&[p(0.3, 0.0), p(3.6, 0.2), p(7.4, 2.4), p(9.6, 5.4), p(5.8, 3.9), p(2.4, 3.0), p(0.3, 1.9)])?;
                }
            }
        }
        // It needs glasses to read, if it wears none anyway.
        if old > 0.75 && !doll.look.clothes.glasses.is_on() {
            self.reading(head, half, view)?;
        }
        Ok(())
    }

    /// A white tuft of hair with a thin line around it.
    fn snow(&mut self, line: &[V2]) -> Result<()> {
        let shape = self.through(line, true)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(LINE, 0.30), 0.7, &self.round);
            self.dc.FillGeometry(&shape, self.ink(SNOW, 1.0), None);
        }
        Ok(())
    }

    /// Lines below an eye and at its outer corner, around the middle of the eye.
    fn wrinkles(&mut self, doll: &Doll, half: V2, side: f32, old: f32) -> Result<()> {
        let (much, color) = (smooth(0.15, 0.8, old), doll.dye.skin.at(0.0).to(LINE, 0.55));
        let (x, y) = (half.x, half.y);
        let under = [v(-x * 0.8, y + 1.0), v(0.0, y + 2.0), v(x * 0.9, y + 0.8)];
        let upper = [v(side * (x + 1.0), -0.6), v(side * (x + 2.4), -1.4), v(side * (x + 3.6), -2.6)];
        let lower = [v(side * (x + 1.0), 1.0), v(side * (x + 2.4), 1.7), v(side * (x + 3.6), 2.9)];
        for line in [under, upper, lower] {
            let line = self.through(&line, false)?;
            unsafe { self.dc.DrawGeometry(&line, self.ink(color, 0.85 * much), 0.6, &self.round) };
        }
        Ok(())
    }

    /// Small half glasses, low on its nose.
    fn reading(&mut self, head: &Ball, half: V2, view: &Matrix3x2) -> Result<()> {
        const FRAME: Rgb = hex(0x8A6A2F);
        let wide = half.x * 1.25;
        for side in [-1.0f32, 1.0] {
            let Some(way) = on(head, side * EYES.x, EYES.y + 0.065, view) else { continue };
            unsafe { self.dc.SetTransform(&way) };
            let glass = self.through(&[v(-wide, 0.0), v(0.0, 0.3), v(wide, 0.0), v(wide * 0.75, 2.8), v(0.0, 3.7), v(-wide * 0.75, 2.8)], true)?;
            unsafe {
                self.dc.FillGeometry(&glass, self.ink(WHITE, 0.22), None);
                self.dc.DrawGeometry(&glass, self.ink(FRAME, 1.0), 0.8, &self.round);
            }
            // The bridge, towards the other one.
            let bridge = self.through(&[v(-side * wide, 0.2), v(-side * (wide + 1.4), -0.6), v(-side * (wide + 2.8), -0.5)], false)?;
            unsafe { self.dc.DrawGeometry(&bridge, self.ink(FRAME, 1.0), 0.8, &self.round) };
        }
        Ok(())
    }

    fn skin(&mut self, doll: &Doll, edge: &[(V2, bool)], light: V3) -> Result<()> {
        let line: Vec<V2> = edge.iter().map(|e| e.0).collect();
        let (low, high) = bounds(&line);
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5 + v(0.5, 0.5));
        let ramp = doll.dye.skin;
        let shape = self.through(&line, true)?;
        let deep = doll.dye.fur.at(0.0);
        // It is round itself, and the fur around it lies in its shadow; there is
        // none where the head ends.
        let first = (0..edge.len()).find(|i| edge[*i].1 && !edge[(i + edge.len() - 1) % edge.len()].1);
        let crease = match first {
            Some(first) => self.through(&(0..edge.len()).map(|i| edge[(first + i) % edge.len()]).take_while(|e| e.1).map(|e| e.0).collect::<Vec<_>>(), false)?,
            None => shape.clone(),
        };
        for (wide, dark) in [(4.6, 0.10), (2.8, 0.16), (1.3, 0.30)] {
            unsafe { self.dc.DrawGeometry(&crease, self.ink(deep, dark), wide, &self.round) };
        }
        let to = light.flat();
        let brush = self.brush_at(middle + half.times(to) * 0.30, half * 1.36, v(0.0, 0.0), &[(0.0, ramp.at(0.74), 1.0), (0.38, ramp.at(0.63), 1.0), (0.70, ramp.at(0.47), 1.0), (0.90, ramp.at(0.33), 1.0), (1.0, ramp.at(0.24), 1.0)])?;
        unsafe { self.dc.FillGeometry(&shape, &brush, None) };
        // Its edge goes back into the fur.
        let brush = self.brush_at(middle, half * 1.02, v(0.0, 0.0), &[(0.0, ramp.at(0.04), 0.0), (0.84, ramp.at(0.04), 0.0), (0.95, ramp.at(0.04), 0.20), (1.0, ramp.at(0.04), 0.42)])?;
        unsafe { self.dc.FillGeometry(&shape, &brush, None) };
        Ok(())
    }

    fn cheeks(&mut self, doll: &Doll, head: &Ball, pose: &Pose, view: &Matrix3x2) -> Result<()> {
        let blush = stepped((doll.dye.blush_by * pose.face.blush).min(1.0));
        if blush <= 0.0 {
            return Ok(());
        }
        let c = doll.dye.blush;
        for side in [-1.0f32, 1.0] {
            let Some(way) = on(head, side * CHEEKS.x, CHEEKS.y, view) else { continue };
            unsafe { self.dc.SetTransform(&way) };
            self.glow(v(0.0, 0.0), v(6.2, 5.2), &[(0.0, c, 0.82 * blush), (0.36, c, 0.60 * blush), (0.70, c, 0.20 * blush), (1.0, c, 0.0)])?;
        }
        Ok(())
    }

    fn eye(&mut self, doll: &Doll, half: V2, open: f32, pose: &Pose) -> Result<()> {
        let face = &pose.face;
        let half = half * mix(1.0, open.max(1.0), 0.9);
        let open = open.clamp(0.0, 1.0);
        // A small eye is wider when it is closed, or it would be a dot.
        let bright = doll.look.eyes.shape == EyeShape::Bright;
        let half = v(half.x * mix(if bright { 1.0 } else { 1.28 }, 1.0, smooth(0.0, 0.6, open)), half.y);

        // Between its lids: 1 is as far as the eye goes, 0 where they meet.
        const STEPS: usize = 14;
        let lid = |x: f32, up: bool| {
            let round = (1.0 - x * x).max(0.0).sqrt();
            let meet = mix(0.42, -0.46, (face.arch + 1.0) * 0.5) * (1.0 - x * x) + face.arch * 0.22;
            let (edge, by) = if up { (-round, open) } else { (round, open * (1.0 - 0.55 * face.squint)) };
            mix(meet, edge, smooth(0.0, 1.0, by.clamp(0.0, 1.0)))
        };
        let row = |up: bool| (0..=STEPS).map(move |i| { let x = -(std::f32::consts::PI * i as f32 / STEPS as f32).cos(); v(x * half.x, lid(x, up) * half.y) }).collect::<Vec<_>>();
        let (upper, lower) = (row(true), row(false));
        if face.dizzy > 0.5 {
            return self.spiral(half, pose);
        }
        if open > 0.05 {
            // It lies in the skin, not on it.
            let c = doll.dye.skin.at(0.0);
            self.glow(v(0.0, 0.15), half * 1.24, &[(0.0, c, 0.5 * stepped(open)), (0.78, c, 0.38 * stepped(open)), (1.0, c, 0.0)])?;
            let edge: Vec<V2> = upper.iter().copied().chain(lower[1..STEPS].iter().rev().copied()).collect();
            let hole = self.through(&edge, true)?;
            self.within(&hole, (half * -1.2, half * 1.2), |me| me.inside(doll, half, face.gaze, face.pupil))?;
        }
        // The lashes: a bow over an open eye, and all there is of a closed one.
        if bright && open > 0.05 {
            let bow = |i: usize, out: f32| { let p = upper[i]; p + v(p.x * 0.05, -0.45) * (out * (1.0 - (p.x / half.x).powi(2)).max(0.0).sqrt()) };
            let edge: Vec<V2> = (0..=STEPS).map(|i| bow(i, 1.15)).chain((1..STEPS).rev().map(|i| bow(i, -1.3))).collect();
            let bow = self.through(&edge, true)?;
            unsafe { self.dc.FillGeometry(&bow, self.ink(DARK, 1.0), None) };
        }
        let shut = 1.0 - smooth(0.15, 0.95, open);
        if shut > 0.03 {
            let line = self.through(&upper, false)?;
            unsafe { self.dc.DrawGeometry(&line, self.ink(LINE.to(DARK, 0.5), 1.0), 1.05 * shut, &self.round) };
        }
        Ok(())
    }

    /// The eye of one who doesn't know where up is.
    fn spiral(&mut self, half: V2, pose: &Pose) -> Result<()> {
        // It goes round with the head, which does that by itself.
        let turn = pose.nod.x * 1.4;
        let line: Vec<V2> = (0..=26).map(|i| { let k = i as f32 / 26.0; let (s, c) = (k * 14.0 + turn).sin_cos(); v(c, s) * (half.x * 1.12 * k) }).collect();
        let line = self.through(&line, false)?;
        unsafe { self.dc.DrawGeometry(&line, self.ink(DARK, 1.0), 0.72, &self.round) };
        Ok(())
    }

    /// Draws only what is inside of a shape, which is between `low` and `high`.
    pub(super) fn within(&mut self, shape: &ID2D1PathGeometry1, (low, high): (V2, V2), draw: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        unsafe {
            let layer = D2D1_LAYER_PARAMETERS1 {
                contentBounds: D2D_RECT_F { left: low.x, top: low.y, right: high.x, bottom: high.y },
                geometricMask: std::mem::ManuallyDrop::new(Some(shape.cast::<ID2D1Geometry>()?)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };
            self.dc.PushLayer(&layer, None::<&ID2D1Layer>);
            let _ = std::mem::ManuallyDrop::into_inner(layer.geometricMask);
        }
        let drawn = draw(self);
        unsafe { self.dc.PopLayer() };
        drawn
    }

    fn dot(&self, at: V2, r: f32, color: Rgb, alpha: f32) {
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(at), radiusX: r, radiusY: r }, self.ink(color, alpha)) };
    }

    fn inside(&mut self, doll: &Doll, half: V2, gaze: V2, pupil: f32) -> Result<()> {
        let color = Rgb::read(&doll.look.eyes.color).unwrap_or(hex(0x6B4030));
        let bright = color.to(hex(0xFFC98A), 0.45);
        let spot = gaze.times(half) * 0.14;
        if doll.look.eyes.shape == EyeShape::Bright {
            self.glow(v(0.0, 0.0), half * 1.25, &[(0.0, hex(0xFFFDF8), 1.0), (0.62, hex(0xFFF8EE), 1.0), (0.84, hex(0xE9D3C0), 1.0), (1.0, hex(0xD9BCA6), 1.0)])?;
            let ring = half.x * 0.92;
            let at = gaze.times(v(half.x * 0.28, half.y * 0.20)) + v(0.0, -half.y * 0.02);
            self.glow_from(at, v(ring, ring), v(0.0, 0.45), &[(0.0, bright.to(WHITE, 0.10), 1.0), (0.34, color.to(bright, 0.55), 1.0), (0.66, color, 1.0), (0.92, color.times(0.38), 1.0), (1.0, color.times(0.30), 1.0)])?;
            self.glow(at + v(0.0, -ring * 0.05), v(1.0, 1.0) * (ring * 0.66 * pupil), &[(0.0, DARK.times(0.6), 1.0), (0.80, DARK.times(0.6), 1.0), (1.0, DARK.times(0.6), 0.0)])?;
            self.dot(at + v(ring * 0.34, -ring * 0.38), ring * 0.30, WHITE, 0.97);
            self.dot(at + v(-ring * 0.37, ring * 0.30), ring * 0.14, WHITE, 0.80);
            return Ok(());
        }
        // All of it is colored, lightest below, with a dark edge and a large
        // dark middle.
        self.glow_from(spot, half * 1.06, v(0.0, 0.62), &[(0.0, color.to(bright, 0.55), 1.0), (0.30, color, 1.0), (0.66, color.times(0.62), 1.0), (0.90, color.times(0.30), 1.0), (1.0, color.times(0.20), 1.0)])?;
        self.glow(spot * 1.5 + v(0.0, -half.y * 0.10), v(0.74, 0.72).times(half) * pupil, &[(0.0, DARK.times(0.5), 1.0), (0.80, DARK.times(0.5), 1.0), (1.0, DARK.times(0.5), 0.0)])?;
        self.dot(spot * 1.6 + v(half.x * 0.36, -half.y * 0.42), half.x * 0.24, WHITE, 0.98);
        self.dot(spot * 1.0 + v(-half.x * 0.34, half.y * 0.44), half.x * 0.10, WHITE, 0.45);
        Ok(())
    }

    /// Its middle is a little above the lowest place of a smile.
    fn mouth(&mut self, m: &Mouth) -> Result<()> {
        let (w, sag) = (6.5 * m.wide, m.smile * 2.5);
        if m.open > 0.04 && m.smile < 0.3 {
            // A small round one, for wonder.
            let round = D2D1_ELLIPSE { point: point(v(0.0, m.open * 0.9)), radiusX: w * 0.34, radiusY: 0.5 + m.open * 3.0 };
            unsafe {
                self.dc.FillEllipse(&round, self.ink(RED, 1.0));
                self.dc.DrawEllipse(&round, self.ink(LINE, 1.0), 0.55, None);
            }
            return Ok(());
        }
        if m.open > 0.04 {
            let (w, top, low) = (w * mix(0.95, 0.80, m.open), -sag * 0.62, 1.0 + m.open * 9.0);
            let hole = self.path(|sink| unsafe {
                let p = |x: f32, y: f32| point(v(x, y));
                sink.BeginFigure(p(-w, top), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(-w * 0.45, top + 1.7), point2: p(w * 0.45, top + 1.7), point3: p(w, top) });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: p(w * 0.98, low), point2: p(-w * 0.98, low), point3: p(-w, top) });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            })?;
            unsafe {
                self.dc.FillGeometry(&hole, self.ink(RED, 1.0), None);
                let tongue = D2D1_ELLIPSE { point: point(v(0.0, mix(top, low, 0.60))), radiusX: w * 0.50, radiusY: m.open * 1.9 };
                self.dc.FillEllipse(&tongue, self.ink(TONGUE, 1.0));
                self.dc.DrawGeometry(&hole, self.ink(LINE, 1.0), 0.65, &self.round);
            }
            return Ok(());
        }
        let bow = |x: f32| v(w * x, sag * (0.42 - x * x));
        let line = self.through(&[-1.0, -0.72, -0.38, 0.0, 0.38, 0.72, 1.0].map(bow), false)?;
        unsafe { self.dc.DrawGeometry(&line, self.ink(LINE, 1.0), 0.80, &self.round) };
        Ok(())
    }
}
