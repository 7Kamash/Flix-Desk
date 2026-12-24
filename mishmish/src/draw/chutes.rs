//! What carries it down when it falls from high up. Its shorts are white, with
//! hearts, and then they lie on its head; the others are in `sails` and in
//! `flyers`.
use super::coat::{dyed, LIGHT};
use super::painter::{placed, Painter};
use super::things::HEART;
use crate::body::chutes::lies;
use crate::body::figure::figure;
use crate::body::motion::{Chute, Sight};
use crate::body::wear::tall;
use crate::clothes::{ChuteKind, Kind, Wear};
use crate::color::{hex, rgb, Ramp, Rgb};
use crate::geom::{mix, smooth, v, V2};
use crate::look::Look;
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

/// The left half, from the end of the waistband up along its side, around the
/// hem of the leg, and down again to where both legs meet. Full of air, and as
/// a strip in the wind, both from between the hands; and on the head, from
/// between the feet.
const OPEN: [V2; 7] = [v(-41.0, 0.0), v(-59.0, -28.0), v(-65.0, -60.0), v(-60.0, -93.0), v(-19.0, -108.0), v(-8.0, -89.0), v(0.0, -71.0)];
const STRIP: [V2; 7] = [v(-15.0, -1.0), v(-12.0, -30.0), v(-10.0, -60.0), v(-13.0, -94.0), v(-4.0, -100.0), v(-2.0, -88.0), v(0.0, -78.0)];
const WORN: [V2; 7] = [v(-29.5, -66.0), v(-32.0, -80.0), v(-38.0, -90.0), v(-57.0, -73.0), v(-63.0, -86.0), v(-37.0, -107.0), v(0.0, -106.0)];
/// The hearts on it, open and on the head, and how large each is.
const HEARTS: [(V2, V2, f32); 10] = [
    (v(-45.0, -28.0), v(-19.0, -77.0), 5.0),
    (v(-24.0, -50.0), v(-9.0, -91.0), 4.4),
    (v(-49.0, -58.0), v(-45.0, -90.0), 4.6),
    (v(-33.0, -82.0), v(-55.0, -82.0), 5.0),
    (v(-3.0, -54.0), v(3.0, -99.0), 4.6),
    (v(21.0, -47.0), v(12.0, -78.0), 5.0),
    (v(47.0, -33.0), v(23.0, -92.0), 4.4),
    (v(45.0, -62.0), v(45.0, -92.0), 5.0),
    (v(28.0, -78.0), v(54.0, -81.0), 4.4),
    (v(42.0, -87.0), v(36.0, -100.0), 4.0),
];

/// One of them, as it is just now.
pub(super) struct Flight<'a> {
    pub c: &'a Chute,
    pub s: &'a Sight,
    pub look: &'a Look,
    /// Its two colors, and each of them from its shadow to its light.
    pub dye: [Rgb; 2],
    pub paint: [Ramp; 2],
    /// The middle of each hand, from between its feet.
    pub hands: [V2; 2],
    /// Whether what is in front of the creature is drawn, or what is behind.
    pub ahead: bool,
    pub view: &'a Matrix3x2,
    /// The same, leaning as the creature does.
    pub whole: Matrix3x2,
    /// How far it is open, and how much smaller it is before that.
    pub open: f32,
    /// How long ago it came down, and something went wrong; 0 is not yet.
    pub down: f32,
    pub failed: f32,
    /// Of cloth that comes down over the head: how much it lies on that, how
    /// much it is lifted again, and how far it is put away.
    pub on: f32,
    pub lifts: f32,
    pub away: f32,
}

