//! Shirts and their sleeves; what makes one another is in shirts.rs.
use super::shirts::cut;
use super::{stitches, Dress, Painter, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{self, ring, Torso, HEM};
use crate::clothes::ShirtKind;
use crate::color::{Ramp, Rgb};
use crate::draw::painter::Shadow;
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::TAU;
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;
use windows_numerics::Matrix3x2;

pub(super) const SIDES: [f32; 2] = [-1.0, 1.0];

/// Stitches all around a shirt, where they are seen.
pub(super) fn knitted(t: &Torso, (from, to): (f32, f32), rows: usize, around: usize) -> Vec<Vec<V2>> {
    let (high, half) = ((to - from) / rows as f32 * 0.36, TAU / around as f32 * 0.42);
    (0..rows * around).filter_map(|i| {
        let (down, way) = (mix(from, to, ((i / around) as f32 + 0.5) / rows as f32), (i % around) as f32 / around as f32 * TAU);
        (t.seen(down, way).1 > 0.15).then(|| vec![t.seen(down - high, way - half).0, t.seen(down + high, way).0, t.seen(down - high, way + half).0])
    }).collect()
}

/// Lines down a band around it, as ribs are.
pub(super) fn ribbed(t: &Torso, (from, to): (f32, f32), around: usize, off: f32) -> Vec<Vec<V2>> {
    (0..around).filter_map(|i| {
        let way = (i as f32 + off) / around as f32 * TAU;
        (t.seen(to, way).1 > 0.08).then(|| vec![t.seen(mix(from, to, 0.1), way).0, t.seen(mix(from, to, 0.9), way).0])
    }).collect()
}

impl Painter {
    pub(super) fn shirt(&mut self, d: &Dress, trunk: &Ball, shadows: &[Shadow]) -> Result<()> {
        let kind = d.doll.look.clothes.shirt.kind;
        let [ramp, second] = d.doll.dye.worn.shirt;
        let ((off, flare), long) = (cut(kind), wear::long_shirt(kind));
        let t = match long { Some(low) => Torso::long(trunk, d.pose, off, low), None => Torso::new(trunk, d.pose.turn, off, HEM, flare) };
        let line = t.outline();
        let all = bounds(&line);
        self.cast(&t.row(1.0, -0.85, 0.85), 0.9, 0.9, d.below(), trunk)?;
        let shape = self.cloth(&line, &ramp, d)?;
        let stripe = |me: &mut Self, from: f32, to: f32, ramp: &Ramp| -> Result<()> {
            let shape = me.corners(&t.band(from, to), true)?;
            me.lay(&shape, all, ramp, d)
        };
        match kind {
            ShirtKind::Plain => {
                stripe(self, 0.94, 1.0, &second)?;
                if let Some((p, across, along)) = trunk.front(0.0, 0.10).filter(|f| f.1.x > 0.30) {
                    let heart = self.heart_line()?;
                    unsafe {
                        self.dc.SetTransform(&(Matrix3x2 { M11: across.x * 6.2, M12: 0.0, M21: 0.0, M22: along.y * 6.2, M31: p.x, M32: p.y } * *d.view));
                        self.dc.FillGeometry(&heart, self.ink(second.at(0.5), 0.95), None);
                        self.dc.SetTransform(d.view);
                    }
                }
            }
            ShirtKind::Striped => for (from, to) in [(0.24, 0.34), (0.46, 0.56), (0.68, 0.78), (0.93, 1.0)] {
                stripe(self, from, to, &second)?;
            },
            ShirtKind::Tank => {
                stripe(self, 0.95, 1.0, &second)?;
                // A sun on it.
                if let Some((p, across, along)) = trunk.front(0.0, 0.10).filter(|f| f.1.x > 0.30) {
                    let rays: Vec<Vec<V2>> = (0..10).map(|i| { let (s, c) = (i as f32 / 10.0 * TAU).sin_cos(); let way = v(across.x * c, along.y * s); vec![p + way * 5.6, p + way * 7.9] }).collect();
                    self.threads(&rays, second.at(0.55), 1.0, 1.3)?;
                    self.oval(p, v(4.0 * across.x, 4.0), second.at(0.55));
                }
            }
            ShirtKind::Formal => {
                // Buttoned in the middle; a pocket on its left side.
                self.threads(&[t.opening(1.0, |_| 0.13, (0.24, 1.0)), t.opening(-1.0, |_| 0.13, (0.24, 1.0))], ramp.at(0.0), 0.42, 0.45)?;
                for down in [0.42, 0.57, 0.72, 0.87] {
                    let (p, seen) = t.seen(down, 0.0);
                    self.button(p, seen, 1.0, second.at(0.5))?;
                }
                if let Some(pocket) = t.patch(&[(0.40, 0.42), (0.40, 0.78), (0.54, 0.76), (0.58, 0.60), (0.54, 0.44)]) {
                    self.threads(&[pocket], ramp.at(0.0), 0.45, 0.5)?;
                }
            }
            ShirtKind::Sweater => {
                // A band with a pattern, and ribs at its hem.
                stripe(self, 0.40, 0.62, &second)?;
                stripe(self, 0.33, 0.355, &second)?;
                stripe(self, 0.665, 0.69, &second)?;
                for i in 0..14 {
                    let way = i as f32 / 14.0 * TAU;
                    if let (true, Some(diamond)) = (t.seen(0.51, way).1 > 0.12, t.patch(&[(0.435, way), (0.51, way + 0.15), (0.585, way), (0.51, way - 0.15)])) {
                        let shape = self.corners(&diamond, true)?;
                        self.lay(&shape, all, &ramp, d)?;
                    }
                }
                self.threads(&knitted(&t, (0.14, 0.92), 12, 30), ramp.at(0.0).times(0.8), 0.22, 0.55)?;
                self.hem(&t, &ramp, d, all)?;
            }
            ShirtKind::Hoodie => {
                if let Some(pocket) = t.patch(&[(0.62, -0.34), (0.62, 0.0), (0.62, 0.34), (0.76, 0.56), (0.90, 0.60), (0.90, 0.0), (0.90, -0.60), (0.76, -0.56)]) {
                    self.sewn(&pocket, all, &ramp, d)?;
                }
                self.hem(&t, &ramp, d, all)?;
            }
            _ => self.printed(d, &t, kind, &shape, all)?,
        }
        let folds = long.is_none() && !matches!(kind, ShirtKind::Sweater | ShirtKind::Cable | ShirtKind::Snow);
        self.folded(&shape, all, &t, &ramp, shadows, folds, d)?;
        match kind {
            ShirtKind::Formal => {
                self.neck(d, &ramp, 19.0, -1.6, 4.4, false)?;
                for side in SIDES {
                    if let Some(flap) = t.patch(&[(0.17, side * 0.02), (0.30, side * 0.06), (0.41, side * 0.30), (0.33, side * 0.52), (0.17, side * 0.60)]) {
                        self.sewn(&flap, all, &Ramp(ramp.0.map(|c| c.to(WHITE, 0.25))), d)?;
                    }
                }
                Ok(())
            }
            ShirtKind::Sweater => self.neck(d, &ramp, 19.5, -0.6, 7.6, true),
            ShirtKind::Hoodie => {
                self.hood(d, &ramp)?;
                for side in SIDES {
                    let ((a, seen), (b, _)) = (t.seen(0.24, side * 0.20), t.seen(0.50, side * 0.24));
                    if seen > 0.1 {
                        self.threads(&[vec![a, a.to(b, 0.5) + v(side * 0.4, 0.0), b]], ramp.at(0.0), 0.5, 1.9)?;
                        self.threads(&[vec![a, a.to(b, 0.5) + v(side * 0.4, 0.0), b]], second.at(0.5), 1.0, 1.3)?;
                        self.oval(b, v(0.95, 1.4), second.at(0.2));
                    }
                }
                Ok(())
            }
            _ => self.trimmed(d, &t, kind, &shape, all),
        }
    }

    /// The knitted band at its lower edge.
    pub(super) fn hem(&mut self, t: &Torso, ramp: &Ramp, d: &Dress, all: (V2, V2)) -> Result<()> {
        self.sewn(&t.band(0.91, 1.0), all, ramp, d)?;
        self.threads(&ribbed(t, (0.91, 1.0), 46, 0.0), ramp.at(0.0), 0.40, 0.7)?;
        self.threads(&ribbed(t, (0.91, 1.0), 46, 0.5), ramp.at(1.0), 0.30, 0.8)
    }

    /// The shadows of the head and of the arms, and folds.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folded(&mut self, shape: &ID2D1PathGeometry1, all: (V2, V2), t: &Torso, ramp: &Ramp, shadows: &[Shadow], folds: bool, d: &Dress) -> Result<()> {
        // From the armpits, and up from the hem.
        const LINES: [[(f32, f32); 2]; 4] = [[(0.28, 0.90), (0.46, 0.46)], [(0.42, 0.94), (0.64, 0.58)], [(1.0, 0.54), (0.70, 0.46)], [(1.0, 0.13), (0.78, 0.17)]];
        let dark = ramp.at(0.0).times(0.7);
        self.within(shape, all, |me| {
            for s in shadows {
                me.soft((s.from, s.to), v((s.to - s.from).len() * 0.5 + s.wide * 0.8, s.wide * 1.15), dark, s.dark * 1.3, d)?;
            }
            if folds {
                for (side, [from, to]) in SIDES.into_iter().flat_map(|side| LINES.map(|l| (side, l))) {
                    let line = (t.at(from.0, from.1 * side), t.at(to.0, to.1 * side));
                    let long = (line.1 - line.0).len() * 0.5;
                    me.soft(line, v(long, 1.5), dark, 0.28, d)?;
                    let beside = v(1.7, -0.5);
                    me.soft((line.0 + beside, line.1 + beside), v(long * 0.9, 1.3), ramp.at(1.0), 0.20, d)?;
                }
            }
            Ok(())
        })
    }

    /// A ring of cloth around the neck.
    pub(super) fn neck(&mut self, d: &Dress, ramp: &Ramp, wide: f32, low: f32, thick: f32, knit: bool) -> Result<()> {
        let at = ring(d.pose, wide, low);
        let line: Vec<V2> = (0..=16).map(|i| at(mix(-1.8, 1.8, i as f32 / 16.0))).collect();
        self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.8, thick + 0.9)?;
        self.cord(&line, thick, ramp, d, true)?;
        if knit {
            let limb = Limb::new(&line, &[thick * 0.5; 17]);
            let ticks: Vec<Vec<V2>> = (1..34).map(|i| { let (p, way) = limb.at(i as f32 / 34.0); let side = way.side() * (thick * 0.40); vec![p - side, p + side] }).collect();
            self.threads(&ticks, ramp.at(0.0), 0.40, 0.7)?;
        }
        Ok(())
    }

    /// A hood that is not on: it lies around the neck and hangs on the back.
    pub(super) fn hood(&mut self, d: &Dress, ramp: &Ramp) -> Result<()> {
        let (s, c) = d.pose.turn.sin_cos();
        if c < 0.45 {
            let at = ring(d.pose, 20.0, 0.0);
            let (p, by) = (at(0.0) + v(-13.0 * s, -3.0), mix(0.45, 1.0, ((0.45 - c) / 1.45).clamp(0.0, 1.0)));
            let bag: Vec<V2> = [v(-16.0, -4.0), v(-8.0, 0.0), v(0.0, 1.0), v(8.0, 0.0), v(16.0, -4.0), v(13.5, 6.0), v(7.5, 13.5), v(0.0, 17.0), v(-7.5, 13.5), v(-13.5, 6.0)].iter().map(|q| p + v(q.x * by, q.y)).collect();
            let shape = self.through(&bag, true)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, bounds(&bag), ramp, d)?;
            self.threads(&[vec![p + v(0.0, 4.0), p + v(0.3, 9.0), p + v(0.0, 15.0)]], ramp.at(0.0), 0.35, 0.8)?;
        }
        self.neck(d, ramp, 21.0, 0.2, 9.0, false)?;
        // One looks into it a little.
        let at = ring(d.pose, 19.4, -2.6);
        if c > 0.0 {
            self.threads(&[(0..=12).map(|i| at(mix(-0.9, 0.9, i as f32 / 12.0))).collect()], ramp.at(0.0), 0.55, 2.2)?;
        }
        Ok(())
    }

    /// The part of the arm in it.
    pub(super) fn sleeve(&mut self, d: &Dress, arm: &Limb) -> Result<()> {
        let c = &d.doll.look.clothes;
        if wear::sleeved(c.jacket.kind) {
            return self.jacket_sleeve(d, arm);
        }
        let to = wear::sleeves(&d.doll.look);
        let button = |me: &mut Self, t: f32, color: Rgb| -> Result<()> { let (p, way) = arm.at(t); me.button(p + way.side() * (arm.width(t) * 0.45), 1.0, 0.85, color) };
        let rib = |me: &mut Self, from: f32, ramp: &Ramp| me.rib(d, arm, (from, to), ramp);
        let [ramp, second] = d.doll.dye.worn.shirt;
        let bands: &[(f32, f32)] = match c.shirt.kind {
            ShirtKind::Plain => &[(0.37, 0.42)],
            ShirtKind::Striped => &[(0.06, 0.15), (0.24, 0.33), (0.38, 0.42)],
            ShirtKind::Sweater => &[(0.40, 0.56)],
            ShirtKind::Formal | ShirtKind::Hoodie => &[],
            kind => return self.sleeve_of(d, arm, kind, to),
        };
        let fat = match c.shirt.kind { ShirtKind::Sweater | ShirtKind::Hoodie => 2.9, ShirtKind::Formal => 1.9, _ => 2.3 };
        self.tube(arm, (-1.0, to), &|_| fat, &ramp, d)?;
        for band in bands {
            self.tube(arm, *band, &|_| fat, &second, d)?;
        }
        match c.shirt.kind {
            ShirtKind::Sweater => {
                self.threads(&stitches(arm, arm.width(0.5) + 2.0, (0.02, 0.86), 2.6), ramp.at(0.0).times(0.8), 0.26, 0.55)?;
                rib(self, 0.87, &ramp)
            }
            ShirtKind::Hoodie => rib(self, 0.88, &ramp),
            ShirtKind::Formal => {
                self.tube(arm, (0.86, to), &|_| 2.2, &ramp, d)?;
                button(self, 0.91, second.at(0.5))
            }
            _ => Ok(()),
        }
    }
}
