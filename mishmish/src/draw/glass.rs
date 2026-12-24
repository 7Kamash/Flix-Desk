//! What is seen on the glass of the screen when it knocks there: a flash,
//! waves that run off from its hand, and cracks that heal again.
use super::painter::{point, stepped, Painter};
use super::props::borne;
use crate::body::figure::{figure, HEAD};
use crate::body::motion::Sight;
use crate::body::moves::{long, show, KNOCKS};
use crate::color::{hex, Rgb};
use crate::geom::{mix, smooth, v, Dice, V2};
use crate::look::Look;
use crate::wish::Show;
use std::f32::consts::TAU;
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::D2D1_ELLIPSE;
use windows_numerics::Matrix3x2;

const LIGHT: Rgb = hex(0xF4FBFF);
const DARK: Rgb = hex(0x35597A);
/// Where the later ones hit, seen from the first, and how far the cracks are
/// after each.
const HITS: [(V2, f32); 3] = [(v(0.0, 0.0), 0.36), (v(5.0, -4.0), 0.64), (v(-3.0, 2.0), 1.0)];
/// How far the waves run, in units.
pub const WAVES: f32 = 96.0;

/// The cracks from the middle outwards, each a line of points, and those
/// across from one to the next. They are the same every time.
fn cracks() -> (Vec<Vec<V2>>, Vec<[V2; 3]>) {
    let mut dice = Dice::new(29);
    const RAYS: usize = 11;
    let rays: Vec<Vec<V2>> = (0..RAYS).map(|i| {
        let mut way = (i as f32 + 0.62 * dice.about()) / RAYS as f32 * TAU;
        let far = dice.between(26.0, 44.0) + if i % 3 == 0 { 20.0 } else { 0.0 };
        let mut at = v(0.0, 0.0);
        let mut line = vec![at];
        for _ in 0..5 {
            way += 0.34 * dice.about();
            let (sin, cos) = way.sin_cos();
            at += v(cos, sin) * (far / 5.0 * dice.between(0.7, 1.3));
            line.push(at);
        }
        line
    }).collect();
    let across = (0..RAYS).flat_map(|i| [(i, 1usize), (i, 2), (i, 3)]).filter(|(i, n)| (i * 7 + n * 5) % 11 < [0, 9, 6, 4][*n]).map(|(i, n)| {
        let (a, b) = (rays[i][n], rays[(i + 1) % RAYS][n]);
        [a, (a + b) * 0.5 * dice.between(0.86, 0.97), b]
    }).collect();
    (rays, across)
}