impl Flight<'_> {
    /// Between its hands, or at the one that found it.
    pub fn middle(&self) -> V2 {
        self.hands[1].to((self.hands[0] + self.hands[1]) * 0.5, self.c.held)
    }

    /// How much of what is loose is blown to a side, so far from its hands.
    pub fn flutter(&self, far: f32) -> f32 {
        (far * -0.075 + self.s.clock * 27.0).sin() * far * 0.075
    }

    /// How much more a hat makes of its head.
    pub fn higher(&self) -> f32 {
        1.0 + (tall(self.look).min(58.0) - 27.0).max(0.0) / 40.0
    }

    /// From its place on the head at rest to where that is now.
    pub fn head(&self) -> V2 {
        self.s.pose.nod + v(0.0, -self.s.pose.up)
    }

    /// Cloth is behind the creature, and in front of it once it comes down over
    /// its head, until it is put away.
    pub fn is_cloth_here(&self) -> bool {
        self.ahead == (self.c.down.is_some() && self.away < 0.42) && self.away < 1.0 && self.c.out > 0.0
    }

    /// As cloth is put away it gets small, on the way to its back.
    pub fn put_by(&self) -> Matrix3x2 {
        if self.away <= 0.0 {
            return self.whole;
        }
        let small = mix(1.0, 0.30, self.away);
        let from = v(0.0, -88.0);
        let to = from.to(self.hands[1], smooth(0.10, 0.80, self.away)) + v(0.0, -26.0 * (self.away * std::f32::consts::PI).sin());
        Matrix3x2 { M31: -from.x, M32: -from.y, ..Matrix3x2::identity() } * placed(to, 0.7 * self.away, v(small, small), &self.whole)
    }
}

/// More places on a soft line through these.
pub(super) fn soft(points: &[V2]) -> Vec<V2> {
    const STEPS: usize = 7;
    let last = points.len() as i32 - 1;
    let at = |i: i32| points[i.clamp(0, last) as usize];
    (0..last).flat_map(|i| (0..STEPS).map(move |k| (i, k as f32 / STEPS as f32))).map(|(i, s)| {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let (s2, s3) = (s * s, s * s * s);
        b * (2.0 * s3 - 3.0 * s2 + 1.0) + (c - a) * (0.5 * (s3 - 2.0 * s2 + s)) + c * (3.0 * s2 - 2.0 * s3) + (d - b) * (0.5 * (s3 - s2))
    }).chain([at(last)]).collect()
}

impl Painter {
    /// What of it is in front of the creature, or behind that.
    pub(super) fn chute(&mut self, chute: &Chute, s: &Sight, look: &Look, ahead: bool, view: &Matrix3x2) -> Result<()> {
        let body = figure(look, &s.pose);
        let (Some(left), Some(right)) = (body.hand(0), body.hand(1)) else { return Ok(()) };
        // Without a choice it has the usual colors, whichever it is.
        let own = &look.clothes.chute;
        let dye = if own.kind == chute.kind { dyed(own) } else { dyed(&Wear::of(chute.kind)) }.map(|c| c.unwrap_or(hex(0xF4F5F8)));
        let t = chute.down.unwrap_or(0.0);
        let cloth = lies(chute.kind);
        let f = &Flight {
            c: chute,
            s,
            look,
            dye,
            paint: dye.map(Ramp::of),
            hands: [left, right],
            ahead,
            view,
            whole: placed(v(0.0, 0.0), s.pose.lean, s.pose.size, view),
            open: chute.open.clamp(0.0, 1.14),
            down: t,
            failed: chute.failed.unwrap_or(0.0),
            on: if cloth { smooth(0.0, 0.42, t) } else { 0.0 },
            lifts: if cloth { smooth(1.25, 1.50, t) } else { 0.0 },
            away: if cloth { smooth(1.85, 2.35, t) } else { 0.0 },
        };
        match chute.kind {
            ChuteKind::None | ChuteKind::Shorts => self.shorts(f),
            ChuteKind::Round => self.parachute(f),
            ChuteKind::Glider => self.glider(f),
            ChuteKind::Kite => self.kite(f),
            ChuteKind::Umbrella => self.parasol(f),
            ChuteKind::Blanket => self.blanket(f),
            ChuteKind::Leaf => self.leaf(f),
            ChuteKind::Balloons => self.balloons(f),
            ChuteKind::Bubble => self.around_it(f),
            ChuteKind::Cloud => self.sky(f),
            ChuteKind::Carpet => self.carpet(f),
            ChuteKind::Jetpack => self.jets(f),
            ChuteKind::Propeller => self.blades(f),
            ChuteKind::Birds => self.birds(f),
        }
    }

