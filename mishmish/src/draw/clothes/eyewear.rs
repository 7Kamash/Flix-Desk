//! Glasses, goggles and masks.
use super::bands::hull;
use super::{Dress, Painter, WHITE};
use crate::body::shape::Ball;
use crate::body::wear::Round;
use crate::clothes::GlassesKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::face::{on, EYES};
use crate::draw::painter::point;
use crate::geom::{bounds, mix, smooth, v, v3, V2, V3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

/// The line around a glass has so many points.
const STEPS: usize = 40;
/// How far down its eyes are for what goes before both of them, in radians.
const LEVEL: f32 = EYES.y + 0.015;

/// The line around a glass, 1 from its middle: x goes to the outside.
fn glass(kind: GlassesKind, i: usize) -> V2 {
    let a = i as f32 / STEPS as f32 * TAU;
    let (s, c) = a.sin_cos();
    let full = |e: f32| (c.abs().powf(e) + s.abs().powf(e)).powf(-1.0 / e);
    match kind {
        GlassesKind::Square => v(c, s) * full(4.0),
        // Wider above, and a little higher outside.
        GlassesKind::Sun => { let p = v(c, s) * full(3.0); v(p.x * (1.0 - 0.10 * p.y), p.y - 0.07 * p.x) }
        // As a drop that hangs outwards.
        GlassesKind::Aviator => { let p = v(c, s) * full(2.5); v(p.x * (1.0 - 0.16 * p.y) + 0.10 * p.y, p.y * mix(0.86, 1.10, smooth(-0.4, 0.8, p.y))) }
        GlassesKind::Heart => { let a = a + PI; v(a.sin().powi(3) * 1.02, -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 15.2 - 0.10) }
        // The lower half of one.
        GlassesKind::Half => { let p = v(c, s) * full(2.5); v(p.x, if p.y < 0.0 { p.y * 0.26 } else { p.y }) }
        // Its outer corner is drawn up to a tip.
        GlassesKind::Cat => { let p = v(c, s) * full(2.7); v(p.x * (1.0 - 0.10 * p.y), p.y) + v(0.30, -0.46) * (smooth(0.10, 1.0, p.x) * smooth(0.25, -0.95, p.y)) }
        // Straight from corner to corner, one of them being above.
        GlassesKind::Star => {
            let corner = |k: usize| { let (s, c) = (k as f32 / 10.0 * TAU - FRAC_PI_2).sin_cos(); v(c, s) * if k % 2 == 0 { 1.16 } else { 0.62 } };
            corner(i / 4).to(corner(i / 4 + 1), (i % 4) as f32 / 4.0)
        }
        // Eight petals.
        GlassesKind::Flower => v(c, s) * (0.80 + 0.28 * (a * 4.0).cos().abs().powf(0.55)),
        _ => v(c, s),
    }
}

/// More points between these, so that the line through them is soft and still
/// one that can be bent.
fn soft(points: &[(f32, f32)]) -> Vec<V2> {
    let at = |i: usize| { let p = points[i % points.len()]; v(p.0, p.1) };
    (0..points.len()).flat_map(|i| (0..5).map(move |k| (i, k as f32 / 5.0))).map(|(i, t)| {
        let (a, b, c, d) = (at(i + points.len() - 1), at(i), at(i + 1), at(i + 2));
        (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
    }).collect()
}

/// The same for one that has corners.
fn straight(points: &[(f32, f32)]) -> Vec<V2> {
    let at = |i: usize| { let p = points[i % points.len()]; v(p.0, p.1) };
    (0..points.len()).flat_map(|i| (0..6).map(move |k| (i, k as f32 / 6.0))).map(|(i, t)| at(i).to(at(i + 1), t)).collect()
}

/// A line whose right half this is, from its middle above to its middle below.
fn both(half: &[(f32, f32)]) -> Vec<(f32, f32)> {
    half.iter().copied().chain(half[1..half.len() - 1].iter().rev().map(|(x, y)| (-x, *y))).collect()
}

/// What goes around the head before its eyes, `off` from the skin. A place on
/// it goes by how far to the right it is, in radians, and how far below the
/// eyes, in units.
struct Bent<'a> {
    head: &'a Ball,
    off: f32,
}

impl Bent<'_> {
    /// Where that is seen, if it isn't behind the edge of the head.
    fn at(&self, p: V2) -> Option<V2> {
        let n = self.head.turn.of(V3::on_ball(p.x, LEVEL + p.y / self.head.half.y) * (1.0 + self.off));
        (n.z > 0.0).then(|| self.head.at(n.flat()))
    }

    /// The part of a line that is seen, or none if there isn't any.
    fn line(&self, points: &[V2]) -> Option<Vec<V2>> {
        let seen: Vec<V2> = points.iter().filter_map(|p| self.at(*p)).collect();
        (seen.len() > 3).then_some(seen)
    }
}

