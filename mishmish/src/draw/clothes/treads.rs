//! Shoes from below, as one sees them while it sits: each has soles of its own.
use super::prints::Mark;
use super::{Dress, Painter, METAL, WHITE};
use crate::body::figure::Sole;
use crate::clothes::ShoesKind;
use crate::color::{hex, Ramp, Rgb};
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::TAU;
use windows::core::Result;
use windows_numerics::Matrix3x2;

/// A sole, its toes above. A place on it goes by how far from its middle and
/// how high above its heel it is; the toes end at 19.
#[derive(Clone, Copy)]
struct Below {
    /// How much of its height is seen.
    tall: f32,
    /// How much longer its tip is, and how much narrower that and its middle.
    tip: f32,
    pointed: f32,
    waist: f32,
}

impl Below {
    fn at(&self, x: f32, high: f32) -> V2 {
        v(x, -high * self.tall)
    }

    fn outline(&self, more: f32) -> Vec<V2> {
        (0..40).map(|i| {
            let (s, c) = (i as f32 / 40.0 * TAU).sin_cos();
            let full = (c.abs().powf(2.5) + s.abs().powf(2.5)).powf(-0.4);
            let (x, y) = (c * full, s * full);
            let toes = (-y).max(0.0);
            let by = mix(1.0, 0.86, (y + 1.0) * 0.5) * (1.0 - self.pointed * toes.powf(2.2)) * (1.0 - self.waist * (-((y - 0.25) / 0.34).powi(2)).exp());
            v(x * (9.4 + more) * by, (-9.4 + y * (10.0 + more) - self.tip * toes.powi(3)) * self.tall)
        }).collect()
    }
}

impl Painter {
    /// Marks on a sole, all of one color.
    fn stamp(&mut self, what: Mark, places: &[(f32, f32)], half: V2, color: Rgb, b: &Below, d: &Dress) -> Result<()> {
        let line = self.mark_line(what)?;
        for (x, high) in places {
            let at = b.at(*x, *high);
            self.mark(what, line.as_ref(), color, &Matrix3x2 { M11: half.x, M12: 0.0, M21: 0.0, M22: half.y * b.tall, M31: at.x, M32: at.y }, d);
        }
        Ok(())
    }

