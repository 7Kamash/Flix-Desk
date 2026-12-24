//! What is printed on cloth or woven into it: dots and flowers, checks, spots
//! and numbers. It goes around what it is on, and gets narrow at the sides.
use super::{Dress, Painter};
use crate::body::wear::Torso;
use crate::color::Rgb;
use crate::geom::{mix, v, Dice, V2};
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

/// Cloth that something is printed on. A place on it goes by how far down it
/// is, from 0 to 1, and by the way around, 0 being its front.
pub(super) struct Fabric<'a> {
    /// Where a place is seen, and how much it is turned to you: less than 0 is
    /// behind.
    at: Box<dyn Fn(f32, f32) -> (V2, f32) + 'a>,
    /// How long it is, and how long the way around it is, in units.
    long: f32,
    around: f32,
    /// Which way around is towards you.
    facing: f32,
}

/// Something small that is printed again and again, 1 from its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    Dot,
    Heart,
    Star,
    Moon,
    Diamond,
    Leaf,
    Flake,
    /// With a middle of another color.
    Flower(Rgb),
}

impl<'a> Fabric<'a> {
    pub fn new(at: impl Fn(f32, f32) -> (V2, f32) + 'a, long: f32, around: f32, facing: f32) -> Fabric<'a> {
        Fabric { at: Box::new(at), long, around, facing }
    }

    /// Around the trunk, from one place down it to another.
    pub fn torso(t: &'a Torso, (from, to): (f32, f32)) -> Fabric<'a> {
        let (long, half) = t.size();
        Fabric::new(move |down, way| t.seen(mix(from, to, down), way), long * (to - from), half * TAU, t.nearest())
    }

    pub fn at(&self, down: f32, way: f32) -> (V2, f32) {
        (self.at)(down, way)
    }

    /// So many units further around and down than a place.
    pub fn beside(&self, (down, way): (f32, f32), off: V2) -> (V2, f32) {
        self.at(down + off.y / self.long, way + off.x * TAU / self.around)
    }

    /// Something flat of a unit at that place, as it is seen. None if that is
    /// behind.
    pub fn spot(&self, down: f32, way: f32, size: f32) -> Option<Matrix3x2> {
        let (p, seen) = self.at(down, way);
        if seen < 0.10 {
            return None;
        }
        let place = |x: f32, y: f32| self.beside((down, way), v(x, y)).0;
        let (across, along) = (place(1.0, 0.0) - place(-1.0, 0.0), place(0.0, 1.0) - place(0.0, -1.0));
        let (across, along) = (across * (0.5 * size), along * (0.5 * size));
        Some(Matrix3x2 { M11: across.x, M12: across.y, M21: along.x, M22: along.y, M31: p.x, M32: p.y })
    }

    /// Along it at one way around, as far as that is seen.
    pub fn column(&self, way: f32) -> Vec<V2> {
        (0..=14).map(|i| self.at(i as f32 / 14.0, way)).filter(|p| p.1 > 0.02).map(|p| p.0).collect()
    }

    /// Around it, from the one edge to the other.
    pub fn row(&self, down: f32) -> Vec<V2> {
        (0..=14).map(|i| self.at(down, self.facing + mix(-1.54, 1.54, i as f32 / 14.0)).0).collect()
    }
}

impl Painter {
    /// The line around a mark, for those that have one.
    pub(super) fn mark_line(&self, mark: Mark) -> Result<Option<ID2D1PathGeometry1>> {
        Ok(Some(match mark {
            Mark::Dot | Mark::Flower(_) => return Ok(None),
            Mark::Heart => self.heart_line()?,
            Mark::Star => self.corners(&(0..10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU - PI * 0.5).sin_cos(); v(c, s) * if i % 2 == 0 { 1.1 } else { 0.48 } }).collect::<Vec<_>>(), true)?,
            Mark::Moon => {
                let arc = |at: V2, r: f32, from: f32, to: f32| (0..=12).map(move |i| { let (s, c) = mix(from, to, i as f32 / 12.0).sin_cos(); at + v(c, s) * r });
                self.corners(&arc(v(0.0, 0.0), 1.0, 0.9, TAU - 0.9).chain(arc(v(0.52, 0.0), 0.79, TAU - 1.62, 1.62)).collect::<Vec<_>>(), true)?
            }
            Mark::Diamond => self.corners(&[v(0.0, -1.0), v(0.68, 0.0), v(0.0, 1.0), v(-0.68, 0.0)], true)?,
            Mark::Leaf => self.through(&[v(0.0, -1.1), v(0.46, -0.30), v(0.34, 0.50), v(0.0, 1.0), v(-0.34, 0.50), v(-0.46, -0.30)], true)?,
            Mark::Flake => self.path(|sink| for i in 0..6 {
                let way = { let (s, c) = (i as f32 / 6.0 * TAU).sin_cos(); v(s, -c) };
                let lines = [[v(0.0, 0.0), way], [way * 0.58, way * 0.92 + way.side() * 0.32], [way * 0.58, way * 0.92 - way.side() * 0.32]];
                for [a, b] in lines {
                    unsafe {
                        sink.BeginFigure(crate::draw::painter::point(a), D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddLine(crate::draw::painter::point(b));
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                }
            })?,
        }))
    }

    /// One mark, `way` being how a unit there is seen on the cloth.
    pub(super) fn mark(&mut self, mark: Mark, line: Option<&ID2D1PathGeometry1>, color: Rgb, way: &Matrix3x2, d: &Dress) {
        unsafe { self.dc.SetTransform(&(*way * *d.view)) };
        match (mark, line) {
            (Mark::Flower(middle), _) => {
                for i in 0..5 {
                    let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
                    self.oval(v(s * 0.60, -c * 0.60), v(0.48, 0.48), color);
                }
                self.oval(v(0.0, 0.0), v(0.36, 0.36), middle);
            }
            (Mark::Flake, Some(line)) => unsafe { self.dc.DrawGeometry(line, self.ink(color, 1.0), 0.20, &self.round) },
            (_, Some(line)) => unsafe { self.dc.FillGeometry(line, self.ink(color, 1.0), None) },
            _ => self.oval(v(0.0, 0.0), v(1.0, 1.0), color),
        }
        unsafe { self.dc.SetTransform(d.view) };
    }

    /// Marks all over cloth, so far from each other across and down. Every
    /// other row is between those of the one above, and the kinds take turns.
    pub(super) fn marks(&mut self, on: &Fabric, what: &[(Mark, Rgb)], size: f32, every: V2, d: &Dress) -> Result<()> {
        let lines: Vec<Option<ID2D1PathGeometry1>> = what.iter().map(|w| self.mark_line(w.0)).collect::<Result<_>>()?;
        let (rows, count) = ((on.long / every.y).round().max(1.0) as usize, (on.around / every.x).round().max(1.0) as usize);
        for (row, i) in (0..rows).flat_map(|row| (0..count).map(move |i| (row, i))) {
            let way = (i as f32 + (row % 2) as f32 * 0.5) / count as f32 * TAU;
            if let Some(way) = on.spot((row as f32 + 0.5) / rows as f32, way, size) {
                let n = (i + row / 2) % what.len();
                self.mark(what[n].0, lines[n].as_ref(), what[n].1, &way, d);
            }
        }
        Ok(())
    }

    /// Stripes around it, `every` so many units, the first one a half of that
    /// from its edge.
    pub(super) fn rows(&mut self, on: &Fabric, color: Rgb, alpha: f32, every: f32, wide: f32) -> Result<()> {
        let count = (on.long / every).round().max(1.0) as usize;
        self.threads(&(0..count).map(|i| on.row((i as f32 + 0.5) / count as f32)).collect::<Vec<_>>(), color, alpha, wide)
    }

    /// Stripes along it. Those at the sides are seen narrower.
    pub(super) fn columns(&mut self, on: &Fabric, color: Rgb, alpha: f32, every: f32, wide: f32) -> Result<()> {
        let count = (on.around / every).round().max(1.0) as usize;
        for i in 0..count {
            let way = (i as f32 + 0.5) / count as f32 * TAU;
            let seen = on.at(0.5, way).1;
            if seen > 0.05 {
                self.threads(&[on.column(way)], color, alpha, wide * seen.max(0.2))?;
            }
        }
        Ok(())
    }

    /// Checks: wide bands both ways, darker where they cross, and thin lines
    /// between them.
    pub(super) fn checks(&mut self, on: &Fabric, band: Rgb, line: Rgb, every: f32) -> Result<()> {
        self.rows(on, band, 0.50, every, every * 0.42)?;
        self.columns(on, band, 0.50, every, every * 0.42)?;
        self.rows(on, line, 0.55, every * 0.5, 0.45)?;
        self.columns(on, line, 0.55, every * 0.5, 0.45)
    }

    /// Spots as leaves throw them on the ground, in turn in these colors.
    pub(super) fn spots(&mut self, on: &Fabric, colors: &[Rgb], size: f32, seed: u64) -> Result<()> {
        let mut dice = Dice::new(seed);
        let (rows, count) = ((on.long / (size * 1.45)).round().max(1.0) as usize, (on.around / (size * 2.5)).round().max(1.0) as usize);
        for (row, i) in (0..rows).flat_map(|row| (0..count).map(move |i| (row, i))) {
            let place = ((row as f32 + 0.5 + dice.about() * 0.35) / rows as f32, (i as f32 + (row % 2) as f32 * 0.5 + dice.about() * 0.30) / count as f32 * TAU);
            let line: Vec<(V2, f32)> = (0..8).map(|k| {
                let (s, c) = (k as f32 / 8.0 * TAU).sin_cos();
                on.beside(place, v(c * 1.35, s * 0.72) * (size * dice.between(0.62, 1.22)))
            }).collect();
            if on.at(place.0, place.1).1 > 0.0 {
                let shape = self.through(&line.iter().map(|p| p.0).collect::<Vec<_>>(), true)?;
                unsafe { self.dc.FillGeometry(&shape, self.ink(colors[(i + row) % colors.len()], 1.0), None) };
            }
        }
        Ok(())
    }

    /// Digits or letters in the middle of a place, so many units high. Only
    /// those that are in here can be written.
    pub(super) fn letters(&mut self, on: &Fabric, text: &str, place: (f32, f32), high: f32, color: Rgb, edge: Option<Rgb>) -> Result<()> {
        if on.at(place.0, place.1).1 < 0.12 {
            return Ok(());
        }
        const GAP: f32 = 0.34;
        let forms: Vec<&[(f32, f32)]> = text.chars().filter_map(|c| Some(match c {
            '0' => &[(0.12, 0.0), (0.48, 0.0), (0.60, 0.16), (0.60, 0.84), (0.48, 1.0), (0.12, 1.0), (0.0, 0.84), (0.0, 0.16), (0.12, 0.0)][..],
            '1' => &[(0.0, 0.22), (0.26, 0.0), (0.26, 1.0)],
            '7' => &[(0.0, 0.0), (0.60, 0.0), (0.22, 1.0)],
            'M' => &[(0.0, 1.0), (0.0, 0.0), (0.38, 0.58), (0.76, 0.0), (0.76, 1.0)],
            _ => return None,
        })).collect();
        let wide = |form: &[(f32, f32)]| form.iter().map(|p| p.0).fold(0.0, f32::max);
        let all = forms.iter().map(|f| wide(f)).sum::<f32>() + GAP * (forms.len().max(1) - 1) as f32;
        let mut left = -all * 0.5;
        let mut lines = Vec::new();
        for form in forms {
            lines.push(form.iter().map(|(x, y)| on.beside(place, v(left + x, y - 0.5) * high).0).collect::<Vec<_>>());
            left += wide(form) + GAP;
        }
        if let Some(edge) = edge {
            self.threads(&lines, edge, 1.0, high * 0.30)?;
        }
        self.threads(&lines, color, 1.0, high * 0.17)
    }
}