/// The head as something round about its height, for what goes around it.
fn around(head: &Ball, up: V3) -> Round {
    let up = up.unit();
    let side = (v3(1.0, 0.0, 0.0) - up * up.x).unit();
    let front = v3(up.y * side.z - up.z * side.y, up.z * side.x - up.x * side.z, up.x * side.y - up.y * side.x);
    Round { ball: *head, up: head.turn.of(up), side: head.turn.of(side), front: head.turn.of(front), wide: 0.0 }
}

/// What is seen of a strap around the head, but for the part before its face:
/// `from` is where it begins, in radians from its front.
fn strap(r: &Round, low: (f32, f32), high: (f32, f32), from: f32) -> Vec<Vec<V2>> {
    let ways: Vec<f32> = (0..=48).map(|i| r.nearest() + (i as f32 / 24.0 - 1.0) * FRAC_PI_2).collect();
    ways.split(|way| way.cos() > from.cos()).filter(|part| part.len() > 1).map(|part| part.iter().map(|way| r.at(low, *way).0).chain(part.iter().rev().map(|way| r.at(high, *way).0)).collect()).collect()
}

/// Large eyes need large ones.
fn large(d: &Dress) -> f32 {
    (d.doll.look.eyes.size.clamp(60, 160) as f32 / 100.0).max(1.0).powf(0.6)
}

impl Painter {
    pub(super) fn glasses(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        match d.doll.look.clothes.glasses.kind {
            GlassesKind::Monocle => self.monocle(d, head),
            GlassesKind::Pixel => self.pixels(d, head),
            GlassesKind::ThreeD => self.cardboard(d, head),
            GlassesKind::Ski => self.goggles(d, head),
            GlassesKind::Swim => self.swimming(d, head),
            GlassesKind::Visor => self.glass_visor(d, head),
            GlassesKind::Mask => self.mask(d, head),
            GlassesKind::EyePatch => self.eye_patch(d, head),
            kind => self.pair(d, head, kind),
        }
    }

