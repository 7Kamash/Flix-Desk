//! Jackets and their sleeves. Those that are long, and those for work, are in
//! coats.rs.
use super::prints::{Fabric, Mark};
use super::tops::{knitted, ribbed, SIDES};
use super::{ribs, stitches, Dress, Painter, METAL, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{self, gap, ring, Torso, HEM};
use crate::clothes::JacketKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{point, Shadow};
use crate::geom::{bounds, mix, smooth, v, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;

/// A jacket as it is on the trunk now.
pub(super) struct On {
    pub kind: JacketKind,
    pub t: Torso,
    /// What it is between.
    pub all: (V2, V2),
    pub ramp: Ramp,
    pub second: Ramp,
}

impl On {
    fn new(d: &Dress, trunk: &Ball) -> On {
        use JacketKind::{Bomber, Life, Puffer, Raincoat, Safety, Space, Suit, Tuxedo, Vest};
        let kind = d.doll.look.clothes.jacket.kind;
        let (off, hem, flare) = match kind {
            Puffer => (4.4, HEM + 0.04, 0.8),
            Raincoat => (4.0, HEM + 0.13, 3.2),
            Suit | Tuxedo => (3.6, HEM + 0.09, 1.0),
            Vest => (3.2, HEM + 0.16, 0.2),
            Bomber => (4.6, HEM + 0.02, 0.0),
            Safety => (3.8, HEM + 0.04, 1.4),
            Life => (6.0, HEM - 0.02, 0.0),
            Space => (4.8, HEM + 0.08, 0.4),
            _ => (3.8, HEM + 0.02, 0.6),
        };
        let mut t = match wear::long_jacket(kind) { Some(low) => Torso::long(trunk, d.pose, off, low), None => Torso::new(trunk, d.pose.turn, off, hem, flare) };
        t.rings = match kind { Puffer => 5.0, Life => 3.0, _ => 0.0 };
        let [ramp, second] = d.doll.dye.worn.jacket;
        On { kind, all: bounds(&t.outline()), t, ramp, second }
    }

    pub fn open(&self, down: f32) -> f32 {
        gap(self.kind, down)
    }

    /// Whether one side of its opening is turned to you.
    pub fn faces(&self, side: f32, down: f32) -> bool {
        self.t.seen(down, side * self.open(down)).1 > 0.0
    }

    /// Its back, for what is sewn on there: the way around that doesn't cross
    /// an edge.
    pub fn back(&self) -> f32 {
        if self.t.nearest() < 0.0 { -PI } else { PI }
    }

    /// Cloth along one side of the opening: from where to where beside that,
    /// as `wide` says for each place down it.
    pub fn strip(&self, side: f32, (from, to): (f32, f32), wide: impl Fn(f32) -> (f32, f32)) -> Option<Vec<V2>> {
        let line = |outer: bool| (0..=24).map(|i| mix(from, to, i as f32 / 24.0)).map(|k| { let (a, b) = wide(k); (k, side * (self.open(k) + if outer { b } else { a })) }).collect::<Vec<_>>();
        self.t.patch(&line(false).into_iter().chain(line(true).into_iter().rev()).collect::<Vec<_>>())
    }

    /// Something flat with round corners on it, from one way around to another.
    pub fn plate(&self, (top, low): (f32, f32), (from, to): (f32, f32)) -> Option<Vec<V2>> {
        let (r, a) = (((low - top) * 0.22).min(0.035), (to - from) * 0.12);
        let row = |k: f32| (0..=6).map(move |i| (k, mix(from + a, to - a, i as f32 / 6.0)));
        self.t.patch(&row(top).chain([(top + r, to), (low - r, to)]).chain(row(low).rev()).chain([(low - r, from), (top + r, from)]).collect::<Vec<_>>())
    }

    /// Its two halves, as far as they are seen.
    fn halves(&self) -> Vec<Vec<V2>> {
        if self.kind != JacketKind::Vest {
            // Of one that is nearly behind one would see only a line.
            let wide = |half: &Vec<V2>| half.iter().zip(half.iter().rev()).map(|(a, b)| (a.x - b.x).abs()).fold(0.0, f32::max);
            return self.t.halves(|k| self.open(k)).into_iter().filter(|half| wide(half) > 1.8).collect();
        }
        // It goes down to a point on each side.
        let (t, to) = (&self.t, self.t.nearest());
        let low = |way: f32| { let a = ((way + PI).rem_euclid(TAU) - PI).abs(); if a < 0.30 { mix(0.86, 1.0, a / 0.30) } else { mix(1.0, 0.89, ((a - 0.30) / 0.50).min(1.0)) } };
        let x = |way: f32| (way - to).clamp(-FRAC_PI_2, FRAC_PI_2).sin();
        SIDES.into_iter().filter(|side| (0..=8).any(|i| 1.0 - side * x(side * self.open(i as f32 / 8.0)) > 0.02)).map(|side| {
            let (edge, inner) = (low(to + side * FRAC_PI_2), x(side * self.open(1.0)));
            let along = |k: usize| k as f32 / 24.0;
            (0..=24).map(|i| t.at(along(i) * edge, side))
                .chain((0..=24).map(|i| { let x = mix(side, inner, along(i)); t.at(low(x.asin() + to), x) }))
                .chain((0..=24).rev().map(|i| { let k = along(i) * low(self.open(1.0)); t.at(k, x(side * self.open(k))) }))
                .collect()
        }).collect()
    }

    /// Where the arms come out of those without sleeves.
    pub fn holes(&self) -> Vec<Vec<V2>> {
        SIDES.into_iter().flat_map(|side| {
            let mut lines = vec![Vec::new()];
            for i in 0..=28 {
                let (s, c) = (i as f32 / 28.0 * TAU).sin_cos();
                match self.t.seen(0.20 - 0.24 * c, side * (FRAC_PI_2 + 0.50 * s)) {
                    (p, seen) if seen > 0.02 => lines.last_mut().unwrap().push(p),
                    _ => lines.push(Vec::new()),
                }
            }
            lines
        }).filter(|l| l.len() > 1).collect()
    }
}

/// Across a sleeve, as a seam is.
pub(super) fn across(arm: &Limb, t: f32, more: f32) -> Vec<V2> {
    let ((p, way), wide) = (arm.at(t), arm.width(t) + more);
    (0..=8).map(|i| i as f32 / 4.0 - 1.0).map(|x| p + way.side() * (wide * x) + way * (1.1 * (1.0 - x * x))).collect()
}

impl Painter {
    /// Several outlines as one shape.
    fn shapes(&self, lines: &[Vec<V2>]) -> Result<ID2D1PathGeometry1> {
        self.path(|sink| for line in lines {
            unsafe {
                sink.BeginFigure(point(line[0]), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLines(&line[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }
        })
    }

    pub(super) fn jacket(&mut self, d: &Dress, trunk: &Ball, shadows: &[Shadow]) -> Result<()> {
        if d.doll.look.clothes.jacket.kind == JacketKind::Apron {
            return self.apron(d, trunk, shadows);
        }
        let on = On::new(d, trunk);
        let On { kind, t, all, ramp, .. } = &on;
        self.cast(&t.row(if *kind == JacketKind::Vest { 0.92 } else { 1.0 }, -0.85, 0.85), 0.9, 0.9, d.below(), trunk)?;
        // Its edges lie over what is below it.
        if !matches!(kind, JacketKind::Raincoat | JacketKind::Space) {
            let edges = SIDES.map(|side| t.opening(side, |k| on.open(k), (0.06, 1.0)));
            let deep = if d.doll.look.clothes.shirt.is_on() { d.doll.dye.worn.shirt[0].at(0.0).times(0.6) } else { d.deep.times(0.8) };
            let below = trunk.edge(36);
            let shape = self.through(&below, true)?;
            self.within(&shape, bounds(&below), |me| {
                [(6.0, 0.08), (3.6, 0.10), (1.8, 0.14)].iter().try_for_each(|(wide, dark)| me.threads(&edges, deep, *dark, *wide))
            })?;
        }
        let shape = self.shapes(&on.halves())?;
        self.outlined(&shape, ramp);
        self.lay(&shape, *all, ramp, d)?;
        self.within(&shape, *all, |me| me.woven(d, &on))?;
        self.folded(&shape, *all, t, ramp, shadows, !matches!(kind, JacketKind::Puffer | JacketKind::Life | JacketKind::Cardigan), d)?;
        self.jacket_trimmed(d, &on)
    }

    /// What is flat on its cloth, below the shadows.
    fn woven(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        let dark = ramp.at(0.0).times(0.7);
        // Light on something smooth.
        let shine = |me: &mut Self, by: f32| [(0.24f32, 0.52f32, 0.66f32), (0.60, 0.80, 0.80), (0.30, 0.46, -0.52)].iter().try_for_each(|(from, to, x)| {
            me.threads(&[(0..=6).map(|i| t.at(mix(*from, *to, i as f32 / 6.0), x + 0.06 * (i as f32 - 3.0) / 3.0)).collect()], WHITE, by, 2.6)
        });
        match on.kind {
            JacketKind::Puffer => {
                for i in 1..5 {
                    let down = i as f32 / 5.0;
                    self.threads(&[t.row(down - 0.02, -1.0, 1.0)], dark, 0.10, 5.0)?;
                    self.threads(&[t.row(down - 0.01, -1.0, 1.0)], dark, 0.16, 2.6)?;
                    self.threads(&[t.row(down, -1.0, 1.0)], dark, 0.55, 0.8)?;
                }
                let light: Vec<Vec<V2>> = (0..5).map(|i| t.row((i as f32 + 0.32) / 5.0, -0.85, 0.92)).collect();
                self.threads(&light, ramp.at(1.0), 0.16, 3.0)?;
                self.threads(&light, ramp.at(1.0), 0.18, 1.2)
            }
            JacketKind::Leather => {
                self.waistband(d, on, 0.89, second)?;
                shine(self, 0.13)
            }
            JacketKind::Vest => self.columns(&Fabric::torso(t, (0.0, 1.0)), second.at(0.6), 0.30, 5.6, 0.45),
            JacketKind::Bomber => {
                shine(self, 0.10)?;
                // The cloth is gathered above the band.
                let folds: Vec<Vec<V2>> = (0..34).filter_map(|i| { let way = i as f32 / 34.0 * TAU; (t.seen(0.8, way).1 > 0.1).then(|| vec![t.seen(0.89, way).0, t.seen(0.80 + 0.03 * (i % 3) as f32, way + 0.02).0]) }).collect();
                self.threads(&folds, dark, 0.30, 1.0)?;
                self.waistband(d, on, 0.89, second)
            }
            JacketKind::Varsity => {
                self.waistband(d, on, 0.88, ramp)?;
                self.threads(&[t.row(0.92, -1.0, 1.0), t.row(0.965, -1.0, 1.0)], second.at(0.55), 1.0, 1.1)
            }
            JacketKind::Track => {
                // An arrow over its breast, and the same behind.
                for back in [0.0, on.back()] {
                    for (at, high) in [(0.40, 0.085), (0.515, 0.026)] {
                        let row = |more: f32| (-6..=6).map(move |i| i as f32 / 6.0).map(move |x| (at + more - 0.12 * x.abs(), back + 1.62 * x)).collect::<Vec<_>>();
                        if let Some(band) = t.patch(&row(0.0).into_iter().chain(row(high).into_iter().rev()).collect::<Vec<_>>()) {
                            let band = self.corners(&band, true)?;
                            self.lay(&band, *all, second, d)?;
                        }
                    }
                }
                self.waistband(d, on, 0.91, ramp)
            }
            JacketKind::Cardigan => {
                self.threads(&knitted(t, (0.10, 0.90), 11, 28), ramp.at(0.0).times(0.8), 0.32, 0.6)?;
                self.waistband(d, on, 0.90, ramp)
            }
            _ => self.woven_coat(d, on),
        }
    }

    /// The knitted band at its lower edge.
    fn waistband(&mut self, d: &Dress, on: &On, from: f32, ramp: &Ramp) -> Result<()> {
        self.sewn(&on.t.band(from, 1.0), on.all, ramp, d)?;
        self.threads(&ribbed(&on.t, (from, 1.0), 46, 0.0), ramp.at(0.0).times(0.75), 0.55, 0.7)?;
        self.threads(&ribbed(&on.t, (from, 1.0), 46, 0.5), ramp.at(1.0), 0.22, 0.7)
    }

    /// What is sewn on it, over all.
    fn jacket_trimmed(&mut self, d: &Dress, on: &On) -> Result<()> {
        let On { t, all, ramp, second, .. } = on;
        let all = *all;
        let open = |down: f32| on.open(down);
        match on.kind {
            JacketKind::Suit => {
                self.lapels(d, on, 0.64, 0.40, None)?;
                for side in SIDES {
                    if let Some(flap) = t.patch(&[(0.77, side * 0.52), (0.77, side * 0.98), (0.83, side * 0.98), (0.83, side * 0.52)]) {
                        self.sewn(&flap, all, ramp, d)?;
                    }
                }
                // The cloth in its pocket is on the side of the heart.
                if let Some(cloth) = t.patch(&[(0.42, 0.62), (0.36, 0.66), (0.395, 0.73), (0.345, 0.79), (0.39, 0.86), (0.375, 0.92), (0.42, 0.93)]) {
                    self.sewn(&cloth, all, second, d)?;
                }
                for down in [0.66, 0.80] {
                    let (p, seen) = t.seen(down, open(down) + 0.08);
                    self.button(p, seen, 1.3, ramp.at(0.0))?;
                }
            }
            JacketKind::Tuxedo => {
                let wide = |k: f32| 0.05 + 0.33 * smooth(0.02, 0.26, k) * smooth(0.76, 0.36, k);
                for side in SIDES {
                    if let Some(welt) = t.patch(&[(0.765, side * 0.54), (0.75, side * 0.98), (0.79, side * 0.98), (0.805, side * 0.54)]) {
                        self.sewn(&welt, all, second, d)?;
                    }
                    if let (true, Some(silk)) = (on.faces(side, 0.4), on.strip(side, (0.04, 0.76), |k| (0.0, wide(k)))) {
                        self.sewn(&silk, all, second, d)?;
                        for (by, alpha) in [(2.6, 0.16), (1.1, 0.30)] {
                            self.threads(&[t.opening(side, |k| open(k) + wide(k) * 0.52, (0.20, 0.64))], second.at(1.0), alpha, by)?;
                        }
                    }
                }
                // A flower on the side of the heart.
                let (down, way) = (0.455, open(0.455) + 0.115);
                if let ((p, seen), Some(at)) = (t.seen(down, way), Fabric::torso(t, (0.0, 1.0)).spot(down, way, 2.5)) {
                    let leaf = |x: f32, y: f32| vec![p, p + v(x * 0.6 * seen, y * 0.3), p + v(x * seen, y)];
                    self.threads(&[leaf(-2.6, 3.0), leaf(1.2, 3.8)], hex(0x4F8A4B), 1.0, 1.5)?;
                    self.oval(p + v(0.0, 0.2), v(2.5 * seen.max(0.3), 2.6), hex(0x6E1420));
                    self.mark(Mark::Flower(hex(0x8E1F2B)), None, hex(0xD8404A), &at, d);
                }
                let (p, seen) = t.seen(0.755, open(0.755) + 0.055);
                self.button(p, seen, 1.6, second.at(0.5))?;
            }
            JacketKind::Vest => {
                self.threads(&[t.opening(1.0, |_| 0.0, (0.46, 0.86))], ramp.at(0.0), 0.8, 0.7)?;
                let edges: Vec<Vec<V2>> = SIDES.iter().map(|side| t.opening(*side, |k| open(k) + 0.045, (0.08, 0.46))).chain(on.holes()).collect();
                self.threads(&edges, ramp.at(0.0), 0.65, 0.6)?;
                for (down, from, to) in [(0.68, 0.34, 0.74), (0.46, 0.42, 0.70)] {
                    for side in SIDES {
                        if let Some(welt) = t.patch(&[(down, side * from), (down - 0.012, side * to), (down + 0.026, side * to), (down + 0.038, side * from)]) {
                            self.sewn(&welt, all, &Ramp(ramp.0.map(|c| c.to(ramp.at(1.0), 0.14))), d)?;
                        }
                    }
                }
                // The chain of its watch hangs from a button to a pocket.
                let chain: Vec<V2> = (0..=14).map(|i| i as f32 / 14.0).map(|k| t.seen(mix(0.645, 0.69, k) + 0.075 * (1.0 - (2.0 * k - 1.0).powi(2)), mix(0.02, 0.46, k))).filter(|p| p.1 > 0.05).map(|p| p.0).collect();
                self.threads(std::slice::from_ref(&chain), second.at(0.0).times(0.55), 0.8, 1.6)?;
                self.threads(std::slice::from_ref(&chain), second.at(0.75), 1.0, 0.9)?;
                self.threads(&chain.chunks(2).filter(|c| c.len() > 1).map(|c| vec![c[0], c[0].to(c[1], 0.3)]).collect::<Vec<_>>(), second.at(0.1), 0.9, 0.9)?;
                for down in [0.51, 0.62, 0.73, 0.84] {
                    let (p, seen) = t.seen(down, 0.02);
                    self.button(p, seen, 1.2, second.at(0.5))?;
                }
                // A strap and its buckle behind.
                let back = on.back();
                if let Some(strap) = t.patch(&(0..=8).map(|i| (0.60, back - 0.9 + 0.225 * i as f32)).chain((0..=8).rev().map(|i| (0.65, back - 0.9 + 0.225 * i as f32))).collect::<Vec<_>>()) {
                    self.sewn(&strap, all, ramp, d)?;
                    let (p, seen) = t.seen(0.625, back);
                    if seen > 0.1 {
                        self.block((p.x - 2.4 * seen, p.y - 1.9, p.x + 2.4 * seen, p.y + 1.9), 0.6, second.at(0.55), Some((second.at(0.0), 0.35)));
                        self.block((p.x - 1.2 * seen, p.y - 0.8, p.x + 1.2 * seen, p.y + 0.8), 0.3, ramp.at(0.2), None);
                    }
                }
            }
            JacketKind::Denim => {
                self.collar(d, on, ramp, 0.42)?;
                let seam = |lines: &[Vec<V2>]| self.threads(lines, second.at(0.5), 0.85, 0.55);
                seam(&SIDES.map(|side| t.opening(side, |k| open(k) + 0.09, (0.30, 1.0))))?;
                seam(&[t.opening(-1.0, |_| 0.70, (0.40, 0.90)), t.opening(1.0, |_| 0.70, (0.40, 0.90))])?;
                for side in SIDES {
                    let row = |down: f32| (0..=8).map(|i| t.seen(down, side * mix(open(down), 1.5, i as f32 / 8.0))).filter(|s| s.1 > 0.02).map(|s| s.0).collect::<Vec<_>>();
                    self.threads(&[row(0.37), row(0.895), row(0.985)], second.at(0.5), 0.85, 0.55)?;
                    if let Some(flap) = t.patch(&[(0.40, side * 0.46), (0.40, side * 0.94), (0.465, side * 0.94), (0.50, side * 0.70), (0.465, side * 0.46)]) {
                        self.sewn(&flap, all, ramp, d)?;
                        let (p, seen) = t.seen(0.465, side * 0.70);
                        self.button(p, seen, 0.9, METAL)?;
                    }
                }
                for down in [0.48, 0.63, 0.78, 0.94] {
                    let (p, seen) = t.seen(down, open(down) + 0.045);
                    self.button(p, seen, 1.0, METAL)?;
                }
            }
            JacketKind::Leather => {
                self.collar(d, on, second, 0.36)?;
                for side in SIDES {
                    let pocket: Vec<V2> = [(0.60, 0.56), (0.70, 0.70), (0.80, 0.80)].iter().map(|(k, w)| t.seen(*k, side * w)).filter(|s| s.1 > 0.02).map(|s| s.0).collect();
                    self.threads(std::slice::from_ref(&pocket), ramp.at(0.0).times(0.6), 1.0, 1.5)?;
                    self.threads(&[pocket], METAL, 0.9, 0.6)?;
                }
                self.zip(on, METAL)?;
            }
            JacketKind::Bomber => {
                for side in SIDES {
                    // The seam of the sleeve, and a pocket that is closed with a flap.
                    self.threads(&[[(0.06, 0.42), (0.20, 0.62), (0.34, 0.86), (0.44, 1.10)].iter().map(|(k, w)| t.seen(*k, side * w)).filter(|s| s.1 > 0.02).map(|s| s.0).collect()], ramp.at(0.0), 0.6, 0.6)?;
                    if let Some(flap) = t.patch(&[(0.585, side * 0.40), (0.655, side * 0.86), (0.725, side * 0.82), (0.70, side * 0.58), (0.655, side * 0.36)]) {
                        self.sewn(&flap, all, ramp, d)?;
                        let (p, seen) = t.seen(0.67, side * 0.60);
                        self.button(p, seen, 0.9, METAL)?;
                    }
                }
                self.zip(on, METAL)?;
                self.stand(d, on, second, (20.4, -0.2, 6.6))?;
            }
            JacketKind::Varsity => {
                let cloth = Fabric::torso(t, (0.0, 1.0));
                self.letters(&cloth, "M", (0.455, 0.43), 7.4, second.at(0.6), Some(ramp.at(0.0).times(0.7)))?;
                self.letters(&cloth, "M", (0.50, PI), 17.0, second.at(0.6), Some(ramp.at(0.0).times(0.7)))?;
                for side in SIDES {
                    if let Some(welt) = t.patch(&[(0.62, side * 0.52), (0.76, side * 0.80), (0.79, side * 0.73), (0.65, side * 0.45)]) {
                        self.sewn(&welt, all, second, d)?;
                    }
                }
                self.threads(&SIDES.map(|side| t.opening(side, |k| open(k) + 0.10, (0.24, 0.88))), ramp.at(0.0), 0.55, 0.5)?;
                for down in [0.36, 0.49, 0.62, 0.75, 0.94] {
                    let (p, seen) = t.seen(down, open(down) + 0.05);
                    self.button(p, seen, 1.15, second.at(0.6))?;
                }
                self.stand(d, on, ramp, (20.4, -0.2, 6.6))?;
            }
            JacketKind::Track => {
                self.threads(&[t.opening(1.0, |_| 0.0, (0.12, 1.0))], ramp.at(0.0).times(0.8), 0.9, 1.9)?;
                self.threads(&[t.opening(1.0, |_| 0.0, (0.12, 1.0))], second.at(0.55), 1.0, 0.9)?;
                let (p, seen) = t.seen(0.33, 0.0);
                if seen > 0.1 {
                    self.block((p.x - 0.9 * seen, p.y - 0.6, p.x + 0.9 * seen, p.y + 3.2), 0.7, METAL, Some((ramp.at(0.0), 0.35)));
                }
                for side in SIDES {
                    let pocket: Vec<V2> = [(0.66, 0.56), (0.74, 0.66), (0.83, 0.74)].iter().map(|(k, w)| t.seen(*k, side * w)).filter(|s| s.1 > 0.02).map(|s| s.0).collect();
                    self.threads(std::slice::from_ref(&pocket), ramp.at(0.0).times(0.8), 0.9, 1.5)?;
                    self.threads(&[pocket], second.at(0.55), 1.0, 0.7)?;
                }
                self.stand(d, on, ramp, (20.6, 0.0, 7.6))?;
            }
            JacketKind::Cardigan => {
                for side in SIDES {
                    // A pocket with an edge in the other color.
                    if let Some(pocket) = t.patch(&[(0.66, side * 0.34), (0.66, side * 0.60), (0.66, side * 0.86), (0.87, side * 0.84), (0.88, side * 0.60), (0.87, side * 0.36)]) {
                        self.threads(&[pocket], ramp.at(0.0), 0.7, 0.8)?;
                    }
                    if let Some(rim) = t.patch(&[(0.65, side * 0.32), (0.65, side * 0.60), (0.65, side * 0.88), (0.695, side * 0.88), (0.695, side * 0.60), (0.695, side * 0.32)]) {
                        self.sewn(&rim, all, second, d)?;
                    }
                }
                for side in SIDES {
                    if let (true, Some(band)) = (on.faces(side, 0.6), on.strip(side, (0.04, 1.0), |_| (0.0, 0.135))) {
                        self.sewn(&band, all, second, d)?;
                        let ribs: Vec<Vec<V2>> = (0..30).map(|i| mix(0.06, 0.99, i as f32 / 29.0)).filter(|k| t.seen(*k, side * open(*k)).1 > 0.05).map(|k| vec![t.seen(k, side * (open(k) + 0.02)).0, t.seen(k, side * (open(k) + 0.115)).0]).collect();
                        self.threads(&ribs, second.at(0.0), 0.45, 0.55)?;
                    }
                }
                for down in [0.60, 0.73, 0.86] {
                    let (p, seen) = t.seen(down, open(down) + 0.068);
                    self.button(p, seen, 1.5, ramp.at(0.0).times(0.8))?;
                }
            }
            JacketKind::Puffer => {
                self.zip(on, second.at(0.5))?;
                self.neck(d, ramp, 21.0, 0.0, 8.6, false)?;
            }
            JacketKind::Raincoat => {
                self.threads(&[t.opening(1.0, |_| 0.16, (0.2, 1.0))], ramp.at(0.0), 0.75, 0.7)?;
                for down in [0.40, 0.56, 0.72, 0.88] {
                    let (p, seen) = t.seen(down, 0.05);
                    self.button(p, seen, 1.5, second.at(0.5))?;
                }
                for side in SIDES {
                    if let Some(flap) = t.patch(&[(0.70, side * 0.44), (0.70, side * 0.98), (0.79, side * 0.98), (0.79, side * 0.44)]) {
                        self.sewn(&flap, all, ramp, d)?;
                    }
                }
                self.threads(&[t.row(0.965, -0.98, 0.98)], ramp.at(0.0), 0.45, 0.5)?;
                self.hood(d, ramp)?;
            }
            _ => self.trimmed_coat(d, on)?,
        }
        Ok(())
    }

    /// Two lapels, cut in where the collar begins. They end `low` on a usual
    /// jacket, and are so `wide`; some have an edge of another color.
    pub(super) fn lapels(&mut self, d: &Dress, on: &On, low: f32, wide: f32, edge: Option<Rgb>) -> Result<()> {
        let light = Ramp(on.ramp.0.map(|c| c.to(on.ramp.at(1.0), 0.12)));
        let like = |down: f32| if wear::long_jacket(on.kind).is_some() { on.t.like(down) } else { down };
        for side in SIDES {
            let e = |down: f32, more: f32| { let down = like(down); (down, side * (on.open(down) + more)) };
            let by = wide / 0.40;
            let lapel = [e(low, 0.0), e(0.30, wide), e(0.27, 0.27 * by), e(0.19, 0.38 * by), e(0.08, 0.30 * by), e(0.08, 0.0), e(0.20, 0.0), e(0.34, 0.0), e(mix(0.34, low, 0.53), 0.0)];
            if let (true, Some(line)) = (on.faces(side, like(0.4)), on.t.patch(&lapel)) {
                self.sewn(&line, on.all, &light, d)?;
                if let Some(edge) = edge {
                    self.threads(&[line[..5].iter().map(|p| *p + v(-side * 0.25, -0.2)).collect()], edge, 1.0, 0.9)?;
                }
            }
        }
        Ok(())
    }

    /// Two flaps that lie down beside the opening.
    fn collar(&mut self, d: &Dress, on: &On, ramp: &Ramp, wide: f32) -> Result<()> {
        for side in SIDES {
            let e = |down: f32, more: f32| (down, side * (on.open(down) + more));
            if let (true, Some(flap)) = (on.t.seen(0.2, side * on.open(0.2)).1 > -0.2, on.t.patch(&[e(0.08, -0.04), e(0.22, -0.02), e(0.37, 0.08), e(0.33, wide), e(0.18, wide + 0.12), e(0.08, wide + 0.12)])) {
                self.sewn(&flap, on.all, ramp, d)?;
            }
        }
        Ok(())
    }

    /// A collar that stands around the neck and is open in front: how wide that
    /// ring is, how low, and how thick.
    pub(super) fn stand(&mut self, d: &Dress, on: &On, ramp: &Ramp, (wide, low, thick): (f32, f32, f32)) -> Result<()> {
        const TO: f32 = 1.8;
        let (at, front, open) = (ring(d.pose, wide, low), -on.t.nearest(), on.open(0.14).max(0.05));
        let stripes = match on.kind { JacketKind::Varsity => &[-0.18, 0.20][..], JacketKind::Track => &[-0.22][..], _ => &[] };
        for (from, to) in [(-TO, (front - open).clamp(-TO, TO)), ((front + open).clamp(-TO, TO), TO)] {
            if to - from < 0.16 {
                continue;
            }
            // What is left of it when it goes behind the chin is thinner.
            let thick = thick * smooth(-0.1, 1.0, to - from);
            let line: Vec<V2> = (0..=16).map(|i| at(mix(from, to, i as f32 / 16.0))).collect();
            self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.8, thick + 0.9)?;
            self.cord(&line, thick, ramp, d, true)?;
            let limb = Limb::new(&line, &[thick * 0.5; 17]);
            if on.kind != JacketKind::Track {
                let count = ((to - from) * 11.0) as usize + 1;
                let ticks: Vec<Vec<V2>> = (1..count).map(|i| { let (p, way) = limb.at(i as f32 / count as f32); let side = way.side() * (thick * 0.40); vec![p - side, p + side] }).collect();
                self.threads(&ticks, ramp.at(0.0).times(0.75), 0.50, 0.7)?;
            }
            for off in stripes {
                self.threads(&[(0..=16).map(|i| { let (p, way) = limb.at(i as f32 / 16.0); p + way.side() * (off * thick) }).collect()], on.second.at(0.6), 1.0, 1.1)?;
            }
        }
        Ok(())
    }

    /// Along both sides of an opening.
    pub(super) fn zip(&self, on: &On, color: Rgb) -> Result<()> {
        for side in SIDES {
            let line = on.t.opening(side, |k| on.open(k) + 0.03, (0.16, 0.98));
            self.threads(std::slice::from_ref(&line), color.times(0.35), 0.8, 1.7)?;
            self.threads(&[line], color, 1.0, 0.9)?;
        }
        Ok(())
    }

    /// The narrow band at the hand, all around it.
    pub(super) fn rib(&mut self, d: &Dress, arm: &Limb, (from, to): (f32, f32), ramp: &Ramp) -> Result<()> {
        self.tube(arm, (from, to), &|_| 0.9, ramp, d)?;
        self.threads(&ribs(arm, arm.width(to) + 0.7, (from + 0.01, to - 0.01), 9, 0.5), ramp.at(0.0), 0.45, 0.7)
    }

    /// The part of the arm in a jacket.
    pub(super) fn jacket_sleeve(&mut self, d: &Dress, arm: &Limb) -> Result<()> {
        let (worn, kind, to) = (d.doll.dye.worn, d.doll.look.clothes.jacket.kind, wear::sleeves(&d.doll.look));
        let [ramp, second] = worn.jacket;
        let button = |me: &mut Self, t: f32, color: Rgb| -> Result<()> { let (p, way) = arm.at(t); me.button(p + way.side() * (arm.width(t) * 0.45), 1.0, 0.85, color) };
        let shine = |me: &mut Self| me.threads(&[vec![arm.at(0.16).0 + v(1.6, -0.6), arm.at(0.30).0 + v(2.0, -0.4), arm.at(0.46).0 + v(1.6, 0.0)]], WHITE, 0.16, 2.2);
        match kind {
            JacketKind::Puffer => {
                self.tube(arm, (-1.0, 0.90), &|t| 2.4 + 1.5 * (t.max(0.0) / 0.90 * 4.0 * PI).sin().abs().powf(0.6), &ramp, d)?;
                let seams: Vec<Vec<V2>> = [0.25f32, 0.5, 0.75].iter().map(|t| across(arm, t * 0.90, 2.0)).collect();
                self.threads(&seams, ramp.at(0.0), 0.22, 2.4)?;
                self.threads(&seams, ramp.at(0.0).times(0.8), 0.60, 0.8)?;
                self.rib(d, arm, (0.89, to), &second)
            }
            JacketKind::Leather => {
                self.tube(arm, (-1.0, 0.90), &|_| 2.8, &ramp, d)?;
                shine(self)?;
                self.rib(d, arm, (0.88, to), &second)
            }
            JacketKind::Bomber => {
                self.tube(arm, (-1.0, 0.90), &|t| 3.2 + 0.6 * smooth(0.4, 0.8, t), &ramp, d)?;
                shine(self)?;
                // A small pocket with a zip.
                let beside = |t: f32, x: f32| { let (p, way) = arm.at(t); p + way.side() * (arm.width(t) * x) };
                self.threads(&[vec![beside(0.26, -0.42), beside(0.26, 0.34), beside(0.56, 0.34), beside(0.56, -0.42), beside(0.26, -0.42)]], ramp.at(0.0), 0.7, 0.6)?;
                self.threads(&[vec![beside(0.30, -0.12), beside(0.52, -0.12)]], METAL, 0.95, 0.9)?;
                self.rib(d, arm, (0.87, to), &second)
            }
            JacketKind::Varsity => {
                self.tube(arm, (-1.0, 0.90), &|_| 2.9, &second, d)?;
                shine(self)?;
                self.rib(d, arm, (0.84, to), &ramp)?;
                self.threads(&[across(arm, 0.875, 0.5), across(arm, 0.93, 0.5)], second.at(0.6), 1.0, 0.9)
            }
            JacketKind::Track => {
                self.tube(arm, (-1.0, 0.92), &|_| 2.7, &ramp, d)?;
                let along = |x: f32| (0..=8).map(|i| { let t = mix(-0.04, 0.88, i as f32 / 8.0); let (p, way) = arm.at(t); p + way.side() * ((arm.width(t) + 2.7) * x) }).collect::<Vec<_>>();
                self.threads(&[along(-0.20), along(0.20)], second.at(0.55), 1.0, 1.7)?;
                self.rib(d, arm, (0.89, to), &ramp)
            }
            JacketKind::Cardigan => {
                self.tube(arm, (-1.0, 0.90), &|_| 3.0, &ramp, d)?;
                self.threads(&stitches(arm, arm.width(0.5) + 2.0, (0.02, 0.84), 2.6), ramp.at(0.0).times(0.8), 0.30, 0.55)?;
                self.rib(d, arm, (0.84, to), &second)
            }
            JacketKind::Suit | JacketKind::Tuxedo | JacketKind::Denim | JacketKind::Raincoat => {
                let cuff = wear::shows_cuff(&d.doll.look);
                if cuff {
                    // The shirt looks out below it.
                    self.tube(arm, (0.80, 1.0), &|_| 1.5, &worn.shirt[0], d)?;
                }
                self.tube(arm, (-1.0, if cuff { 0.88 } else { to }), &|_| if kind == JacketKind::Raincoat { 3.3 } else { 2.7 }, &ramp, d)?;
                match kind {
                    JacketKind::Suit | JacketKind::Tuxedo => {
                        let color = if kind == JacketKind::Suit { ramp.at(0.0) } else { second.at(0.6) };
                        button(self, 0.75, color)?;
                        button(self, 0.82, color)
                    }
                    JacketKind::Denim => {
                        self.threads(&[across(arm, 0.85, 1.6), across(arm, 0.955, 1.6)], second.at(0.5), 0.85, 0.55)?;
                        button(self, 0.905, METAL)
                    }
                    _ => self.threads(&[across(arm, 0.88, 2.2)], ramp.at(0.0), 0.5, 0.6),
                }
            }
            _ => self.coat_sleeve(d, arm, to),
        }
    }
}
