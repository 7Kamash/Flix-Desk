//! Draws the creature: each part, its fur lock by lock, and the face on it.
use super::coat::{lit, Coat, Dye, HAIR, LIGHT, PICTURES};
use super::gpu::Gpu;
use crate::body::figure::{figure, patch, Part, Piece, Solid, BELLY};
use crate::body::pose::Pose;
use crate::color::{rgb, Rgb};
use crate::geom::{bounds, mix, smooth, v, v3, Dice, V2, V3};
use crate::look::Look;
use std::collections::HashMap;
use std::f32::consts::PI;
use windows::core::{Interface, Result};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_numerics::{Matrix3x2, Vector2};

pub fn point(p: V2) -> Vector2 {
    Vector2 { X: p.x, Y: p.y }
}

pub fn tint(c: Rgb, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c.r, g: c.g, b: c.b, a }
}

/// Moved, turned and sized, then as `view` has it.
pub fn placed(at: V2, turn: f32, size: V2, view: &Matrix3x2) -> Matrix3x2 {
    let (s, c) = turn.sin_cos();
    Matrix3x2 { M11: c * size.x, M12: s * size.x, M21: -s * size.y, M22: c * size.y, M31: at.x, M32: at.y } * *view
}

/// Where in a gradient a color is, which one, and how solid.
pub type Stop = (f32, Rgb, f32);

/// In steps, so that a slow change doesn't need new colors for each drawing.
pub fn stepped(x: f32) -> f32 {
    (x * 16.0).round() / 16.0
}

/// A look, ready to be drawn.
pub struct Doll {
    pub look: Look,
    pub dye: Dye,
    coats: Vec<Coat>,
    /// The longest and the widest of its locks.
    most: (f32, f32),
}

impl Doll {
    /// `fine` is how many pixels a unit has.
    pub fn new(look: &Look, fine: f32) -> Doll {
        let dye = Dye::of(look);
        let coats: Vec<Coat> = figure(look, &Pose::default()).pieces.iter().filter_map(|p| Coat::new(look, p, &dye, fine)).collect();
        let most = coats.iter().flat_map(|c| &c.strands).fold((1.0f32, 1.0f32), |m, s| (m.0.max(s.way.len()), m.1.max(s.wide)));
        Doll { look: look.clone(), dye, coats, most }
    }

    pub fn locks(&self) -> usize {
        self.coats.iter().map(|c| c.strands.len()).sum()
    }
}

#[repr(C)]
struct Sprite {
    place: D2D_RECT_F,
    from: D2D_RECT_U,
    color: D2D1_COLOR_F,
    way: Matrix3x2,
}

/// The drawings of a lock, next to each other.
struct Hairs {
    picture: ID2D1Bitmap1,
    cell: (u32, u32),
}

/// What a part lies or stands on, as that part sees it: which way down is, and
/// how far it is from between the feet.
#[derive(Clone, Copy)]
struct Ground {
    down: V2,
    floor: f32,
}

impl Ground {
    const FLAT: Ground = Ground { down: v(0.0, 1.0), floor: 0.0 };

    fn of(pose: &Pose) -> Ground {
        if pose.ground < 0.5 {
            return Ground::FLAT;
        }
        let (s, c) = pose.lean.sin_cos();
        Ground { down: v(s * pose.size.x, c * pose.size.y), floor: pose.ground }
    }

    /// The same for a part that is turned about a place.
    fn turned(&self, about: V2, angle: f32) -> Ground {
        let down = self.down.turned(-angle);
        Ground { down, floor: self.floor - about.dot(self.down) + about.dot(down) }
    }

    /// A lock lies on it, not in it.
    fn lying(&self, at: V2, way: V2) -> V2 {
        let sinks = way.dot(self.down);
        let low = at.dot(self.down) + sinks + 0.8 - self.floor;
        if low <= 0.0 || sinks <= 0.3 {
            return way;
        }
        let along = -self.down.side();
        way + self.down * ((sinks - low).max(0.3) - sinks) + along * (low * 0.35 * at.dot(along).signum())
    }
}

