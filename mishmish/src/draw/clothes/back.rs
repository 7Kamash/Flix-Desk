//! What it has on its back.
use super::prints::{Fabric, Mark};
use super::tops::SIDES;
use super::{Dress, Painter, WHITE};
use crate::body::shape::{Ball, Limb};
use crate::body::wear::{ring, Torso, HEM};
use crate::clothes::BackKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::{placed, stepped, Stop};
use crate::geom::{bounds, mix, smooth, v, v3, V2, V3};
use std::f32::consts::{PI, TAU};
use windows::core::Result;
use windows_numerics::Matrix3x2;

const DARK: Rgb = hex(0x1A1418);

/// Places behind it as they are seen: `x` is to the right when it looks at
/// you, `y` down from the middle of its trunk, and `z` to where it looks.
struct Behind {
    spin: (f32, f32),
    middle: V2,
}

impl Behind {
    fn at(&self, p: V3) -> V3 {
        let (s, c) = self.spin;
        v3(self.middle.x + p.x * c + p.z * s, self.middle.y + p.y, p.z * c - p.x * s)
    }

    /// Half of how wide something upright looks that is so wide and so deep.
    fn wide(&self, half: V2) -> f32 {
        (half.x * self.spin.1).hypot(half.y * self.spin.0)
    }

    /// Where something flat is seen that goes from its back to one side, and
    /// also further behind it: x is along it and y is down. The second one is
    /// how near its tip is.
    fn wing(&self, side: f32, back: f32) -> (Matrix3x2, f32) {
        let ((s, c), (bs, bc)) = (self.spin, back.sin_cos());
        let from = self.at(v3(side * 3.5, 0.0, -25.0));
        (Matrix3x2 { M11: side * bc * c - bs * s, M12: 0.0, M21: 0.0, M22: 1.0, M31: from.x, M32: from.y }, -bs * c - side * bc * s)
    }
}

/// Around something with round corners: `full` is 2 for an oval, and more for
/// what is nearly a square.
fn rounded(middle: V2, half: V2, full: f32) -> Vec<V2> {
    (0..32).map(|i| { let (s, c) = (i as f32 / 32.0 * TAU).sin_cos(); let by = (c.abs().powf(full) + s.abs().powf(full)).powf(-1.0 / full); middle + v(c * half.x, s * half.y) * by }).collect()
}

/// Cloth that hangs from its neck around its back, down to `hem` below the
/// middle of the trunk.
struct Cloak<'a> {
    on: &'a Behind,
    hem: f32,
    swing: f32,
    wind: V2,
}

impl Cloak<'_> {
    const TOP: f32 = -20.5;

    /// How far it is around there, to one side from its middle.
    fn reach(t: f32) -> f32 {
        mix(1.20, 1.46, t)
    }

    /// `t` is how far down it is, and `w` the way around it, 0 being behind.
    fn at(&self, t: f32, w: f32) -> V2 {
        let out = smooth(0.0, 0.34, t);
        let (x, z, wave) = (mix(12.0, 29.0, out) + 12.0 * t, mix(15.0, 31.0, out) + 8.0 * t, (w * 8.4).cos() * t);
        let p = self.on.at(v3(x * w.sin() * (1.0 + 0.045 * wave), mix(Self::TOP, self.hem, t) + 1.3 * wave * t, -z * w.cos() * (1.0 + 0.045 * wave))).flat();
        let neck = self.on.middle + v(0.0, Self::TOP);
        neck + (p - neck).turned(self.swing * t) + self.wind * (t * t)
    }

    /// From where to where around it one sees its outer side.
    fn outside(&self, t: f32) -> Option<(f32, f32)> {
        let ((s, c), far) = (self.on.spin, Self::reach(t));
        if s.abs() < 1e-3 {
            return (c < 0.0).then_some((-far, far));
        }
        let turns = (-0.95 * c / s).atan();
        let (from, to) = if s > 0.0 { (-far, turns.min(far)) } else { (turns.max(-far), far) };
        (to - from > 0.02).then_some((from, to))
    }

    /// The line around what is seen of its outer side.
    fn front(&self) -> Option<Vec<V2>> {
        let rows: Vec<(f32, (f32, f32))> = (0..=16).filter_map(|i| { let t = i as f32 / 16.0; Some((t, self.outside(t)?)) }).collect();
        let &(low, (from, to)) = rows.last()?;
        let hem = (1..24).map(|i| self.at(low, mix(from, to, i as f32 / 24.0)));
        Some(rows.iter().map(|(t, w)| self.at(*t, w.0)).chain(hem).chain(rows.iter().rev().map(|(t, w)| self.at(*t, w.1))).collect())
    }

    fn row(&self, t: f32, (from, to): (f32, f32)) -> Vec<V2> {
        (0..=24).map(|i| self.at(t, mix(from, to, i as f32 / 24.0))).collect()
    }

    /// The line around all of it.
    fn whole(&self) -> Vec<V2> {
        let rows: Vec<Vec<V2>> = (0..=16).map(|i| { let t = i as f32 / 16.0; let mut row = self.row(t, (-Self::reach(t), Self::reach(t))); row.sort_by(|a, b| a.x.total_cmp(&b.x)); row }).collect();
        rows.iter().map(|r| r[0]).chain(rows[16].iter().copied()).chain(rows.iter().rev().map(|r| r[24])).collect()
    }
}