impl Painter {
    /// `t` seconds after it began with that.
    pub(super) fn knocks(&mut self, t: f32, s: &Sight, look: &Look, view: &Matrix3x2) -> Result<()> {
        // Its hand moves on, but what it did to the glass stays there.
        let hits = show(Show::Knock, KNOCKS[0]).pose;
        let Some(hand) = figure(look, &hits).hand(1) else { return Ok(()) };
        let first = borne(&hits, hand);
        unsafe { self.dc.SetTransform(view) };
        self.fog(t, s)?;
        let heals = smooth(2.55, 3.35, t);
        let far = KNOCKS.iter().zip(HITS).fold(0.0f32, |far, (at, (_, to))| if t >= *at { mix(far, to, smooth(0.0, 0.07, t - at)) } else { far });
        if far > 0.0 && heals < 1.0 {
            // From the outside in.
            let far = far * mix(1.0, 0.35, heals);
            let (rays, across) = cracks();
            let shown = stepped(1.0 - heals);
            let cut = |line: &[V2]| -> Vec<V2> {
                // As much of it as is there by now.
                let end = (line.len() - 1) as f32 * far;
                let whole = end as usize;
                let mut out = line[..=whole.min(line.len() - 1)].to_vec();
                if whole + 1 < line.len() {
                    out.push(line[whole].to(line[whole + 1], end.fract()));
                }
                out.iter().map(|p| first + *p).collect()
            };
            let mut lines: Vec<(Vec<V2>, f32)> = rays.iter().map(|r| (cut(r), 1.0)).collect();
            lines.extend(across.iter().filter(|a| a[0].len().max(a[2].len()) < 58.0 * far).map(|a| (a.iter().map(|p| first + *p).collect(), 0.72)));
            for (color, wide, off, alpha) in [(DARK, 2.0, v(0.5, 0.7), 0.50), (LIGHT, 0.95, v(0.0, 0.0), 0.98)] {
                for (line, thin) in lines.iter().filter(|l| l.0.len() > 1) {
                    let line = self.corners(&line.iter().map(|p| *p + off).collect::<Vec<_>>(), false)?;
                    unsafe { self.dc.DrawGeometry(&line, self.ink(color, alpha * shown), wide * thin, &self.round) };
                }
            }
            self.glow(first, v(7.0, 6.5), &[(0.0, LIGHT, 0.85 * shown), (0.5, LIGHT, 0.40 * shown), (1.0, LIGHT, 0.0)])?;
        }
        for (at, (off, _)) in KNOCKS.iter().zip(HITS) {
            let past = t - at;
            if !(0.0..1.2).contains(&past) {
                continue;
            }
            let middle = first + off;
            let flash = stepped(smooth(0.20, 0.0, past));
            if flash > 0.0 {
                self.glow(middle, v(34.0, 34.0), &[(0.0, LIGHT, 0.95 * flash), (0.35, LIGHT, 0.55 * flash), (1.0, LIGHT, 0.0)])?;
            }
            for (n, strong) in [1.0f32, 0.62, 0.36].into_iter().enumerate() {
                let past = past - n as f32 * 0.085;
                if past <= 0.0 {
                    continue;
                }
                let r = 9.0 + (WAVES - 9.0) * (1.0 - (-3.1 * past).exp());
                let shown = strong * smooth(0.98, 0.10, past);
                if shown > 0.01 {
                    let ring = D2D1_ELLIPSE { point: point(middle), radiusX: r, radiusY: r };
                    let wide = mix(3.4, 1.1, smooth(0.0, 0.7, past));
                    unsafe {
                        self.dc.DrawEllipse(&ring, self.ink(DARK, 0.42 * shown), wide + 1.7, None);
                        self.dc.DrawEllipse(&ring, self.ink(LIGHT, 0.95 * shown), wide, None);
                    }
                }
            }
        }
        Ok(())
    }

    /// Its breath on the glass, while it waits with its nose there.
    fn fog(&mut self, t: f32, s: &Sight) -> Result<()> {
        let all = long(Show::Knock);
        let shown = smooth(2.25, 2.60, t) * smooth(all, all - 0.55, t);
        if shown <= 0.0 {
            return Ok(());
        }
        let breath = 0.5 + 0.5 * ((t - 2.25) * TAU / 0.95).sin();
        let shown = stepped(shown * mix(0.45, 1.0, breath));
        let at = borne(&s.pose, HEAD.0 + s.pose.nod + v(0.0, 11.0 - s.pose.up));
        self.glow(at, v(24.0, 15.0) * mix(0.85, 1.05, breath), &[(0.0, LIGHT, 0.62 * shown), (0.55, LIGHT, 0.42 * shown), (1.0, LIGHT, 0.0)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cracks_run_to_all_sides_and_no_further_than_the_waves() {
        let (rays, across) = cracks();
        for quarter in 0..4 {
            let within = |p: &V2| ((p.y.atan2(p.x) + TAU) % TAU / TAU * 4.0) as usize == quarter;
            assert!(rays.iter().filter(|r| within(r.last().unwrap())).count() > 1, "{quarter}");
        }
        assert!(rays.iter().flatten().all(|p| p.len() < WAVES) && across.len() > 8);
    }
}
