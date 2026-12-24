//! Low shoes: for sports, for at home and for the beach.
use super::last::{around, Hoop, Last, Shaft};
use super::prints::Mark;
use super::{Dress, Painter, WHITE};
use crate::body::figure::Sole;
use crate::clothes::ShoesKind;
use crate::color::{hex, Ramp};
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::{FRAC_PI_2, PI};
use windows::core::Result;

const RUNNER: [Hoop; 8] = [(-10.8, 6.2, 3.2, 8.4), (-9.0, 8.6, 3.2, 9.8), (-4.0, 9.4, 3.2, 9.0), (1.0, 9.9, 3.2, 8.4), (6.0, 9.9, 3.2, 6.9), (10.6, 8.6, 3.2, 5.9), (13.6, 6.0, 3.2, 5.0), (15.0, 3.6, 3.2, 4.2)];
/// Thick, and bent up a little at both ends.
const FOAM: [Hoop; 7] = [(-12.6, 7.4, 1.0, 4.4), (-10.0, 9.6, 0.0, 4.2), (-3.0, 10.4, 0.0, 3.8), (4.0, 10.7, 0.0, 3.6), (9.0, 10.3, 0.0, 3.6), (13.0, 8.2, 0.5, 3.7), (16.2, 4.6, 1.7, 4.0)];
const BOOT: [Hoop; 8] = [(-9.8, 6.0, 0.8, 5.4), (-8.0, 8.2, 0.8, 6.6), (-3.0, 9.0, 0.8, 6.6), (2.0, 9.5, 0.8, 6.0), (7.0, 9.4, 0.8, 4.7), (11.0, 7.8, 0.8, 3.9), (13.4, 5.4, 0.8, 3.2), (14.6, 3.2, 0.8, 2.4)];
const LOAFER: [Hoop; 8] = [(-10.0, 6.4, 1.6, 6.2), (-8.0, 8.6, 1.6, 7.6), (-3.0, 9.4, 1.4, 7.4), (2.0, 10.0, 1.2, 7.6), (7.0, 9.9, 1.2, 6.0), (11.0, 8.4, 1.2, 5.0), (13.6, 5.6, 1.2, 4.0), (14.8, 3.2, 1.2, 2.8)];
const SOFT: [Hoop; 7] = [(-9.4, 5.8, 0.2, 5.2), (-7.4, 8.0, 0.2, 6.0), (-2.0, 9.2, 0.0, 5.0), (3.0, 9.6, 0.0, 5.6), (8.0, 9.0, 0.0, 5.4), (12.0, 6.6, 0.0, 4.2), (14.4, 3.0, 0.3, 2.6)];
/// Only the front of it is closed.
const POINTED: [Hoop; 8] = [(-2.0, 9.8, 0.8, 7.0), (3.0, 10.2, 0.8, 7.2), (7.0, 9.4, 0.8, 5.9), (11.0, 7.0, 0.8, 4.8), (14.0, 4.6, 1.4, 4.6), (16.6, 2.9, 3.0, 5.8), (18.4, 1.7, 5.4, 8.0), (19.0, 0.6, 7.6, 9.4)];
const ROUND: [Hoop; 7] = [(-2.4, 10.4, 1.6, 7.0), (2.0, 10.9, 1.6, 8.4), (6.0, 11.0, 1.6, 8.6), (10.0, 10.4, 1.6, 7.7), (13.0, 8.6, 1.6, 6.2), (15.0, 6.0, 1.6, 4.7), (16.2, 3.4, 1.6, 3.2)];
/// A foot's own length, for what is open behind.
const UNDER: [Hoop; 7] = [(-10.4, 6.8, 0.0, 2.0), (-8.0, 9.2, 0.0, 2.0), (-1.0, 10.2, 0.0, 2.0), (6.0, 11.0, 0.0, 2.0), (11.0, 10.0, 0.0, 2.0), (14.0, 7.6, 0.0, 2.0), (16.0, 4.4, 0.0, 2.0)];
const BUNNY: [Hoop; 7] = [(-10.0, 6.4, 0.6, 5.8), (-8.0, 8.8, 0.6, 7.2), (-2.0, 9.8, 0.6, 7.6), (4.0, 10.4, 0.6, 8.8), (9.0, 10.4, 0.6, 9.2), (13.0, 8.6, 0.6, 7.6), (16.0, 5.0, 0.6, 4.6)];
const DINO: [Hoop; 7] = [(-10.0, 6.8, 0.2, 6.6), (-8.0, 9.2, 0.2, 7.8), (-2.0, 10.0, 0.0, 8.2), (4.0, 10.6, 0.0, 7.8), (9.0, 10.8, 0.0, 6.4), (12.0, 10.0, 0.0, 5.4), (14.0, 8.0, 0.0, 4.2)];
/// The foot of a flipper, and what one swims with.
const POCKET: [Hoop; 6] = [(-9.8, 6.4, 0.3, 4.4), (-7.0, 8.6, 0.3, 5.0), (0.0, 9.4, 0.3, 6.6), (6.0, 9.4, 0.3, 6.4), (10.0, 8.8, 0.3, 5.2), (12.6, 7.6, 0.3, 4.2)];
const BLADE: [Hoop; 6] = [(8.0, 8.8, 0.0, 4.8), (13.0, 9.8, 0.0, 3.6), (19.0, 11.2, 0.0, 2.7), (25.0, 12.6, 0.0, 2.0), (30.0, 13.2, 0.0, 1.5), (31.4, 12.6, 0.0, 1.1)];