impl Painter {
    /// `layer` is 0 for what is behind it, 1 for what goes over its shoulders
    /// in front, and 2 for what is over it when one sees it from behind.
    pub(super) fn back(&mut self, d: &Dress, trunk: &Ball, layer: usize) -> Result<()> {
        // Where it lies there is no room for it.
        let seen = stepped(smooth(0.80, 0.55, d.pose.lean.abs()));
        if seen <= 0.0 {
            return Ok(());
        }
        let (kind, on) = (d.doll.look.clothes.back.kind, &Behind { spin: d.pose.turn.sin_cos(), middle: trunk.middle });
        let now = layer == if on.spin.1 < -0.06 { 2 } else { 0 };
        self.faded(seen, v(90.0, 130.0), |me| match kind {
            BackKind::Cape => me.back_cape(d, on, layer),
            BackKind::Backpack if layer == 1 => me.back_straps(d, trunk),
            BackKind::Backpack if now => me.back_bag(d, on),
            BackKind::Wings | BackKind::Butterfly if now => {
                // The farther one is behind the other.
                let mut both = SIDES.map(|side| on.wing(side, if kind == BackKind::Wings { 0.42 } else { 0.34 }));
                both.sort_by(|a, b| a.1.total_cmp(&b.1));
                // They lift a little when it falls.
                let lift = (-d.pose.wind.y * 0.035).clamp(-0.10, 0.30) + d.pose.curl.abs().min(0.6) * 0.16;
                for (plane, _) in both {
                    let view = placed(v(0.0, 0.0), -lift, v(1.0, 1.0), &(plane * *d.view));
                    let d = &Dress { view: &view, light: v3(d.light.x * plane.M11.signum(), d.light.y, d.light.z), ..*d };
                    unsafe { me.dc.SetTransform(&view) };
                    if kind == BackKind::Wings { me.back_feathers(d)? } else { me.back_butterfly(d)? }
                }
                unsafe { me.dc.SetTransform(d.view) };
                Ok(())
            }
            _ => Ok(()),
        })
    }

