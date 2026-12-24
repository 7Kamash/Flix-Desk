//! Socks: what is around the ankle, and the foot in them.
use super::prints::{Fabric, Mark};
use super::{Dress, Painter, WHITE};
use crate::body::figure::Sole;
use crate::body::shape::Ball;
use crate::body::wear;
use crate::clothes::{ShoesKind, SocksKind};
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, point};
use crate::geom::{bounds, mix, smooth, v, Dice, Turn, V2, V3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_FILL_MODE_WINDING};
use windows::Win32::Graphics::Direct2D::ID2D1PathGeometry1;

const RAINBOW: [Rgb; 6] = [hex(0xE5484D), hex(0xF5903D), hex(0xF7CE46), hex(0x5DB85C), hex(0x4A90D9), hex(0x8E6BD0)];

/// How far above the ground they go, and how much of that is the band at the
/// top.
fn high(kind: SocksKind) -> (f32, f32) {
    match kind {
        SocksKind::Football => (16.4, 3.4),
        SocksKind::Striped | SocksKind::Argyle | SocksKind::Rainbow => (15.4, 1.8),
        SocksKind::Wool => (15.6, 4.2),
        SocksKind::Snow => (15.4, 2.2),
        SocksKind::Fluffy => (13.6, 0.0),
        SocksKind::Sport => (14.6, 0.0),
        _ => (14.6, 2.0),
    }
}

/// All that is within `wide` radians of a place on a ball of radius 1, as it is
/// seen. Empty if that is behind.
fn near(at: V3, wide: f32) -> Vec<V2> {
    let (flat, to) = (at.x.hypot(at.z).max(1e-4), at.x.atan2(at.z));
    let ends: Vec<(V2, V2)> = (0..=40).filter_map(|i| {
        let y = i as f32 / 20.0 - 1.0;
        let r = (1.0 - y * y).max(0.0).sqrt();
        let half = ((wide.cos() - y * at.y) / (r * flat).max(1e-4)).clamp(-1.0, 1.0).acos();
        let (from, to) = ((to - half).max(-FRAC_PI_2), (to + half).min(FRAC_PI_2));
        (half > 0.0 && from < to).then(|| (v(r * from.sin(), y), v(r * to.sin(), y)))
    }).collect();
    ends.iter().map(|e| e.0).chain(ends.iter().rev().map(|e| e.1)).collect()
}

/// One of them as it stands: the ankle goes over into the foot.
struct Knit {
    turn: f32,
    high: f32,
    foot: Ball,
}

impl Knit {
    fn new(turn: f32, high: f32) -> Knit {
        let (s, c) = turn.sin_cos();
        // Longer than wide, with its toes ahead.
        let half = v(((10.9 * c).powi(2) + (12.3 * s).powi(2)).sqrt(), mix(4.9, 5.7, s.abs()));
        Knit { turn, high, foot: Ball { square: (2.3, 2.9), ..Ball::round(v(1.1 * s, -half.y), half, Turn::new(turn, 0.0)) } }
    }

    /// The middle of it so far above the ground, and half of how wide it is.
    fn size(&self, up: f32) -> (f32, f32) {
        let (s, k) = (self.turn.sin(), smooth(9.6, 4.8, up));
        (mix(-2.7 * s, self.foot.middle.x, k), mix(mix(11.0, 9.5, s.abs()) + 0.03 * (up - 9.0), self.foot.half.x, k))
    }

    /// `x` is from its left to its right side.
    fn at(&self, up: f32, x: f32) -> V2 {
        let (middle, half) = self.size(up);
        v(middle + half * x, -up + 1.3 * (1.0 - x * x) * smooth(0.0, 4.0, up))
    }

    /// What is around the ankle, down to somewhere in the foot. It gets narrow
    /// there, to go into a shoe.
    fn shaft(&self, from: f32) -> Vec<V2> {
        let edge = |x: f32| (0..=8).map(|i| mix(from, 5.2, i as f32 / 8.0)).map(|up| self.at(up, x * (1.0 - 0.11 * smooth(7.4, 5.2, up)))).collect::<Vec<_>>();
        self.row(from).into_iter().chain(edge(1.0)).chain(edge(-1.0).into_iter().rev()).collect()
    }

    fn row(&self, up: f32) -> Vec<V2> {
        (0..=14).map(|i| self.at(up, i as f32 / 7.0 - 1.0)).collect()
    }

    fn band(&self, from: f32, to: f32) -> Vec<V2> {
        self.row(from).into_iter().chain(self.row(to).into_iter().rev()).collect()
    }