/// The line around something with fur of its own.
fn fluffy(line: &[V2], long: f32) -> Vec<V2> {
    let (low, high) = bounds(line);
    let middle = v((low.x + high.x) * 0.5, high.y);
    line.windows(2).enumerate().flat_map(|(i, p)| {
        let (at, out) = (p[0].to(p[1], 0.5), (p[1] - p[0]).side());
        let out = if out.dot(at - middle) < 0.0 { -out } else { out }.unit();
        // None at its lower edge.
        let by = if at.y > high.y - 0.4 { 0.0 } else { long * [1.0, 0.6, 0.85][i % 3] * ((p[1] - p[0]).len() / 1.4).min(1.0) };
        [p[0], at + out * by]
    }).collect()
}

impl Painter {
    /// A small ball in the light, `half` as large as it is seen.
    pub(super) fn bead(&mut self, at: V2, half: V2, ramp: &Ramp, d: &Dress) -> Result<()> {
        self.oval(at, half + v(0.4, 0.4), ramp.at(0.0));
        self.glow_from(at, half, d.light.flat() * 0.45, &[(0.0, ramp.at(0.86), 1.0), (0.55, ramp.at(0.55), 1.0), (1.0, ramp.at(0.18), 1.0)])
    }

    pub(super) fn low_shoe(&mut self, d: &Dress, f: &Sole, kind: ShoesKind, [ramp, second]: [Ramp; 2]) -> Result<()> {
        use ShoesKind::*;
        let (s, c) = f.turn.sin_cos();
        let last = |hoops| Last::new(hoops, 0.0, f.turn);
        let flat = |hoops| Last::flat(hoops, 0.0, f.turn);
        let dark = Ramp(ramp.0.map(|c| c.times(0.78)));
        const BOTH: [f32; 2] = [-1.0, 1.0];
        match kind {
            Running => {
                let foot = &last(&RUNNER);
                self.tipped(foot, 11.2, &ramp, &dark, d)?;
                // Two arrows ahead on both sides, and a band over the heel.
                let arrows: Vec<Vec<V2>> = BOTH.iter().flat_map(|x| [2.6f32, -2.2].map(|z| foot.line(&[(z - 1.4, 0.56 * x), (z + 1.6, 0.86 * x), (z - 2.2, 0.985 * x)]))).collect();
                self.threads(&arrows, second.at(0.10), 0.9, 1.9)?;
                self.threads(&arrows, second.at(0.55), 1.0, 1.4)?;
                if c < 0.35 {
                    let (from, to) = (foot.put(0.0, 3.6, -10.8), foot.put(0.0, 10.4, -9.4));
                    self.threads(&[vec![from, to]], second.at(0.10), 1.0, 2.8 * c.min(0.0).abs() + 1.7)?;
                    self.threads(&[vec![from, to]], second.at(0.55), 1.0, 2.8 * c.min(0.0).abs() + 1.1)?;
                }
                let laces: Vec<Vec<V2>> = [8.6f32, 6.6, 4.6, 2.6].iter().map(|z| foot.over(*z, (-0.30, 0.30))).collect();
                self.threads(&laces, second.at(0.10), 0.9, 1.4)?;
                self.threads(&laces, second.at(0.60), 1.0, 1.0)?;
                let foam = &flat(&FOAM);
                let line = foam.outline(foam.all());
                let pale = Ramp::of(hex(0xF6F7FA));
                let shape = self.cloth(&line, &pale, d)?;
                let (low, high) = bounds(&line);
                self.within(&shape, (low, high), |me| {
                    // What touches the ground is colored, and so is a wave in it.
                    let wave: Vec<V2> = (0..=16).map(|i| { let x = i as f32 / 16.0; v(mix(low.x, high.x, x), -2.4 - 0.55 * (x * 9.0).sin()) }).collect();
                    me.threads(&[wave], ramp.at(0.5), 0.9, 0.6)?;
                    me.threads(&[vec![v(low.x, -0.3), v(high.x, -0.3)]], second.at(0.42), 1.0, 1.5)
                })
            }
            Football => {
                let foot = &Last { lift: 1.9, ..last(&BOOT) };
                let ground = Last { lift: 0.0, ..*foot };
                // Those further away are seen between the others.
                let mut studs: Vec<(f32, f32)> = [(-4.6f32, -8.0f32), (4.6, -8.0), (-5.4, -3.6), (5.4, -3.6), (-7.2, 4.0), (7.2, 4.0), (-5.6, 9.4), (5.6, 9.4), (0.0, 11.8)].to_vec();
                studs.sort_by(|a, b| (a.1 * c - a.0 * s).total_cmp(&(b.1 * c - b.0 * s)));
                for (x, z) in studs {
                    let (top, tip) = (ground.put(x, 2.3, z), ground.put(x, 0.0, z));
                    self.cloth(&[top - v(1.5, 0.0), top + v(1.5, 0.0), tip + v(0.85, 0.0), tip - v(0.85, 0.0)], &second, d)?;
                }
                self.tipped(foot, 14.0, &ramp, &ramp, d)?;
                for x in BOTH {
                    // One wide stripe that gets thin, to the heel.
                    let stripe: Vec<V2> = foot.line(&[(3.6, 0.52 * x), (-1.0, 0.80 * x), (-7.4, 0.90 * x)]).into_iter().chain(foot.line(&[(-7.4, 0.90 * x), (-0.6, 0.955 * x), (6.0, 0.70 * x)])).collect();
                    if stripe.len() > 12 {
                        self.cloth(&stripe, &second, d)?;
                    }
                }
                if let Some(tongue) = foot.band((0.4, 8.2), (-0.36, 0.36)) {
                    // It lies over the laces.
                    self.cloth(&tongue, &second, d)?;
                    self.threads(&[foot.over(6.4, (-0.24, 0.24)), foot.over(4.4, (-0.24, 0.24))], ramp.at(0.4), 0.9, 0.8)?;
                }
                self.rim(foot, 1.2, &second);
                Ok(())
            }
            Loafers => {
                let foot = &last(&LOAFER);
                let leather = Ramp::of(ramp.at(0.0).times(0.60));
                let heel = |me: &mut Self| me.cloth(&foot.solid(&[(7.0, 2.6, -10.3), (7.4, 2.6, -4.0), (6.8, 0.0, -10.1), (7.2, 0.0, -4.4)]), &leather, d).map(|_| ());
                if c >= 0.0 {
                    heel(self)?;
                }
                let sole: Vec<Hoop> = LOAFER.iter().map(|h| (h.0, h.1 + 0.5, if h.0 < -4.0 { 1.2 } else { 0.0 }, 1.9)).collect();
                let sole = flat(&sole);
                self.cloth(&sole.outline(sole.all()), &leather, d)?;
                self.tipped(foot, 14.6, &ramp, &ramp, d)?;
                if c < 0.0 {
                    heel(self)?;
                }
                // The seam around its toes, a band over it, and a buckle on that.
                let seam = foot.line(&[(3.0, -0.74), (8.0, -0.66), (11.2, -0.46), (12.2, 0.0), (11.2, 0.46), (8.0, 0.66), (3.0, 0.74)]);
                self.threads(&[seam], ramp.at(0.0), 0.75, 0.9)?;
                if let Some(band) = foot.band((2.0, 7.4), (-1.0, 1.0)) {
                    self.sewn(&band, bounds(&band), &dark, d)?;
                }
                if let Some(buckle) = foot.band((3.4, 6.4), (-0.40, 0.40)) {
                    self.cloth(&buckle, &second, d)?;
                    if let Some(hole) = foot.band((4.3, 5.5), (-0.20, 0.20)) {
                        self.cloth(&hole, &dark, d)?;
                    }
                }
                self.threads(&[foot.over(-7.8, (-1.0, 1.0))], ramp.at(0.0), 0.5, 0.6)?;
                let at = foot.on(9.6, 0.46);
                if at.1 > 0.0 {
                    self.threads(&[foot.line(&[(9.8, 0.24), (8.8, 0.52)])], WHITE, 0.45, 0.9)?;
                }
                Ok(())
            }
            Ballet => {
                let foot = &last(&SOFT);
                // Two ribbons cross in front of the ankle, and go around it.
                let ankle = &Shaft { half: v(11.6, 11.0), ahead: -1.8, from: 3.0, to: 14.0, flare: 1.0, turn: foot.turn };
                let ribbons: Vec<Vec<V2>> = BOTH.iter().flat_map(|x| [
                    ankle.line(&[(4.0, 1.35 * x), (6.6, 0.5 * x), (8.6, -0.5 * x), (10.6, -1.35 * x), (12.2, -2.3 * x), (12.4, -PI * x)]),
                    ankle.line(&[(4.0, 1.9 * x), (7.4, 2.6 * x), (9.6, PI * x)]),
                ]).filter(|l| l.len() > 1).collect();
                self.threads(&ribbons, second.at(0.0), 0.75, 2.5)?;
                self.threads(&ribbons, second.at(0.56), 1.0, 1.8)?;
                self.threads(&ribbons, second.at(0.90), 0.6, 0.5)?;
                self.tipped(foot, 14.2, &ramp, &ramp, d)?;
                // Where the foot goes in, with a small bow, and folds at the tip.
                self.threads(&[foot.line(&[(-7.0, -0.70), (2.0, -0.78), (6.0, -0.52), (7.4, 0.0), (6.0, 0.52), (2.0, 0.78), (-7.0, 0.70)])], second.at(0.45), 1.0, 1.2)?;
                self.threads(&[-0.42f32, -0.14, 0.14, 0.42].map(|x| foot.line(&[(13.9, x), (11.6, x * 1.25)])), ramp.at(0.0), 0.45, 0.5)?;
                let (at, seen) = foot.on(8.2, 0.0);
                if seen > 0.0 && c > 0.0 {
                    let wide = c.max(0.45);
                    for x in BOTH {
                        self.cloth(&[at, at + v(2.9 * x * wide, -1.5), at + v(3.2 * x * wide, 1.3)], &second, d)?;
                    }
                    self.bead(at, v(0.8 * wide, 0.8), &second, d)?;
                }
                Ok(())
            }
            Babouche => {
                let leather = Ramp::of(hex(0xC99A62));
                let sole: Vec<Hoop> = UNDER.iter().map(|h| (h.0, h.1 - 0.4, 0.0, 1.3)).collect();
                let sole = flat(&sole);
                self.cloth(&sole.outline((-10.4, 13.0)), &leather, d)?;
                if c < 0.3 {
                    // The back is trodden down.
                    const BACK: [Hoop; 4] = [(-10.0, 6.4, 1.0, 2.6), (-8.0, 8.8, 1.0, 3.4), (-4.0, 9.6, 1.0, 4.4), (-1.0, 9.8, 1.0, 5.8)];
                    self.cloth(&last(&BACK).outline((-10.0, -1.0)), &ramp, d)?;
                }
                let foot = &last(&POINTED);
                self.tipped(foot, 12.4, &ramp, &ramp, d)?;
                let gold = |me: &Self, lines: &[Vec<V2>], wide: f32| -> Result<()> { me.threads(lines, second.at(0.05), 0.9, wide + 0.6)?; me.threads(lines, second.at(0.60), 1.0, wide) };
                // A golden edge where the foot goes in, and leaves on top.
                gold(self, &[foot.over(3.4, (-1.0, 1.0))], 1.2)?;
                let leaves: Vec<Vec<V2>> = BOTH.iter().flat_map(|x| [foot.line(&[(11.6, 0.0), (9.6, 0.34 * x), (6.4, 0.30 * x), (5.6, 0.0)]), foot.line(&[(10.4, 0.62 * x), (7.6, 0.66 * x), (6.2, 0.84 * x)])]).collect();
                gold(self, &leaves, 0.6)?;
                self.bead(foot.put(0.0, 9.2, 18.8), v(1.25, 1.25), &second, d)
            }
            Clogs => {
                let (sole, foot) = (&flat(&UNDER), &last(&ROUND));
                // The strap turns about a pin on both sides, and lies on the heel.
                let strap = Shaft { half: v(11.0, 10.4), ahead: -1.2, from: 4.2, to: 7.0, flare: 1.0, turn: foot.turn };
                let strap = strap.patch((4.6, 7.0), (FRAC_PI_2 - 0.1, PI * 1.5 + 0.1));
                if c >= 0.0 {
                    if let Some(strap) = &strap { self.cloth(strap, &second, d)?; }
                }
                let edge: Vec<Hoop> = UNDER.iter().map(|h| (h.0, h.1 + 0.2, 0.0, 3.6)).collect();
                let edge = flat(&edge);
                self.cloth(&edge.outline((-10.4, 4.0)), &ramp, d)?;
                self.tipped(foot, 15.8, &ramp, &ramp, d)?;
                if c < 0.0 {
                    if let Some(strap) = &strap { self.cloth(strap, &second, d)?; }
                }
                for (z, places) in [(13.4f32, &[-0.40f32, 0.0, 0.40][..]), (10.8, &[-0.60, -0.20, 0.20, 0.60]), (7.6, &[-0.44, 0.0, 0.44]), (4.4, &[-0.62, -0.20, 0.20, 0.62])] {
                    let holes: Vec<_> = places.iter().filter_map(|x| { let fabric = foot.fabric(); let (from, to) = foot.all(); fabric.spot((z - from) / (to - from), *x, 1.05) }).collect();
                    for way in holes {
                        self.mark(Mark::Dot, Option::None, ramp.at(0.0).times(0.55), &way, d);
                    }
                }
                self.rim(sole, 2.0, &ramp);
                self.threads(&[{ let (a, b) = sole.span(sole.all()); vec![v(a, -2.4), v(b, -2.4)] }], ramp.at(0.0), 0.5, 0.5)?;
                for x in BOTH {
                    let seen = -x * s;
                    if seen > 0.15 {
                        self.bead(foot.put(10.9 * x, 5.6, -1.0), v(1.7 * seen, 1.7), &second, d)?;
                    }
                }
                Ok(())
            }
            FlipFlops => {
                let (left, right) = { let sole = flat(&UNDER); sole.span((-10.4, 15.0)) };
                self.block((left, -1.6, right, 0.0), 0.8, ramp.at(0.42), Some((ramp.at(0.0), 0.35)));
                self.block((left, -3.0, right, -1.3), 0.8, second.at(0.56), Some((second.at(0.0), 0.30)));
                if !d.doll.look.clothes.socks.is_on() {
                    self.foot(&d.doll.dye, &Sole { at: v(0.0, -2.4), size: 1.0, ..*f }, d.light, d.view)?;
                    unsafe { self.dc.SetTransform(d.view) };
                }
                // From between its toes to both sides.
                let on = &last(&UNDER);
                let toe = -f.side * 2.9;
                for x in BOTH {
                    let line = [(toe, 4.6, 9.6), (mix(toe, 7.0 * x, 0.35), 7.6, 7.4), (7.0 * x, 8.2, 4.0), (9.2 * x, 6.0, 1.0), (10.2 * x, 3.0, -1.6)].map(|(x, y, z)| on.put(x, y, z));
                    // What is behind the foot isn't seen.
                    if c > -0.2 || -x * s > 0.3 {
                        self.cord(if c > -0.2 { &line } else { &line[2..] }, 2.6, &ramp, d, true)?;
                    }
                }
                if c > -0.2 {
                    let at = on.put(toe, 5.0, 10.0);
                    self.mark(Mark::Flower(ramp.at(0.7)), Option::None, second.at(0.70), &windows_numerics::Matrix3x2 { M11: 1.9 * c.max(0.6), M12: 0.0, M21: 0.0, M22: 1.9, M31: at.x, M32: at.y }, d);
                }
                Ok(())
            }
            Bunny => {
                let foot = &last(&BUNNY);
                let (from, to) = foot.all();
                if c < -0.15 {
                    // Only from behind one sees its tail; the ears are behind the leg.
                    let line = fluffy(&foot.outline((from, to)), 0.9);
                    self.cloth(&line, &ramp, d)?;
                    self.rim(foot, 1.5, &second);
                    let at = foot.put(0.0, 5.0, -10.4);
                    let ball: Vec<V2> = (0..=20).map(|i| { let (s, c) = (i as f32 / 20.0 * 2.0 * PI + 0.5 * PI).sin_cos(); at + v(c, s) * 3.0 }).collect();
                    return self.cloth(&fluffy(&ball, 0.9), &ramp, d).map(|_| ());
                }
                if s.abs() > 0.4 {
                    let at = foot.put(0.0, 5.0, -10.0);
                    let ball: Vec<V2> = (0..=20).map(|i| { let (s, c) = (i as f32 / 20.0 * 2.0 * PI + 0.5 * PI).sin_cos(); at + v(c, s) * 2.8 }).collect();
                    self.cloth(&fluffy(&ball, 0.8), &ramp, d)?;
                }
                // One ear after the other, the nearer one last.
                for x in if s > 0.0 { [1.0f32, -1.0] } else { [-1.0, 1.0] } {
                    let places = [(3.8 * x, 7.0, 6.4), (4.6 * x, 11.5, 5.4), (5.6 * x, 15.4, 5.0), (6.6 * x, 18.4, 5.6)].map(|(x, y, z)| foot.put(x, y, z));
                    let ear = |wide: f32, from: f32, to: f32| {
                        let limb = crate::body::shape::Limb::new(&places, &[1.0; 4]);
                        let edge = |side: f32| (0..=9).map(move |i| i as f32 / 9.0).map(move |t| (t, side));
                        edge(1.0).chain(edge(-1.0).rev()).map(|(t, side)| { let (p, way) = limb.at(mix(from, to, t)); p + way.side() * (side * wide * (0.35 + 0.65 * (t * 0.95 * PI).sin().max(0.0)) * (1.0 - t.powi(6))) }).collect::<Vec<_>>()
                    };
                    let wide = mix(2.9, 2.1, s.abs());
                    self.cloth(&ear(wide, 0.0, 1.0), &ramp, d)?;
                    if c > 0.3 {
                        let inner = self.through(&ear(wide * 0.52 * c, 0.16, 0.88), true)?;
                        unsafe { self.dc.FillGeometry(&inner, self.ink(second.at(0.46), 1.0), Option::None) };
                    }
                }
                self.cloth(&fluffy(&foot.outline((from, to)), 0.9), &ramp, d)?;
                self.rim(foot, 1.5, &second);
                // Its face is where the toes are.
                for x in BOTH {
                    let (at, seen) = foot.on(13.4, 0.46 * x);
                    if seen > 0.05 {
                        let wide = (c + 0.35 * -x * s).clamp(0.35, 1.0);
                        self.oval(at, v(1.0 * wide, 1.25), hex(0x3A2A2E));
                        self.oval(at + v(0.3 * wide, -0.45), v(0.36, 0.40), WHITE);
                        let cheek = foot.on(13.8, 0.72 * x);
                        if cheek.1 > 0.1 {
                            self.glow(cheek.0 + v(0.0, 1.0), v(1.5 * wide, 1.1), &[(0.0, second.at(0.4), 0.9), (0.6, second.at(0.4), 0.6), (1.0, second.at(0.4), 0.0)])?;
                        }
                    }
                }
                let nose = foot.put(0.0, 4.4, 16.0);
                let wide = c.max(0.4);
                self.threads(&[vec![nose, nose + v(0.0, 1.2), nose + v(-1.0 * wide, 1.8)], vec![nose + v(0.0, 1.2), nose + v(1.0 * wide, 1.8)]], hex(0x3A2A2E), 0.7, 0.5)?;
                self.oval(nose, v(1.25 * wide, 0.85), second.at(0.10));
                self.oval(nose, v(1.0 * wide, 0.62), second.at(0.42));
                Ok(())
            }
            Dino => {
                let foot = &last(&DINO);
                // Spikes behind, over each other.
                let spikes = |me: &mut Self| -> Result<()> {
                    for (y, long) in [(6.4f32, 2.4f32), (4.4, 2.8), (2.2, 3.2)] {
                        me.cloth(&foot.solid(&[(1.5, y - 1.5, -9.2), (0.2, y + 1.7, -9.0), (0.2, y - 0.4, -9.8 - long)]), &second, d)?;
                    }
                    Ok(())
                };
                // Three toes, each with a claw; the nearest last.
                let mut toes = [(-6.6f32, 11.0f32), (0.0, 12.4), (6.6, 11.0)];
                toes.sort_by(|a, b| (a.1 * c - a.0 * s).total_cmp(&(b.1 * c - b.0 * s)));
                let toes = |me: &mut Self| -> Result<()> {
                    for (x, z) in toes {
                        let line = around(&[foot.put(x - 1.7, 1.7, z + 2.0), foot.put(x + 1.7, 1.7, z + 2.0), foot.put(x - 0.9, 3.9, z + 2.6), foot.put(x + 0.9, 3.9, z + 2.6), foot.put(x, 0.1, z + 5.6), foot.put(x, 2.2, z + 4.9)]);
                        if c < 0.0 { me.cloth(&line, &second, d)?; }
                        me.bead(foot.put(x, 3.7, z), v(3.9, 3.3), &ramp, d)?;
                        if c >= 0.0 { me.cloth(&line, &second, d)?; }
                    }
                    Ok(())
                };
                if c < 0.0 { toes(self)?; }
                if c > -0.3 { spikes(self)?; }
                self.tipped(foot, 13.9, &ramp, &ramp, d)?;
                if c <= -0.3 { spikes(self)?; }
                let scales: Vec<Vec<V2>> = [-7.0f32, -3.6, -0.2, 3.2, 6.6].iter().enumerate().flat_map(|(n, z)| (-3..=3).map(move |i| (*z, (i as f32 + if n % 2 == 0 { 0.0 } else { 0.5 }) * 0.30))).filter(|p| p.1.abs() < 0.98)
                    .map(|(z, x)| foot.line(&[(z, x - 0.11), (z + 1.5, x), (z, x + 0.11)])).collect();
                self.threads(&scales, ramp.at(0.0), 0.60, 0.75)?;
                if c >= 0.0 { toes(self)?; }
                Ok(())
            }
            _ => {
                let (pocket, blade) = (&last(&POCKET), &last(&BLADE));
                let swim = |me: &mut Self| -> Result<()> {
                    let line = blade.outline(blade.all());
                    let shape = me.cloth(&line, &ramp, d)?;
                    me.within(&shape, bounds(&line), |me| {
                        // Thick at both edges, and with ribs between them.
                        let ribs: Vec<Vec<V2>> = [-0.62f32, -0.22, 0.22, 0.62].iter().map(|x| blade.line(&[(12.0, x * 0.8), (31.4, *x)])).collect();
                        me.threads(&ribs, ramp.at(0.0), 0.8, 0.9)?;
                        me.threads(&BOTH.map(|x| blade.line(&[(8.0, 0.90 * x), (31.4, 0.95 * x)])), second.at(0.5), 1.0, 1.5)
                    })?;
                    Ok(())
                };
                if c < 0.0 { swim(self)?; }
                self.tipped(pocket, 12.0, &second, &second, d)?;
                // Rings where it is bent, and a buckle of the strap behind.
                self.threads(&[3.6f32, 6.2, 8.8].map(|z| pocket.over(z, (-1.0, 1.0))), second.at(0.9), 0.35, 0.7)?;
                for x in BOTH {
                    let seen = -x * s;
                    if seen > 0.15 {
                        self.bead(pocket.put(8.8 * x, 3.4, -4.4), v(1.4 * seen, 1.4), &ramp, d)?;
                    }
                }
                if c >= 0.0 { swim(self)?; }
                Ok(())
            }
        }
    }
}
