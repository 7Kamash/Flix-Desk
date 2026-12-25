//! Notchi's own shape: it hangs from the edge of the screen or floats below
//! it, with its light, the edge that moves, and the eyes.
use super::pages::Look;
use crate::ink::{Color, Ink, Layer};
use crate::plate::Plate;

/// Room beside it, for where it flares out; and above it while it floats.
pub const SIDE: f32 = 13.0;
pub const GAP: f32 = 8.0;
const FLARE: f32 = 12.0;

/// The edge that moves.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rim {
    /// spin, twin, pulse or flash
    pub how: How,
    /// How often it was around, or how far a pulse is.
    pub turn: f32,
    pub c: Color,
    pub c2: Color,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Spin,
    Twin,
    Pulse,
    Flash,
}

#[derive(Clone, PartialEq)]
pub struct Shape {
    pub w: f32,
    pub h: f32,
    pub round: f32,
    pub float: bool,
    pub thin: bool,
    pub fill: f32,
    pub gloss: bool,
    pub look: Look,
    pub rim: Option<Rim>,
    /// Something is held over it.
    pub drop: bool,
}

/// Something that was drawn already, where it goes, and how solid.
pub struct Over<'a> {
    pub plate: &'a mut Plate,
    pub at: (i32, i32),
    pub alpha: f32,
    /// Only between these, across and down.
    pub clip: [i32; 4],
}

/// What stays of the picture while the shape does: for each pixel its color
/// before anything lies on it (or, outside of it, what is there), how much of
/// it the shape covers, and how far outside of it it is.
#[derive(Default)]
pub struct Body {
    key: Option<Kept>,
    p: Vec<[f32; 4]>,
    cover: Vec<f32>,
    out: Vec<f32>,
}

/// All that those depend on.
#[derive(PartialEq)]
struct Kept {
    wide: i32,
    tall: i32,
    s: u32,
    shape: Shape,
}

