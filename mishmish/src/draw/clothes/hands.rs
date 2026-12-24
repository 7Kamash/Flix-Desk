//! Gloves, and what is around a wrist.
use super::{ribs, Dress, Painter, METAL, WHITE};
use crate::body::figure::Hand;
use crate::body::shape::Limb;
use crate::clothes::GlovesKind;
use crate::color::{hex, Ramp, Rgb};
use crate::draw::painter::placed;
use crate::geom::{bounds, mix, v, v3, V2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use windows::core::Result;

const DARK: Rgb = hex(0x1A1418);

/// How a hand is turned: 0 if its fingers are down.
fn turned(h: &Hand) -> f32 {
    let way = h.way.unit();
    way.y.atan2(way.x) - FRAC_PI_2
}

/// Around something round, `full` being 2 for that and more for what has
/// corners.
fn oval_line(middle: V2, half: V2, full: f32) -> Vec<V2> {
    (0..20).map(|i| { let (s, c) = (i as f32 / 20.0 * TAU).sin_cos(); let by = (c.abs().powf(full) + s.abs().powf(full)).powf(-1.0 / full); middle + v(c * half.x, s * half.y) * by }).collect()
}

impl Painter {
    /// The hand itself, with what is on its glove. It has the color of that
    /// already, or its own where the fingers are bare.
    pub(super) fn glove(&mut self, d: &Dress, h: &Hand) -> Result<()> {
        let kind = d.doll.look.clothes.gloves.kind;
        let [ramp, second] = d.doll.dye.worn.gloves;
        if kind == GlovesKind::Boxing {
            return self.boxing_glove(d, h, &ramp);
        }
        self.hand(&d.doll.dye, h, d.light, d.view)?;
        // As it lies: down is to the fingers, and the thumb is on one side.
        let view = &placed(h.at, turned(h), v(h.size, h.size * h.way.len().max(0.6)), d.view);
        let (middle, half, thumb) = (v(h.thumb, 3.0), v(4.7, 5.5), v(-h.thumb.signum() * mix(1.2, 4.1, h.thumb.abs()), 2.0));
        let across = |y: f32| (0..=6).map(|i| { let x = i as f32 / 3.0 - 1.0; v(middle.x + x * 5.2, y + 1.0 * (1.0 - x * x)) }).collect::<Vec<_>>();
        unsafe { self.dc.SetTransform(view) };
        match kind {
            GlovesKind::Striped => {
                let line = oval_line(middle, half, 2.0);
                let shape = self.through(&line, true)?;
                self.within(&shape, bounds(&line), |me| me.threads(&[across(2.9), across(6.0)], second.at(0.46), 1.0, 1.55))?;
                self.glow_from(middle, half, v(0.20, -0.36), &[(0.0, ramp.at(0.0), 0.0), (0.50, ramp.at(0.0), 0.0), (1.0, ramp.at(0.0), 0.55)])?;
            }
            GlovesKind::Fingerless => {
                // Down to the middle of the fingers, with a band at its end.
                let mut line: Vec<V2> = (0..=12).map(|i| { let (s, c) = mix(PI - 0.2, TAU + 0.2, i as f32 / 12.0).sin_cos(); middle + v(c, s).times(half + v(0.5, 0.3)) }).collect();
                line.extend(across(4.0).into_iter().rev());
                let shape = self.corners(&line, true)?;
                let low = Ramp(std::array::from_fn(|i| ramp.at(i as f32 * 0.20)));
                self.lay(&shape, bounds(&line), &low, d)?;
                self.threads(&[across(4.0)], second.at(0.0), 1.0, 2.0)?;
                self.threads(&[across(4.0)], second.at(0.45), 1.0, 1.3)?;
                // The thumb looks out, too.
                let skin = d.doll.dye.hands;
                self.glow(thumb, v(2.4, 3.6), &[(0.0, skin.at(0.0), 0.5), (0.86, skin.at(0.0), 0.5), (1.0, skin.at(0.0), 0.0)])?;
                self.glow_from(thumb, v(2.0, 3.2), v(0.2, -0.36), &[(0.0, skin.at(0.52), 1.0), (0.5, skin.at(0.34), 1.0), (1.0, skin.at(0.04), 1.0)])?;
            }
            // Three seams on the back of it.
            GlovesKind::White => self.threads(&[-1.7f32, 0.0, 1.7].map(|x| vec![v(middle.x + x, 1.8), v(middle.x + x * 1.10, 3.4), v(middle.x + x * 1.12, 4.8)]), second.at(0.0), 0.75, 0.6)?,
            GlovesKind::Rubber => self.threads(&[vec![v(middle.x + 1.7, 2.2), v(middle.x + 2.8, 4.2), v(middle.x + 2.3, 6.2)]], WHITE, 0.62, 1.1)?,
            GlovesKind::Leather => self.threads(&[vec![v(middle.x + 1.8, 2.6), v(middle.x + 2.6, 4.4), v(middle.x + 2.2, 5.8)]], WHITE, 0.20, 1.1)?,
            _ => {}
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Large and round, around the whole hand.
    fn boxing_glove(&mut self, d: &Dress, h: &Hand, ramp: &Ramp) -> Result<()> {
        let (turn, thumb) = (turned(h), -h.thumb);
        let view = &placed(h.at + h.way * (h.size * 5.0), turn, v(h.size, h.size), d.view);
        let flat = d.light.flat().turned(-turn);
        let d = &Dress { view, light: v3(flat.x, flat.y, d.light.z), ..*d };
        unsafe { self.dc.SetTransform(view) };
        let mut part = |line: Vec<V2>| -> Result<()> {
            let shape = self.through(&line, true)?;
            self.outlined(&shape, ramp);
            self.lay(&shape, bounds(&line), ramp, d)
        };
        part(oval_line(v(-thumb * 0.9, 0.6), v(8.6, 8.9), 2.35))?;
        // The thumb lies beside it.
        let way = v(0.0, 1.0).turned(thumb * 0.34);
        let at = v(thumb * 6.3, -1.8);
        part(oval_line(v(0.0, 0.0), v(3.3, 5.6), 2.0).into_iter().map(|p| at + way * p.y - way.side() * p.x).collect())?;
        // Where the fingers are bent, and how it shines.
        self.threads(&[(0..=8).map(|i| { let x = i as f32 / 4.0 - 1.0; v(-thumb * 1.4 + x * 5.6, 4.0 + 1.4 * (1.0 - x * x)) }).collect()], ramp.at(0.0).times(0.8), 0.42, 0.8)?;
        let light = flat.unit();
        self.glow(v(-thumb * 0.9, 0.6) + light.times(v(4.6, 5.0)), v(2.5, 2.0), &[(0.0, WHITE, 0.62), (0.45, WHITE, 0.34), (1.0, WHITE, 0.0)])?;
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }

    /// Where a glove ends, or what is around the wrist: `i` is which hand.
    pub(super) fn cuff(&mut self, d: &Dress, h: &Hand, i: usize) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.gloves;
        let kind = d.doll.look.clothes.gloves.kind;
        // How far it goes up the arm and down the hand, and half of how wide
        // it is at both ends.
        let ((from, to), (wide, thin)) = match kind {
            GlovesKind::Rubber => ((-11.0, 1.7), (7.2, 5.4)),
            GlovesKind::Boxing => ((-8.0, 0.2), (6.6, 6.2)),
            GlovesKind::White => ((-2.6, 1.6), (6.2, 5.5)),
            GlovesKind::Watch => ((-3.0, 0.4), (6.2, 5.7)),
            _ => ((-4.2, 1.6), (6.4, 5.4)),
        };
        let way = h.way * h.size;
        let limb = Limb::new(&[h.at + way * from, h.at + way * mix(from, to, 0.5), h.at + way * to], &[wide, (wide + thin) * 0.5 + 0.3, thin].map(|w| w * h.size));
        if limb.long() < 1.2 {
            return Ok(());
        }
        // Across it at one place, a little bent as it goes around.
        let across = |t: f32, more: f32| { let (p, way) = limb.at(t); let side = way.side() * (limb.width(t) + more); (0..=6).map(|i| { let x = i as f32 / 3.0 - 1.0; p + side * x + way * (1.1 * (1.0 - x * x)) }).collect::<Vec<_>>() };
        match kind {
            GlovesKind::Watch => if i == 0 { self.wrist_watch(d, h, &limb) } else { Ok(()) },
            GlovesKind::Bracelets => {
                for (row, along) in [-3.9f32, -0.9].iter().enumerate() {
                    // Those in the middle are the nearest.
                    for k in [-3i32, 3, -2, 2, -1, 1, 0] {
                        let ((s, c), side) = ((k as f32 * 0.46).sin_cos(), h.way.unit().side());
                        let at = h.at + way * (*along + 1.3 * c) - side * (6.9 * h.size * s);
                        self.pearl(at, 1.75 * h.size * mix(0.7, 1.0, c), if (k + row as i32).rem_euclid(2) == 0 { &ramp } else { &second })?;
                    }
                }
                Ok(())
            }
            GlovesKind::Knitted | GlovesKind::Striped | GlovesKind::Fingerless => {
                self.tube(&limb, (0.0, 1.0), &|_| 1.4, &ramp, d)?;
                let bands: &[(f32, f32)] = match kind { GlovesKind::Knitted => &[(0.22, 0.46)], GlovesKind::Striped => &[(0.10, 0.30), (0.50, 0.70)], _ => &[(0.0, 0.16)] };
                for band in bands {
                    self.tube(&limb, *band, &|_| 1.4, &second, d)?;
                }
                self.threads(&ribs(&limb, 6.6 * h.size, (0.06, 0.94), 9, 0.5), ramp.at(0.0), 0.40, 0.7)
            }
            GlovesKind::White => {
                self.tube(&limb, (0.0, 1.0), &|_| 1.1, &ramp, d)?;
                self.threads(&[across(0.30, 0.8)], second.at(0.0), 0.7, 0.6)?;
                let (p, way) = limb.at(0.62);
                self.button(p + way.side() * (limb.width(0.6) * 0.30), 1.0, 1.15, second.at(0.6))
            }
            GlovesKind::Rubber => {
                // Long and wide, with a roll at its end.
                self.tube(&limb, (0.0, 1.0), &|t| 1.2 + 1.2 * (1.0 - t).powi(2), &ramp, d)?;
                self.threads(&[across(0.80, 0.6), across(0.88, 0.5)], ramp.at(0.0), 0.55, 0.6)?;
                let shine: Vec<V2> = [0.24f32, 0.44, 0.66].iter().map(|t| { let (p, way) = limb.at(*t); let side = way.side(); p + side * (limb.width(*t) * 0.50 * if side.dot(d.light.flat()) > 0.0 { 1.0 } else { -1.0 }) }).collect();
                self.threads(&[shine], WHITE, 0.55, 1.5)?;
                self.cord(&across(0.04, 2.3), 3.0, &second, d, true)
            }
            GlovesKind::Boxing => {
                self.tube(&limb, (0.0, 1.0), &|t| 1.0 + 0.8 * t, &second, d)?;
                self.threads(&[across(0.10, 0.9), across(0.92, 1.2)], ramp.at(0.5), 1.0, 1.0)?;
                // A lace goes to and fro.
                let lace = |way: f32| (0..=4).map(|i| { let (p, along) = limb.at(mix(0.22, 0.80, i as f32 / 4.0)); p + along.side() * (if i % 2 == 0 { way } else { -way } * 1.9 * h.size) }).collect::<Vec<_>>();
                self.threads(&[lace(1.0), lace(-1.0)], second.at(0.0).times(0.75), 0.95, 0.75)
            }
            _ => {
                self.tube(&limb, (0.0, 1.0), &|_| 1.4, &ramp, d)?;
                let (p, side) = (limb.at(0.5).0, limb.at(0.5).1.side() * (6.8 * h.size));
                self.threads(&[vec![p - side, p + side]], ramp.at(0.0).times(0.6), 0.9, 1.6)?;
                self.button(p + side * 0.35, 1.0, 1.1, second.at(0.5))
            }
        }
    }

    /// Its face is on the outer side, and towards you unless one sees it from
    /// behind.
    fn wrist_watch(&mut self, d: &Dress, h: &Hand, limb: &Limb) -> Result<()> {
        let [ramp, second] = d.doll.dye.worn.gloves;
        self.tube(limb, (0.0, 1.0), &|_| 1.3, &ramp, d)?;
        let (p, way) = limb.at(0.5);
        let at = p - way.side() * (h.thumb * 1.5 * h.size);
        unsafe { self.dc.SetTransform(&placed(at, turned(h) * 0.5, v(h.size, h.size), d.view)) };
        if d.pose.turn.cos() < -0.25 {
            // The buckle.
            self.block((-2.2, -2.4, 2.2, 2.4), 0.8, METAL, Some((METAL.times(0.45), 0.35)));
            self.block((-1.1, -1.4, 1.1, 1.4), 0.4, ramp.at(0.25), None);
        } else {
            const R: f32 = 4.7;
            self.glow(v(-0.3, 0.7), v(R + 1.6, R + 1.5), &[(0.0, DARK, 0.45), (0.76, DARK, 0.30), (1.0, DARK, 0.0)])?;
            self.block((R - 0.4, -1.0, R + 1.2, 1.0), 0.5, METAL, Some((METAL.times(0.45), 0.35)));
            self.hoop(v(0.0, 0.0), v(R, R), &Ramp::of(METAL), 1.3);
            self.oval(v(0.0, 0.0), v(R - 0.5, R - 0.5), second.at(0.55));
            let marks = |all: std::ops::Range<usize>, from: f32| all.map(|i| { let (s, c) = (i as f32 / 4.0 * TAU).sin_cos(); vec![v(s, -c) * from, v(s, -c) * 3.6] }).collect::<Vec<_>>();
            self.threads(&marks(0..4, 2.9), second.at(0.0).times(0.5), 0.9, 0.55)?;
            // Ten past ten.
            let hand = |of: f32, long: f32| { let (s, c) = (of * TAU).sin_cos(); vec![v(0.0, 0.0), v(s, -c) * long] };
            self.threads(&[hand(10.17 / 12.0, 2.0)], DARK, 1.0, 0.95)?;
            self.threads(&[hand(10.0 / 60.0, 2.9)], DARK, 1.0, 0.65)?;
            self.oval(v(0.0, 0.0), v(0.6, 0.6), ramp.at(0.5));
            self.threads(&[vec![v(1.4, -3.0), v(2.7, -1.8)]], WHITE, 0.85, 0.7)?;
        }
        unsafe { self.dc.SetTransform(d.view) };
        Ok(())
    }
}
