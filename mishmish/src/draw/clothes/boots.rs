//! Shoes that go up around the ankle: high tops, skates and boots.
use super::last::{Hoop, Last, Shaft};
use super::{Dress, Painter, METAL, WHITE};
use crate::body::figure::Sole;
use crate::clothes::ShoesKind;
use crate::color::{hex, Ramp};
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::{FRAC_PI_2, PI};
use windows::core::Result;

/// The foot of most of them.
const ANKLE: [Hoop; 9] = [(-11.2, 6.4, 1.0, 6.0), (-9.4, 8.6, 1.0, 7.0), (-4.0, 10.0, 1.0, 6.6), (1.0, 10.2, 1.0, 7.0), (5.0, 10.1, 1.0, 7.4), (8.6, 9.6, 1.0, 6.0), (11.6, 8.3, 1.0, 5.2), (13.6, 6.0, 1.0, 4.4), (14.8, 3.4, 1.0, 3.0)];
/// With a heel, and pointed.
const POINTED: [Hoop; 9] = [(-11.0, 6.2, 2.9, 7.6), (-9.0, 8.2, 2.8, 8.4), (-4.0, 9.4, 2.4, 8.0), (1.0, 9.8, 1.3, 8.0), (5.0, 9.5, 0.8, 7.6), (9.0, 7.8, 0.8, 5.9), (13.0, 5.0, 0.9, 4.5), (16.4, 2.3, 1.4, 3.6), (18.2, 0.7, 2.0, 3.0)];
const RUBBER: [Hoop; 8] = [(-11.4, 6.6, 1.0, 6.6), (-9.4, 9.0, 1.0, 7.8), (-4.0, 10.2, 1.0, 7.6), (1.0, 10.5, 1.0, 8.0), (5.0, 10.5, 1.0, 8.0), (9.0, 10.0, 1.0, 6.9), (12.6, 8.0, 1.0, 5.8), (15.2, 4.2, 1.0, 3.6)];
const PUFFY: [Hoop; 8] = [(-12.4, 7.4, 2.2, 7.6), (-10.0, 10.0, 2.2, 9.0), (-4.0, 11.3, 2.2, 8.6), (2.0, 11.8, 2.2, 8.8), (6.0, 11.7, 2.2, 8.6), (10.0, 10.9, 2.2, 7.6), (13.6, 8.6, 2.2, 6.2), (16.2, 4.6, 2.2, 4.2)];

impl Painter {
    /// A shoe whose tip has another color, from `at` on. What is further away
    /// comes first. Gives back the box around it.
    pub(super) fn tipped(&mut self, foot: &Last, at: f32, ramp: &Ramp, tip: &Ramp, d: &Dress) -> Result<(V2, V2)> {
        let (from, to) = foot.all();
        let all = bounds(&foot.outline((from, to)));
        let mut parts = [((from, at), ramp), ((at, to), tip)];
        if foot.turn.1 < 0.0 {
            parts.reverse();
        }
        for (part, ramp) in parts {
            self.sewn(&foot.outline(part), all, ramp, d)?;
        }
        Ok(all)
    }

    /// What it stands on, so thick.
    pub(super) fn rim(&mut self, foot: &Last, high: f32, ramp: &Ramp) {
        let ((left, right), low) = (foot.span(foot.all()), -foot.lift);
        self.block((left - 0.5, low - high, right + 0.5, low), (high * 0.45).min(1.1), ramp.at(0.52), Some((ramp.at(0.0), 0.35)));
    }