    pub(super) fn tread(&mut self, d: &Dress, f: &Sole, kind: ShoesKind, [ramp, second]: [Ramp; 2]) -> Result<()> {
        use ShoesKind::*;
        let plain = Below { tall: mix(0.55, 1.0, (f.sole - 0.5) * 2.0), tip: 0.0, pointed: 0.0, waist: 0.0 };
        let b = &match kind {
            Loafers => Below { pointed: 0.10, waist: 0.16, ..plain },
            Ballet => Below { pointed: 0.34, waist: 0.20, ..plain },
            Babouche => Below { tip: 5.0, pointed: 0.66, waist: 0.12, ..plain },
            Cowboy => Below { tip: 3.4, pointed: 0.52, waist: 0.24, ..plain },
            Running | Hiking | Football | Skates | IceSkates => Below { waist: 0.09, ..plain },
            _ => plain,
        };
        let dark = Ramp(ramp.0.map(|c| c.times(0.78)));
        let leather = Ramp::of(hex(0xC99A62));
        let steel = Ramp::of(METAL);
        const BOTH: [f32; 2] = [-1.0, 1.0];
        // Something that lies on it: from there to there, with round corners.
        let plate = |me: &Self, (left, low, right, high): (f32, f32, f32, f32), r: f32, ramp: &Ramp| {
            let (a, z) = (b.at(left, high), b.at(right, low));
            me.block((a.x, a.y, z.x, z.y), r, ramp.at(0.55), Some((ramp.at(0.0), 0.35)));
        };
        // Across it, higher in the middle.
        let arrow = |high: f32, bent: f32| (0..=8).map(|i| { let x = i as f32 / 4.0 - 1.0; b.at(x * 11.0, high - bent * x.abs()) }).collect::<Vec<_>>();
        // What is above its toes comes first.
        match kind {
            Bunny => for x in BOTH {
                let ear = |wide: f32, from: f32, to: f32| { let way = v(0.20 * x, 1.0); (0..18).map(|i| { let (s, c) = (i as f32 / 18.0 * TAU).sin_cos(); let high = mix(from, to, (s + 1.0) * 0.5); b.at(4.4 * x + way.x * (high - 17.0) + c * wide, high) }).collect::<Vec<_>>() };
                self.cloth(&ear(2.7, 15.0, 29.0), &ramp, d)?;
                let inner = self.corners(&ear(1.4, 17.0, 27.4), true)?;
                unsafe { self.dc.FillGeometry(&inner, self.ink(second.at(0.46), 1.0), Option::None) };
            },
            Dino => for x in [-6.2f32, 6.2, 0.0] {
                let high = if x == 0.0 { 1.2 } else { 0.0 };
                self.cloth(&[b.at(x - 2.0, 17.6 + high), b.at(x - 1.5, 21.0 + high), b.at(x, 24.4 + high), b.at(x + 1.5, 21.0 + high), b.at(x + 2.0, 17.6 + high)], &second, d)?;
            },
            Flippers => {
                let side = |x: f32| [(8.4, 8.0), (8.8, 14.0), (9.8, 22.0), (10.8, 31.0), (10.4, 33.4), (9.0, 34.6)].map(|(half, high)| b.at(half * x, high));
                let line: Vec<V2> = side(-1.0).into_iter().chain([b.at(0.0, 35.6)]).chain(side(1.0).into_iter().rev()).collect();
                let shape = self.cloth(&line, &ramp, d)?;
                self.within(&shape, bounds(&line), |me| {
                    me.threads(&[-0.6f32, -0.2, 0.2, 0.6].map(|x| vec![b.at(8.0 * x, 14.0), b.at(10.6 * x, 36.0)]), ramp.at(0.0), 0.8, 0.9)?;
                    me.threads(&BOTH.map(|x| side(x).to_vec()), second.at(0.5), 1.0, 3.0)
                })?;
            }
            _ => {}
        }
        // Its edge is what it is made of, and the sole lies on that.
        let (more, edge, sole): (f32, &Ramp, Ramp) = match kind {
            HighTops | Wellies | Moon => (if kind == Moon { 2.4 } else { 1.6 }, &ramp, second),
            Running => (1.6, &ramp, Ramp::of(hex(0xF6F7FA))),
            Football | Skates => (1.3, &ramp, dark),
            IceSkates => (1.5, &ramp, second),
            Loafers | Babouche | Cowboy => (1.4, &ramp, leather),
            Ballet => (1.0, &ramp, ramp),
            Hiking => (1.6, &ramp, Ramp::of(hex(0x3B3634))),
            FlipFlops => (1.2, &second, ramp),
            Clogs | Dino => (2.0, &dark, ramp),
            Bunny => (1.6, &ramp, ramp),
            _ => (0.8, &dark, second),
        };
        if kind == Bunny {
            let line: Vec<V2> = b.outline(more).iter().enumerate().map(|(i, p)| { let middle = b.at(0.0, 9.4); middle + (*p - middle) * if i % 2 == 0 { 1.07 } else { 0.98 } }).collect();
            self.cloth(&line, edge, d)?;
        } else {
            self.cloth(&b.outline(more), edge, d)?;
        }
        let inside = b.outline(0.0);
        let all = bounds(&inside);
        let shape = self.corners(&inside, true)?;
        if kind != Bunny {
            self.outlined(&shape, &sole);
        }
        self.lay(&shape, all, &sole, d)?;
        // Its heel, down to there.
        let heel = |me: &mut Self, high: f32, ramp: &Ramp| me.within(&shape, all, |me| {
            me.block((-12.0, -high * b.tall, 12.0, 4.0), 0.8, ramp.at(0.50), Some((ramp.at(0.0), 0.5)));
            Ok(())
        });
        let inset = |me: &mut Self, less: f32, color: Rgb, alpha: f32, wide: f32| -> Result<()> {
            let mut line = b.outline(-less);
            line.push(line[0]);
            me.threads(&[line], color, alpha, wide)
        };
        match kind {
            HighTops => {
                inset(self, 1.5, ramp.at(0.45), 0.9, 0.7)?;
                let dots: Vec<(f32, f32)> = (0..6).flat_map(|row| (-2..=2).map(move |i| ((i as f32 + (row % 2) as f32 * 0.5 - 0.25) * 2.9, 3.4 + row as f32 * 2.5))).filter(|p| p.0.abs() < 6.4).collect();
                self.stamp(Mark::Diamond, &dots, v(1.0, 1.0), ramp.at(0.45), b, d)
            }
            Running => {
                let line = b.outline(-1.1);
                let pads = self.corners(&line, true)?;
                self.lay(&pads, bounds(&line), &second, d)?;
                let mut gaps: Vec<Vec<V2>> = [4.6f32, 8.0, 11.4, 14.8].iter().map(|h| arrow(h + 1.4, 3.0)).collect();
                gaps.push(vec![b.at(0.0, -1.0), b.at(0.0, 20.0)]);
                self.within(&pads, bounds(&line), |me| me.threads(&gaps, sole.at(0.5), 1.0, 1.3))?;
                self.stamp(Mark::Dot, &[(0.0, 9.2)], v(2.0, 2.0), ramp.at(0.5), b, d)
            }
            Football => {
                self.threads(&[vec![b.at(-6.0, 14.6), b.at(0.0, 10.6), b.at(6.0, 14.6)], vec![b.at(0.0, 10.6), b.at(0.0, 7.0)], vec![b.at(-4.6, 3.0), b.at(0.0, 7.0), b.at(4.6, 3.0)]], second.at(0.4), 0.8, 0.9)?;
                for (x, high) in [(-6.4f32, 14.8f32), (6.4, 14.8), (-3.0, 17.4), (3.0, 17.4), (-6.8, 10.4), (6.8, 10.4), (-4.9, 5.4), (4.9, 5.4), (-3.9, 1.8), (3.9, 1.8)] {
                    self.bead(b.at(x, high), v(1.7, 1.7 * b.tall.max(0.8)), &second, d)?;
                }
                Ok(())
            }
            Skates => {
                plate(self, (-3.2, 2.0, 3.2, 17.4), 1.4, &steel);
                for high in [4.8f32, 14.4] {
                    self.threads(&[vec![b.at(-8.0, high), b.at(8.0, high)]], steel.at(0.0), 1.0, 2.0)?;
                    self.threads(&[vec![b.at(-8.0, high), b.at(8.0, high)]], steel.at(0.7), 1.0, 1.2)?;
                    for x in BOTH {
                        let (low, high) = (b.at(6.4 * x - 1.9, high + 3.0), b.at(6.4 * x + 1.9, high - 3.0));
                        self.cloth(&[low + v(0.6, 0.0), v(high.x - 0.6, low.y), v(high.x, low.y + 0.8), v(high.x, high.y - 0.8), v(high.x - 0.6, high.y), v(low.x + 0.6, high.y), v(low.x, high.y - 0.8), v(low.x, low.y + 0.8)], &second, d)?;
                        self.threads(&[vec![v(low.x + 1.2, low.y + 1.0), v(low.x + 1.2, high.y - 1.0)]], WHITE, 0.40, 0.7)?;
                    }
                }
                let bolts = [(-1.8f32, 9.6f32), (1.8, 9.6), (0.0, 7.8), (0.0, 11.4)];
                self.stamp(Mark::Dot, &bolts, v(0.55, 0.55), steel.at(0.0), b, d)?;
                self.bead(b.at(0.0, 19.4), v(2.7, 2.7 * b.tall), &Ramp::of(second.at(0.18)), d)
            }
            IceSkates => {
                for (high, half) in [(4.4f32, v(4.6, 3.2)), (14.4, v(5.6, 3.8))] {
                    let at = b.at(0.0, high);
                    self.oval(at, half.times(v(1.0, b.tall)) + v(0.4, 0.4), steel.at(0.0));
                    self.oval(at, half.times(v(1.0, b.tall)), steel.at(0.55));
                    self.stamp(Mark::Dot, &BOTH.map(|x| (x * half.x * 0.68, high)), v(0.6, 0.6), steel.at(0.0), b, d)?;
                }
                let blade = [b.at(-1.1, -2.0), b.at(-1.1, 21.0), b.at(-0.5, 23.0), b.at(0.5, 23.0), b.at(1.1, 21.0), b.at(1.1, -2.0)];
                self.cloth(&blade, &Ramp::of(hex(0xCBD2DC)), d)?;
                self.threads(&[vec![b.at(0.1, -1.4), b.at(0.1, 22.0)]], WHITE, 0.95, 0.7)
            }
            Loafers => {
                inset(self, 1.5, leather.at(0.0), 0.6, 0.5)?;
                heel(self, 6.0, &Ramp::of(ramp.at(0.0).times(0.70)))?;
                plate(self, (-3.0, 12.2, 3.0, 14.6), 0.8, &second);
                Ok(())
            }
            Ballet => {
                self.threads(&(-3..=3).map(|i| { let x = i as f32; vec![b.at(x * 1.7, 15.6 - x.abs() * 0.3), b.at(x * 1.15, 18.6 - x.abs() * 0.35)] }).collect::<Vec<_>>(), ramp.at(0.0), 0.55, 0.6)?;
                for (high, half) in [(3.4f32, v(4.6, 3.0)), (12.0, v(6.0, 3.6))] {
                    let at = b.at(0.0, high);
                    self.oval(at, half.times(v(1.0, b.tall)) + v(0.35, 0.35), second.at(0.0));
                    self.oval(at, half.times(v(1.0, b.tall)), second.at(0.48));
                }
                Ok(())
            }
            Babouche => {
                inset(self, 1.4, second.at(0.35), 1.0, 0.8)?;
                heel(self, 4.6, &Ramp::of(leather.at(0.12)))?;
                self.stamp(Mark::Star, &[(0.0, 11.6)], v(2.4, 2.4), ramp.at(0.45), b, d)?;
                let tip = b.outline(more).iter().fold(v(0.0, 0.0), |a, p| if p.y < a.y { *p } else { a });
                self.bead(v(0.0, tip.y - 0.6), v(1.5, 1.5), &second, d)
            }
            Hiking => {
                let block = Ramp::of(hex(0x6E655F));
                for (high, half) in [(1.2f32, 2.8f32), (4.2, 3.0), (7.4, 2.6), (10.6, 3.0), (13.8, 3.4), (16.6, 3.0)] {
                    for x in BOTH {
                        plate(self, ((5.4 * x) - half * 0.62, high - 0.95, (5.4 * x) + half * 0.62, high + 0.95), 0.4, &block);
                    }
                }
                self.threads(&[2.4f32, 5.6, 12.2, 15.4, 18.0].map(|h| vec![b.at(-2.2, h - 1.0), b.at(0.0, h + 0.5), b.at(2.2, h - 1.0)]), block.at(0.55), 1.0, 1.6)?;
                plate(self, (-2.0, 7.8, 2.0, 10.0), 0.6, &second);
                Ok(())
            }
            Cowboy => {
                inset(self, 1.6, leather.at(0.0), 0.7, 0.5)?;
                let block = Ramp::of(ramp.at(0.0).times(0.66));
                heel(self, 6.4, &block)?;
                self.stamp(Mark::Dot, &[(-4.0, 2.0), (0.0, 1.2), (4.0, 2.0), (-4.2, 4.6), (4.2, 4.6)], v(0.5, 0.5), second.at(0.7), b, d)
            }
            Wellies => {
                let waves: Vec<Vec<V2>> = (0..6).map(|n| (0..=16).map(|i| { let x = i as f32 / 8.0 - 1.0; b.at(x * 6.6, 2.6 + n as f32 * 2.7 + if i % 4 < 2 { 0.55 } else { -0.55 }) }).collect()).collect();
                self.threads(&waves, second.at(0.0), 0.75, 1.0)?;
                inset(self, 1.2, ramp.at(0.45), 0.9, 0.8)
            }
            Moon => {
                // Bars, as the first steps up there left them.
                let line = b.outline(-1.4);
                let field = self.corners(&line, true)?;
                self.within(&field, bounds(&line), |me| {
                    let bars: Vec<Vec<V2>> = (0..8).map(|i| 1.6 + i as f32 * 2.3).map(|h| vec![b.at(-11.0, h), b.at(11.0, h)]).collect();
                    me.threads(&bars, second.at(0.0), 1.0, 1.7)?;
                    me.threads(&bars.iter().map(|l| l.iter().map(|p| *p - v(0.0, 0.25)).collect()).collect::<Vec<_>>(), second.at(0.86), 1.0, 1.0)
                })
            }
            FlipFlops => {
                let waves: Vec<Vec<V2>> = (0..6).map(|n| (0..=16).map(|i| { let x = i as f32 / 8.0 - 1.0; b.at(x * 7.0, 2.4 + n as f32 * 2.8 + 0.6 * (x * 7.0).sin()) }).collect()).collect();
                self.threads(&waves, ramp.at(0.0), 0.50, 0.8)?;
                for (x, high) in [(-f.side * 2.6, 15.4f32), (-6.0, 7.4), (6.0, 7.4)] {
                    self.bead(b.at(x, high), v(1.8, 1.8 * b.tall), &second, d)?;
                }
                Ok(())
            }
            Clogs => {
                for (high, half) in [(3.6f32, v(5.6, 3.2)), (13.0, v(7.2, 4.8))] {
                    let at = b.at(0.0, high);
                    self.oval(at, half.times(v(1.0, b.tall)) + v(0.3, 0.3), ramp.at(0.0));
                    self.oval(at, half.times(v(1.0, b.tall)), dark.at(0.5));
                    let bars: Vec<Vec<V2>> = [-0.45f32, 0.0, 0.45].iter().map(|k| { let wide = half.x * (1.0 - k * k).sqrt() * 0.72; vec![b.at(-wide, high + k * half.y), b.at(wide, high + k * half.y)] }).collect();
                    self.threads(&bars, ramp.at(0.55), 1.0, 0.9)?;
                }
                self.stamp(Mark::Dot, &[(0.0, 7.6)], v(1.5, 1.2), second.at(0.55), b, d)
            }
            Bunny => {
                self.stamp(Mark::Heart, &[(0.0, 6.6)], v(5.0, 4.0), second.at(0.44), b, d)?;
                self.stamp(Mark::Dot, &[(-5.6, 13.0), (5.6, 13.0)], v(1.6, 2.0), second.at(0.44), b, d)?;
                self.stamp(Mark::Dot, &[(-2.0, 15.4), (2.0, 15.4)], v(1.6, 2.0), second.at(0.44), b, d)
            }
            Dino => {
                self.stamp(Mark::Dot, &[(0.0, 5.8)], v(5.6, 4.6), dark.at(0.40), b, d)?;
                self.stamp(Mark::Dot, &[(-5.8, 14.2), (5.8, 14.2), (0.0, 15.8)], v(2.5, 2.7), dark.at(0.40), b, d)?;
                self.stamp(Mark::Dot, &[(-0.8, 7.0)], v(2.6, 1.6), ramp.at(0.62), b, d)
            }
            _ => {
                self.threads(&[4.0f32, 7.0, 10.0, 13.0].map(|h| vec![b.at(-5.4, h), b.at(5.4, h)]), second.at(0.95), 0.45, 0.9)?;
                self.stamp(Mark::Dot, &[(0.0, 16.0)], v(2.0, 1.6), ramp.at(0.5), b, d)
            }
        }
    }
}
