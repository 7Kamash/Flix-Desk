//! Colors, and how one color of fur becomes its shadows and its lights. That
//! goes by OKLCH, where a step looks as large in every color.
use crate::geom::mix;

/// As on the screen, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

pub const fn rgb(r: f32, g: f32, b: f32) -> Rgb {
    Rgb { r, g, b }
}

/// `0xRRGGBB`
pub const fn hex(n: u32) -> Rgb {
    Rgb { r: (n >> 16 & 255) as f32 / 255.0, g: (n >> 8 & 255) as f32 / 255.0, b: (n & 255) as f32 / 255.0 }
}

impl Rgb {
    /// `#RRGGBB`
    pub fn read(text: &str) -> Option<Rgb> {
        let digits = text.strip_prefix('#')?;
        (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex(u32::from_str_radix(digits, 16).unwrap_or(0)))
    }

    pub fn to(self, other: Rgb, t: f32) -> Rgb {
        rgb(mix(self.r, other.r, t), mix(self.g, other.g, t), mix(self.b, other.b, t))
    }

    /// Lighter or darker as a whole.
    pub fn times(self, by: f32) -> Rgb {
        rgb((self.r * by).min(1.0), (self.g * by).min(1.0), (self.b * by).min(1.0))
    }

    /// How light it is, how strong its color is, and which one, in degrees.
    pub fn lch(self) -> [f32; 3] {
        let line = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        let (r, g, b) = (line(self.r), line(self.g), line(self.b));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let (light, x, y) = (
            0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        );
        [light, x.hypot(y), y.atan2(x).to_degrees().rem_euclid(360.0)]
    }

    /// The nearest color a screen can show.
    pub fn from_lch([light, strong, which]: [f32; 3]) -> Rgb {
        let exact = |strong: f32| {
            let (y, x) = which.to_radians().sin_cos();
            let (x, y) = (x * strong, y * strong);
            let l = (light + 0.396_337_78 * x + 0.215_803_76 * y).powi(3);
            let m = (light - 0.105_561_346 * x - 0.063_854_17 * y).powi(3);
            let s = (light - 0.089_484_18 * x - 1.291_485_5 * y).powi(3);
            [4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s, -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s, -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s]
        };
        // Less of the color, not another one, where the screen can't.
        let fits = |c: [f32; 3]| c.iter().all(|c| (-0.001..=1.001).contains(c));
        let mut strong = strong;
        let mut c = exact(strong);
        for _ in 0..24 {
            if fits(c) {
                break;
            }
            strong *= 0.94;
            c = exact(strong);
        }
        let curve = |c: f32| { let c = c.clamp(0.0, 1.0); if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } };
        rgb(curve(c[0]), curve(c[1]), curve(c[2]))
    }
}

/// From the deepest shadow of a fur to its brightest light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp(pub [Rgb; 5]);

impl Ramp {
    /// Shadows lean away from yellow and lights towards it, as in the sun.
    pub fn of(base: Rgb) -> Ramp {
        let [light, strong, which] = base.lch();
        let from_yellow = (which - 95.0 + 180.0).rem_euclid(360.0) - 180.0;
        let away = if from_yellow >= 0.0 { 1.0 } else { -1.0 };
        let step = |dl: f32, by: f32, turn: f32| {
            // A color can't turn past yellow, and grey has none to turn.
            let turn = if turn < 0.0 { -turn.abs().min(from_yellow.abs()) } else { turn };
            Rgb::from_lch([(light + dl).clamp(light.min(0.05), light.max(0.985)), strong * by, which + away * turn])
        };
        // Near white there is less room above; and what is dark stays dark in
        // the light.
        let room = (0.985 - light).clamp(0.03, 0.38);
        Ramp([step(-0.23, 1.08, 17.0), step(-0.105, 1.10, 8.0), base, step(room * 0.40, 0.92, -6.0), step(room * 0.74, 0.66, -10.0)])
    }

    /// 0 is the shadow, a half the fur's own color, 1 the light.
    pub fn at(&self, tone: f32) -> Rgb {
        let t = tone.clamp(0.0, 1.0) * 4.0;
        let i = (t as usize).min(3);
        self.0[i].to(self.0[i + 1], t - i as f32)
    }

    pub fn to(&self, other: &Ramp, t: f32) -> Ramp {
        let mut out = *self;
        for (a, b) in out.0.iter_mut().zip(other.0) {
            *a = a.to(b, t);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Rgb, b: Rgb) -> bool {
        (a.r - b.r).abs() < 0.01 && (a.g - b.g).abs() < 0.01 && (a.b - b.b).abs() < 0.01
    }

    #[test]
    fn colors_come_back_the_same() {
        for n in [0xF7A766, 0x000000, 0xFFFFFF, 0x3366CC, 0x808080, 0xFF0000, 0x00FF80] {
            assert!(near(Rgb::from_lch(hex(n).lch()), hex(n)), "{n:06X}");
        }
        assert_eq!(Rgb::read("#F7A766"), Some(hex(0xF7A766)));
        for no in ["", "F7A766", "#F7A76", "#F7A7667", "#GGGGGG", "red", "#٧٧٧"] {
            assert_eq!(Rgb::read(no), None, "{no}");
        }
    }

    #[test]
    fn every_fur_gets_lighter_from_shadow_to_light() {
        for n in [0xF7A766, 0xFFFFFF, 0x202020, 0x5B8DEF, 0xE86AA6, 0x7BC47F, 0xFFE08A, 0x000000] {
            let ramp = Ramp::of(hex(n));
            assert_eq!(ramp.at(0.5), hex(n), "its own color is in the middle");
            let light: Vec<f32> = ramp.0.iter().map(|c| c.lch()[0]).collect();
            assert!(light.windows(2).all(|w| w[1] >= w[0] - 0.012), "{n:06X} {light:?}");
        }
    }
}
