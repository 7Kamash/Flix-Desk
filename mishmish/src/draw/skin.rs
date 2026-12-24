//! What has no fur: the hands and the feet.
use super::coat::{lit, Dye};
use super::painter::{placed, Painter};
use crate::body::figure::{Hand, Sole};
use crate::color::Ramp;
use crate::geom::{mix, v, v3, V2, V3};
use windows::core::Result;
use windows_numerics::Matrix3x2;

impl Painter {
    /// A small soft ball of skin, `turn` being how it lies. `dim` is how much
    /// less light it has than in the open.
    fn bulb(&mut self, ramp: &Ramp, at: V2, half: V2, turn: f32, dim: f32, light: V3, view: &Matrix3x2) -> Result<()> {
        unsafe { self.dc.SetTransform(&placed(at, turn, v(1.0, 1.0), view)) };
        let to = light.flat().turned(-turn);
        let tone = |n: f32| {
            // From its lightest place to the edge on the other side.
            let flat = light.flat().unit() * (1.0 - n * 2.0) * n.max(0.6);
            ramp.at((lit(v3(flat.x, flat.y, (1.0 - flat.len().powi(2)).max(0.0).sqrt()), light) - dim).clamp(0.0, 1.0))
        };
        // A dark line around it, which only shows where it lies on another.
        self.glow(v(0.0, 0.0), half + v(0.45, 0.45), &[(0.0, ramp.at(0.0), 0.42), (0.88, ramp.at(0.0), 0.42), (1.0, ramp.at(0.0), 0.0)])?;
        self.glow_from(v(0.0, 0.0), half, to * 0.42, &[(0.0, tone(0.0), 1.0), (0.45, tone(0.42), 1.0), (0.80, tone(0.78), 1.0), (1.0, tone(1.0), 1.0)])
    }

    /// The fingers in one, and the thumb.
    pub(super) fn hand(&mut self, dye: &Dye, h: &Hand, light: V3, view: &Matrix3x2) -> Result<()> {
        let way = h.way.unit();
        let long = h.way.len().max(0.6);
        // Down is to the fingers.
        let turn = way.y.atan2(way.x) - std::f32::consts::FRAC_PI_2;
        let by = h.size;
        let on = |x: f32, y: f32| h.at + (-way.side()) * (x * by) + way * (y * long * by);
        let (side, seen) = (-h.thumb.signum(), h.thumb.abs());
        self.bulb(&dye.hands, on(-side * 1.0 * seen, 3.0), v(4.7, 5.5 * long) * by, turn, 0.31, light, view)?;
        self.bulb(&dye.hands, on(side * mix(1.2, 4.1, seen), 2.0), v(2.1, 3.3 * long) * by, turn - side * 0.20 * seen, 0.30, light, view)
    }

    /// The toes, and the sole when it is stretched towards you.
    pub(super) fn foot(&mut self, dye: &Dye, f: &Sole, light: V3, view: &Matrix3x2) -> Result<()> {
        let ((s, c), up) = (f.turn.sin_cos(), f.sole);
        // Larger from its lower edge on.
        let view = &placed(f.at, 0.0, v(f.size, f.size), view);
        let f = &Sole { at: v(0.0, 0.0), ..*f };
        // From above to its other end, seen from any side.
        let wide = ((9.4 * c).powi(2) + (8.6 * s).powi(2)).sqrt();
        let high = mix(3.6 + 0.9 * s.abs(), 8.0, up);
        let middle = f.at + v(1.4 * s, mix(-high, -7.6, up));
        self.bulb(&dye.feet, middle, v(wide, high), 0.0, 0.40 - 0.16 * up, light, view)?;
        let mut toes: Vec<(V2, f32, V2)> = [(-6.5f32, 3.0f32), (-0.4, 3.25), (6.1, 3.5)].iter().map(|(x, r)| {
            // The large one is on the inside.
            let (x, z) = (-f.side * x, 8.4 - 0.05 * x * x);
            let (across, depth) = (x * c + z * s, z * c - x * s);
            let high = mix(-r * 0.96, -13.6 + 0.045 * x * x, up);
            (f.at + v(across, high), depth, v(*r, *r * mix(0.96, 1.0, up)))
        }).collect();
        toes.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (at, _, half) in toes.into_iter().filter(|t| t.1 > -4.0) {
            self.bulb(&dye.feet, at, half, 0.0, 0.34 - 0.10 * up, light, view)?;
        }
        Ok(())
    }
}
