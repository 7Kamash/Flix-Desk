//! Shoes. The first few of them are drawn here, the others where their kind is.
use super::{Dress, Painter, WHITE};
use crate::body::figure::Sole;
use crate::body::wear;
use crate::clothes::ShoesKind;
use crate::color::Ramp;
use crate::draw::painter::placed;
use crate::geom::{bounds, mix, v, V2};
use std::f32::consts::PI;
use windows::core::Result;

impl Painter {
    pub(super) fn shoe(&mut self, d: &Dress, f: &Sole) -> Result<()> {
        let kind = d.doll.look.clothes.shoes.kind;
        let [ramp, second] = d.doll.dye.worn.shoes;
        let view = &placed(f.at, 0.0, v(f.size, f.size), d.view);
        let ((s, c), up) = (f.turn.sin_cos(), f.sole);
        if !matches!(kind, ShoesKind::Sneakers | ShoesKind::Formal | ShoesKind::Boots | ShoesKind::Sandals) {
            let (d, colors) = (&Dress { view, ..*d }, [ramp, second]);
            unsafe { self.dc.SetTransform(view) };
            return if up > 0.5 { self.tread(d, f, kind, colors) } else if wear::high(kind) { self.high_shoe(d, f, kind, colors) } else { self.low_shoe(d, f, kind, colors) };
        }
        // As wide as it is seen from there, with its toes ahead.
        let wide = ((10.0 * c).powi(2) + (12.0 * s).powi(2)).sqrt();
        let mid = 2.6 * s * (1.0 - up);
        if kind == ShoesKind::Sandals && up <= 0.5 {
            unsafe { self.dc.SetTransform(view) };
            self.block((mid - wide - 0.4, -2.2, mid + wide + 0.4, 0.6), 1.2, ramp.at(0.35), Some((ramp.at(0.0), 0.35)));
            // In a sock the foot has been drawn already.
            if !d.doll.look.clothes.socks.is_on() {
                self.foot(&d.doll.dye, &Sole { at: f.at + v(0.0, -1.0), ..*f }, d.light, d.view)?;
                unsafe { self.dc.SetTransform(view) };
            }
            // Two straps go over it, behind the toes.
            for (high, half) in [(-7.6f32, 0.80f32), (-5.4, 0.97)] {
                let strap: Vec<V2> = (0..=8).map(|i| { let x = i as f32 / 4.0 - 1.0; v(mid * 0.4 + x * wide * half, high + 3.6 * x * x) }).collect();
                self.threads(std::slice::from_ref(&strap), ramp.at(0.0), 0.8, 3.2)?;
                self.threads(std::slice::from_ref(&strap), ramp.at(0.5), 1.0, 2.4)?;
                self.threads(&[strap], second.at(0.6), 0.7, 0.6)?;
            }
            unsafe { self.dc.SetTransform(d.view) };
            return Ok(());
        }
        let d = &Dress { view, ..*d };
        unsafe { self.dc.SetTransform(view) };
        // What it stands on is light for some, and dark for the others.
        let below = match kind { ShoesKind::Boots => Ramp::of(ramp.at(0.0).times(0.7)), ShoesKind::Sandals => Ramp(ramp.0.map(|c| c.times(0.82))), _ => second };
        if up > 0.5 {
            // One sees it from below.
            let tall = mix(0.55, 1.0, (up - 0.5) * 2.0);
            let round = |more: f32| (0..28).map(|i| {
                let (s, c) = (i as f32 / 28.0 * 2.0 * PI).sin_cos();
                let full = (c.abs().powf(2.5) + s.abs().powf(2.5)).powf(-1.0 / 2.5);
                v(c * full * (9.4 + more) * mix(1.0, 0.86, (s + 1.0) * 0.5), -9.4 * tall + s * full * (10.0 + more) * tall)
            }).collect::<Vec<_>>();
            self.cloth(&round(1.5), &ramp, d)?;
            self.cloth(&round(0.0), &below, d)?;
            let tread: Vec<Vec<V2>> = [-14.6f32, -11.6, -8.6, -4.6, -2.4].iter().map(|y| (0..=8).map(|i| v((i as f32 / 4.0 - 1.0) * 6.6, y * tall + if i % 2 == 0 { 0.5 } else { -0.5 })).collect()).collect();
            self.threads(&tread, below.at(0.0), 0.45, 0.9)?;
        } else {
            let toe = s.signum() * s.abs();
            // Higher at the heel than at the toes.
            let top = |x: f32| mix(8.6, 6.9, 0.5 + 0.5 * x * toe) + if kind == ShoesKind::Boots { 0.8 } else { 0.0 };
            let upper: Vec<V2> = (0..=22).map(|i| { let (s, c) = (PI + i as f32 / 22.0 * PI).sin_cos(); let full = (c.abs().powf(2.7) + s.abs().powf(2.7)).powf(-1.0 / 2.7); v(mid + c * full * wide, -1.4 + s * full * (top(c * full) - 1.4)) }).collect();
            self.cloth(&upper, &ramp, d)?;
            let all = bounds(&upper);
            if c > -0.35 {
                // The cap at its toes, and the laces above it.
                let (x, half) = (mid + 6.8 * s, 7.0 * (c * c + 0.30 * s * s).sqrt());
                let cap: Vec<V2> = (0..=12).map(|i| { let (s, c) = (PI + i as f32 / 12.0 * PI).sin_cos(); v(x + c * half, -1.6 + s * 3.7) }).collect();
                match kind {
                    ShoesKind::Sneakers => self.sewn(&cap, all, &second, d)?,
                    ShoesKind::Formal => self.threads(&[cap], ramp.at(0.0).times(0.7), 0.8, 0.6)?,
                    _ => {}
                }
                if c > 0.2 && kind != ShoesKind::Boots {
                    let laces: Vec<Vec<V2>> = [0.0f32, 1.5].iter().map(|k| vec![v(mid + 4.6 * s - (2.6 - 0.3 * k) * c, -6.0 - k), v(mid + 4.6 * s + (2.6 - 0.3 * k) * c, -6.0 - k)]).collect();
                    self.threads(&laces, if kind == ShoesKind::Sneakers { second.at(0.5) } else { ramp.at(0.0).times(0.6) }, 1.0, 0.9)?;
                }
            }
            if s.abs() > 0.45 && kind == ShoesKind::Sneakers {
                let stripes: Vec<Vec<V2>> = [-1.6f32, 0.4, 2.4].iter().map(|x| vec![v(mid - (x + 1.2) * s.signum(), -6.6), v(mid - (x - 0.6) * s.signum(), -2.8)]).collect();
                self.threads(&stripes, second.at(0.5), 1.0, 0.9)?;
            }
            if kind == ShoesKind::Formal {
                // Polished.
                self.threads(&[vec![v(mid + 6.0 * s + 1.0 * c, -4.6), v(mid + 6.0 * s + 3.6 * c, -4.2)]], WHITE, 0.45, 1.1)?;
            }
            self.block((mid - wide - 0.5, -2.5, mid + wide + 0.5, 0.0), 1.1, below.at(0.52), Some((below.at(0.0), 0.35)));
            if kind == ShoesKind::Sneakers {
                self.threads(&[vec![v(mid - wide + 0.6, -1.0), v(mid + wide - 0.6, -1.0)]], ramp.at(0.5), 0.8, 0.5)?;
            }
        }
        if kind == ShoesKind::Boots {
            // Around the ankle, with fur on top.
            let (x, high) = (-1.4 * s, mix(-14.4, -17.0, up));
            if up < 0.5 {
                self.cloth(&[v(x - 10.6, -5.6), v(x - 10.9, high), v(x + 10.9, high), v(x + 10.6, -5.6)], &ramp, d)?;
                self.threads(&[vec![v(x - 9.6, -6.4), v(x, -5.2), v(x + 9.6, -6.4)]], ramp.at(0.0), 0.45, 0.8)?;
                for (more, color) in [(0.5, second.at(0.0)), (0.0, second.at(0.55))] {
                    for i in 0..8 {
                        self.oval(v(x - 10.2 + i as f32 * 2.92, high - 0.3 + if i % 2 == 0 { 0.4 } else { -0.3 }), v(2.3 + more, 2.4 + more), color);
                    }
                }
            }
        }
        Ok(())
    }

}