/// As `hypot`, which is far slower because it is exact for all numbers.
#[inline(always)]
fn far(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn rgb(c: Color) -> [f32; 3] {
    [c.0 & 255, c.0 >> 8 & 255, c.0 >> 16 & 255].map(|v| v as f32)
}

/// Lays a color over another one; both are as Windows wants them.
#[inline(always)]
fn put(p: &mut [f32; 4], c: [f32; 3], a: f32) {
    if a > 0.0 {
        for i in 0..3 {
            p[i] = c[i] * a + p[i] * (1.0 - a);
        }
        p[3] = 255.0 * a + p[3] * (1.0 - a);
    }
}

fn mix(stops: &[(f32, [f32; 3], f32)], t: f32) -> ([f32; 3], f32) {
    let i = stops.partition_point(|s| s.0 <= t);
    if i == 0 {
        return (stops[0].1, stops[0].2);
    }
    let Some(b) = stops.get(i) else { return (stops[i - 1].1, stops[i - 1].2) };
    let a = &stops[i - 1];
    let u = (t - a.0) / (b.0 - a.0);
    (std::array::from_fn(|n| a.1[n] + (b.1[n] - a.1[n]) * u), a.2 + (b.2 - a.2) * u)
}

impl Shape {
    /// How large its window is, in pixels.
    pub fn size(&self, s: f32) -> (i32, i32) {
        (((self.w + 2.0 * SIDE) * s).ceil() as i32, ((self.h + if self.float { GAP + 1.0 } else { 1.0 }) * s).ceil() as i32)
    }

    /// Its upper left corner in the window.
    pub fn from(&self) -> (f32, f32) {
        (SIDE, if self.float { GAP } else { 0.0 })
    }

    /// How far outside of it something is; less than 0 is in it.
    fn out(&self, x: f32, y: f32) -> f32 {
        let r = self.round.min(self.w / 2.0).min(self.h / 2.0);
        let dx = (x - self.w / 2.0).abs() - self.w / 2.0 + r;
        // Above the edge of the screen it goes on.
        let dy = if self.float { (y - self.h / 2.0).abs() - self.h / 2.0 + r } else { y - self.h + r };
        far(dx.max(0.0), dy.max(0.0)) + dx.max(dy).min(0.0) - r
    }

    /// How far around it a point of the edge is, from the upper left on, and
    /// how long all of it is.
    fn around(&self, x: f32, y: f32) -> (f32, f32) {
        // Hanging, its upper side is a little above the screen.
        let (y, h) = if self.float { (y, self.h) } else { (y + 4.0, self.h + 4.0) };
        let (w, r) = (self.w, self.round.min(self.w / 2.0).min(h / 2.0));
        let bend = std::f32::consts::FRAC_PI_2 * r;
        let (a, b) = ((w - 2.0 * r).max(0.0), (h - 2.0 * r).max(0.0));
        let all = 2.0 * (a + b) + 4.0 * bend;
        let turn = |dx: f32, dy: f32| dy.abs().atan2(dx.abs()) * r;
        let at = match (x < r, x > w - r, y < r, y > h - r) {
            (_, true, true, _) => a + bend - turn(x - w + r, y - r),
            (_, true, _, true) => a + bend + b + turn(x - w + r, y - h + r),
            (true, _, _, true) => 2.0 * a + 2.0 * bend + b + (bend - turn(x - r, y - h + r)),
            (true, _, true, _) => 2.0 * a + 3.0 * bend + 2.0 * b + turn(x - r, y - r),
            _ => {
                let sides = [y, w - x, h - y, x];
                match sides.iter().enumerate().min_by(|p, q| p.1.total_cmp(q.1)).map_or(0, |s| s.0) {
                    0 => x - r,
                    1 => a + bend + y - r,
                    2 => a + 2.0 * bend + b + (w - r - x),
                    _ => 2.0 * a + 3.0 * bend + b + (h - r - y),
                }
            }
        };
        (at, all)
    }

    /// All of it, with what lies on it, on this plate.
    pub fn draw(&self, plate: &mut Plate, s: f32, over: &mut [Over]) {
        self.paint(plate, s, over, None);
    }

    /// The same, keeping in `body` what stays from one picture to the next
    /// while the shape does: then only the edge that moves and what lies on
    /// it are worked out again. The pixels are the same as without it.
    pub fn draw_kept(&self, plate: &mut Plate, s: f32, over: &mut [Over], body: &mut Body) {
        self.paint(plate, s, over, Some(body));
    }

    fn paint(&self, plate: &mut Plate, s: f32, over: &mut [Over], body: Option<&mut Body>) {
        let (wide, tall) = (plate.width, plate.height);
        let (ox, oy) = self.from();
        let (w, h) = (self.w, self.h);
        let l = &self.look;
        let white = [255.0; 3];
        let (back, ink, a, a2) = (rgb(l.back), rgb(l.ink), rgb(l.a), rgb(l.a2));
        // Along 205 degrees, as the edge catches the light.
        let (gx, gy) = (-0.4226f32, 0.9063f32);
        let long = w * gx.abs() + h * gy;
        let edge = if l.light { [(0.0, white, 1.0), (0.4, ink, 0.12), (1.0, a, 0.6), (2.0, a, 0.6)] } else { [(0.0, white, 0.62), (0.22, white, 0.16), (0.58, white, 0.07), (1.0, a, 0.46)] };
        let rim = self.rim.filter(|_| !self.thin);
        let comet = ((w + h) * 0.34).clamp(70.0, 200.0);
        let tail = rim.map(|r| [(0.0, white, 1.0), (0.12, rgb(r.c2), 1.0), (0.46, rgb(r.c), 1.0), (0.92, rgb(r.c), 0.0)]);
        let mut layers: Vec<_> = over.iter_mut().map(|o| (o.plate.width, o.plate.height, o.at, o.alpha, o.clip, o.plate.pixels() as &[[u8; 4]])).collect();
        layers.retain(|o| o.3 > 0.0);
        let near = 14.0;
        // Where a pixel is: how far outside the shape, and how much of it is covered.
        let place = |px: i32, py: i32| {
            let (x, y) = ((px as f32 + 0.5) / s - ox, (py as f32 + 0.5) / s - oy);
            let out = self.out(x, y);
            let mut cover = (0.5 - out * s).clamp(0.0, 1.0);
            let beside = if x < 0.0 { -x } else { x - w };
            if !self.float && !self.thin && beside > 0.0 && beside < FLARE + 1.0 && y < FLARE + 1.0 {
                // Round the other way, where it grows out of the edge.
                if y < FLARE && beside < FLARE {
                    cover = corner(FLARE, beside, y, s);
                }
            }
            (x, y, out, cover)
        };
        // What is outside of it.
        let outside = |x: f32, y: f32| if self.float && y < 0.0 && x > 0.0 && x < w { [0, 0, 0, 1] } else { [0u8; 4] };
        // Its color with its light and its edge, before anything lies on it.
        let under = |x: f32, y: f32, out: f32, rim: Option<Rim>| {
            let mut p = [0f32; 4];
            put(&mut p, back, self.fill);
            let inner = out <= 0.5 / s;
            // Fades where it comes out of the edge.
            let hangs = if self.float { 1.0 } else { (y / 15.0).clamp(0.0, 1.0) };
            if self.gloss && !self.thin && inner {
                let light = |cx: f32, cy: f32, rx: f32, ry: f32, end: f32| (1.0 - far((x / w - cx) / rx, (y / h - cy) / ry) / end).max(0.0);
                if l.light {
                    put(&mut p, white, 0.75 * (1.0 - y / h / 0.5).max(0.0));
                    put(&mut p, a, 0.2 * light(0.94, -0.12, 0.58, 1.2, 0.72));
                } else {
                    put(&mut p, white, 0.085 * (1.0 - y / h / 0.46).max(0.0));
                    put(&mut p, a2, 0.09 * light(0.04, 1.12, 0.46, 0.8, 0.7));
                    put(&mut p, a, 0.24 * light(0.94, -0.12, 0.58, 1.2, 0.72));
                }
            }
            if inner && out > -near {
                if let Some(r) = rim {
                    let wave = match r.how { How::Pulse | How::Flash => r.turn, _ => 1.0 };
                    put(&mut p, rgb(r.c), 0.5 * wave * (1.0 + out / near).max(0.0).powi(2) * hangs.max(0.2));
                }
                let on = (1.0 + out).clamp(0.0, 1.0).min(1.0);
                if self.gloss && !self.thin && on > 0.0 {
                    let t = ((x - w / 2.0) * gx + (y - h / 2.0) * gy) / long + 0.5;
                    let (c, much) = mix(&edge, t);
                    put(&mut p, c, much * on * hangs);
                } else if self.float && !self.gloss {
                    put(&mut p, ink, 0.1 * on);
                }
            }
            p
        };
        // The same shape a second time in a row: from now on what stays is kept.
        let key = Kept { wide, tall, s: s.to_bits(), shape: Shape { rim: None, drop: false, ..self.clone() } };
        let kept = match body {
            Some(body) if body.key.as_ref() == Some(&key) => {
                if body.cover.is_empty() {
                    let n = (wide * tall) as usize;
                    (body.p, body.cover, body.out) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
                    for i in 0..n as i32 {
                        let (x, y, out, cover) = place(i % wide, i / wide);
                        let p = if cover <= 0.0 { outside(x, y).map(|v| v as f32) } else { under(x, y, out, None) };
                        body.p.push(p);
                        body.cover.push(cover);
                        body.out.push(out);
                    }
                }
                Some(&*body)
            }
            Some(body) => {
                *body = Body { key: Some(key), ..Body::default() };
                None
            }
            None => None,
        };
        for (i, to) in plate.pixels().iter_mut().enumerate() {
            let (px, py) = (i as i32 % wide, i as i32 / wide);
            debug_assert!(py < tall);
            let (x, y, out, cover, mut p);
            if let Some(k) = kept {
                (x, y) = ((px as f32 + 0.5) / s - ox, (py as f32 + 0.5) / s - oy);
                (out, cover) = (k.out[i], k.cover[i]);
                if cover <= 0.0 {
                    *to = k.p[i].map(|v| v as u8);
                    continue;
                }
                // Only the edge that moves is new.
                p = if rim.is_some() && out <= 0.5 / s && out > -near { under(x, y, out, rim) } else { k.p[i] };
            } else {
                (x, y, out, cover) = place(px, py);
                if cover <= 0.0 {
                    // The edge above it still belongs to it while it floats.
                    *to = outside(x, y);
                    continue;
                }
                p = under(x, y, out, rim);
            }
            let inner = out <= 0.5 / s;
            let hangs = if self.float { 1.0 } else { (y / 15.0).clamp(0.0, 1.0) };
            for (ow, oh, at, alpha, clip, pixels) in &layers {
                let (lx, ly) = (px - at.0, py - at.1);
                if lx < 0 || ly < 0 || lx >= *ow || ly >= *oh || px < clip[0] || py < clip[1] || px >= clip[2] || py >= clip[3] {
                    continue;
                }
                let q = pixels[(ly * ow + lx) as usize];
                if q[3] > 0 {
                    let rest = 1.0 - q[3] as f32 / 255.0 * alpha;
                    for n in 0..4 {
                        p[n] = q[n] as f32 * alpha + p[n] * rest;
                    }
                }
            }
            if let (Some(r), Some(tail)) = (rim.filter(|_| inner && out > -2.5), tail.as_ref()) {
                let on = (2.0 + out + 0.5).clamp(0.0, 1.0) * hangs;
                match r.how {
                    How::Spin | How::Twin => {
                        put(&mut p, rgb(r.c), 0.26 * on);
                        let (at, all) = self.around(x, y);
                        for n in 0..if r.how == How::Twin { 2 } else { 1 } {
                            let behind = (r.turn * all + n as f32 * all / 2.0 - at).rem_euclid(all) / comet;
                            if behind < 0.92 {
                                let (c, much) = mix(tail, behind);
                                put(&mut p, c, much * on);
                            }
                        }
                    }
                    _ => {
                        let t = ((x / w - 0.5) + (y / h - 0.5) * 0.5).abs() * 1.4;
                        let (c, _) = mix(&[(0.0, rgb(r.c2), 1.0), (1.0, rgb(r.c), 1.0)], t.min(1.0));
                        put(&mut p, c, r.turn * on);
                    }
                }
            }
            if self.drop && inner && out > -2.0 {
                put(&mut p, a, 1.0);
            }
            *to = p.map(|v| (v * cover + 0.5) as u8);
        }
    }
}

/// How much of a pixel is outside of a circle that touches both edges.
fn corner(r: f32, x: f32, y: f32, s: f32) -> f32 {
    ((far(r - x, r - y) - r) * s + 0.5).clamp(0.0, 1.0)
}

// ================= the eyes =================
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eyes {
    /// Where they look, from -1 to 1.
    pub gaze: (f32, f32),
    /// How far they are open, and how high each hops with music.
    pub lid: f32,
    pub hop: [f32; 2],
    pub glad: bool,
    pub tired: bool,
    pub wide: bool,
}

/// As in ui/eyes.css: how wide and high one is, and how far apart.
fn frame(kind: &str, e: &Eyes) -> (f32, f32, f32) {
    let (w, h, gap) = match kind {
        "dots" => (0.7, 0.7, 0.8),
        "round" => (1.5, 1.5, 0.35),
        "shiny" => (1.35, 1.65, 0.4),
        "robot" => (1.15, 1.0, 0.55),
        "cat" => (1.5, 1.2, 0.55),
        "one" => (1.75, 1.75, 0.0),
        "smile" => (1.0, 0.8, 0.65),
        _ => (0.8, 1.3, 0.55),
    };
    if e.tired {
        // Round ones keep their shape and get lids, the others are narrow.
        return match kind { "cat" | "round" | "shiny" | "one" => (w, h, gap), "dots" => (w, 0.3, gap), "robot" => (w, 0.5, gap), "smile" => (w, 0.5, gap), _ => (w, 0.45, gap) };
    }
    if e.glad && matches!(kind, "pill" | "dots" | "robot") {
        return (if kind == "robot" { 1.15 } else { 1.0 }, 0.8, gap);
    }
    if e.wide {
        return match kind { "round" | "shiny" | "one" => (1.75, 1.75, gap), "robot" | "cat" => (1.5, 1.3, gap), "smile" => (1.15, 1.0, gap), "dots" => (0.95, 0.95, gap), _ => (0.95, 1.5, gap) };
    }
    (w, h, gap)
}

/// How wide the two are, in units of their size.
pub fn width(kind: &str) -> f32 {
    let calm = Eyes { gaze: (0.0, 0.0), lid: 1.0, hop: [0.0; 2], glad: false, tired: false, wide: false };
    let (w, _, gap) = frame(kind, &calm);
    if kind == "one" { w } else { 2.0 * w + gap }
}

/// A lid on an eye that is as round as can be, and the line of its edge. `up`
/// is -1 for the upper one and 1 for the lower one, `from` how far from the
/// middle its corners are and `hang` how much its edge is bent towards that
/// side of the eye that is open, or away from it below: parts of half its height.
fn lid_of([l, t, r, b]: [f32; 4], (up, from, hang): (f32, f32, f32)) -> (String, String) {
    let (x, y, half) = ((l + r) / 2.0, (t + b) / 2.0, ((b - t) / 2.0).max(0.1));
    let round = half.min((r - l) / 2.0);
    // Where its corners are on the edge of the eye.
    let out = (from * half - (half - round)).clamp(0.0, round);
    let side = round - (round * round - out * out).max(0.0).sqrt();
    let (l, r, edge) = (l + side, r - side, y + up * from * half);
    // The curve only goes half as far as what bends it.
    let bend = edge - up * 2.0 * hang * half;
    let (cap, end, sweep) = (y + up * (half - round), y + up * half, if up < 0.0 { 1 } else { 0 });
    let (al, ar) = (l - side + round, r + side - round);
    let down = if out > 0.0 { String::new() } else { format!("V{cap}") };
    let back = if out > 0.0 { edge } else { cap };
    (format!("M{l} {edge}{down}A{round} {round} 0 0 {sweep} {al} {end}H{ar}A{round} {round} 0 0 {sweep} {r} {back}V{edge}Q{x} {bend} {l} {edge}z"), format!("M{l} {edge}Q{x} {bend} {r} {edge}"))
}

/// Draws them around this middle; `em` is 10 for the usual size. `own` is the
/// person's color for them, with its lighter one.
pub fn eyes(to: &mut Layer, kind: &'static str, (cx, cy): (f32, f32), em: f32, e: &Eyes, look: &Look, own: Option<(Color, Color)>, faint: f32) {
    let (w, h, gap) = frame(kind, e);
    let plain = matches!(kind, "pill" | "dots" | "round" | "smile");
    let eye = own.filter(|_| plain).map_or(look.ink, |o| o.0).fade(faint);
    let (tint, tint2) = own.filter(|_| !plain).unwrap_or((look.a, look.a2));
    let (tint, tint2, pupil) = (tint.fade(faint), tint2.fade(faint), look.back.fade(faint));
    let (gx, gy) = (e.gaze.0 * em, e.gaze.1 * em);
    let (cx, cy) = (cx + gx * 0.35, cy + gy * 0.25 + if e.glad && matches!(kind, "round" | "shiny" | "one") { 0.12 * em } else { 0.0 });
    let (see_x, see_y) = (gx * 0.22, gy * 0.22);
    let count = if kind == "one" { 1 } else { 2 };
    let arch = kind == "smile" || e.glad && matches!(kind, "pill" | "dots" | "robot");
    for n in 0..count {
        let x = if count == 1 { cx } else { cx + (n as f32 - 0.5) * (w + gap) * em };
        let y = cy - e.hop[n] * em;
        let (hw, hh) = (w * em / 2.0, h * em * e.lid / 2.0);
        let at = [x - hw, y - hh, x + hw, y + hh];
        let one = [0.0, 0.0, 1.0];
        if arch {
            // A smiling eye is an arch; a tired one hangs the other way.
            let wide = 0.28 * em;
            let (l, r, t, b) = (at[0] + wide / 2.0, at[2] - wide / 2.0, at[1] + wide / 2.0, at[3]);
            let color = if kind == "robot" { tint2 } else { eye };
            let (rx, ry) = ((r - l) / 2.0, (b - t).max(0.1));
            let path = if e.tired && kind == "smile" { format!("M{l} {}A{rx} {ry} 0 0 0 {r} {}", at[1], at[1]) } else { format!("M{l} {b}A{rx} {ry} 0 0 1 {r} {b}") };
            to.sign(&path, 1.0, one, Some((color, wide)), None);
            continue;
        }
        // Tired it has a heavy upper lid and looks a little down, glad the lower
        // one is up.
        let round = matches!(kind, "round" | "shiny" | "one");
        let see_y = if !round { see_y } else if e.tired { see_y + 0.16 * em * e.lid } else if e.glad { see_y - 0.10 * em * e.lid } else { see_y };
        match kind {
            "robot" => {
                to.area([at[0] - 0.25 * em, at[1] - 0.25 * em, at[2] + 0.25 * em, at[3] + 0.25 * em], 0.5 * em, tint.fade(0.22));
                to.area(at, 0.26 * em, Ink::Down(vec![(0.0, tint2), (1.0, tint)]));
            }
            "cat" => {
                // Two of the corners are sharp.
                let (l, t, r, b) = (at[0], at[1], at[2], at[3]);
                let corner = |part: f32| ((r - l) * part, (b - t) * part);
                let [(aw, ah), (bw, bh)] = if n == 0 { [corner(0.12), corner(0.85)] } else { [corner(0.85), corner(0.12)] };
                let path = format!("M{} {t}H{}A{bw} {bh} 0 0 1 {r} {}V{}A{aw} {ah} 0 0 1 {} {b}H{}A{bw} {bh} 0 0 1 {l} {}V{}A{aw} {ah} 0 0 1 {} {t}z", l + aw, r - bw, t + bh, b - ah, r - aw, l + bw, b - bh, t + ah, l + aw);
                to.sign(&path, 1.0, one, None, Some(tint2.mix(0.5, tint)));
                to.area([x - 0.15 * em + see_x, y - 0.5 * em * e.lid + see_y, x + 0.15 * em + see_x, y + 0.5 * em * e.lid + see_y], 0.15 * em, Color(0, faint));
            }
            "round" | "one" | "shiny" => {
                to.area(at, 99.0, eye);
                let l = e.lid;
                let ball = |to: &mut Layer, rx: f32, ry: f32, c: Ink| {
                    let (px, py) = (x + see_x, y + see_y);
                    to.area([px - rx * em, py - ry * em * l, px + rx * em, py + ry * em * l], 99.0, c);
                };
                match kind {
                    "round" => ball(to, 0.35, 0.35, pupil.into()),
                    "one" => {
                        ball(to, 0.525, 0.525, Ink::Down(vec![(0.0, tint2), (1.0, tint)]));
                        ball(to, 0.21, 0.21, pupil.into());
                    }
                    _ => {
                        ball(to, 0.525, 0.625, Ink::Down(vec![(0.35, pupil), (1.0, tint2)]));
                        let (px, py) = (x + see_x + 0.18 * em, y + see_y - 0.28 * em * l);
                        to.area([px - 0.21 * em, py - 0.21 * em * l, px + 0.21 * em, py + 0.21 * em * l], 99.0, eye);
                    }
                }
                if e.tired || e.glad {
                    let lid = if kind == "round" { eye } else { tint2 }.mix(0.42, pupil);
                    let (whole, edge) = lid_of(at, if e.tired { (-1.0, 0.04, 0.22) } else { (1.0, 0.52, 0.30) });
                    to.sign(&whole, 1.0, one, None, Some(lid));
                    to.sign(&edge, 1.0, one, Some((pupil, 0.16 * em)), None);
                }
            }
            _ => to.area(at, 0.5 * em, eye),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::WHITE;

    pub fn shape(w: f32, h: f32) -> Shape {
        let look = Look { back: Color(0, 1.0), ink: WHITE, a: Color(0xff7a00, 1.0), a2: Color(0xffa040, 1.0), light: false };
        Shape { w, h, round: 17.0, float: false, thin: false, fill: 1.0, gloss: true, look, rim: None, drop: false }
    }

    #[test]
    fn it_hangs_from_the_edge() {
        let s = shape(190.0, 34.0);
        let (w, h) = s.size(1.0);
        let mut plate = Plate::new(w, h).unwrap();
        s.draw(&mut plate, 1.0, &mut []);
        let p = |x: i32, y: i32| plate.bytes()[((y * w + x) * 4 + 3) as usize];
        // There in the middle and where it flares out, not below its corners.
        assert_eq!((p(108, 0), p(108, 20), p(12, 0), p(12, 9), p(13, 33), p(108, 34)), (255, 255, p(12, 0), p(12, 9), 0, 0));
        assert!(p(12, 0) > 200 && p(4, 9) == 0 && p(1, 0) < 60, "{} {} {}", p(12, 0), p(4, 9), p(1, 0));
    }

    #[test]
    fn the_light_goes_around_once() {
        let s = shape(190.0, 34.0);
        let all = s.around(20.0, 0.0).1;
        // Clockwise: above, right, below, left.
        let at = [(100.0, -4.0), (190.0, 14.0), (100.0, 34.0), (0.0, 14.0)].map(|(x, y)| s.around(x, y).0);
        assert!(at.windows(2).all(|p| p[0] < p[1]) && at[3] < all, "{at:?} {all}");
    }

    #[test]
    fn what_is_kept_is_the_same_picture() {
        // Something that lies on it, with some see-through pixels.
        let mut over = Plate::new(60, 20).unwrap();
        over.pixels().iter_mut().enumerate().for_each(|(i, p)| *p = if i % 3 == 0 { [0; 4] } else { [(i % 200) as u8 / 2, 40, 90, 160] });
        let rim = |how: How, turn: f32| Some(Rim { how, turn, c: Color(0x33aaff, 1.0), c2: Color(0xffffff, 1.0) });
        let light = Look { light: true, ..shape(1.0, 1.0).look };
        let mut cases: Vec<(Shape, f32)> = Vec::new();
        for (w, h, k) in [(190.0, 34.0, 1.25), (412.0, 160.0, 1.0), (120.0, 7.0, 1.5)] {
            for (float, thin, gloss, look) in [(false, false, true, shape(1.0, 1.0).look), (true, false, true, light), (false, true, false, shape(1.0, 1.0).look), (true, false, false, light)] {
                let base = Shape { float, thin, gloss, look, ..shape(w, h) };
                // The same shape for several pictures, with the edge moving and something held over it.
                for (rim, drop) in [(None, false), (None, false), (rim(How::Spin, 0.1), false), (rim(How::Twin, 0.6), true), (rim(How::Pulse, 0.4), false), (rim(How::Flash, 0.9), false), (None, true)] {
                    cases.push((Shape { rim, drop, ..base.clone() }, k));
                }
            }
        }
        let mut body = Body::default();
        for (n, (s, k)) in cases.iter().enumerate() {
            let (w, h) = s.size(*k);
            let (mut plain, mut kept) = (Plate::new(w, h).unwrap(), Plate::new(w, h).unwrap());
            let mut a = [Over { plate: &mut over, at: (20, 3), alpha: 0.8, clip: [0, 0, w, h] }];
            s.draw(&mut plain, *k, &mut a);
            let mut b = [Over { plate: &mut over, at: (20, 3), alpha: 0.8, clip: [0, 0, w, h] }];
            s.draw_kept(&mut kept, *k, &mut b, &mut body);
            assert!(plain.bytes() == kept.bytes(), "picture {n} differs");
        }
    }

    const KINDS: [&str; 8] = ["pill", "dots", "round", "shiny", "robot", "cat", "one", "smile"];

    fn drawn(k: f32, list: &[(&'static str, (f32, f32), Eyes)], (w, h): (f32, f32)) -> Plate {
        let plate = Plate::new((w * k) as i32, (h * k) as i32).unwrap();
        let to = windows_numerics::Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 };
        let mut layer = Layer::new(&[]);
        let own = Some((Color(0xffd60a, 1.0), Color(0xffe680, 1.0)));
        for (kind, at, e) in list {
            eyes(&mut layer, kind, *at, 10.0, e, &shape(1.0, 1.0).look, own, 1.0);
        }
        plate.draw(|d| { unsafe { d.SetTransform(&to) }; layer.run(d, &to) }).unwrap();
        plate
    }

    fn state(tired: bool, glad: bool, lid: f32) -> Eyes {
        Eyes { gaze: (0.0, 0.0), lid, hop: [0.0; 2], glad, tired, wide: false }
    }

    #[test]
    fn no_eye_is_cut_off() {
        let all = KINDS.into_iter().filter(|k| *k != "smile").map(|k| (k, true)).chain(["round", "shiny", "one"].map(|k| (k, false)));
        for (kind, tired) in all {
            let plate = drawn(8.0, &[(kind, (30.0, 15.0), state(tired, !tired, 1.0))], (60.0, 30.0));
            let (bytes, wide) = (plate.bytes(), plate.width as usize);
            let rows: Vec<usize> = bytes.chunks_exact(wide * 4).map(|r| r.chunks_exact(4).filter(|p| p[3] > 200).count()).filter(|n| *n > 0).collect();
            // It begins and ends round, as wide above as below.
            assert!(rows[1] * 10 < rows.iter().max().unwrap() * 9 && rows[1].abs_diff(rows[rows.len() - 2]) <= 24, "{kind} {rows:?}");
        }
    }

    /// All of them, to look at.
    #[test]
    #[ignore]
    fn all_eyes() {
        let states = [state(false, false, 1.0), state(true, false, 1.0), state(true, false, 0.4), state(false, true, 1.0)];
        let list: Vec<_> = KINDS.iter().enumerate().flat_map(|(i, kind)| states.iter().enumerate().map(move |(j, e)| (*kind, (30.0 + 56.0 * i as f32, 18.0 + 30.0 * j as f32), Eyes { ..*e }))).collect();
        for k in [1.0, 4.0] {
            let plate = drawn(k, &list, (450.0, 126.0));
            std::fs::write(format!("{}/eyes{k}.bin", std::env::var("GB_OUT").unwrap()), plate.bytes()).unwrap();
        }
    }
}