    /// Four wheels with their axles, and a stopper in front.
    fn wheels(&mut self, d: &Dress, foot: &Last, ramp: &Ramp) -> Result<()> {
        let on = &Last { lift: 0.0, ..*foot };
        let (s, c) = foot.turn;
        let metal = Ramp::of(METAL.times(0.86));
        let stopper = Ramp::of(ramp.at(0.18));
        let stop = |me: &mut Self| me.cloth(&on.solid(&[(1.9, 5.0, 11.2), (1.9, 5.0, 14.4), (1.7, 1.3, 15.4), (1.7, 1.0, 13.0)]), &stopper, d).map(|_| ());
        if c < 0.0 {
            stop(self)?;
        }
        self.cloth(&on.solid(&[(4.4, 3.6, -8.6), (4.4, 4.9, -8.6), (4.4, 3.6, 10.6), (4.4, 4.9, 10.6)]), &metal, d)?;
        let mut all: Vec<(f32, f32)> = [-6.4f32, 7.8].iter().flat_map(|z| [(-5.7f32, *z), (5.7, *z)]).collect();
        all.sort_by(|a, b| (a.1 * c - a.0 * s).total_cmp(&(b.1 * c - b.0 * s)));
        for (i, (x, z)) in all.into_iter().enumerate() {
            if i == 2 {
                for z in [-6.4f32, 7.8] {
                    self.cloth(&on.solid(&[(1.3, 2.0, z - 1.0), (1.3, 2.0, z + 1.0), (2.6, 4.6, z - 2.2), (2.6, 4.6, z + 2.2)]), &metal, d)?;
                }
            }
            // Round from the side, and with soft corners from the front.
            const R: f32 = 2.35;
            let (at, half, by) = (on.put(x, R, z), v(R * s.abs() + 1.7 * c.abs(), R), mix(2.0, 3.6, c.abs()));
            let round = |more: f32| (0..24).map(|i| { let (s, c) = (i as f32 / 24.0 * 2.0 * PI).sin_cos(); let full = (c.abs().powf(by) + s.abs().powf(by)).powf(-1.0 / by); at + v(c, s).times(half) * (full * more) }).collect::<Vec<_>>();
            self.cloth(&round(1.0), ramp, d)?;
            // Its hub is on the side that one sees.
            let hub = at + v(-1.7 * s.signum() * c, 0.0);
            if s.abs() > 0.25 {
                self.oval(hub, v(1.15 * s.abs(), 1.15), metal.at(0.15));
                self.oval(hub, v(0.75 * s.abs(), 0.75), metal.at(0.95));
            }
            if c.abs() > 0.6 {
                self.threads(&[vec![at + v(-0.55 * half.x, -0.5 * R), at + v(0.5 * half.x, -0.5 * R)]], WHITE, 0.35, 0.7)?;
            }
        }
        if c >= 0.0 {
            stop(self)?;
        }
        Ok(())
    }

    /// Of steel, with a tip that goes up.
    fn ice_blade(&mut self, d: &Dress, foot: &Last) -> Result<()> {
        let on = &Last { lift: 0.0, ..*foot };
        let (s, c) = foot.turn;
        let steel = Ramp::of(hex(0xCBD2DC));
        for (from, to) in [(-9.6f32, -3.4f32), (3.0, 10.4)] {
            self.cloth(&on.solid(&[(3.6, 4.6, from), (3.6, 4.6, to), (0.8, 1.4, from + 1.6), (0.8, 1.4, to - 1.6)]), &steel, d)?;
        }
        // Thin, but not so thin that it can't be seen from the front.
        let runner: Vec<V2> = [(-12.0f32, 0.3f32), (-12.4, 1.7), (12.6, 1.7), (15.6, 2.5), (17.4, 4.1), (18.5, 3.7), (17.6, 1.7), (15.6, 0.4), (13.0, 0.0), (-11.4, 0.0)].iter().map(|(z, y)| on.put(0.0, *y, *z) + v(1.0 * c.abs() * if z * s > 0.0 || s.abs() < 0.05 && *z > 0.0 { 1.0 } else { -1.0 }, 0.0)).collect();
        self.cloth(&runner, &steel, d)?;
        let (left, right) = (on.put(0.0, 0.5, -11.0), on.put(0.0, 0.5, 13.0));
        self.threads(&[vec![left, right]], WHITE, 0.85, 0.6)
    }