    /// From one height above the ground down to another.
    fn cloth(&self, from: f32, to: f32) -> Fabric<'_> {
        let at = move |down: f32, way: f32| { let (s, c) = (self.turn + way).sin_cos(); (self.at(mix(from, to, down), s), c) };
        Fabric::new(at, from - to, 10.9 * TAU, -self.turn)
    }
}

impl Painter {
    /// Many of them as one.
    fn joined(&self, all: &[&[V2]]) -> Result<ID2D1PathGeometry1> {
        self.path(|sink| for line in all.iter().filter(|l| l.len() > 2) {
            unsafe {
                sink.SetFillMode(D2D1_FILL_MODE_WINDING);
                sink.BeginFigure(point(line[0]), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLines(&line[1..].iter().map(|p| point(*p)).collect::<Vec<_>>());
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            }
        })
    }

    /// Around the ankle, and the whole foot if there is no shoe on it. `i` is 0
    /// for the left one on the screen.
    pub(super) fn sock(&mut self, d: &Dress, f: &Sole, i: usize) -> Result<()> {
        let shoes = d.doll.look.clothes.shoes.kind;
        // Sandals show the foot.
        let bare = matches!(shoes, ShoesKind::None | ShoesKind::Sandals | ShoesKind::FlipFlops);
        if wear::boots(shoes) || f.sole > 0.5 && shoes != ShoesKind::None {
            return Ok(());
        }
        let kind = d.doll.look.clothes.socks.kind;
        let [first, other] = d.doll.dye.worn.socks;
        let (ramp, second) = if kind == SocksKind::Odd && i == 1 { (other, first) } else { (first, other) };
        let view = &placed(f.at, 0.0, v(f.size, f.size), d.view);
        let d = &Dress { view, ..*d };
        unsafe { self.dc.SetTransform(view) };
        if f.sole > 0.5 { self.sole_of(d, f, kind, &[ramp, second]) } else { self.standing(d, f, kind, &[ramp, second], bare) }
    }

    fn standing(&mut self, d: &Dress, f: &Sole, kind: SocksKind, [ramp, second]: &[Ramp; 2], bare: bool) -> Result<()> {
        let (high, cuff) = high(kind);
        let k = Knit::new(f.turn, high);
        // Long trousers hide the rest, also when the leg is stretched out.
        let hidden = wear::trousers(&d.doll.look) > 0.9;
        let from = if hidden { 8.4 } else { high };
        let (shaft, foot) = (k.shaft(from), k.foot.edge(44));
        let lines: Vec<&[V2]> = if bare { vec![&shaft, &foot] } else { vec![&shaft] };
        let points: Vec<V2> = lines.concat();
        let all = bounds(&points);
        let (all, wide) = ((all.0 - v(2.0, 1.0), all.1 + v(2.0, 1.0)), bounds(&points));
        for line in &lines {
            let shape = self.corners(line, true)?;
            self.outlined(&shape, ramp);
        }
        let shape = self.joined(&lines)?;
        self.lay(&shape, wide, ramp, d)?;
        let on = k.cloth(high - cuff, 0.4);
        self.within(&shape, all, |me| {
            me.knitted_in(&k, &on, kind, &[*ramp, *second], wide, d)?;
            // The toes and the heel are of the other color.
            if bare && kind != SocksKind::Fluffy {
                let color = if kind == SocksKind::Rainbow { Ramp::of(RAINBOW[0]) } else { *second };
                for (way, down, size) in [(0.0f32, 0.62f32, 0.92f32), (PI, 0.50, 0.80)] {
                    let line: Vec<V2> = near(k.foot.turn.of(V3::on_ball(way, down)), size).into_iter().map(|u| k.foot.at(u * 1.03)).collect();
                    if line.len() > 2 {
                        let cap = me.corners(&line, true)?;
                        me.lay(&cap, wide, &color, d)?;
                        me.threads(&[line], ramp.at(0.0), 0.40, 0.5)?;
                    }
                }
            }
            Ok(())
        })?;
        if kind == SocksKind::Fluffy {
            return self.fluffy(&k, &lines, (from, if bare { 1.0 } else { 7.4 }), &[*ramp, *second], d);
        }
        if cuff > 0.0 && !hidden {
            // Thicker than the rest, with ribs.
            let more = if kind == SocksKind::Wool { 1.0 } else { 0.25 };
            let band: Vec<V2> = k.band(high + 0.2, high - cuff).into_iter().map(|p| { let (middle, _) = k.size(high); v(middle + (p.x - middle) * (1.0 + more / 10.0), p.y) }).collect();
            let color = if matches!(kind, SocksKind::Plain | SocksKind::Rainbow) { ramp } else { second };
            self.sewn(&band, wide, color, d)?;
            let ribs = k.cloth(high + 0.2, high - cuff);
            let ticks: Vec<Vec<V2>> = (0..34).map(|n| n as f32 / 34.0 * TAU).filter(|way| ribs.at(0.5, *way).1 > 0.10).map(|way| vec![ribs.at(0.12, way).0, ribs.at(0.90, way).0]).collect();
            self.threads(&ticks, color.at(0.0), if kind == SocksKind::Wool { 0.42 } else { 0.30 }, if kind == SocksKind::Wool { 0.7 } else { 0.45 })?;
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Its pattern, from the band at the top down to the toes.
    fn knitted_in(&mut self, k: &Knit, on: &Fabric, kind: SocksKind, [ramp, second]: &[Ramp; 2], all: (V2, V2), d: &Dress) -> Result<()> {
        let ring = |me: &mut Self, from: f32, to: f32, ramp: &Ramp| -> Result<()> {
            let shape = me.corners(&k.band(from, to), true)?;
            me.lay(&shape, all, ramp, d)
        };
        let top = k.high;
        match kind {
            SocksKind::Striped => for i in 0..3 {
                let from = top - 3.6 - i as f32 * 3.7;
                ring(self, from, from - 1.85, second)?;
            },
            SocksKind::Dots => self.marks(on, &[(Mark::Dot, second.at(0.6))], 1.15, v(4.9, 3.6), d)?,
            SocksKind::Hearts => self.marks(on, &[(Mark::Heart, second.at(0.52))], 1.75, v(6.2, 4.2), d)?,
            SocksKind::Argyle => self.argyle(on, &[*ramp, *second])?,
            SocksKind::Rainbow => for (i, color) in RAINBOW.iter().enumerate() {
                let from = top - 2.2 - i as f32 * 1.75;
                ring(self, from, from - 1.8, &Ramp::of(*color))?;
            },
            SocksKind::Football => {
                ring(self, top - 4.6, top - 6.0, second)?;
                self.threads(&(0..26).map(|n| on.column((n as f32 + 0.5) / 26.0 * TAU)).filter(|l| l.len() > 1).collect::<Vec<_>>(), ramp.at(0.0), 0.16, 0.5)?;
            }
            SocksKind::Sport => {
                // Ribs all along its shaft, and two bands around that.
                self.threads(&(0..30).map(|n| k.cloth(top, 6.0).column((n as f32 + 0.5) / 30.0 * TAU)).filter(|l| l.len() > 1).collect::<Vec<_>>(), ramp.at(0.0), 0.30, 0.5)?;
                ring(self, top - 1.2, top - 2.7, second)?;
                ring(self, top - 3.6, top - 5.1, second)?;
            }
            SocksKind::Wool => {
                let (rows, count) = (8usize, 24usize);
                let lines: Vec<Vec<V2>> = (0..rows * count).filter_map(|i| {
                    let place = (((i / count) as f32 + 0.5) / rows as f32, (i % count) as f32 / count as f32 * TAU);
                    (on.at(place.0, place.1).1 > 0.12).then(|| [v(-1.15, -0.75), v(0.0, 0.70), v(1.15, -0.75)].map(|p| on.beside(place, p).0).to_vec())
                }).collect();
                self.threads(&lines, ramp.at(0.0).times(0.8), 0.42, 0.75)?;
            }
            SocksKind::Snow => {
                self.marks(on, &[(Mark::Flake, second.at(0.6))], 2.0, v(6.6, 5.0), d)?;
                let teeth: Vec<V2> = (0..=44).map(|i| mix(-FRAC_PI_2, FRAC_PI_2, i as f32 / 44.0)).map(|a| { let tooth = ((a - k.turn) * 11.0).cos(); k.at(top - 3.5 + tooth * 0.55, a.sin()) }).collect();
                self.threads(&[teeth], second.at(0.55), 1.0, 0.7)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Diamonds beside each other, and thin lines across them.
    fn argyle(&mut self, on: &Fabric, [ramp, second]: &[Ramp; 2]) -> Result<()> {
        let dark = ramp.at(0.0).times(0.85);
        let (count, rows) = (10usize, 2usize);
        let (half, tall) = (10.9 * PI / count as f32, 15.0 / rows as f32 * 0.5);
        for (row, i) in (0..rows).flat_map(|r| (0..count).map(move |i| (r, i))) {
            let place = ((row as f32 + 0.5) / rows as f32, i as f32 / count as f32 * TAU);
            let line = [v(0.0, -tall), v(half, 0.0), v(0.0, tall), v(-half, 0.0)].map(|p| on.beside(place, p * 0.96));
            if line.iter().any(|p| p.1 > 0.0) {
                let shape = self.corners(&line.map(|p| p.0), true)?;
                unsafe { self.dc.FillGeometry(&shape, self.ink(if (i + row) % 2 == 0 { second.at(0.5) } else { dark }, 1.0), None) };
            }
        }
        // From one middle to the next, both ways.
        let lines: Vec<Vec<V2>> = (0..count).flat_map(|i| [-1.0f32, 1.0].map(|way| (0..=10).map(|n| on.at(n as f32 / 10.0, (i as f32 + 0.5 + way * n as f32 / 10.0 * rows as f32) / count as f32 * TAU)).filter(|p| p.1 > 0.02).map(|p| p.0).collect::<Vec<_>>())).collect();
        self.threads(&lines, WHITE, 0.75, 0.4)
    }

    /// Soft all over: light and dark hairs, and longer ones around its edge.
    fn fluffy(&mut self, k: &Knit, lines: &[&[V2]], (from, to): (f32, f32), [ramp, second]: &[Ramp; 2], d: &Dress) -> Result<()> {
        let mut dice = Dice::new(17);
        let edge: Vec<V2> = lines.concat();
        let (low, high) = bounds(&edge);
        let middle = (low + high) * 0.5;
        // Only where the one is not on the other.
        let tufts: Vec<Vec<V2>> = edge.iter().filter(|p| !(p.y > -9.6 && p.y < -4.0 && (p.x - middle.x).abs() < k.foot.half.x * 0.80)).flat_map(|p| {
            let out = (*p - middle).unit();
            (0..5).map(|_| { let from = *p - out * dice.between(0.2, 1.4) + v(dice.about(), dice.about()) * 0.7; vec![from, from + (out + v(dice.about() * 0.6, 0.35 + dice.about() * 0.3)) * dice.between(1.2, 2.4)] }).collect::<Vec<_>>()
        }).filter(|l| l[1].y < 0.4).collect();
        self.threads(&tufts, ramp.at(0.36), 0.75, 0.5)?;
        self.threads(&tufts.iter().step_by(2).map(|l| vec![l[0] + v(0.3, -0.2), l[1] + v(0.3, -0.2)]).collect::<Vec<_>>(), ramp.at(0.76), 0.8, 0.4)?;
        let on = k.cloth(from, to);
        let mut hairs = |count: usize| (0..count).filter_map(|_| {
            let place = (dice.roll(), dice.roll() * TAU);
            let (p, seen) = on.at(place.0, place.1);
            (seen > 0.10).then(|| { let end = p + v(dice.about() * 1.4, dice.between(1.6, 2.8)); vec![p, p.to(end, 0.5) + v(dice.about() * 0.5, 0.0), end] })
        }).collect::<Vec<_>>();
        let (dark, light) = (hairs(260), hairs(300));
        self.threads(&dark, ramp.at(0.16), 0.32, 0.42)?;
        self.threads(&light, ramp.at(0.96), 0.55, 0.38)?;
        // A soft ring in the second color at its top.
        for (more, tone) in [(0.4, 0.24), (0.0, 0.62)] {
            for i in 0..if from < k.high { 0 } else { 10 } {
                let a = mix(-FRAC_PI_2, FRAC_PI_2, i as f32 / 9.0);
                let p = k.at(k.high - 0.4, a.sin() * 0.95);
                self.oval(p + v(0.0, if i % 2 == 0 { 0.3 } else { -0.3 }), v(1.9 + more, 1.9 + more), second.at(tone));
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// The foot in it as it is seen from below.
    fn sole_of(&mut self, d: &Dress, f: &Sole, kind: SocksKind, [ramp, second]: &[Ramp; 2]) -> Result<()> {
        let tall = mix(0.55, 1.0, (f.sole - 0.5) * 2.0);
        let edge: Vec<V2> = (0..48).map(|i| {
            let (s, c) = (i as f32 / 48.0 * TAU).sin_cos();
            let full = (c.abs().powf(2.3) + s.abs().powf(2.3)).powf(-1.0 / 2.3);
            v(c * full * 10.4 * mix(1.0, 0.86, (s + 1.0) * 0.5), (-9.0 + s * full * 9.4) * tall)
        }).collect();
        let shape = self.cloth(&edge, ramp, d)?;
        let all = bounds(&edge);
        let on = Fabric::new(move |down, way| { let (s, c) = way.sin_cos(); (v(s * 10.5, mix(-18.6, 0.4, down) * tall), c) }, 19.0 * tall, 10.5 * TAU, 0.0);
        self.within(&shape, all, |me| {
            let ring = |me: &mut Self, from: f32, to: f32, ramp: &Ramp| -> Result<()> {
                let row = |y: f32| (0..=10).map(|i| i as f32 / 5.0 - 1.0).map(|x| v(x * 12.0, (y - 1.4 * (1.0 - x * x)) * tall)).collect::<Vec<_>>();
                let shape = me.corners(&row(from).into_iter().chain(row(to).into_iter().rev()).collect::<Vec<_>>(), true)?;
                me.lay(&shape, all, ramp, d)
            };
            match kind {
                SocksKind::Striped => for y in [-12.2, -8.5, -4.8] {
                    ring(me, y, y + 1.85, second)?;
                },
                SocksKind::Dots => me.marks(&on, &[(Mark::Dot, second.at(0.6))], 1.15, v(4.9, 3.6), d)?,
                SocksKind::Hearts => me.marks(&on, &[(Mark::Heart, second.at(0.52))], 1.75, v(6.2, 4.2), d)?,
                SocksKind::Argyle => me.argyle(&on, &[*ramp, *second])?,
                SocksKind::Rainbow => for (i, color) in RAINBOW.iter().enumerate() {
                    let y = -14.0 + i as f32 * 1.75;
                    ring(me, y, y + 1.8, &Ramp::of(*color))?;
                },
                SocksKind::Snow => me.marks(&on, &[(Mark::Flake, second.at(0.6))], 2.0, v(6.6, 5.0), d)?,
                SocksKind::Wool => {
                    let lines: Vec<Vec<V2>> = (0..80).map(|i| v(((i % 10) as f32 - 4.5) * 2.4, (-16.5 + (i / 10) as f32 * 2.2) * tall)).map(|p| vec![p + v(-1.15, -0.75), p + v(0.0, 0.70), p + v(1.15, -0.75)]).collect();
                    me.threads(&lines, ramp.at(0.0).times(0.8), 0.42, 0.75)?;
                }
                _ => {}
            }
            if kind != SocksKind::Fluffy {
                let toe = if kind == SocksKind::Rainbow { Ramp::of(RAINBOW[0]) } else { *second };
                for (at, half) in [(v(0.0, -18.8 * tall), v(12.6, 5.6 * tall)), (v(0.0, 0.2), v(7.4, 5.2 * tall))] {
                    let line: Vec<V2> = (0..28).map(|i| { let (s, c) = (i as f32 / 28.0 * TAU).sin_cos(); at + v(c * half.x, s * half.y) }).collect();
                    let cap = me.corners(&line, true)?;
                    me.lay(&cap, all, &toe, d)?;
                    me.threads(&[line], ramp.at(0.0), 0.40, 0.5)?;
                }
            }
            Ok(())
        })?;
        if kind == SocksKind::Fluffy {
            // Pads that don't slip, as a paw has them.
            let mut dice = Dice::new(23);
            let tufts: Vec<Vec<V2>> = edge.iter().flat_map(|p| { let out = (*p - v(0.0, -8.9 * tall)).unit(); (0..7).map(|_| { let from = *p - out * dice.between(0.3, 2.2) + v(dice.about(), dice.about()) * 0.5; vec![from, from + (out + v(dice.about(), dice.about()) * 0.5) * dice.between(1.2, 2.4)] }).collect::<Vec<_>>() }).collect();
            self.threads(&tufts, ramp.at(0.34), 0.75, 0.5)?;
            self.threads(&tufts.iter().step_by(2).cloned().collect::<Vec<_>>(), ramp.at(0.78), 0.8, 0.4)?;
            let color = second.at(0.40);
            self.oval(v(0.0, -6.4 * tall), v(4.7, 3.7 * tall), color);
            for (x, y) in [(-5.4, -12.0), (0.0, -13.8), (5.4, -12.0)] {
                self.oval(v(x, y * tall), v(1.9, 2.1 * tall), color);
            }
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }
}
