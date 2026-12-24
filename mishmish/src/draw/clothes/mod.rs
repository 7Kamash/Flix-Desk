//! What it wears. Each piece is drawn over the part it is on, and turns with
//! that: hats and glasses with the head, shirts with the trunk, sleeves with
//! the arms.
mod back;
mod bands;
mod below;
mod coats;
mod caps;
mod boots;
mod eyewear;
mod feet;
mod hands;
mod hats;
mod held;
mod jackets;
mod last;
mod necks;
mod prints;
mod shirts;
mod slippers;
mod socks;
mod tops;
mod treads;
mod umbrellas;

use super::painter::{placed, point, stepped, Doll, Painter, Shadow};
use crate::body::figure::{Part, Piece, Solid};
use crate::body::pose::Pose;
use crate::body::shape::{Ball, Limb};
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{bounds, mix, v, V2, V3};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

const WHITE: Rgb = hex(0xFFFFFF);
const METAL: Rgb = hex(0xC4C8D0);

/// Who wears it, and how it is seen.
struct Dress<'a> {
    doll: &'a Doll,
    pose: &'a Pose,
    light: V3,
    view: &'a Matrix3x2,
    /// How many pixels a unit has.
    fine: f32,
    /// The color of its shadow on the fur.
    deep: Rgb,
}

impl Dress<'_> {
    /// What is round is drawn in layers, each a little lighter: so many that
    /// one doesn't see where they end.
    fn layers(&self) -> usize {
        (self.fine * 2.2 + 3.0).clamp(5.0, 20.0) as usize
    }

    /// What a hem lies on.
    fn below(&self) -> Rgb {
        if self.doll.look.clothes.trousers.is_on() { self.doll.dye.worn.trousers[0].at(0.0).times(0.75) } else { self.deep }
    }
}

/// Stitches along something knitted, `wide` being half of it.
fn stitches(limb: &Limb, wide: f32, (from, to): (f32, f32), every: f32) -> Vec<Vec<V2>> {
    let count = (limb.long() * (to - from) / every) as usize;
    (0..count).map(|i| {
        let (p, way) = limb.at(mix(from, to, (i as f32 + 0.5) / count as f32));
        let (side, back) = (way.side() * (wide * 0.84), way * (every * 0.62));
        vec![p + side - back, p + side * 0.5 + back * 0.2, p + back, p - side * 0.5 + back * 0.2, p - side - back]
    }).collect()
}

/// Lines along a limb, side by side, as ribs are.
fn ribs(limb: &Limb, wide: f32, (from, to): (f32, f32), count: usize, off: f32) -> Vec<Vec<V2>> {
    (0..count).map(|i| {
        let across = ((i as f32 + off) / count as f32 * 2.0 - 1.0) * wide;
        [from, (from + to) * 0.5, to].map(|t| { let (p, way) = limb.at(t); p + way.side() * across }).to_vec()
    }).collect()
}