    pub(super) fn high_shoe(&mut self, d: &Dress, f: &Sole, kind: ShoesKind, [ramp, second]: [Ramp; 2]) -> Result<()> {
        use ShoesKind::*;
        let (hoops, lift): (&[Hoop], f32) = match kind {
            Cowboy => (&POINTED, 0.0),
            Wellies => (&RUBBER, 0.0),
            Moon => (&PUFFY, 0.0),
            Skates => (&ANKLE, 4.6),
            IceSkates => (&ANKLE, 4.4),
            _ => (&ANKLE, 0.0),
        };
        let foot = &Last::new(hoops, lift, f.turn);
        let (from, to) = foot.all();
        let (s, c) = foot.turn;
        let dark = Ramp(ramp.0.map(|c| c.times(0.80)));
        let shaft = |half: V2, to: f32, flare: f32| Shaft { half, ahead: -2.3, from: lift + 3.0, to, flare, turn: foot.turn };
        let side = f.side * FRAC_PI_2;
        match kind {
            Skates => self.wheels(d, foot, &second)?,
            IceSkates => self.ice_blade(d, foot)?,
            _ => {}
        }
        match kind {
            HighTops | Hiking | Skates | IceSkates => {
                let up = match kind { HighTops => 13.8, Hiking => 13.4, _ => lift + 12.2 };
                let shaft = &shaft(v(10.6, 9.7), up, 1.0);
                self.cloth(&shaft.band(|_| shaft.from, |_| up), &ramp, d)?;
                // The tongue looks out on top.
                if let Some(tongue) = shaft.patch((lift + 5.0, up + 1.0), (-0.36, 0.36)) {
                    self.cloth(&tongue, &if kind == HighTops { ramp } else { dark }, d)?;
                }
                let rows: Vec<f32> = (0..4).map(|i| lift + 8.0 + i as f32 * 1.75).filter(|y| *y < up - 0.5).collect();
                match kind {
                    HighTops => {
                        self.threads(&[shaft.ring(|_| up - 0.7)], second.at(0.5), 0.8, 0.6)?;
                        if let Some(strip) = shaft.patch((shaft.from, up - 0.2), (PI - 0.16, PI + 0.16)) {
                            self.sewn(&strip, bounds(&strip), &second, d)?;
                        }
                        // A round patch on its outside.
                        let (at, seen) = shaft.at(9.3, side);
                        if seen > 0.12 {
                            self.oval(at, v(3.3 * seen + 0.3, 3.4), ramp.at(0.0));
                            self.oval(at, v(3.0 * seen, 3.1), second.at(0.55));
                            let fabric = shaft.fabric();
                            self.letters(&fabric, "M", ((up - 9.3) / (up - shaft.from), side), 2.9, ramp.at(0.45), Option::None)?;
                        }
                        self.threads(&rows.iter().map(|y| shaft.line(&[(*y, -0.32), (*y, 0.32)])).collect::<Vec<_>>(), second.at(0.55), 1.0, 1.0)?;
                    }
                    Hiking => {
                        // Soft around the top.
                        let collar = shaft.band(|_| up - 2.8, |_| up);
                        self.sewn(&collar, bounds(&collar), &dark, d)?;
                        self.threads(&(0..14).map(|i| { let way = shaft.nearest() + (i as f32 - 6.5) * 0.23; shaft.line(&[(up - 2.6, way), (up - 0.3, way)]) }).collect::<Vec<_>>(), dark.at(0.0), 0.5, 0.5)?;
                        let mut lines: Vec<Vec<V2>> = rows.windows(2).flat_map(|p| [shaft.line(&[(p[0], -0.34), (p[1], 0.34)]), shaft.line(&[(p[0], 0.34), (p[1], -0.34)])]).collect();
                        lines.push(shaft.line(&[(rows[0], -0.34), (rows[0], 0.34)]));
                        self.threads(&lines, second.at(0.10), 1.0, 1.5)?;
                        self.threads(&lines, second.at(0.55), 1.0, 1.0)?;
                        for (at, seen) in rows.iter().flat_map(|y| [shaft.at(*y, -0.40), shaft.at(*y, 0.40)]).filter(|p| p.1 > 0.1) {
                            self.oval(at, v(0.75 * seen.max(0.4), 0.75), METAL);
                        }
                    }
                    _ => {
                        let collar = shaft.band(|_| up - 1.9, |_| up);
                        self.sewn(&collar, bounds(&collar), &second, d)?;
                        self.threads(&rows.iter().map(|y| shaft.line(&[(*y, -0.34), (*y, 0.34)])).collect::<Vec<_>>(), second.at(0.10), 1.0, 1.5)?;
                        self.threads(&rows.iter().map(|y| shaft.line(&[(*y, -0.34), (*y, 0.34)])).collect::<Vec<_>>(), second.at(0.60), 1.0, 1.0)?;
                    }
                }
                let all = match kind {
                    HighTops => self.tipped(foot, 9.6, &ramp, &second, d)?,
                    Hiking => self.tipped(foot, 11.0, &ramp, &dark, d)?,
                    _ => { let line = foot.outline((from, to)); self.cloth(&line, &ramp, d)?; bounds(&line) }
                };
                match kind {
                    HighTops => {
                        self.threads(&[foot.over(8.0, (-0.34, 0.34))], second.at(0.55), 1.0, 1.0)?;
                        self.rim(foot, 2.8, &second);
                        self.threads(&[vec![v(all.0.x + 0.4, -1.5), v(all.1.x - 0.4, -1.5)]], ramp.at(0.45), 0.9, 0.55)?;
                    }
                    Hiking => {
                        self.threads(&[foot.over(8.2, (-0.32, 0.32))], second.at(0.10), 1.0, 1.5)?;
                        self.threads(&[foot.over(8.2, (-0.32, 0.32))], second.at(0.55), 1.0, 1.0)?;
                        self.lugs(d, all, &Ramp::of(hex(0x3B3634)))?;
                        self.threads(&[vec![v(all.0.x, -3.2), v(all.1.x, -3.2)]], second.at(0.45), 1.0, 0.7)?;
                    }
                    Skates => {
                        // A stripe on both sides.
                        for x in [-1.0f32, 1.0] {
                            self.threads(&[foot.line(&[(6.0, 0.52 * x), (0.0, 0.93 * x)]), foot.line(&[(2.6, 0.52 * x), (-3.4, 0.93 * x)])], second.at(0.55), 1.0, 1.1)?;
                        }
                        self.rim(foot, 1.5, &dark);
                    }
                    _ => {
                        // Higher at the heel.
                        self.threads(&[foot.line(&[(9.6, -0.80), (11.8, -0.42), (12.4, 0.0), (11.8, 0.42), (9.6, 0.80)])], ramp.at(0.0), 0.6, 0.6)?;
                        self.rim(foot, 1.6, &second);
                    }
                }
            }
            Cowboy => {
                let shaft = &shaft(v(10.6, 9.8), 18.2, 1.06);
                // Lower in front and behind than at its sides.
                let top = |way: f32| 18.4 - 3.4 * way.cos().powi(2);
                self.cloth(&shaft.band(|_| shaft.from, top), &ramp, d)?;
                let stitched = [0.0f32, FRAC_PI_2, PI, -FRAC_PI_2].iter().flat_map(|way| [-1.0f32, 1.0].map(|x| (*way, x))).flat_map(|(way, x)| {
                    [vec![(8.4, way), (10.0, way + 0.20 * x), (12.0, way + 0.24 * x), (13.6, way)], vec![(7.0, way + 0.10 * x), (9.4, way + 0.40 * x), (12.6, way + 0.44 * x), (15.0, way + 0.10 * x)]].map(|l| shaft.line(&l))
                }).collect::<Vec<_>>();
                self.threads(&stitched, second.at(0.5), 0.95, 0.65)?;
                self.threads(&[shaft.ring(|way| top(way) - 0.6)], second.at(0.10), 1.0, 1.7)?;
                self.threads(&[shaft.ring(|way| top(way) - 0.6)], second.at(0.55), 1.0, 1.1)?;
                for way in [-FRAC_PI_2, FRAC_PI_2] {
                    if let Some(loop_) = shaft.patch((14.8, 19.4), (way - 0.13, way + 0.13)) {
                        self.cloth(&loop_, &second, d)?;
                    }
                }
                let leather = Ramp::of(ramp.at(0.0).times(0.62));
                let heel = |me: &mut Self| me.cloth(&foot.solid(&[(7.0, 3.3, -11.2), (7.4, 3.0, -4.6), (6.4, 0.0, -10.0), (6.6, 0.0, -5.2)]), &leather, d).map(|_| ());
                if c >= 0.0 {
                    heel(self)?;
                }
                let sole: Vec<Hoop> = POINTED.iter().map(|h| (h.0, h.1 + 0.5, (h.2 - 0.8).max(0.0), h.2 + 0.6)).collect();
                let sole = Last::flat(&sole, 0.0, f.turn);
                self.cloth(&sole.outline(sole.all()), &leather, d)?;
                self.tipped(foot, 8.4, &ramp, &ramp, d)?;
                let toe = [[(8.8f32, 0.62f32), (11.6, 0.30), (9.4, 0.0)], [(10.6, 0.74), (13.4, 0.30), (11.4, 0.0)]];
                self.threads(&toe.iter().flat_map(|l| [-1.0f32, 1.0].map(|x| foot.line(&l.map(|p| (p.0, p.1 * x))))).collect::<Vec<_>>(), second.at(0.5), 0.95, 0.65)?;
                self.threads(&[foot.over(-6.4, (-1.0, 1.0))], second.at(0.5), 0.75, 0.6)?;
                if c < 0.0 {
                    heel(self)?;
                }
            }
            Wellies => {
                // One smooth piece, so there is no line at the ankle.
                let shaft = &shaft(v(10.7, 9.9), 17.0, 1.03);
                let line = foot.outline((from, to));
                let whole = self.corners(&line, true)?;
                self.outlined(&whole, &ramp);
                let tube = shaft.band(|_| shaft.from, |_| shaft.to);
                self.cloth(&tube, &ramp, d)?;
                self.lay(&whole, bounds(&line), &ramp, d)?;
                self.threads(&[foot.line(&[(5.0, -0.72), (7.2, -0.34), (7.6, 0.0), (7.2, 0.34), (5.0, 0.72)])], ramp.at(0.0), 0.35, 0.8)?;
                let band = shaft.band(|_| 14.2, |_| 17.0);
                self.sewn(&band, bounds(&band), &second, d)?;
                // It shines where the light is.
                let bright = |way: f32| shaft.nearest() + way;
                self.threads(&[shaft.line(&[(8.4, bright(0.62)), (13.0, bright(0.62))])], WHITE, 0.75, 1.5)?;
                self.threads(&[shaft.line(&[(10.4, bright(0.92)), (13.0, bright(0.92))])], WHITE, 0.55, 0.8)?;
                let (low, high) = bounds(&line);
                let tip = v(mix(low.x, high.x, 0.62 + 0.18 * s.max(0.0) - 0.36 * (-s).max(0.0)), -5.2);
                self.soft((tip - v(2.4, -0.5), tip + v(2.4, 0.5)), v(2.6, 0.9), WHITE, 0.85, d)?;
                self.rim(foot, 2.3, &second);
                let marks = ((high.x - low.x) / 2.2) as usize;
                self.threads(&(0..marks).map(|i| { let x = mix(low.x, high.x, (i as f32 + 0.5) / marks as f32); vec![v(x, -1.5), v(x, -0.5)] }).collect::<Vec<_>>(), second.at(0.0), 0.7, 0.6)?;
            }
            _ => {
                // Thick, in three rings one over the other.
                let shaft = &shaft(v(11.6, 10.8), 17.4, 1.0);
                for (low, high) in [(4.0f32, 9.6f32), (8.8, 13.2), (12.4, 16.6)] {
                    let sides = |x: f32| (0..=6).map(move |i| { let y = mix(low, high, i as f32 / 6.0); let edge = shaft.at(y, shaft.nearest() + x * FRAC_PI_2).0; edge + v(x * 0.9 * (i as f32 / 6.0 * PI).sin(), 0.0) });
                    let line: Vec<V2> = shaft.ring(|_| high).into_iter().chain(sides(1.0).rev()).chain(shaft.ring(|_| low).into_iter().rev()).chain(sides(-1.0)).collect();
                    self.cloth(&line, &ramp, d)?;
                }
                let band = shaft.band(|_| 15.4, |_| 17.8);
                self.sewn(&band, bounds(&band), &second, d)?;
                let line = foot.outline((from, to));
                self.cloth(&line, &ramp, d)?;
                self.threads(&[foot.over(11.2, (-1.0, 1.0)), foot.over(-7.4, (-1.0, 1.0))], ramp.at(0.0), 0.75, 0.7)?;
                if let Some(strap) = foot.band((3.4, 7.6), (-1.0, 1.0)) {
                    self.sewn(&strap, bounds(&strap), &second, d)?;
                }
                self.rim(foot, 3.4, &second);
                let (low, high) = bounds(&line);
                let marks = ((high.x - low.x) / 2.6) as usize;
                self.threads(&(0..marks).map(|i| { let x = mix(low.x, high.x, (i as f32 + 0.5) / marks as f32); vec![v(x, -2.2), v(x, -0.5)] }).collect::<Vec<_>>(), second.at(0.0), 0.8, 0.9)?;
            }
        }
        Ok(())
    }

    /// A coarse sole, with teeth.
    fn lugs(&mut self, d: &Dress, (low, high): (V2, V2), ramp: &Ramp) -> Result<()> {
        let (left, right) = (low.x - 0.7, high.x + 0.7);
        let teeth = ((right - left) / 3.0).round() as usize;
        let step = (right - left) / teeth as f32;
        let mut line = vec![v(left + 0.3, -3.2), v(right - 0.3, -3.2), v(right, -2.4)];
        for i in (0..teeth).rev() {
            let x = left + i as f32 * step;
            line.extend([v(x + step * 0.92, 0.0), v(x + step * 0.30, 0.0), v(x + step * 0.22, -1.1), v(x, -1.1)]);
        }
        line.push(v(left, -2.4));
        self.cloth(&line, ramp, d).map(|_| ())
    }
}