    /// Fills something full of air: lightest where the light is. All of it is
    /// between `low` and `high`.
    pub(super) fn airy(&mut self, shape: &ID2D1PathGeometry1, (low, high): (V2, V2), ramp: &Ramp) -> Result<()> {
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5);
        let brush = self.brush_at(middle + half.times(LIGHT.flat()) * 0.66, half * 1.66, v(0.0, 0.0), &[(0.0, ramp.at(0.86), 1.0), (0.32, ramp.at(0.66), 1.0), (0.66, ramp.at(0.46), 1.0), (1.0, ramp.at(0.18), 1.0)])?;
        unsafe { self.dc.FillGeometry(shape, &brush, None) };
        Ok(())
    }

    fn shorts(&mut self, f: &Flight) -> Result<()> {
        // In front of the head once they come down over it.
        if !f.is_cloth_here() {
            return Ok(());
        }
        let Flight { c: shorts, s, ahead, open, on, lifts, .. } = *f;
        let ([left, right], [cloth, red]) = (f.hands, f.dye);
        // White gets violet shadows, and another color its own.
        let shade = cloth.times(0.83).to(rgb(0.80, 0.45, 0.85), 0.15);
        let inside = cloth.times(0.63).to(rgb(0.64, 0.0, 0.68), 0.12);
        let edge = cloth.times(0.48).to(rgb(0.47, 0.01, 0.46), 0.18);
        let hearts = if Rgb::read(ChuteKind::Shorts.usual().1) == Some(red) { HEART } else { red.to(hex(0xFFFFFF), 0.16) };
        // From the one hand that found them to between both.
        let middle = f.middle();
        let flutter = |p: V2, more: f32| v((p.y * 0.075 + s.clock * 27.0).sin() * p.y * more, 0.0);
        let turn = -0.45 * shorts.swing;
        // The hat goes with the head.
        let higher = f.higher();
        let point = |n: usize, side: f32| {
            let strip = (STRIP[n] + flutter(STRIP[n], 0.075)).times(v(1.0, shorts.out));
            let mut full = OPEN[n] + v(1.6, 0.8) * (s.clock * 9.0 + n as f32 * 1.9 + side).sin();
            if n == 0 {
                full = v(-(right - left).len() * 0.5, 0.0);
            }
            let air = middle + strip.to(full, open).times(v(-side, 1.0)).turned(turn);
            let lies = v(WORN[n].x + 1.2 * (s.clock * 3.0 + n as f32).sin() * (n == 3 || n == 4) as u8 as f32, if n == 0 { WORN[n].y } else { -66.0 + (WORN[n].y + 66.0) * higher });
            let lies = lies + v(0.0, -if n == 0 { 13.0 } else { 9.0 } * lifts - s.pose.up) + s.pose.nod;
            air.to(lies.times(v(-side, 1.0)), on)
        };
        let ends = [point(0, -1.0), point(0, 1.0)];
        // The band goes over the head, and later around it in front.
        let high = mix(mix(-3.0, -37.0, open.min(1.0)) + (left + right).y * 0.5 * shorts.held + right.y * (1.0 - shorts.held), -60.5 - 17.0 * lifts - s.pose.up + s.pose.nod.y, on);
        let top = v((ends[0].x + ends[1].x) * 0.5, high);
        let band: Vec<V2> = (0..=16).map(|i| {
            let k = i as f32 / 16.0;
            let flat = ends[0].to(ends[1], k);
            flat + (top - (ends[0] + ends[1]) * 0.5) * (1.0 - (k * 2.0 - 1.0).powi(2)).max(0.0).powf(0.62)
        }).collect();

        let whole = f.put_by();
        unsafe { self.dc.SetTransform(&whole) };

        if !ahead && shorts.down.is_none() && open > 0.05 {
            // One sees into them from below.
            let low = (left + right) * 0.5 + v(0.0, -8.0 * open);
            let back = (0..=12).rev().map(|i| { let k = i as f32 / 12.0; ends[0].to(ends[1], k) + (low - (ends[0] + ends[1]) * 0.5) * (1.0 - (k * 2.0 - 1.0).powi(2)) });
            let back_side = self.corners(&band.iter().copied().chain(back).collect::<Vec<_>>(), true)?;
            unsafe { self.dc.FillGeometry(&back_side, self.ink(inside, 1.0), None) };
        }
        let half = |side: f32| {
            let p: Vec<V2> = (0..7).map(|n| point(n, side)).collect();
            let hem = (p[3] + p[4]) * 0.5 + (p[4] - p[3]).unit().side() * (side * 2.4);
            (soft(&p[0..4]), soft(&[p[3], hem, p[4]]), soft(&p[4..7]))
        };
        let (a, b) = (half(-1.0), half(1.0));
        let around: Vec<V2> = a.0.iter().chain(&a.1).chain(&a.2).copied().chain(b.2.iter().rev().chain(b.1.iter().rev()).chain(b.0.iter().rev()).copied()).chain(band.iter().rev().copied()).collect();
        let shape = self.corners(&around, true)?;
        let (low, high) = crate::geom::bounds(&around);
        let light = self.along(v(high.x, low.y + (high.y - low.y) * 0.2), v(low.x, high.y), &Matrix3x2::identity(), &[(0.0, cloth, 1.0), (0.45, cloth.to(shade, 0.12), 1.0), (0.80, cloth.to(shade, 0.55), 1.0), (1.0, shade, 1.0)])?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(edge, 1.0), 2.2, &self.round);
            self.dc.FillGeometry(&shape, &light, None);
        }
        // Folds, from the band to where the legs meet and to their hems.
        for (k, side, n, by) in [(0.30f32, -1.0f32, 4usize, 0.55f32), (0.70, 1.0, 4, 0.55), (0.12, -1.0, 3, 0.62), (0.88, 1.0, 3, 0.62), (0.5, -1.0, 6, 0.96)] {
            let dark = if n == 6 { 0.85 } else { 0.55 * (1.0 - on) * open.min(1.0) };
            if dark < 0.02 {
                continue;
            }
            let from = band[(k * 16.0) as usize];
            let to = point(n, side);
            let line = [from, from.to(to, by * 0.5) + v(side * 2.6, 0.0), from.to(to, by)];
            let line = self.through(&line, false)?;
            unsafe { self.dc.DrawGeometry(&line, self.ink(shade.times(0.93), dark), if n == 6 { 0.9 } else { 1.5 }, &self.round) };
        }
        let heart = self.heart_line()?;
        for (n, (air, worn, r)) in HEARTS.into_iter().enumerate() {
            let strip = v(air.x * 0.2, air.y) + flutter(air, 0.075);
            let at = middle + strip.times(v(1.0, shorts.out)).to(air, open).turned(turn);
            let worn = v(worn.x, -66.0 + (worn.y + 66.0) * higher - 9.0 * lifts - s.pose.up) + s.pose.nod;
            let r = r * mix(mix(0.42, 1.0, open.min(1.0)), 0.78, on);
            unsafe {
                self.dc.SetTransform(&placed(at.to(worn, on), 0.35 * (n as f32 * 2.1).sin(), v(r * mix(0.6, 1.0, open.min(1.0)), r), &whole));
                self.dc.FillGeometry(&heart, self.ink(hearts, 1.0), None);
            }
        }
        unsafe { self.dc.SetTransform(&whole) };
        // The hems, and the band with its rubber.
        for hem in [&a.1, &b.1] {
            let line = self.corners(hem, false)?;
            unsafe {
                self.dc.DrawGeometry(&line, self.ink(edge, 1.0), 4.4, &self.round);
                self.dc.DrawGeometry(&line, self.ink(red, 1.0), 3.0, &self.round);
            }
        }
        let line = self.corners(&band, false)?;
        unsafe {
            self.dc.DrawGeometry(&line, self.ink(edge, 1.0), 8.6, &self.round);
            self.dc.DrawGeometry(&line, self.ink(red, 1.0), 7.0, &self.round);
        }
        for off in [-1.9, 1.9] {
            let line: Vec<V2> = band.iter().map(|p| *p + v(0.0, off)).collect();
            let line = self.corners(&line[1..16], false)?;
            unsafe { self.dc.DrawGeometry(&line, self.ink(red.to(cloth, 0.65), 1.0), 0.9, &self.round) };
        }
        Ok(())
    }
}
