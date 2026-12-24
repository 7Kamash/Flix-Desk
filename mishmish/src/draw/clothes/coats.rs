//! Long coats, and what is worn for work: how those of the jackets are made
//! that need the most sewing.
use super::jackets::{across, On};
use super::prints::Fabric;
use super::tops::SIDES;
use super::{Dress, Painter, METAL, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{self, ring, Torso};
use crate::clothes::JacketKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::Shadow;
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{PI, TAU};
use windows::core::Result;

/// The places of a line that are turned to you.
fn seen(t: &Torso, places: impl IntoIterator<Item = (f32, f32)>) -> Vec<V2> {
    places.into_iter().map(|(down, way)| t.seen(down, way)).filter(|p| p.1 > 0.03).map(|p| p.0).collect()
}

/// Which way something falls that hangs on it.
fn falls(d: &Dress) -> V2 {
    (v(0.0, 1.0) + d.pose.wind * 0.15).unit().turned((d.pose.curl * 0.5).clamp(-0.9, 0.9) - d.pose.lean)
}

impl Painter {
    /// What is flat on their cloth, below the shadows.
    pub(super) fn woven_coat(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        let all = *all;
        match on.kind {
            JacketKind::Bisht => {
                // Wide on its breast, and narrow from there on.
                let wide = |k: f32| mix(0.235, 0.075, smooth(0.40, 0.56, k));
                for side in SIDES {
                    let Some(edge) = on.strip(side, (0.0, 1.0), |k| (0.0, wide(k))).filter(|_| on.faces(side, 0.5)) else { continue };
                    self.sewn(&edge, all, second, d)?;
                    let line = |x: f32, to: f32| t.opening(side, |k| on.open(k) + wide(k) * x, (0.02, to));
                    self.threads(&[line(0.20, 0.50), line(0.80, 0.50)], second.at(0.0), 0.75, 0.5)?;
                    let zigzag = seen(t, (0..=34).map(|i| { let k = i as f32 / 34.0 * 0.50; (k, side * (on.open(k) + wide(k) * if i % 2 == 0 { 0.34 } else { 0.66 })) }));
                    self.threads(&[zigzag], second.at(0.0), 0.85, 0.6)?;
                    self.threads(&[line(0.10, 0.98)], second.at(1.0), 0.6, 0.5)?;
                }
                self.threads(&[t.row(0.965, -1.0, 1.0)], second.at(0.5), 1.0, 0.9)
            }
            JacketKind::Robe => {
                let loops = |off: f32| (0..10 * 30).map(|i| ((i / 30) as f32, (i % 30) as f32 + (i / 30 % 2) as f32 * 0.5)).filter_map(|(row, i)| { let (p, seen) = t.seen((row + off) / 10.0, i / 30.0 * TAU); (seen > 0.12).then(|| vec![p, p + v(0.3, 0.1)]) }).collect::<Vec<_>>();
                self.threads(&loops(0.62), ramp.at(0.0), 0.20, 1.0)?;
                self.threads(&loops(0.5), ramp.at(1.0), 0.50, 1.0)?;
                self.sewn(&t.band(0.90, 1.0), all, second, d)
            }
            JacketKind::Safety => {
                let edge = second.at(0.0).times(0.7);
                let mut bands = vec![t.band(0.50, 0.60), t.band(0.76, 0.86)];
                for middle in [0.0, on.back()] {
                    // Over the shoulders, down to the first of them.
                    bands.extend(SIDES.iter().filter_map(|side| t.patch(&[(0.0, middle + side * 0.44), (0.25, middle + side * 0.44), (0.50, middle + side * 0.44), (0.50, middle + side * 0.66), (0.25, middle + side * 0.66), (0.0, middle + side * 0.66)])));
                }
                for band in bands.iter().rev() {
                    let shape = self.corners(band, true)?;
                    unsafe { self.dc.DrawGeometry(&shape, self.ink(edge, 0.75), 0.9, &self.round) };
                    self.lay(&shape, all, second, d)?;
                }
                // Small mirrors, all along.
                let mirrors: Vec<Vec<V2>> = [0.53f32, 0.57, 0.79, 0.83].iter().flat_map(|down| (0..40).map(|i| i as f32 / 40.0 * TAU).filter(|way| t.seen(*down, *way).1 > 0.15).map(|way| vec![t.seen(*down - 0.012, way).0, t.seen(*down + 0.012, way + 0.05).0])).collect();
                self.threads(&mirrors, WHITE, 0.9, 0.6)?;
                self.threads(&[t.row(0.975, -1.0, 1.0)], edge, 0.8, 1.4)
            }
            JacketKind::Life => {
                let dark = ramp.at(0.0).times(0.7);
                let seams = [t.row(1.0 / 3.0, -1.0, 1.0), t.row(2.0 / 3.0, -1.0, 1.0), seen(t, (0..=8).map(|i| (0.04 + 0.12 * i as f32, 0.78))), seen(t, (0..=8).map(|i| (0.04 + 0.12 * i as f32, -0.78)))];
                for (wide, by) in [(5.0, 0.12), (2.6, 0.18), (0.9, 0.60)] {
                    self.threads(&seams, dark, by, wide)?;
                }
                let light: Vec<Vec<V2>> = (0..3).map(|i| t.row((i as f32 + 0.30) / 3.0, -0.85, 0.92)).collect();
                self.threads(&light, ramp.at(1.0), 0.20, 4.4)?;
                self.threads(&light, ramp.at(1.0), 0.26, 1.6)
            }
            JacketKind::Space => {
                // Thick folds at the waist, and its color around that and at its sides.
                let dark = ramp.at(0.0).times(0.8);
                self.sewn(&t.band(0.86, 0.93), all, second, d)?;
                self.threads(&[t.row(0.80, -1.0, 1.0), t.row(0.965, -1.0, 1.0)], dark, 0.50, 0.7)?;
                self.threads(&[t.row(0.815, -0.9, 0.95)], ramp.at(1.0), 0.8, 1.0)?;
                for middle in [0.0, on.back()] {
                    for side in SIDES {
                        if let Some(stripe) = t.patch(&[(0.0, middle + side * 0.52), (0.20, middle + side * 0.60), (0.50, middle + side * 0.78), (0.80, middle + side * 0.84), (0.80, middle + side * 0.95), (0.50, middle + side * 0.90), (0.20, middle + side * 0.72), (0.0, middle + side * 0.62)]) {
                            self.sewn(&stripe, all, second, d)?;
                        }
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// What is sewn on them, over all.
    pub(super) fn trimmed_coat(&mut self, d: &Dress, on: &On) -> Result<()> {
        match on.kind {
            JacketKind::Coat => self.long_coat(d, on),
            JacketKind::Bisht => self.tassels(d, on),
            JacketKind::Robe => self.robe(d, on),
            JacketKind::Doctor => self.doctor(d, on),
            JacketKind::Safety => {
                let edge = on.second.at(0.0).times(0.6);
                let edges: Vec<Vec<V2>> = SIDES.iter().map(|side| on.t.opening(*side, |k| on.open(k) + 0.02, (0.04, 0.99))).chain(on.holes()).collect();
                self.threads(&edges, edge, 0.95, 1.5)?;
                // Straps close it.
                for down in [0.55, 0.81] {
                    if let Some(strap) = on.plate((down - 0.034, down + 0.034), (-0.15, 0.15)).filter(|_| on.t.seen(down, 0.0).1 > 0.1) {
                        self.sewn(&strap, on.all, &Ramp::of(edge), d)?;
                    }
                }
                Ok(())
            }
            JacketKind::Life => self.life(d, on),
            JacketKind::Space => self.space(d, on),
            _ => Ok(()),
        }
    }

    /// The strap behind, with two buttons, and the slit below it.
    fn strap(&mut self, d: &Dress, on: &On, (from, to): (f32, f32), color: Rgb) -> Result<()> {
        let back = on.back();
        if on.t.seen(from, back).1 < 0.05 {
            return Ok(());
        }
        self.threads(&[seen(&on.t, [(to, back), (0.80, back), (1.0, back)])], on.ramp.at(0.0), 0.75, 0.8)?;
        if let Some(strap) = on.plate((from, to), (back - 0.50, back + 0.50)) {
            self.sewn(&strap, on.all, &on.ramp, d)?;
        }
        SIDES.iter().try_for_each(|side| { let (p, seen) = on.t.seen((from + to) * 0.5, back + side * 0.38); self.button(p, seen, 1.3, color) })
    }

    /// Pockets on both sides of the front.
    fn pockets(&mut self, d: &Dress, on: &On, down: (f32, f32), way: (f32, f32)) -> Result<()> {
        for side in SIDES {
            let (a, b) = (way.0 * side, way.1 * side);
            if let Some(pocket) = on.plate(down, (a.min(b), a.max(b))) {
                self.sewn(&pocket, on.all, &on.ramp, d)?;
            }
        }
        Ok(())
    }

    fn long_coat(&mut self, d: &Dress, on: &On) -> Result<()> {
        let (t, ramp, trim) = (&on.t, &on.ramp, on.second.at(0.5));
        // One half goes far over the other.
        let edge = seen(t, [(0.37, 0.02), (0.41, 0.16), (0.46, 0.26), (0.58, 0.29), (0.70, 0.30), (0.80, 0.30), (0.90, 0.30), (1.0, 0.30)]);
        for (wide, dark) in [(2.6, 0.14), (0.8, 0.75)] {
            self.threads(std::slice::from_ref(&edge), ramp.at(0.0), dark, wide)?;
        }
        self.pockets(d, on, (0.63, 0.685), (0.46, 0.92))?;
        self.lapels(d, on, 0.52, 0.50, Some(trim))?;
        for down in [0.445, 0.565, 0.685] {
            for way in [-0.17, 0.17] {
                let (p, seen) = t.seen(down, way);
                self.button(p, seen, 1.55, trim)?;
            }
        }
        self.strap(d, on, (0.46, 0.53), trim)
    }

    /// Cords that hang from the ends of the wide edge.
    fn tassels(&mut self, d: &Dress, on: &On) -> Result<()> {
        let (way, gold) = (falls(d), &on.second);
        for side in SIDES {
            let (p, seen) = on.t.seen(0.47, side * (on.open(0.47) + 0.10));
            if seen < 0.12 {
                continue;
            }
            let end = p + way * 6.4;
            self.threads(&[vec![p, end]], gold.at(0.0).times(0.6), 0.8, 1.7)?;
            self.threads(&[vec![p, end]], gold.at(0.6), 1.0, 1.0)?;
            let loose: Vec<Vec<V2>> = (-2..=2).map(|i| vec![end, end + way * 4.4 + way.side() * (i as f32 * 0.62 * seen)]).collect();
            self.threads(&loose, gold.at(0.0).times(0.7), 0.9, 1.5)?;
            self.threads(&loose, gold.at(0.55), 1.0, 0.8)?;
            self.oval(end, v(1.5 * seen.max(0.4), 1.4), gold.at(0.0));
            self.oval(end + v(0.1, -0.15), v(1.15 * seen.max(0.4), 1.05), gold.at(0.8));
        }
        Ok(())
    }

    fn robe(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        let all = *all;
        for side in SIDES {
            if let Some(pocket) = on.plate((0.66, 0.83), if side < 0.0 { (-0.90, -0.44) } else { (0.44, 0.90) }) {
                self.sewn(&pocket, all, ramp, d)?;
            }
            if let Some(rim) = on.plate((0.65, 0.70), if side < 0.0 { (-0.92, -0.42) } else { (0.42, 0.92) }) {
                self.sewn(&rim, all, second, d)?;
            }
        }
        // Its collar goes on down to the hem as an edge.
        for side in SIDES {
            let wide = |k: f32| 0.13 + 0.24 * smooth(0.0, 0.20, k) * smooth(0.48, 0.26, k);
            if let (true, Some(collar)) = (on.faces(side, 0.4), on.strip(side, (0.03, 1.0), |k| (0.0, wide(k)))) {
                self.sewn(&collar, all, second, d)?;
                self.threads(&[t.opening(side, |k| on.open(k) + wide(k) * 0.55, (0.12, 0.44))], second.at(1.0), 0.5, 2.0)?;
            }
        }
        // The belt, tied in front.
        let belt = Ramp(ramp.0.map(|c| c.times(0.93)));
        self.threads(&[t.row(0.60, -1.0, 1.0)], ramp.at(0.0), 0.30, 2.6)?;
        self.sewn(&t.band(0.515, 0.585), all, &belt, d)?;
        self.threads(&[t.row(0.55, -1.0, 1.0)], ramp.at(1.0), 0.35, 0.7)?;
        let (p, seen) = t.seen(0.55, 0.0);
        if seen < 0.12 {
            return Ok(());
        }
        let (way, wide) = (falls(d), seen.max(0.35) * 1.2);
        for (side, long) in [(-1.0f32, 13.0f32), (1.0, 11.0)] {
            let points: Vec<V2> = (0..4).map(|i| i as f32 / 3.0).map(|k| p + way.turned(-0.34 * side * (1.0 - 0.45 * k)) * (long * k)).map(|q| v(mix(p.x, q.x, wide), q.y.min(-1.8))).collect();
            let end = Limb::new(&points, &[1.6, 2.0, 2.2, 2.3]);
            self.cloth(&end.edge(0.0, 1.0), &belt, d)?;
            self.cloth(&end.edge(0.80, 1.0), second, d)?;
        }
        for side in SIDES {
            let half: Vec<V2> = [v(0.4, -1.2), v(3.4, -4.0), v(6.8, -3.9), v(7.6, -0.8), v(5.0, 1.8), v(0.4, 1.4)].iter().map(|q| p + v(q.x * side * wide, q.y)).collect();
            let shape = self.through(&half, true)?;
            self.outlined(&shape, &belt);
            self.lay(&shape, bounds(&half), &belt, d)?;
            self.threads(&[vec![p + v(1.6 * side * wide, -0.4), p + v(3.6 * side * wide, -1.5), p + v(5.4 * side * wide, -1.7)]], belt.at(0.0), 0.6, 0.7)?;
        }
        self.glow(p, v(2.6 * wide, 2.7), &[(0.0, belt.at(0.0), 0.9), (0.80, belt.at(0.0), 0.8), (1.0, belt.at(0.0), 0.0)])?;
        self.glow_from(p, v(2.1 * wide, 2.3), d.light.flat() * 0.4, &[(0.0, belt.at(0.80), 1.0), (0.5, belt.at(0.55), 1.0), (1.0, belt.at(0.16), 1.0)])
    }

    fn doctor(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, ramp, second, .. } = on;
        let grey = ramp.at(0.0);
        self.pockets(d, on, (0.62, 0.81), (0.44, 0.90))?;
        self.threads(&SIDES.map(|side| seen(t, (0..=6).map(|i| (0.655, side * mix(0.47, 0.87, i as f32 / 6.0))))), grey, 0.55, 0.5)?;
        self.lapels(d, on, 0.60, 0.42, None)?;
        // A pocket for its pens, on the side of the heart.
        for (way, color) in [(0.63, second.at(0.4)), (0.72, hex(0xC8323A))] {
            let ((p, seen), (q, _)) = (t.seen(0.385, way), t.seen(0.31, way));
            if seen > 0.05 {
                self.threads(&[vec![q, p]], color.times(0.55), 0.9, 1.9)?;
                self.threads(&[vec![q, p]], color, 1.0, 1.2)?;
                self.threads(&[vec![q + v(0.5 * seen, 0.6), q + v(0.5 * seen, 2.2)]], METAL, 1.0, 0.5)?;
            }
        }
        if let Some(pocket) = on.plate((0.36, 0.475), (0.53, 0.86)) {
            self.sewn(&pocket, on.all, ramp, d)?;
        }
        for down in [0.50, 0.62, 0.74] {
            let (p, seen) = t.seen(down, on.open(down) + 0.06);
            self.button(p, seen, 1.1, ramp.at(0.25))?;
        }
        self.strap(d, on, (0.46, 0.53), ramp.at(0.25))?;
        // What it listens with lies around its neck, one end on each side.
        let cord = |me: &mut Self, places: &[(f32, f32)]| -> Result<Option<V2>> {
            let line = seen(t, places.iter().copied());
            if line.len() < 3 {
                return Ok(None);
            }
            me.threads(&[line.iter().map(|p| *p + v(-0.5, 0.7)).collect()], grey.times(0.6), 0.22, 2.6)?;
            me.cord(&line, 1.9, second, d, true)?;
            Ok((line.len() == places.len()).then(|| line[line.len() - 1]))
        };
        if let Some(end) = cord(self, &[(0.02, 0.52), (0.10, 0.56), (0.20, 0.55), (0.30, 0.50), (0.40, 0.45), (0.50, 0.42)])? {
            let by = t.seen(0.50, 0.42).1;
            self.button(end + v(0.0, 2.2), by, 3.1, METAL)?;
            self.oval(end + v(0.0, 2.2), v(1.9 * by, 1.9), hex(0xE9EDF2));
            self.threads(&[vec![end + v(-0.7 * by, 1.5), end + v(0.4 * by, 1.2)]], WHITE, 1.0, 0.7)?;
        }
        if let Some(end) = cord(self, &[(0.02, -0.52), (0.10, -0.56), (0.20, -0.55), (0.29, -0.51), (0.37, -0.47)])? {
            // Two thin pipes, for one ear each.
            let by = t.seen(0.37, -0.47).1;
            for side in SIDES {
                let pipe = vec![end, end + v(2.2 * side * by, 1.8), end + v(3.2 * side * by, 4.6), end + v(3.2 * side * by, 6.8), end + v(2.2 * side * by, 8.6)];
                self.threads(std::slice::from_ref(&pipe), hex(0x5C6270), 0.8, 1.7)?;
                self.threads(std::slice::from_ref(&pipe), METAL, 1.0, 1.0)?;
                self.oval(pipe[4], v(1.3, 1.3), hex(0x2B2D36));
            }
        }
        Ok(())
    }

    /// Thick blocks that float, held together by belts.
    fn life(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        self.zip(on, second.at(0.5))?;
        self.threads(&on.holes(), ramp.at(0.0), 0.8, 1.2)?;
        // Bright cloth on its breast.
        for side in SIDES {
            if let Some(patch) = on.plate((0.535, 0.625), if side < 0.0 { (-0.68, -0.26) } else { (0.26, 0.68) }) {
                self.sewn(&patch, *all, &Ramp::of(hex(0xE6E9EF)), d)?;
            }
        }
        for down in [0.445, 0.775] {
            self.threads(&[t.row(down + 0.05, -1.0, 1.0)], ramp.at(0.0).times(0.6), 0.35, 1.8)?;
            self.sewn(&t.band(down - 0.035, down + 0.035), *all, second, d)?;
            self.threads(&[t.row(down - 0.018, -0.98, 0.98), t.row(down + 0.018, -0.98, 0.98)], second.at(1.0), 0.45, 0.4)?;
            let (p, seen) = t.seen(down, 0.0);
            if seen > 0.12 {
                let (x, light) = (3.4 * seen, hex(0xEEF0F4));
                self.block((p.x - x, p.y - 2.3, p.x + x, p.y + 2.3), 0.9, light, Some((second.at(0.0).times(0.6), 0.5)));
                self.block((p.x - x * 0.62, p.y - 1.2, p.x - x * 0.12, p.y + 1.2), 0.4, second.at(0.35), None);
                self.block((p.x + x * 0.12, p.y - 1.2, p.x + x * 0.62, p.y + 1.2), 0.4, second.at(0.35), None);
            }
        }
        self.neck(d, ramp, 20.8, 0.0, 8.4, false)
    }

    /// The box on the breast of a space suit, with what goes into it.
    fn space(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        let (grey, dark) = (Ramp::of(hex(0xB9C1CE)), hex(0x2A3140));
        if t.seen(0.5, 0.0).1 > 0.10 {
            for side in SIDES {
                // Air goes in on one side, and out on the other.
                let hose = seen(t, [(0.60, 0.24), (0.70, 0.30), (0.745, 0.46), (0.72, 0.66), (0.64, 0.88), (0.54, 1.10)].map(|(k, w)| (k, w * side)));
                if hose.len() > 2 {
                    self.threads(std::slice::from_ref(&hose), dark, 0.55, 3.7)?;
                    self.cord(&hose, 2.9, if side < 0.0 { second } else { &grey }, d, true)?;
                    let limb = Limb::new(&hose, &vec![1.45; hose.len()]);
                    let rings: Vec<Vec<V2>> = (1..14).map(|i| { let (p, way) = limb.at(i as f32 / 14.0); vec![p - way.side() * 1.2, p + way.side() * 1.2] }).collect();
                    self.threads(&rings, dark, 0.40, 0.6)?;
                }
            }
            if let Some(plate) = on.plate((0.37, 0.67), (-0.36, 0.36)) {
                self.threads(&[plate.iter().map(|p| *p + v(-0.5, 1.0)).collect()], ramp.at(0.0), 0.35, 2.2)?;
                self.sewn(&plate, *all, &grey, d)?;
            }
            if let Some(screen) = on.plate((0.415, 0.515), (-0.28, 0.02)) {
                self.sewn(&screen, *all, &Ramp([dark; 5]), d)?;
                let beat = [(-0.25, 0.0), (-0.19, 0.0), (-0.16, -0.03), (-0.12, 0.03), (-0.09, 0.0), (-0.01, 0.0)].map(|(w, k)| t.seen(0.468 + k, w).0);
                self.threads(&[beat.to_vec()], hex(0x6FE3A1), 1.0, 0.7)?;
            }
            for (way, color) in [(0.10, 0xE8483F), (0.19, 0xF5C33B), (0.28, 0x58C26B)] {
                let (p, seen) = t.seen(0.465, way);
                self.oval(p, v(1.35 * seen.max(0.3), 1.35), dark);
                self.oval(p, v(0.98 * seen.max(0.3), 0.98), hex(color));
                self.oval(p + v(0.25 * seen, -0.35), v(0.32, 0.32), WHITE);
            }
            for (way, color) in [(-0.20, second.at(0.5)), (-0.04, METAL)] {
                let (p, seen) = t.seen(0.59, way);
                self.button(p, seen, 1.6, color)?;
            }
            self.threads(&[seen(t, [(0.565, 0.10), (0.565, 0.28)]), seen(t, [(0.605, 0.10), (0.605, 0.28)])], dark, 0.6, 0.7)?;
        }
        // Its helmet goes on this ring.
        let (at, metal) = (ring(d.pose, 20.8, 0.6), Ramp::of(hex(0xC4CCD8)));
        let line = |low: f32| (0..=16).map(|i| at(mix(-1.8, 1.8, i as f32 / 16.0)) + v(0.0, low)).collect::<Vec<_>>();
        self.threads(&[line(0.0)], metal.at(0.0), 0.8, 7.4)?;
        self.cord(&line(0.0), 6.4, &metal, d, true)?;
        self.threads(&[line(0.9)], second.at(0.0), 0.9, 2.0)?;
        self.threads(&[line(0.9)], second.at(0.55), 1.0, 1.4)
    }

    /// The part of the arm in one of them.
    pub(super) fn coat_sleeve(&mut self, d: &Dress, arm: &Limb, to: f32) -> Result<()> {
        let worn = d.doll.dye.worn;
        let [ramp, second] = worn.jacket;
        let beside = |t: f32, x: f32| { let (p, way) = arm.at(t); p + way.side() * (arm.width(t) * x) };
        match d.doll.look.clothes.jacket.kind {
            JacketKind::Coat => {
                self.tube(arm, (-1.0, to), &|t| 3.2 + 0.5 * t.max(0.0), &ramp, d)?;
                // A strap with a button.
                self.tube(arm, (0.76, 0.845), &|_| 4.1, &ramp, d)?;
                self.threads(&[across(arm, 0.925, 3.3)], second.at(0.5), 0.95, 0.8)?;
                self.button(beside(0.80, 0.30), 1.0, 1.05, second.at(0.5))
            }
            JacketKind::Bisht => {
                if wear::shows_cuff(&d.doll.look) {
                    self.tube(arm, (0.72, 1.0), &|_| 1.5, &worn.shirt[0], d)?;
                }
                // Wider and wider.
                let fat = |t: f32| 2.4 + 6.4 * t.max(0.0).powi(2);
                self.tube(arm, (-1.0, to), &fat, &ramp, d)?;
                let (one, two) = (across(arm, to - 0.10, fat(to - 0.10)), across(arm, to, fat(to)));
                let edge: Vec<V2> = one.iter().copied().chain(two.iter().rev().copied()).collect();
                self.cloth(&edge, &second, d)?;
                let zigzag = (0..=12).map(|i| { let (x, t) = (i as f32 / 6.0 - 1.0, if i % 2 == 0 { to - 0.075 } else { to - 0.025 }); let (p, way) = arm.at(t); p + way.side() * ((arm.width(t) + fat(t)) * x * 0.94) + way * (1.1 * (1.0 - x * x)) }).collect();
                self.threads(&[zigzag], second.at(0.0), 0.8, 0.55)
            }
            JacketKind::Robe => {
                self.tube(arm, (-1.0, 0.84), &|_| 3.4, &ramp, d)?;
                self.tube(arm, (0.74, to), &|_| 4.3, &second, d)
            }
            JacketKind::Space => {
                let hem = |t: f32| 3.4 + 1.1 * (t.max(0.0) * 3.0 * PI).sin().abs().powf(0.7);
                self.tube(arm, (-1.0, 0.90), &hem, &ramp, d)?;
                let folds: Vec<Vec<V2>> = [0.36f32, 0.43, 0.50].iter().map(|t| across(arm, *t, 3.0)).collect();
                self.threads(&folds, ramp.at(0.0), 0.30, 1.8)?;
                self.threads(&folds, ramp.at(0.0).times(0.8), 0.60, 0.6)?;
                self.tube(arm, (0.12, 0.21), &|t| hem(t) + 0.1, &second, d)?;
                self.tube(arm, (0.83, to), &|_| 2.7, &Ramp::of(hex(0xC4CCD8)), d)?;
                self.threads(&[across(arm, 0.89, 2.2)], second.at(0.5), 1.0, 1.2)
            }
            // The one of a doctor is plain.
            _ => {
                self.tube(arm, (-1.0, to), &|_| 2.9, &ramp, d)?;
                self.threads(&[across(arm, 0.88, 2.4)], ramp.at(0.0), 0.5, 0.6)?;
                self.button(beside(0.925, 0.40), 1.0, 0.8, ramp.at(0.25))
            }
        }
    }

    /// Only in front, from its breast down to its feet, and tied behind.
    pub(super) fn apron(&mut self, d: &Dress, trunk: &Ball, shadows: &[Shadow]) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.jacket;
        let t = Torso::long(trunk, d.pose, 3.6, (11.0, 28.0));
        let on = On { kind: JacketKind::Apron, all: bounds(&t.outline()), t, ramp, second };
        let (t, all) = (&on.t, on.all);
        const TOP: f32 = 0.205;
        const WAIST: f32 = 0.47;
        // The strings go around it, close to what is below.
        let (string, back) = (Ramp(second.0.map(|c| c.times(0.96))), on.back());
        let close = Torso::long(trunk, d.pose, 2.0, (11.0, 27.5));
        let around = close.row(WAIST + 0.03, -0.99, 0.99);
        self.threads(std::slice::from_ref(&around), string.at(0.0).times(0.8), 0.85, 3.0)?;
        self.threads(std::slice::from_ref(&around), string.at(0.55), 1.0, 2.1)?;
        let (p, behind) = t.seen(WAIST + 0.04, back);
        if behind > 0.05 {
            self.bow(d, p, v(behind.max(0.25), 1.0) * 0.72, &[string, string], true)?;
        }
        for side in SIDES {
            let strap = seen(t, (0..=6).map(|i| { let k = i as f32 / 6.0; (mix(0.0, TOP + 0.03, k), side * mix(0.62, 0.36, k)) }));
            self.threads(std::slice::from_ref(&strap), string.at(0.0).times(0.8), 0.85, 3.0)?;
            self.threads(&[strap], string.at(0.55), 1.0, 2.1)?;
        }
        // Half of how wide it is, from the bib to the skirt.
        let half = |k: f32| if k < WAIST { mix(0.42, 1.10, smooth(TOP + 0.02, WAIST, k).powi(2)) } else { 1.10 - 0.28 * smooth(0.90, 1.02, k).powi(2) };
        let edge = |side: f32| (0..=26).map(move |i| mix(TOP, 1.0, i as f32 / 26.0)).map(move |k| (k, side * half(k))).collect::<Vec<_>>();
        let row = |k: f32, from: f32, to: f32| (1..12).map(move |i| (k, mix(from, to, i as f32 / 12.0)));
        let line: Vec<(f32, f32)> = edge(1.0).into_iter().chain(row(1.0, half(1.0), -half(1.0))).chain(edge(-1.0).into_iter().rev()).chain(row(TOP, -half(TOP), half(TOP))).collect();
        // Of its edge alone one would see only a line.
        let Some(line) = t.patch(&line).filter(|line| (0..=26).any(|i| (line[i].x - line[64 - i].x).abs() > 3.0)) else { return Ok(()) };
        // Its shadow on what is below.
        let below = trunk.edge(36);
        let shape = self.through(&below, true)?;
        self.within(&shape, bounds(&below), |me| {
            let round: Vec<V2> = line.iter().chain(&line[..1]).map(|p| *p + v(-0.4, 0.5)).collect();
            [(5.4, 0.08), (3.2, 0.10), (1.6, 0.14)].iter().try_for_each(|(wide, dark)| me.threads(std::slice::from_ref(&round), d.deep.times(0.7), *dark, *wide))
        })?;
        let shape = self.corners(&line, true)?;
        self.outlined(&shape, &ramp);
        self.lay(&shape, all, &ramp, d)?;
        let round: Vec<V2> = line.iter().chain(&line[..1]).copied().collect();
        self.within(&shape, all, |me| {
            me.threads(std::slice::from_ref(&round), ramp.at(0.0), 0.7, 3.6)?;
            me.threads(&[round], second.at(0.55), 1.0, 2.6)
        })?;
        // A pocket over all of it, with a heart.
        if let Some(pocket) = on.plate((0.565, 0.80), (-0.52, 0.52)) {
            self.sewn(&pocket, all, &second, d)?;
            self.threads(&[seen(t, (0..=8).map(|i| (0.60, mix(-0.49, 0.49, i as f32 / 8.0))))], second.at(0.0), 0.55, 0.5)?;
            if let Some(at) = Fabric::torso(t, (0.0, 1.0)).spot(0.70, 0.0, 3.4) {
                let heart = self.heart_line()?;
                self.mark(super::prints::Mark::Heart, Some(&heart), ramp.at(0.5), &at, d);
            }
        }
        self.folded(&shape, all, t, &ramp, shadows, true, d)
    }
}