/// What keeps the light from the fur behind it: it goes along a line.
#[derive(Clone, Copy)]
pub(super) struct Shadow {
    pub from: V2,
    pub to: V2,
    pub wide: f32,
    pub dark: f32,
}

impl Shadow {
    fn on(&self, p: V2) -> f32 {
        let way = self.to - self.from;
        let t = ((p.x - self.from.x) * way.x + (p.y - self.from.y) * way.y) / (way.x * way.x + way.y * way.y).max(1e-3);
        self.dark * smooth(self.wide, self.wide * 0.35, (p - self.from - way * t.clamp(0.0, 1.0)).len())
    }
}

pub struct Painter {
    pub dc: ID2D1DeviceContext3,
    pub factory: ID2D1Factory4,
    device: ID2D1Device3,
    batch: ID2D1SpriteBatch,
    hairs: Option<Hairs>,
    sprites: Vec<Sprite>,
    near: Vec<Sprite>,
    pub plain: ID2D1SolidColorBrush,
    pub round: ID2D1StrokeStyle1,
    glows: HashMap<Vec<u32>, ID2D1RadialGradientBrush>,
    lines: HashMap<Vec<u32>, ID2D1LinearGradientBrush>,
}

fn key(stops: &[Stop]) -> Vec<u32> {
    stops.iter().flat_map(|(at, c, a)| [*at, c.r, c.g, c.b, *a]).map(f32::to_bits).collect()
}

fn collection(dc: &ID2D1DeviceContext3, stops: &[Stop]) -> Result<ID2D1GradientStopCollection1> {
    let list: Vec<_> = stops.iter().map(|(at, c, a)| D2D1_GRADIENT_STOP { position: *at, color: tint(*c, *a) }).collect();
    unsafe { dc.CreateGradientStopCollection(&list, D2D1_COLOR_SPACE_SRGB, D2D1_COLOR_SPACE_SRGB, D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_EXTEND_MODE_CLAMP, D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED) }
}

fn linear(dc: &ID2D1DeviceContext3, from: V2, to: V2, stops: &[Stop]) -> Result<ID2D1LinearGradientBrush> {
    let ends = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: point(from), endPoint: point(to) };
    unsafe { dc.CreateLinearGradientBrush(&ends, None, &collection(dc, stops)?) }
}

fn grey(g: f32) -> Rgb {
    rgb(g, g, g)
}

/// Fur is warmer where it is darker: the light went through more of it.
fn shade(g: f32) -> Rgb {
    rgb(g.powf(0.72), g, g.powf(1.18))
}

impl Painter {
    pub fn new(gpu: &Gpu) -> Result<Painter> {
        unsafe {
            let dc = gpu.device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let caps = D2D1_STROKE_STYLE_PROPERTIES1 { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0, ..Default::default() };
            Ok(Painter {
                batch: dc.CreateSpriteBatch()?,
                plain: dc.CreateSolidColorBrush(&tint(rgb(0.0, 0.0, 0.0), 1.0), None)?,
                round: gpu.factory.CreateStrokeStyle(&caps, None)?,
                factory: gpu.factory.clone(),
                device: gpu.device.clone(),
                hairs: None,
                sprites: Vec::new(),
                near: Vec::new(),
                glows: HashMap::new(),
                lines: HashMap::new(),
                dc,
            })
        }
    }