    /// Over its shoulders and back below the arms, and across the breast.
    fn back_straps(&mut self, d: &Dress, trunk: &Ball) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.back;
        let t = Torso::new(trunk, d.pose.turn, if d.doll.look.clothes.jacket.is_on() { 5.0 } else { 3.6 }, HEM, 1.0);
        for side in SIDES {
            let along = |off: f32| (0..=10).map(move |i| { let k = i as f32 / 10.0; (mix(0.02, 0.80, k), side * (0.62 + 0.62 * smooth(0.45, 1.0, k) + off)) }).collect::<Vec<_>>();
            let Some(line) = t.patch(&along(-0.09).into_iter().chain(along(0.09).into_iter().rev()).collect::<Vec<_>>()) else { continue };
            self.threads(&[line.iter().map(|p| *p + v(-0.5, 0.8)).collect()], DARK, 0.14, 2.0)?;
            self.cloth(&line, &ramp, d)?;
            let seams = [-0.055, 0.055].map(|off| along(off).into_iter().map(|p| t.seen(p.0, p.1)).filter(|p| p.1 > 0.02).map(|p| p.0).collect());
            self.threads(&seams, second.at(0.6), 0.8, 0.45)?;
        }
        let (p, seen) = t.seen(0.50, 0.0);
        let band: Vec<V2> = (0..=8).map(|i| t.seen(0.50, mix(-0.55, 0.55, i as f32 / 8.0))).filter(|p| p.1 > 0.02).map(|p| p.0).collect();
        self.threads(std::slice::from_ref(&band), ramp.at(0.0), 1.0, 2.8)?;
        self.threads(&[band], ramp.at(0.45), 1.0, 2.0)?;
        if seen > 0.06 {
            self.cloth(&rounded(p, v(3.0 * seen, 1.9), 3.4), &second, d)?;
        }
        Ok(())
    }

    /// A school bag with a pocket in the second color.
    fn back_bag(&mut self, d: &Dress, on: &Behind) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.back;
        let (s, c) = on.spin;
        // Along places on its outer side, as far as they are seen: across it
        // from -1 to 1, and down.
        let line = |half: V2, z: f32, points: &[(f32, f32)]| points.iter().filter_map(|&(q, y)| {
            let out = (1.0 - q * q).max(0.0).sqrt();
            (-out * c / half.y - q * s / half.x > 0.0).then(|| on.at(v3(half.x * q, y, z - half.y * out)).flat())
        }).collect::<Vec<V2>>();
        let (bag, pocket) = ((v(18.0, 8.6), -31.5), (v(12.6, 4.0), -39.0));
        let dark = ramp.at(0.0).times(0.65);
        // What is further away comes first.
        for front in if c < 0.0 { [false, true] } else { [true, false] } {
            if front {
                let (at, half) = (on.at(v3(0.0, 4.4, pocket.1)).flat(), v(on.wide(pocket.0), 8.4));
                self.glow(at + v(-0.6, 1.0), half * 1.16, &[(0.0, dark, 0.45), (0.72, dark, 0.32), (1.0, dark, 0.0)])?;
                self.cloth(&rounded(at, half, 3.2), &second, d)?;
                let zip = [line(pocket.0, pocket.1, &(0..=12).map(|i| (mix(-0.84, 0.84, i as f32 / 12.0), 0.2)).collect::<Vec<_>>())];
                self.threads(&zip, second.at(0.0), 0.95, 1.4)?;
                self.threads(&zip, ramp.at(0.6), 0.9, 0.5)?;
                if let [p] = line(pocket.0, pocket.1, &[(0.0, 6.6)])[..] {
                    let star = self.mark_line(Mark::Star)?;
                    self.mark(Mark::Star, star.as_ref(), ramp.at(0.5), &placed(p, 0.0, v(c.abs(), 1.0) * 3.4, &Matrix3x2::identity()), d);
                }
            } else {
                let (at, half) = (on.at(v3(0.0, -5.5, bag.1)).flat(), v(on.wide(bag.0), 19.0));
                let shape = self.cloth(&rounded(at, half, 3.0), &ramp, d)?;
                // The zip goes up one side and down the other.
                let zip = [line(bag.0, bag.1, &(0..=20).map(|i| { let (s, c) = (PI + PI * i as f32 / 20.0).sin_cos(); (c * 0.80, -4.0 + s * 14.2) }).collect::<Vec<_>>())];
                self.threads(&zip, dark, 0.85, 1.7)?;
                self.threads(&zip, second.at(0.7), 0.9, 0.55)?;
                self.within(&shape, (at - half, at + half), |me| {
                    me.threads(&[vec![at + v(-30.0, 19.0), at + v(30.0, 19.0)]], dark, 0.42, 9.0)?;
                    me.threads(&[vec![at + v(-30.0, 14.5), at + v(30.0, 14.5)]], second.at(0.6), 0.8, 0.5)
                })?;
            }
        }
        Ok(())
    }

    /// One wing of an angel, from its back to the right: three rows of
    /// feathers over each other.
    fn back_feathers(&mut self, d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.back;
        // Its upper edge, and where the longest feathers end.
        let bone = Limb::new(&[v(0.0, -8.0), v(15.0, -26.0), v(32.0, -41.0), v(47.0, -43.0), v(54.0, -35.0)], &[4.6, 5.6, 5.2, 4.0, 2.4]);
        let ends = Limb::new(&[v(6.0, 10.0), v(24.0, 17.0), v(42.0, 13.0), v(56.0, -3.0), v(62.0, -23.0)], &[1.0; 5]);
        for (count, long, wide, paint, base) in [(10, 1.0f32, 4.6f32, second, 0.24f32), (9, 0.62, 4.4, ramp.to(&second, 0.45), 0.34), (8, 0.36, 4.2, ramp, 0.44)] {
            // The last ones are below those that are nearer to its back.
            for i in (0..count).rev() {
                let s = (i as f32 + 0.5) / count as f32;
                let from = bone.at(s * 0.98).0;
                self.back_feather(from, from.to(ends.at(s).0, long), wide * mix(1.1, 0.92, s), &paint, base)?;
            }
        }
        // The soft edge above them.
        self.tube(&bone, (0.0, 1.0), &|_| -0.6, &ramp, d)
    }

    /// One feather, light at its tip and dark where others lie over it.
    fn back_feather(&mut self, from: V2, to: V2, wide: f32, ramp: &Ramp, base: f32) -> Result<()> {
        let (way, side) = (to - from, (to - from).unit().side() * wide);
        let at = |t: f32, across: f32| from + way * t + side * across;
        let shape = self.through(&[at(0.0, 0.45), at(0.35, 0.86), at(0.72, 1.0), at(0.94, 0.62), at(1.0, 0.0), at(0.94, -0.62), at(0.72, -1.0), at(0.35, -0.86), at(0.0, -0.45)], true)?;
        let stops: [Stop; 3] = [(0.0, ramp.at(base - 0.22), 1.0), (0.45, ramp.at(base), 1.0), (1.0, ramp.at(base + 0.36), 1.0)];
        let brush = self.along(from, to, &Matrix3x2::identity(), &stops)?;
        unsafe {
            self.dc.DrawGeometry(&shape, self.ink(ramp.at(0.0).times(0.80), 0.55), 0.9, &self.round);
            self.dc.FillGeometry(&shape, &brush, None);
        }
        self.threads(&[vec![at(0.1, 0.0), at(0.90, 0.0)]], ramp.at(0.0), 0.38, 0.5)
    }

    /// One side of a butterfly: a large wing above a small one.
    fn back_butterfly(&mut self, d: &Dress) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.back;
        let low = [v(0.0, -4.0), v(14.0, -5.0), v(32.0, -5.0), v(46.0, 1.0), v(51.0, 12.0), v(45.0, 22.0), v(33.0, 24.0), v(20.0, 17.0), v(8.0, 6.0)];
        let high = [v(0.0, -7.0), v(8.0, -22.0), v(22.0, -40.0), v(40.0, -50.0), v(55.0, -48.0), v(62.0, -36.0), v(58.0, -20.0), v(46.0, -8.0), v(24.0, -2.0)];
        for (line, spots) in [(&low, [(v(36.0, 9.0), 4.6f32), (v(25.0, 6.0), 2.6)]), (&high, [(v(41.0, -31.0), 6.0), (v(26.0, -22.0), 3.4)])] {
            let (shape, all, from) = (self.through(line, true)?, bounds(line), line[0]);
            self.outlined(&shape, &second);
            // Light near its back, and dark at its edge.
            let brush = self.brush_at(from, v(46.0, 42.0), v(0.0, 0.0), &[(0.0, ramp.at(0.85), 1.0), (0.45, ramp.at(0.62), 1.0), (1.0, ramp.at(0.40), 1.0)])?;
            unsafe { self.dc.FillGeometry(&shape, &brush, None) };
            self.within(&shape, all, |me| {
                for (tone, wide) in [(0.30, 11.5), (0.52, 9.5)] {
                    unsafe { me.dc.DrawGeometry(&shape, me.ink(second.at(tone), 1.0), wide, &me.round) };
                }
                // Lines go from its back to the edge.
                let veins: Vec<Vec<V2>> = line[2..8].iter().map(|p| vec![from, from.to(*p, 0.5) + (*p - from).unit().side() * 1.2, *p]).collect();
                me.threads(&veins, second.at(0.30), 0.55, 0.8)?;
                for (at, r) in spots {
                    me.oval(at, v(r + 1.0, r + 1.0), second.at(0.42));
                    me.oval(at, v(r, r), ramp.at(0.98));
                    me.oval(at, v(r, r) * 0.42, second.at(0.30));
                }
                // Light dots along the edge.
                let inside = (all.0 + all.1) * 0.5;
                for (p, k) in (0..line.len()).flat_map(|i| [(i, 0.0f32), (i, 0.5)]) {
                    let p = line[p].to(line[(p + 1) % line.len()], k);
                    if p.x > 26.0 {
                        me.oval(p + (inside - p).unit() * 2.6, v(1.15, 1.15), WHITE);
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    /// One sees its inner side from the front, and all of it from behind.
    fn back_cape(&mut self, d: &Dress, on: &Behind, layer: usize) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.back;
        // Down to a little above the ground, and on it when it sits.
        let swing = ((d.pose.curl * 0.5).clamp(-0.6, 0.6) - d.pose.lean) * 0.6;
        let cloak = Cloak { on, hem: 26.0 + d.pose.up.min(0.0), swing, wind: d.pose.wind * 1.5 };
        let far = Cloak::reach(1.0);
        if layer == 0 && on.spin.1 > -0.75 {
            let (line, inner) = (cloak.whole(), Ramp(ramp.0.map(|c| c.times(0.70))));
            let shape = self.cloth(&line, &inner, d)?;
            self.within(&shape, bounds(&line), |me| (-3..=3).try_for_each(|i| me.soft((cloak.at(0.30, i as f32 * 0.39), cloak.at(1.0, i as f32 * 0.39)), v(26.0, 2.0), inner.at(0.0).times(0.7), 0.55, d)))?;
            let hem = cloak.row(0.95, (-far, far));
            return self.threads(&[hem], second.at(0.40), 1.0, 1.3);
        }
        if layer != 2 {
            return Ok(());
        }
        if let Some(line) = cloak.front() {
            let shape = self.cloth(&line, &ramp, d)?;
            let dark = ramp.at(0.0).times(0.75);
            let sees = |t: f32, w: f32| cloak.outside(t).is_some_and(|(a, b)| (a..=b).contains(&w));
            self.within(&shape, bounds(&line), |me| {
                // It falls in folds: dark in the hollows, light on the ridges.
                for i in -3..=3 {
                    let (low, high) = (i as f32 * TAU / 8.4, (i as f32 + 0.5) * TAU / 8.4);
                    if sees(0.7, high) {
                        me.soft((cloak.at(0.34, high), cloak.at(1.0, high)), v(19.0, 2.6), dark, 0.50, d)?;
                    }
                    if sees(0.7, low) {
                        me.soft((cloak.at(0.40, low), cloak.at(1.0, low)), v(17.0, 2.0), ramp.at(1.0), 0.34, d)?;
                    }
                }
                Ok(())
            })?;
            if let Some(seen) = cloak.outside(0.94) {
                self.threads(&[cloak.row(0.94, seen)], second.at(0.45), 1.0, 1.7)?;
            }
            // A star on it.
            let fabric = Fabric::new(|t, w| (cloak.at(t, w), if sees(t, w) { 1.0 } else { -1.0 }), 48.0, 33.0 * TAU, 0.0);
            if let Some(way) = fabric.spot(0.50, 0.0, 9.5) {
                let star = self.mark_line(Mark::Star)?;
                self.mark(Mark::Star, star.as_ref(), second.at(0.10), &(placed(v(0.0, 0.0), 0.0, v(1.1, 1.1), &way)), d);
                self.mark(Mark::Star, star.as_ref(), second.at(0.52), &way, d);
            }
        }
        // Rolled around its neck, with a clasp in front.
        let at = ring(d.pose, 21.4, 0.2);
        let line: Vec<V2> = (0..=20).map(|i| at(mix(-1.75, 1.75, i as f32 / 20.0))).collect();
        self.threads(std::slice::from_ref(&line), ramp.at(0.0), 0.75, 7.0)?;
        self.cord(&line, 6.1, &ramp, d, true)?;
        let (s, front) = on.spin;
        if front < 0.04 {
            return Ok(());
        }
        let (at, by) = (at(d.pose.turn) + v(s * 1.6, 0.4), v(front.max(0.35), 1.0));
        self.glow(at + v(-0.4, 1.0), by * 6.2, &[(0.0, DARK, 0.36), (0.72, DARK, 0.24), (1.0, DARK, 0.0)])?;
        self.oval(at, by * 4.9, second.at(0.0));
        self.glow_from(at, by * 4.4, d.light.flat() * 0.45, &[(0.0, second.at(1.0), 1.0), (0.45, second.at(0.66), 1.0), (1.0, second.at(0.24), 1.0)])
    }
}