impl Painter {
    /// Draws a piece of clothes, and says whether it is one.
    pub(super) fn worn(&mut self, doll: &Doll, piece: &Piece, pose: &Pose, shadows: &[Shadow], light: V3, view: &Matrix3x2) -> Result<bool> {
        let fine = (view.M11 * view.M22 - view.M12 * view.M21).abs().sqrt();
        let d = &Dress { doll, pose, light, view, fine, deep: doll.dye.fur.at(0.0) };
        match (&piece.solid, piece.part) {
            (Solid::Ball(b), Part::Hat(i)) => self.hat(d, b, i == 1)?,
            (Solid::Ball(b), Part::Glasses) => self.glasses(d, b)?,
            (Solid::Ball(b), Part::Shirt) => self.shirt(d, b, shadows)?,
            (Solid::Ball(b), Part::Jacket) => self.jacket(d, b, shadows)?,
            (Solid::Ball(b), Part::Tie) => self.tie(d, b)?,
            (Solid::Ball(b), Part::Necklace) => self.necklace(d, b)?,
            (Solid::Ball(b), Part::Back(layer)) => self.back(d, b, layer)?,
            (Solid::Ball(b), Part::Hips) => self.hips(d, b)?,
            (Solid::Ball(b), Part::Scarf) => self.scarf(d, b)?,
            (_, Part::Bow) => self.bows(d)?,
            (Solid::Limb(l), Part::Sleeve(_)) => self.sleeve(d, l)?,
            (Solid::Limb(l), Part::Trouser(i)) => self.trouser(d, l, i)?,
            (Solid::Hand(h), Part::Hand(_)) if doll.look.clothes.gloves.is_on() => self.glove(d, h)?,
            (Solid::Hand(h), Part::Cuff(i)) => self.cuff(d, h, i)?,
            (Solid::Hand(h), Part::Umbrella) => self.umbrella(d, h)?,
            (Solid::Hand(h), Part::Held) => self.held(d, h)?,
            (Solid::Foot(f), Part::Sock(i)) => self.sock(d, f, i)?,
            (Solid::Foot(f), _) if doll.look.clothes.shoes.is_on() => self.shoe(d, f)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Fills cloth that goes around something: lightest where the light is. All
    /// of it is between `low` and `high`.
    fn lay(&mut self, shape: &ID2D1PathGeometry1, (low, high): (V2, V2), ramp: &Ramp, d: &Dress) -> Result<()> {
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5);
        let brush = self.brush_at(middle + half.times(d.light.flat()) * 0.62, half * 1.62, v(0.0, 0.0), &[(0.0, ramp.at(0.76), 1.0), (0.30, ramp.at(0.62), 1.0), (0.64, ramp.at(0.42), 1.0), (1.0, ramp.at(0.16), 1.0)])?;
        unsafe { self.dc.FillGeometry(shape, &brush, None) };
        Ok(())
    }

    fn outlined(&self, shape: &ID2D1PathGeometry1, ramp: &Ramp) {
        unsafe { self.dc.DrawGeometry(shape, self.ink(ramp.at(0.0), 0.60), 1.0, &self.round) };
    }

    /// A whole piece, with a dark line around it.
    fn cloth(&mut self, points: &[V2], ramp: &Ramp, d: &Dress) -> Result<ID2D1PathGeometry1> {
        let shape = self.corners(points, true)?;
        self.outlined(&shape, ramp);
        self.lay(&shape, bounds(points), ramp, d)?;
        Ok(shape)
    }

    /// Something sewn on that, in the light of all of it.
    fn sewn(&mut self, points: &[V2], all: (V2, V2), ramp: &Ramp, d: &Dress) -> Result<()> {
        let shape = self.corners(points, true)?;
        self.outlined(&shape, ramp);
        self.lay(&shape, all, ramp, d)
    }

    /// Many thin lines at once.
    pub(super) fn threads(&self, lines: &[Vec<V2>], color: Rgb, alpha: f32, wide: f32) -> Result<()> {
        if !lines.iter().any(|l| l.len() > 1) {
            return Ok(());
        }
        let all = self.path(|sink| for line in lines.iter().filter(|l| l.len() > 1) {
            unsafe {
                sink.BeginFigure(point(line[0]), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLines(&line[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
            }
        })?;
        unsafe { self.dc.DrawGeometry(&all, self.ink(color, alpha), wide, &self.round) };
        Ok(())
    }

    /// The shadow of an edge on what is `below` it: only on that ball, not on
    /// what is behind it.
    fn cast(&self, edge: &[V2], below: f32, wide: f32, color: Rgb, on: &Ball) -> Result<()> {
        let line: Vec<V2> = edge.iter().map(|p| *p + v(-0.4, below)).filter(|p| { let u = *p - on.middle; v(u.x / on.half.x, u.y / on.half.y).len() < 0.97 }).collect();
        for (by, dark) in [(6.4, 0.08), (4.2, 0.10), (2.2, 0.14)] {
            self.threads(std::slice::from_ref(&line), color, dark, by * wide)?;
        }
        Ok(())
    }

    /// Something long and soft on cloth, as a fold or the shadow of an arm:
    /// `half` as long and as wide as it is.
    fn soft(&mut self, (from, to): (V2, V2), half: V2, color: Rgb, alpha: f32, d: &Dress) -> Result<()> {
        let way = to - from;
        unsafe { self.dc.SetTransform(&placed(from.to(to, 0.5), way.y.atan2(way.x), v(1.0, 1.0), d.view)) };
        let a = stepped(alpha * 2.0) * 0.5;
        self.glow(v(0.0, 0.0), half, &[(0.0, color, a), (0.42, color, a * 0.80), (0.74, color, a * 0.30), (1.0, color, 0.0)])?;
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Cloth around a limb, from one place along it to another. `fat` is how
    /// thick it is there.
    fn tube(&mut self, limb: &Limb, (from, to): (f32, f32), fat: &dyn Fn(f32) -> f32, ramp: &Ramp, d: &Dress) -> Result<()> {
        // Each is smaller than the one below it, and nearer to the light.
        let side = (limb.at(to).0 - limb.at(from).0).unit().side();
        let light = side * d.light.flat().dot(side);
        // Round where the limb is.
        let wide = |t: f32, wide: f32| if t < 0.0 { wide * (1.0 + fat(0.0) / limb.width(0.0).max(0.1)) } else { wide + fat(t) };
        let layers = d.layers();
        for i in 0..layers {
            let k = i as f32 / (layers - 1) as f32;
            let shape = self.corners(&limb.edge_by(from, to, |t, w| wide(t, w) * (1.0 - 0.82 * k)), true)?;
            if i == 0 {
                self.outlined(&shape, ramp);
            }
            unsafe {
                self.dc.SetTransform(&placed(light * (limb.width(0.4) * 0.52 * k), 0.0, v(1.0, 1.0), d.view));
                self.dc.FillGeometry(&shape, self.ink(ramp.at(mix(0.14, 0.70, k.powf(0.8))), 1.0), None);
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Something thick and round along a line.
    fn cord(&mut self, points: &[V2], wide: f32, ramp: &Ramp, d: &Dress, ends: bool) -> Result<()> {
        let line = self.through(points, false)?;
        let layers = d.layers();
        for i in 0..layers {
            let k = i as f32 / (layers - 1) as f32;
            unsafe {
                self.dc.SetTransform(&placed(d.light.flat() * (wide * 0.38 * k), 0.0, v(1.0, 1.0), d.view));
                let ink = self.ink(ramp.at(mix(0.10, 0.72, k.powf(0.8))), 1.0);
                let wide = wide * (1.0 - 0.80 * k);
                if ends { self.dc.DrawGeometry(&line, ink, wide, &self.round) } else { self.dc.DrawGeometry(&line, ink, wide, None) }
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// `seen` is how much of it is turned to you.
    fn button(&mut self, at: V2, seen: f32, r: f32, color: Rgb) -> Result<()> {
        if seen <= 0.08 {
            return Ok(());
        }
        let ramp = Ramp::of(color);
        self.glow(at + v(-0.15, 0.35), v(seen.max(0.3) + 0.2, 1.2) * r, &[(0.0, hex(0x1A1418), 0.40), (0.7, hex(0x1A1418), 0.30), (1.0, hex(0x1A1418), 0.0)])?;
        self.glow_from(at, v(seen.max(0.3), 1.0) * r, v(0.3, -0.4), &[(0.0, ramp.at(0.92), 1.0), (0.55, ramp.at(0.55), 1.0), (1.0, ramp.at(0.14), 1.0)])
    }
}