    pub fn ink(&self, color: Rgb, alpha: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.plain.SetColor(&tint(color, alpha)) };
        &self.plain
    }

    pub fn path(&self, draw: impl FnOnce(&ID2D1GeometrySink)) -> Result<ID2D1PathGeometry1> {
        unsafe {
            let path = self.factory.CreatePathGeometry()?;
            let sink = path.Open()?;
            draw(&sink);
            sink.Close()?;
            Ok(path)
        }
    }

    /// A soft line through all the points.
    pub fn through(&self, points: &[V2], closed: bool) -> Result<ID2D1PathGeometry1> {
        let n = points.len() as i32;
        let at = |i: i32| points[if closed { i.rem_euclid(n) } else { i.clamp(0, n - 1) } as usize];
        self.path(|sink| unsafe {
            sink.SetFillMode(D2D1_FILL_MODE_WINDING);
            sink.BeginFigure(point(points[0]), if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            for i in 0..if closed { n } else { n - 1 } {
                let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: point(b + (c - a) * (1.0 / 6.0)), point2: point(c - (d - b) * (1.0 / 6.0)), point3: point(c) });
            }
            sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        })
    }

    /// An oval whose color changes from its middle to its edge.
    pub fn glow(&mut self, middle: V2, half: V2, stops: &[Stop]) -> Result<()> {
        self.glow_from(middle, half, v(0.0, 0.0), stops)
    }

    /// The same with its brightest place beside the middle, in parts of `half`.
    pub fn glow_from(&mut self, middle: V2, half: V2, from: V2, stops: &[Stop]) -> Result<()> {
        let brush = self.brush_at(middle, half, from, stops)?;
        unsafe { self.dc.FillEllipse(&D2D1_ELLIPSE { point: point(middle), radiusX: half.x, radiusY: half.y }, &brush) };
        Ok(())
    }

    pub fn brush_at(&mut self, middle: V2, half: V2, from: V2, stops: &[Stop]) -> Result<ID2D1RadialGradientBrush> {
        let brush = self.brush(stops)?;
        unsafe {
            brush.SetCenter(point(middle));
            brush.SetGradientOriginOffset(point(from.times(half)));
            brush.SetRadiusX(half.x);
            brush.SetRadiusY(half.y);
        }
        Ok(brush)
    }

    fn brush(&mut self, stops: &[Stop]) -> Result<ID2D1RadialGradientBrush> {
        let key = key(stops);
        if let Some(brush) = self.glows.get(&key) {
            return Ok(brush.clone());
        }
        let brush = unsafe { self.dc.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES::default(), None, &collection(&self.dc, stops)?)? };
        // Colors that change with the mood would fill it.
        if self.glows.len() > 128 {
            self.glows.clear();
        }
        self.glows.insert(key, brush.clone());
        Ok(brush)
    }

    /// Colors that change along a line, both ends being as `way` has them.
    pub fn along(&mut self, from: V2, to: V2, way: &Matrix3x2, stops: &[Stop]) -> Result<ID2D1LinearGradientBrush> {
        let key = key(stops);
        let brush = match self.lines.get(&key) {
            Some(brush) => brush.clone(),
            None => {
                let brush = linear(&self.dc, from, to, stops)?;
                if self.lines.len() > 128 {
                    self.lines.clear();
                }
                self.lines.insert(key, brush.clone());
                brush
            }
        };
        unsafe {
            brush.SetStartPoint(point(from));
            brush.SetEndPoint(point(to));
            brush.SetTransform(way);
        }
        Ok(brush)
    }

    /// Draws the locks that all fur is made of, as large as they are needed.
    fn hairs(&mut self, long: f32, wide: f32) -> Result<()> {
        let cell = ((wide * 1.2).clamp(6.0, 160.0).ceil() as u32 + 2, (long * 1.05).clamp(10.0, 320.0).ceil() as u32 + 1);
        // One that is a little too large does as well.
        if self.hairs.as_ref().is_some_and(|h| h.cell.0 >= cell.0 && h.cell.1 >= cell.1 && h.cell.1 < cell.1 * 2) {
            return Ok(());
        }
        let (w, h) = (cell.0 as f32, cell.1 as f32);
        unsafe {
            let dc = self.device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let kind = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, ..Default::default() };
            let picture = dc.CreateBitmap(D2D_SIZE_U { width: cell.0 * PICTURES as u32, height: cell.1 }, None, 0, &kind)?;
            dc.SetTarget(&picture);
            dc.BeginDraw();
            dc.Clear(None);
            for n in 0..PICTURES {
                // Each in a square of 1: its root is below, its tip above.
                dc.SetTransform(&Matrix3x2 { M11: w - 2.0, M12: 0.0, M21: 0.0, M22: h - 1.0, M31: n as f32 * w + 1.0, M32: 1.0 });
                let drawn = if n == HAIR { self.hair(&dc) } else { self.tuft(&dc, n) };
                drawn?;
            }
            dc.EndDraw(None, None)?;
            self.hairs = Some(Hairs { picture, cell });
        }
        Ok(())
    }

    /// Many hairs that come together in one tip.
    fn tuft(&self, dc: &ID2D1DeviceContext3, n: u8) -> Result<()> {
        let bend = [-0.26f32, -0.13, 0.10, 0.20, 0.30, -0.04][n as usize % 6];
        let mut dice = Dice::new(n as u64 * 7 + 3);
        let middle = |t: f32| 0.5 + bend * (t.powf(1.5) - 0.50 * (PI * t).sin());
        let half = |t: f32| 0.33 * (1.0 - t).max(0.0).powf(0.62) * mix(0.62, 1.0, smooth(0.0, 0.3, t));
        let at = |t: f32, across: f32| v(middle(t) + across * half(t), 1.0 - t);
        let up = |stops: &[Stop]| linear(dc, v(0.0, 1.0), v(0.0, 0.0), stops);
        unsafe {
            // Dark where others lie over it, light at the tip.
            // Softer to its sides: three on each other.
            for (wide, by) in [(1.22f32, 0.34f32), (0.96, 0.55), (0.66, 0.85)] {
                let shape: Vec<V2> = (0..=8).map(|i| at(i as f32 / 8.0, -wide)).chain((0..8).rev().map(|i| at(i as f32 / 8.0, wide))).collect();
                let body = up(&[(0.0, shade(0.80), 0.0), (0.18, shade(0.83), 0.70 * by), (0.42, shade(0.90), by), (0.74, shade(0.97), by), (0.92, shade(0.99), 0.70 * by), (1.0, shade(1.0), 0.0)])?;
                dc.FillGeometry(&self.through(&shape, true)?, &body, None);
            }
            let light = up(&[(0.0, grey(1.0), 0.0), (0.30, grey(1.0), 0.30), (0.80, grey(1.0), 0.55), (1.0, grey(1.0), 0.10)])?;
            let dark = up(&[(0.0, shade(0.70), 0.0), (0.25, shade(0.74), 0.26), (0.75, shade(0.84), 0.24), (1.0, shade(0.90), 0.0)])?;
            const LINES: usize = 13;
            for i in 0..LINES {
                let across = (i as f32 + 0.5) / LINES as f32 * 2.0 - 1.0 + dice.about() * 0.06;
                let (from, to) = (dice.between(0.02, 0.12), dice.between(0.80, 1.0));
                let line: Vec<V2> = (0..=5).map(|k| at(mix(from, to, k as f32 / 5.0), across * 0.94)).collect();
                dc.DrawGeometry(&self.through(&line, false)?, if i % 2 == 0 { &light } else { &dark }, dice.between(0.018, 0.036), &self.round);
            }
            // Some go their own way.
            for (from, aside) in [(0.50f32, -0.16f32), (0.60, 0.13)] {
                let begin = at(from, aside.signum() * 0.7);
                let end = v(middle(1.0) + aside, dice.between(0.05, 0.16));
                dc.DrawGeometry(&self.through(&[begin, begin.to(end, 0.55) + v(aside * 0.10, 0.0), end], false)?, &light, 0.030, &self.round);
            }
        }
        Ok(())
    }

    /// One smooth line of combed hair.
    fn hair(&self, dc: &ID2D1DeviceContext3) -> Result<()> {
        let ends = |g: f32, a: f32| linear(dc, v(0.0, 1.0), v(0.0, 0.0), &[(0.0, grey(g), 0.0), (0.24, grey(g), a), (0.76, grey(g), a), (1.0, grey(g), 0.0)]);
        let line = |x: f32| self.through(&[v(x, 1.0), v(x, 0.5), v(x, 0.0)], false);
        unsafe {
            dc.DrawGeometry(&line(0.5)?, &ends(0.94, 0.95)?, 0.86, None);
            dc.DrawGeometry(&line(0.42)?, &ends(1.0, 0.80)?, 0.30, None);
            dc.DrawGeometry(&line(0.84)?, &ends(0.80, 0.40)?, 0.18, None);
        }
        Ok(())
    }

    /// Puts the locks of a part into the list that is drawn at once.
    fn comb(&mut self, piece: &Piece, coat: &Coat, pose: &Pose, light: V3, shadows: &[Shadow], ground: &Ground) {
        let cell = self.hairs.as_ref().map_or((1, 1), |h| h.cell);
        let place = D2D_RECT_F { left: -0.5, top: -1.0, right: 0.5, bottom: 0.0 };
        let (sprites, near) = (&mut self.sprites, &mut self.near);
        let mut put = |s: &Strand, at: V2, way: V2, n: V3, solid: f32| {
            let tone = lit(n, light) + s.tone - shadows.iter().map(|w| w.on(at + way * 0.5)).fold(0.0, f32::max);
            let color = if s.second > 0.0 { coat.ramp.at(tone).to(coat.other.at(tone * 0.75 + 0.20), s.second) } else { coat.ramp.at(tone) };
            let across = way.unit().side() * if s.flip { -s.wide } else { s.wide };
            let left = s.picture as u32 * cell.0;
            // What grows at the edge is below the rest: only its tip is seen.
            if n.z < 0.16 { &mut *sprites } else { &mut *near }.push(Sprite {
                place,
                from: D2D_RECT_U { left, top: 0, right: left + cell.0, bottom: cell.1 },
                color: tint(color, solid),
                way: Matrix3x2 { M11: across.x, M12: across.y, M21: -way.x, M22: -way.y, M31: at.x, M32: at.y },
            });
        };
        use super::coat::Strand;
        match &piece.solid {
            Solid::Ball(b) => {
                for s in &coat.strands {
                    let n = b.turn.of(s.at);
                    if n.z < -0.14 {
                        continue;
                    }
                    // One that points to you is still to be seen.
                    let (way, least) = (b.turn.of(s.way).flat(), s.way.len() * 0.42);
                    let long = way.len();
                    let way = if long >= least { way } else if long > 1e-3 { way * (least / long) } else { v(0.0, least) };
                    let way = way * pose.fluff + pose.wind * s.loose;
                    // At the edge there is nothing that would hide its root.
                    let at = b.at(n.flat()) - way * (0.28 * smooth(0.5, 0.1, n.z));
                    put(s, at, ground.lying(at, way), n, 1.0);
                }
            }
            Solid::Limb(l) => {
                let (cap, long) = (l.cap(), l.long().max(1e-3));
                let on = match piece.part {
                    _ if pose.ground > 0.5 => *ground,
                    Part::Leg(_) => Ground { floor: l.points[2].y + 5.6, ..Ground::FLAT },
                    _ => Ground { floor: f32::MAX, ..Ground::FLAT },
                };
                for s in &coat.strands {
                    let (at, along, w) = l.place(s.at.y, cap);
                    // To the right of where it goes.
                    let side = -along.side();
                    let n = v3(side.x * s.at.x, side.y * s.at.x, (1.0 - s.at.x * s.at.x).max(0.0).sqrt());
                    let root = at + side * (s.at.x * w * 0.97);
                    if s.picture == HAIR {
                        // It goes to the next place of its own line, and so
                        // around every bend. Its root comes out of the fur.
                        let (at, along, w) = l.place(s.at.y + s.way.y / long, cap);
                        let way = at - along.side() * (s.at.x * w * 0.97) - root;
                        if way.len() > 0.2 {
                            put(s, root, way, n, smooth(-0.02, 0.22, s.at.y));
                        }
                        continue;
                    }
                    let way = side * s.way.x + along * s.way.y;
                    put(s, root, on.lying(root, way * pose.fluff + pose.wind * s.loose), n, 1.0);
                }
            }
            _ => {}
        }
        self.sprites.append(&mut self.near);
    }

    /// Everything of it. `view` brings its units to pixels.
    pub fn creature(&mut self, doll: &Doll, pose: &Pose, view: &Matrix3x2) -> Result<()> {
        let fine = (view.M11 * view.M22 - view.M12 * view.M21).abs().sqrt();
        self.hairs(doll.most.0 * fine, doll.most.1 * fine)?;
        let figure = figure(&doll.look, pose);
        // Wide and low, or thin and high; and leaning, about the feet. The
        // head is tilted about the neck.
        let whole = placed(v(0.0, 0.0), pose.lean, pose.size, view);
        let back = Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: -figure.neck.x, M32: -figure.neck.y };
        let head = back * placed(figure.neck, pose.tilt, v(1.0, 1.0), &whole);
        // The light stays where it is when it leans.
        let light = |angle: f32| { let flat = LIGHT.flat().turned(-angle); v3(flat.x, flat.y, LIGHT.z) };
        let lights = (light(pose.lean), light(pose.lean + pose.tilt));

        // The head keeps the light from what is below it, and the arms from the
        // trunk. One that is raised doesn't.
        let mut ahead = 1.0;
        // Nor does one that is behind it.
        let trunk = figure.pieces.iter().position(|p| p.part == Part::Trunk);
        let shadows: Vec<Shadow> = figure.pieces.iter().enumerate().filter(|(i, p)| p.part == Part::Head || Some(*i) > trunk).filter_map(|(_, p)| match (&p.solid, p.part) {
            (Solid::Ball(b), Part::Head) => {
                ahead = stepped(smooth(0.30, 0.80, b.turn.of(v3(0.0, -0.5, 0.86)).z));
                Some(Shadow { from: b.middle + v(-0.62 * b.half.x, 0.98 * b.half.y), to: b.middle + v(0.62 * b.half.x, 0.98 * b.half.y), wide: 11.0, dark: 0.24 })
            }
            (Solid::Limb(l), Part::Arm(_)) => Some(Shadow { from: l.at(0.25).0, to: l.at(0.95).0, wide: l.width(0.5) + 8.0, dark: 0.30 * smooth(0.2, 0.85, l.at(0.5).1.y) }),
            _ => None,
        }).filter(|s| s.dark > 0.0).collect();
        let below: Vec<Shadow> = shadows.iter().filter(|s| s.wide == 11.0).copied().collect();

        let ground = Ground::of(pose);
        let grounds = (ground, if pose.ground > 0.5 { ground.turned(figure.neck, pose.tilt) } else { ground });
        self.sprites.clear();
        let mut ranges = Vec::with_capacity(figure.pieces.len());
        for piece in &figure.pieces {
            let from = self.sprites.len();
            if let Some(coat) = doll.coats.iter().find(|c| c.part == piece.part) {
                self.comb(piece, coat, pose, if piece.on_head { lights.1 } else { lights.0 }, match piece.part { Part::Trunk => &shadows, Part::Arm(_) => &below, _ => &[] }, if piece.on_head { &grounds.1 } else { &grounds.0 });
            }
            ranges.push((from as u32, (self.sprites.len() - from) as u32));
        }
        unsafe {
            self.batch.Clear();
            if let Some(first) = self.sprites.first() {
                let step = size_of::<Sprite>() as u32;
                self.batch.AddSprites(self.sprites.len() as u32, &first.place, Some(&first.from), Some(&first.color), Some(&first.way), step, step, step, step)?;
            }
            for (piece, (from, count)) in figure.pieces.iter().zip(ranges) {
                let (view, light) = if piece.on_head { (&head, lights.1) } else { (&whole, lights.0) };
                self.dc.SetTransform(view);
                if self.worn(doll, piece, pose, &shadows, light, view)? {
                    continue;
                }
                match (&piece.solid, piece.part) {
                    (Solid::Ball(b), Part::Face) => self.face(doll, b, pose, light, view)?,
                    (Solid::Hand(h), _) => self.hand(&doll.dye, h, light, view)?,
                    (Solid::Foot(f), _) => self.foot(&doll.dye, f, light, view)?,
                    _ => {
                        self.shade(piece, &doll.dye, ahead)?;
                        self.below(doll, piece, light)?;
                    }
                }
                if let (Some(hairs), true) = (&self.hairs, count > 0) {
                    self.dc.SetTransform(view);
                    // Their edges are soft in the drawings already.
                    self.dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
                    self.dc.DrawSpriteBatch(&self.batch, from, count, &hairs.picture, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_SPRITE_OPTIONS_NONE);
                    self.dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                }
            }
            self.dc.SetTransform(&Matrix3x2::identity());
        }
        Ok(())
    }

    /// What fills a part below its hairs.
    fn below(&mut self, doll: &Doll, piece: &Piece, light: V3) -> Result<()> {
        let Some(coat) = doll.coats.iter().find(|c| c.part == piece.part) else { return Ok(()) };
        let (edge, brush): (Vec<V2>, ID2D1Brush) = match &piece.solid {
            Solid::Ball(b) => {
                // At the edge of a ball the light goes evenly from one side to
                // the other.
                let to = light.flat().unit();
                let stops: [Stop; 5] = std::array::from_fn(|i| { let n = to * (1.0 - i as f32 * 0.5); (i as f32 / 4.0, coat.ramp.at(lit(v3(n.x, n.y, 0.0), light) - 0.05), 1.0) });
                (b.edge(36), self.along(to, -to, &placed(b.middle, 0.0, b.half, &Matrix3x2::identity()), &stops)?.cast()?)
            }
            // At its tip it is only hair, and there is no hip above trousers.
            Solid::Limb(l) => {
                let from = match piece.part { Part::Lock(_) => 0.20, Part::Leg(_) if doll.look.clothes.trousers.is_on() => 0.30, _ => -1.0 };
                (l.edge(from, if matches!(piece.part, Part::Arm(_) | Part::Leg(_)) { 0.97 } else { 0.90 }), self.ink(coat.ramp.at(0.40), 1.0).cast()?)
            }
            _ => return Ok(()),
        };
        // A limb is cut off straight, and a soft line would swing out there.
        let shape = if let Solid::Limb(_) = piece.solid { self.corners(&edge, true)? } else { self.through(&edge, true)? };
        unsafe { self.dc.FillGeometry(&shape, &brush, None) };
        // Between the locks of the belly there is its color, too.
        if let (Solid::Ball(b), Part::Trunk, true) = (&piece.solid, piece.part, doll.look.fur.belly) {
            if let Some(edge) = patch(b, (BELLY.0, BELLY.1 * 0.94), 24) {
                let shape = self.through(&edge.iter().map(|e| e.0).collect::<Vec<_>>(), true)?;
                unsafe { self.dc.FillGeometry(&shape, self.ink(coat.other.at(0.42), 1.0), None) };
            }
        }
        Ok(())
    }

    /// The soft shadow of a curl on the forehead, `ahead` being how much that
    /// looks at you.
    fn shade(&mut self, piece: &Piece, dye: &Dye, ahead: f32) -> Result<()> {
        let (Solid::Limb(l), Part::Lock(0), true) = (&piece.solid, piece.part, ahead > 0.0) else { return Ok(()) };
        let deep = dye.fur.at(0.0).times(0.72);
        let (low, high) = bounds(&l.points[2..]);
        self.glow((low + high) * 0.5 + v(-0.3, 1.2), (high - low) * 0.5 + v(3.0, 3.0), &[(0.0, deep, 0.28 * ahead), (0.62, deep, 0.22 * ahead), (1.0, deep, 0.0)])
    }
}