    /// A piece with holes: the first line is around it, the others around
    /// those.
    fn cut_out(&self, lines: &[&[V2]]) -> Result<ID2D1PathGeometry1> {
        self.path(|sink| for line in lines {
            unsafe {
                sink.BeginFigure(point(line[0]), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLines(&line[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }
        })
    }

    /// A bar of the frame.
    fn glass_bar(&self, points: &[V2], ramp: &Ramp, wide: f32) -> Result<()> {
        let line = self.through(points, false)?;
        unsafe {
            self.dc.DrawGeometry(&line, self.ink(ramp.at(0.02), 1.0), 1.9 * wide, &self.round);
            self.dc.DrawGeometry(&line, self.ink(ramp.at(0.55), 1.0), 1.1 * wide, &self.round);
        }
        Ok(())
    }

    /// Two glasses, a bridge and two bars.
    fn pair(&mut self, d: &Dress, head: &Ball, kind: GlassesKind) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let by = large(d);
        let (half, thick): (V2, f32) = match kind {
            GlassesKind::Round => (v(8.2, 8.0), 1.0),
            GlassesKind::Square => (v(8.8, 7.0), 1.0),
            GlassesKind::Aviator => (v(9.4, 8.2), 0.62),
            GlassesKind::Heart => (v(9.4, 8.6), 1.0),
            GlassesKind::Half => (v(8.0, 4.9), 0.72),
            GlassesKind::Cat => (v(8.7, 7.0), 1.25),
            GlassesKind::Star => (v(9.8, 9.8), 1.15),
            GlassesKind::Flower => (v(10.4, 10.4), 1.0),
            _ => (v(9.4, 7.5), 1.0),
        };
        let half = half * by;
        // Those for reading are low on its nose.
        let (right, down) = (EYES.x + 0.015 + 0.04 * (by - 1.0), EYES.y + if kind == GlassesKind::Half { 0.17 } else { 0.02 });
        let line: Vec<V2> = (0..STEPS).map(|i| glass(kind, i).times(half)).collect();
        let shape = if matches!(kind, GlassesKind::Heart | GlassesKind::Star | GlassesKind::Flower) { self.corners(&line, true)? } else { self.through(&line, true)? };
        // A place on a glass, x being to the outside.
        let spot = |side: f32, x: f32, y: f32| head.front(side * right, down).map(|(at, across, along)| at + v(across.x * side * x + along.x * 0.35 * y, across.y * 0.35 * side * x + along.y * y));
        let bar = thick.clamp(0.75, 1.0);
        // The bars to its ears go below the fur.
        for side in [-1.0f32, 1.0] {
            if let (Some(a), Some((b, ..))) = (spot(side, half.x * 0.98, -half.y * 0.30), head.front(side * 0.93, 0.05)) {
                self.glass_bar(&[a, a.to(b, 0.5) + v(0.0, -0.3), b], &ramp, bar)?;
            }
        }
        let high = match kind { GlassesKind::Aviator => -0.52, GlassesKind::Half => -0.02, _ => -0.22 };
        if let (Some(a), Some((m, ..)), Some(b)) = (spot(-1.0, -half.x * 0.96, half.y * high), head.front(0.0, down + 0.40 * high - 0.05), spot(1.0, -half.x * 0.96, half.y * high)) {
            self.glass_bar(&[a, v((a.x + b.x) * 0.25 + m.x * 0.5, m.y), b], &ramp, bar)?;
        }
        // Of a flower only its middle is of glass.
        let petals = kind == GlassesKind::Flower;
        let lens: Vec<V2> = if petals { (0..STEPS).map(|i| { let (s, c) = (i as f32 / STEPS as f32 * TAU).sin_cos(); v(c, s).times(half) * 0.60 }).collect() } else { line.clone() };
        let pane = if petals { self.corners(&lens, true)? } else { shape.clone() };
        for side in [-1.0f32, 1.0] {
            let Some(way) = on(head, side * right, down, d.view) else { continue };
            unsafe { self.dc.SetTransform(&(Matrix3x2 { M11: side, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 } * way)) };
            let clear = d.doll.dye.worn.clear;
            if clear {
                unsafe { self.dc.FillGeometry(&pane, self.ink(hex(0xEAF6FF), 0.13), None) };
            } else {
                // Darker above, as they are.
                let solid = if matches!(kind, GlassesKind::Sun | GlassesKind::Aviator) { 0.95 } else if petals { 0.42 } else { 0.55 };
                let paint = self.along(v(0.0, -half.y), v(0.0, half.y), &Matrix3x2::identity(), &[(0.0, tone.at(0.18).times(0.85), solid), (0.55, tone.at(0.45), solid * 0.96), (1.0, tone.at(0.85), solid * 0.86)])?;
                unsafe { self.dc.FillGeometry(&pane, &paint, None) };
            }
            // The light is on the same side of both.
            let slant = v(-0.34 * side, 0.92).times(half);
            let streaks: Vec<Vec<V2>> = [(-0.50f32, 0.26f32), (-0.12, 0.10)].iter().map(|(x, wide)| {
                let from = |x: f32| v(x * side, -0.60).times(half);
                vec![from(*x), from(x + wide), from(x + wide) + slant, from(*x) + slant]
            }).collect();
            self.within(&pane, bounds(&lens), |me| {
                for streak in &streaks {
                    unsafe { me.dc.FillGeometry(&me.corners(streak, true)?, me.ink(WHITE, if clear { 0.30 } else { 0.24 }), None) };
                }
                Ok(())
            })?;
            if petals {
                let ring = self.cut_out(&[&line, &lens])?;
                unsafe { self.dc.DrawGeometry(&ring, self.ink(ramp.at(0.02), 1.0), 1.3, &self.round) };
                self.lay(&ring, bounds(&line), &ramp, d)?;
                let folds: Vec<Vec<V2>> = (0..8).map(|i| { let (s, c) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos(); vec![v(c, s).times(half) * 0.66, v(c, s).times(half) * 0.80] }).collect();
                self.threads(&folds, ramp.at(0.0), 0.45, 0.7)?;
            } else {
                unsafe {
                    self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.02), 1.0), 2.2 * thick, &self.round);
                    self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.52), 1.0), 1.3 * thick, &self.round);
                }
                if kind == GlassesKind::Cat {
                    // Small stones at its tip.
                    for (x, y) in [(1.10f32, -1.24f32), (0.84, -1.10), (1.06, -0.90)] {
                        self.oval(v(x, y).times(half), v(0.62, 0.62), WHITE);
                    }
                }
            }
            unsafe { self.dc.SetTransform(d.view) };
        }
        Ok(())
    }

    /// One glass before one eye, and a chain that keeps it.
    fn monocle(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let (r, right, down) = (8.8 * large(d), EYES.x + 0.015, EYES.y + 0.02);
        let (Some((at, across, along)), Some(way)) = (head.front(right, down), on(head, right, down, d.view)) else { return Ok(()) };
        let place = |x: f32, y: f32| at + v(across.x * x + along.x * 0.35 * y, across.y * 0.35 * x + along.y * y);
        // It hangs down beside the cheek to the breast, and is fixed there.
        let hook = place(r * 0.86, r * 0.62);
        let end = v(25.0 * (d.pose.turn + 0.50).sin(), head.middle.y + 38.0);
        let bow = |t: f32| { let low = v(hook.x.max(end.x) + 5.0 * across.x, end.y + 1.0); hook * ((1.0 - t) * (1.0 - t)) + low * (2.0 * t * (1.0 - t)) + end * (t * t) };
        // Its links are all as far from each other.
        let mut links = vec![hook];
        for p in (1..=160).map(|i| bow(i as f32 / 160.0)) {
            if (p - links[links.len() - 1]).len() >= 1.6 {
                links.push(p);
            }
        }
        for (more, color) in [(0.42, ramp.at(0.0).times(0.75)), (0.0, ramp.at(0.66))] {
            for p in &links {
                self.oval(*p, v(0.66 + more, 0.66 + more), color);
            }
            self.oval(end, v(1.5 + more, 1.5 + more), color);
        }
        unsafe { self.dc.SetTransform(&way) };
        let clear = d.doll.dye.worn.clear;
        let (color, solid) = if clear { (hex(0xEAF6FF), 0.20) } else { (tone.at(0.5), 0.5) };
        self.oval_of(v(0.0, 0.0), v(r, r), color, solid);
        for (x, wide) in [(-0.44f32, 0.26f32), (-0.04, 0.11)] {
            let from = |x: f32| v(x, -0.62) * r;
            let slant = v(-0.34, 1.10) * r;
            let streak = self.corners(&[from(x), from(x + wide), from(x + wide) + slant, from(x) + slant], true)?;
            unsafe { self.dc.FillGeometry(&streak, self.ink(WHITE, 0.32), None) };
        }
        let rim: Vec<V2> = (0..STEPS).map(|i| { let (s, c) = (i as f32 / STEPS as f32 * TAU).sin_cos(); v(c, s) * r }).collect();
        let rim = self.corners(&rim, true)?;
        for (tone, wide) in [(0.0, 3.2), (0.42, 2.3), (0.85, 0.9)] {
            unsafe { self.dc.DrawGeometry(&rim, self.ink(ramp.at(tone), 1.0), wide, &self.round) };
        }
        self.oval(v(0.86, 0.62) * r, v(1.7, 1.7), ramp.at(0.0));
        self.oval(v(0.86, 0.62) * r, v(1.0, 1.0), ramp.at(0.7));
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    fn oval_of(&self, at: V2, half: V2, color: Rgb, alpha: f32) {
        unsafe { self.dc.FillEllipse(&windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE { point: point(at), radiusX: half.x, radiusY: half.y }, self.ink(color, alpha)) };
    }

    /// As in an old game: all of it in small squares.
    fn pixels(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let size = 1.95 * large(d);
        let b = Bent { head, off: 0.05 };
        let place = |points: Vec<V2>| points.into_iter().map(|p| v(p.x * size / 27.4, (p.y - 2.6) * size)).collect::<Vec<_>>();
        let frame = straight(&both(&[(0.0, 0.0), (12.0, 0.0), (12.0, 1.0), (10.0, 1.0), (10.0, 3.0), (9.0, 3.0), (9.0, 4.0), (8.0, 4.0), (8.0, 5.0), (4.0, 5.0), (4.0, 4.0), (3.0, 4.0), (3.0, 3.0), (2.0, 3.0), (2.0, 1.0), (0.0, 1.0)]));
        let Some(line) = b.line(&place(frame)) else { return Ok(()) };
        let shape = self.corners(&line, true)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(WHITE, 0.55), 1.3, None);
            self.dc.FillGeometry(&shape, self.ink(ramp.at(0.5), 1.0), None);
        }
        for side in [-1.0f32, 1.0] {
            let square = |x: f32, y: f32| straight(&[(x, y), (x + 1.02, y), (x + 1.02, y + 1.02), (x, y + 1.02)]);
            let glass: Vec<(f32, f32)> = [(3.0, 1.0), (9.0, 1.0), (9.0, 3.0), (8.0, 3.0), (8.0, 4.0), (4.0, 4.0), (4.0, 3.0), (3.0, 3.0)].iter().map(|(x, y): &(f32, f32)| (x * side, *y)).collect();
            if let Some(line) = b.line(&place(straight(&glass))) {
                unsafe { self.dc.FillGeometry(&self.corners(&line, true)?, self.ink(tone.at(0.5), 1.0), None) };
            }
            // The light on it goes from square to square.
            let left = if side < 0.0 { -9.0 } else { 3.0 };
            for (x, y) in [(2.0, 1.0), (1.0, 2.0), (3.0, 1.0), (2.0, 2.0), (1.0, 3.0), (5.0, 1.0), (4.0, 2.0)] {
                if let Some(line) = b.line(&place(square(left + x, y))) {
                    unsafe { self.dc.FillGeometry(&self.corners(&line, true)?, self.ink(WHITE, 0.92), None) };
                }
            }
        }
        Ok(())
    }

    /// Of cardboard, with a glass of each color.
    fn cardboard(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let by = large(d);
        let b = Bent { head, off: 0.05 };
        let sized = |points: Vec<V2>| points.into_iter().map(|p| v(p.x * mix(1.0, by, 0.6), p.y * by)).collect::<Vec<_>>();
        // Its arms are flat, too.
        for side in [-1.0f32, 1.0] {
            if let Some(line) = b.line(&sized(straight(&[(0.78 * side, -6.0), (1.16 * side, -4.6), (1.16 * side, -1.4), (0.78 * side, -1.6)]))) {
                self.cloth(&line, &Ramp(ramp.0.map(|c| c.times(0.88))), d)?;
            }
        }
        let frame = sized(straight(&both(&[(0.0, -6.6), (0.80, -7.4), (0.84, -6.4), (0.80, 5.4), (0.72, 6.4), (0.24, 6.4), (0.16, 4.6), (0.10, 0.4), (0.0, -0.8)])));
        let Some(line) = b.line(&frame) else { return Ok(()) };
        let pane = |side: f32| b.line(&sized(straight(&[(0.13 * side, -4.4), (0.70 * side, -4.8), (0.68 * side, 3.8), (0.26 * side, 3.8), (0.17 * side, 0.6)])));
        let panes = [pane(-1.0), pane(1.0)];
        let mut lines: Vec<&[V2]> = vec![&line];
        lines.extend(panes.iter().flatten().map(|p| p.as_slice()));
        let shape = self.cut_out(&lines)?;
        for (pane, color) in panes.iter().zip([tone, Ramp::of(hex(0x2F8FE6))]) {
            if let Some(line) = pane {
                let (low, high) = bounds(line);
                let glass = self.corners(line, true)?;
                let paint = self.along(v(0.0, low.y), v(0.0, high.y), &Matrix3x2::identity(), &[(0.0, color.at(0.42), 0.72), (1.0, color.at(0.62), 0.58)])?;
                unsafe { self.dc.FillGeometry(&glass, &paint, None) };
                let (wide, x) = (high.x - low.x, low.x);
                let streak = [v(x + wide * 0.30, low.y), v(x + wide * 0.52, low.y), v(x + wide * 0.30, high.y), v(x + wide * 0.08, high.y)];
                self.within(&glass, (low, high), |me| {
                    unsafe { me.dc.FillGeometry(&me.corners(&streak, true)?, me.ink(WHITE, 0.26), None) };
                    Ok(())
                })?;
            }
        }
        unsafe { self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.8), 1.0), 1.3, &self.round) };
        self.lay(&shape, bounds(&line), &ramp, d)
    }

    /// Against snow: one large glass that shines, and a wide strap.
    fn goggles(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let by = large(d);
        let r = around(head, v3(0.0, -1.0, 0.0));
        let at = |k: f32| (k / head.half.y - LEVEL.sin(), 1.12);
        for line in strap(&r, at(-3.4), at(4.2), 0.72) {
            let shape = self.cloth(&line, &ramp, d)?;
            self.within(&shape, bounds(&line), |me| {
                for line in strap(&r, at(-1.2), at(2.0), 0.72) {
                    me.lay(&me.corners(&line, true)?, bounds(&line), &tone, d)?;
                }
                Ok(())
            })?;
        }
        let b = Bent { head, off: 0.07 };
        let edge: Vec<V2> = soft(&both(&[(0.0, -7.6), (0.34, -8.6), (0.66, -8.4), (0.88, -5.6), (0.93, -0.4), (0.84, 5.2), (0.58, 7.8), (0.32, 7.2), (0.15, 3.0), (0.0, -0.6)])).into_iter().map(|p| v(p.x, p.y * by)).collect();
        let Some(line) = b.line(&edge) else { return Ok(()) };
        let shape = self.corners(&line, true)?;
        let (low, high) = bounds(&line);
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.75), 1.0), 5.2, &self.round);
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.48), 1.0), 4.0, &self.round);
        }
        let paint = self.along(v(low.x, low.y), v(high.x, high.y), &Matrix3x2::identity(), &[(0.0, tone.at(0.16).times(0.8), 1.0), (0.42, tone.at(0.50), 1.0), (0.78, tone.at(0.88), 1.0), (1.0, tone.at(1.0), 1.0)])?;
        unsafe { self.dc.FillGeometry(&shape, &paint, None) };
        self.within(&shape, (low, high), |me| {
            for (x, wide, alpha) in [(-0.62f32, 0.26f32, 0.42f32), (-0.28, 0.09, 0.34), (0.42, 0.18, 0.30)] {
                if let Some(line) = b.line(&straight(&[(x, -9.0 * by), (x + wide, -9.0 * by), (x + wide - 0.20, 8.0 * by), (x - 0.20, 8.0 * by)])) {
                    unsafe { me.dc.FillGeometry(&me.corners(&line, true)?, me.ink(WHITE, alpha), None) };
                }
            }
            // Its frame throws a shadow on it.
            unsafe { me.dc.DrawGeometry(&shape, me.ink(hex(0x1A1418), 0.34), 2.0, &me.round) };
            Ok(())
        })
    }

    /// For the water: two small ones in rubber.
    fn swimming(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, tone] = d.doll.dye.worn.glasses;
        let by = large(d);
        let r = around(head, v3(0.0, -1.0, 0.0));
        let at = |k: f32| (k / head.half.y - LEVEL.sin(), 1.11);
        for line in strap(&r, at(-1.7), at(1.7), 0.72) {
            self.cloth(&line, &ramp, d)?;
        }
        let half = v(7.6, 6.2) * by;
        let right = EYES.x + 0.02 + 0.04 * (by - 1.0);
        if let (Some((a, ..)), Some((b, ..))) = (head.front(-0.16, LEVEL - 0.02), head.front(0.16, LEVEL - 0.02)) {
            self.glass_bar(&[a, a.to(b, 0.5) + v(0.0, -0.6), b], &ramp, 1.5)?;
        }
        let edge = |more: f32| (0..STEPS).map(|i| { let (s, c) = (i as f32 / STEPS as f32 * TAU).sin_cos(); let p = v(c, s) * (c.abs().powf(2.5) + s.abs().powf(2.5)).powf(-0.4); v(p.x, p.y * (1.0 + 0.10 * p.x) - 0.05 * p.x).times(half + v(more, more)) }).collect::<Vec<_>>();
        let (inner, outer) = (edge(0.0), edge(2.7));
        for side in [-1.0f32, 1.0] {
            let Some(way) = on(head, side * right, LEVEL, d.view) else { continue };
            unsafe { self.dc.SetTransform(&(Matrix3x2 { M11: side, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 } * way)) };
            let pane = self.corners(&inner, true)?;
            let paint = self.along(v(0.0, -half.y), v(0.0, half.y), &Matrix3x2::identity(), &[(0.0, tone.at(0.20), 0.62), (0.6, tone.at(0.55), 0.44), (1.0, tone.at(0.9), 0.52)])?;
            unsafe { self.dc.FillGeometry(&pane, &paint, None) };
            let from = |x: f32| v(x * side, -1.0).times(half);
            let slant = v(-0.40 * side, 2.0).times(half);
            self.within(&pane, bounds(&inner), |me| {
                for (x, wide) in [(-0.40f32, 0.30f32), (0.06, 0.12)] {
                    unsafe { me.dc.FillGeometry(&me.corners(&[from(x), from(x + wide), from(x + wide) + slant, from(x) + slant], true)?, me.ink(WHITE, 0.36), None) };
                }
                Ok(())
            })?;
            let ring = self.cut_out(&[&outer, &inner])?;
            unsafe { self.dc.DrawGeometry(&ring, self.ink(ramp.at(0.0).times(0.85), 1.0), 1.0, &self.round) };
            self.lay(&ring, bounds(&outer), &ramp, d)?;
            self.threads(&[edge(1.6)[(STEPS * 6 / 10)..(STEPS * 9 / 10)].to_vec()], WHITE, 0.45, 0.7)?;
            unsafe { self.dc.SetTransform(d.view) };
        }
        Ok(())
    }

    /// One dark band from ear to ear, with a line of light on it.
    fn glass_visor(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, light] = d.doll.dye.worn.glasses;
        let by = large(d);
        let b = Bent { head, off: 0.09 };
        let edge: Vec<V2> = straight(&both(&[(0.0, -5.4), (0.50, -6.6), (0.92, -5.4), (1.28, -4.2), (1.30, 0.8), (1.02, 1.8), (0.76, 5.6), (0.30, 6.0), (0.12, 2.6), (0.0, 1.0)])).into_iter().map(|p| v(p.x, p.y * by)).collect();
        let Some(line) = b.line(&edge) else { return Ok(()) };
        let shape = self.corners(&line, true)?;
        let (low, high) = bounds(&line);
        let glow = light.at(0.5);
        self.threads(&[line.iter().copied().chain([line[0]]).collect()], glow, 0.22, 5.0)?;
        let paint = self.along(v(0.0, low.y), v(0.0, high.y), &Matrix3x2::identity(), &[(0.0, ramp.at(0.86), 1.0), (0.22, ramp.at(0.50), 1.0), (0.60, ramp.at(0.18), 1.0), (1.0, ramp.at(0.42), 1.0)])?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.6), 1.0), 1.6, &self.round);
            self.dc.FillGeometry(&shape, &paint, None);
        }
        // Long before its eyes, short beside them.
        let part = |from: f32, to: f32, down: f32| (0..=14).filter_map(|i| b.at(v(mix(from, to, i as f32 / 14.0), down * by))).collect::<Vec<_>>();
        let lines: Vec<Vec<V2>> = [part(-0.72, 0.72, -1.4), part(0.82, 0.94, -1.4), part(1.02, 1.10, -1.4), part(-0.94, -0.82, -1.4), part(-1.10, -1.02, -1.4)].into_iter().filter(|l| l.len() > 1).collect();
        self.within(&shape, (low, high), |me| {
            for (wide, alpha) in [(8.0, 0.14), (5.4, 0.22), (3.4, 0.36)] {
                me.threads(&lines, glow, alpha, wide)?;
            }
            me.threads(&lines, light.at(0.62), 1.0, 2.0)?;
            me.threads(&lines, WHITE, 0.80, 0.8)
        })?;
        self.threads(&[part(-0.90, 0.90, -5.2)], WHITE, 0.30, 0.6)
    }

    /// A mask with holes for its eyes, tied behind the head.
    fn mask(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.glasses;
        let by = large(d);
        let r = around(head, v3(0.0, -1.0, 0.0));
        let at = |k: f32| (k / head.half.y - LEVEL.sin(), 1.11);
        for line in strap(&r, at(0.2), at(3.8), 0.86) {
            self.cloth(&line, &ramp, d)?;
        }
        // The knot, and its two ends.
        let (knot, z) = r.at(at(2.0), PI);
        if z > 0.1 {
            let wide = z.min(1.0);
            let falls = (v(0.0, 1.0) + d.pose.wind * 0.15).unit().turned((d.pose.curl * 0.5).clamp(-0.9, 0.9) - d.pose.lean);
            for side in [-1.0f32, 1.0] {
                let way = falls.turned(-0.50 * side * wide);
                let (across, end) = (way.side() * 2.4, way * 17.0);
                self.cloth(&[knot + across * 0.5, knot + end + across, knot + end - way * 2.6, knot + end - across, knot - across * 0.5], &ramp, d)?;
            }
            self.cloth(&hull(&[knot + v(-1.6 * wide, -1.0), knot + v(1.6 * wide, 1.0)], 2.0), &ramp, d)?;
        }
        let b = Bent { head, off: 0.05 };
        let sized = |points: Vec<V2>| points.into_iter().map(|p| v(p.x * mix(1.0, by, 0.6), p.y * by)).collect::<Vec<_>>();
        let edge = sized(soft(&both(&[(0.0, -4.6), (0.20, -7.4), (0.46, -8.8), (0.72, -8.8), (1.06, -11.8), (0.98, -3.4), (0.80, 4.2), (0.52, 7.6), (0.28, 5.6), (0.12, 0.4), (0.0, -1.0)])));
        let Some(line) = b.line(&edge) else { return Ok(()) };
        let hole = |side: f32| b.line(&sized(soft(&[(0.17, -0.6), (0.24, -4.0), (0.40, -5.4), (0.58, -5.0), (0.70, -3.2), (0.64, 1.6), (0.50, 4.6), (0.34, 4.6), (0.22, 2.6)].map(|(x, y)| (x * side, y)))));
        let holes = [hole(-1.0), hole(1.0)];
        let mut lines: Vec<&[V2]> = vec![&line];
        lines.extend(holes.iter().flatten().map(|h| h.as_slice()));
        let shape = self.cut_out(&lines)?;
        self.outlined(&shape, &ramp);
        self.lay(&shape, bounds(&line), &ramp, d)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(second.at(0.0), 0.8), 1.5, &self.round);
            self.dc.DrawGeometry(&shape, self.ink(second.at(0.55), 1.0), 0.95, &self.round);
        }
        Ok(())
    }

    /// Over one eye, on a cord that goes askew around the head.
    fn eye_patch(&mut self, d: &Dress, head: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.glasses;
        let by = large(d);
        let r = around(head, v3(0.40, -0.914, 0.06));
        self.cord(&r.near((0.235, 1.055), FRAC_PI_2, 26), 2.1, &ramp, d, false)?;
        let Some(way) = on(head, EYES.x + 0.01, EYES.y + 0.03, d.view) else { return Ok(()) };
        unsafe { self.dc.SetTransform(&way) };
        let edge = |size: f32| soft(&[(-7.4, -4.8), (0.0, -6.8), (7.4, -4.8), (7.4, 1.0), (4.4, 6.0), (0.0, 7.8), (-4.4, 6.0), (-7.4, 1.0)]).into_iter().map(|p| p * (size * by)).collect::<Vec<_>>();
        self.threads(&[edge(1.0).into_iter().map(|p| p + v(-0.5, 0.9)).collect()], d.doll.dye.skin.at(0.0), 0.35, 2.0)?;
        self.cloth(&edge(1.0), &ramp, d)?;
        // Stitches along its edge.
        let line = edge(0.80);
        self.threads(&(0..line.len() / 2).map(|i| vec![line[i * 2], line[i * 2 + 1]]).collect::<Vec<_>>(), second.at(0.55), 0.95, 0.75)?;
        let heart = self.heart_line()?;
        let small = Matrix3x2 { M11: 2.7 * by, M12: 0.0, M21: 0.0, M22: 2.7 * by, M31: 0.0, M32: 0.2 };
        unsafe {
            self.dc.SetTransform(&(small * way));
            self.dc.FillGeometry(&heart, self.ink(second.at(0.52), 1.0), None);
            self.dc.SetTransform(d.view);
        }
        Ok(())
    }
}
