//! The wallpaper as Windows shows it on a screen, for glass that lies on the
//! desktop. The picture itself is opened when something is made from it, and
//! let go again: what stays is small.
use windows::core::{Result, HSTRING};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};

/// Blue, green, red; from 0 to 255.
pub type Dye = [f32; 3];

struct Image {
    w: usize,
    h: usize,
    pixels: Vec<u8>,
}

/// It needs COM on this thread.
fn open(path: &str) -> Result<Image> {
    unsafe {
        let maker: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let file = maker.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let to = maker.CreateFormatConverter()?;
        to.Initialize(&file.GetFrame(0)?, &GUID_WICPixelFormat24bppBGR, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let (mut w, mut h) = (0, 0);
        to.GetSize(&mut w, &mut h)?;
        let mut pixels = vec![0; w as usize * h as usize * 3];
        to.CopyPixels(std::ptr::null(), w * 3, &mut pixels)?;
        Ok(Image { w: w as usize, h: h as usize, pixels })
    }
}

/// Which picture, and how it lies on the screen.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Lies {
    pub path: String,
    /// center, tile, stretch, fit, fill or span, from 0
    pub position: i32,
    /// Around it, 0x00BBGGRR as Windows has it.
    pub color: u32,
    pub screen: (i32, i32),
    /// From the corner of the screen to the corner that places are counted from.
    pub offset: (i32, i32),
}

pub struct Wall {
    image: Option<Image>,
    color: Dye,
    /// Left, top, width and height; it may be there more than once.
    at: [f32; 4],
    again: bool,
}

/// A piece of the wallpaper.
#[derive(Clone)]
pub struct View {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Dye>,
}

impl Wall {
    pub fn open(lies: &Lies) -> Self {
        let image = Some(&lies.path).filter(|p| !p.is_empty()).and_then(|p| open(p).ok());
        let (w, h) = image.as_ref().map_or((1.0, 1.0), |i| (i.w as f32, i.h as f32));
        let (sw, sh) = (lies.screen.0 as f32, lies.screen.1 as f32);
        let by = |s: f32| [(sw - w * s) / 2.0, (sh - h * s) / 2.0, w * s, h * s];
        let mut at = match lies.position {
            0 => by(1.0),
            1 => [0.0, 0.0, w, h],
            2 => [0.0, 0.0, sw, sh],
            3 => by((sw / w).min(sh / h)),
            _ => by((sw / w).max(sh / h)),
        };
        at[0] -= lies.offset.0 as f32;
        at[1] -= lies.offset.1 as f32;
        let color = [lies.color >> 16 & 255, lies.color >> 8 & 255, lies.color & 255].map(|v| v as f32);
        Self { image, color, at, again: lies.position == 1 }
    }

    /// From blue, green and red of each pixel, on a screen as large as it is.
    pub fn made(w: usize, h: usize, pixels: Vec<u8>) -> Self {
        Self { image: Some(Image { w, h, pixels }), color: [0.0; 3], at: [0.0, 0.0, w as f32, h as f32], again: false }
    }

    pub fn has_picture(&self) -> bool {
        self.image.is_some()
    }

    /// What is at this place, in a picture of `w` by `h`.
    pub fn view(&self, [x, y, wide, tall]: [f32; 4], w: usize, h: usize) -> View {
        let Some(image) = &self.image else { return View { w, h, pixels: vec![self.color; w * h] } };
        // Which pixels each new one is made of, and how much of each.
        let parts = |from: f32, long: f32, n: usize, at: f32, size: f32, of: usize| -> Vec<Vec<(Option<usize>, f32)>> {
            let s = of as f32 / size;
            let step = long / n as f32 * s;
            (0..n)
                .map(|i| {
                    let middle = (from + (i as f32 + 0.5) * long / n as f32 - at) * s;
                    // Made smaller, each takes the mean of all it covers.
                    let reach = step.max(1.0) / 2.0;
                    let (a, b) = (middle - reach, middle + reach);
                    let all = 2.0 * reach;
                    (a.floor() as i32..b.ceil() as i32)
                        .map(|p| {
                            let much = ((p + 1) as f32).min(b) - (p as f32).max(a);
                            let on = if self.again { Some(p.rem_euclid(of as i32)) } else { (0..of as i32).contains(&p).then_some(p) };
                            (on.map(|p| p as usize), much / all)
                        })
                        .collect()
                })
                .collect()
        };
        let across = parts(x, wide, w, self.at[0], self.at[2], image.w);
        let down = parts(y, tall, h, self.at[1], self.at[3], image.h);
        let line = |row: Option<usize>| -> Vec<Dye> {
            let Some(row) = row else { return vec![self.color; w] };
            let row = &image.pixels[row * image.w * 3..][..image.w * 3];
            across.iter().map(|parts| parts.iter().fold([0.0; 3], |sum, (p, much)| {
                let c = p.map_or(self.color, |p| std::array::from_fn(|i| row[p * 3 + i] as f32));
                std::array::from_fn(|i| sum[i] + c[i] * much)
            })).collect()
        };
        let mut pixels = Vec::with_capacity(w * h);
        // The last line is often a part of the next one too.
        let mut last: (Option<Option<usize>>, Vec<Dye>) = (None, Vec::new());
        for parts in &down {
            let mut sum = vec![[0.0; 3]; w];
            for (row, much) in parts {
                if last.0 != Some(*row) {
                    last = (Some(*row), line(*row));
                }
                for (s, c) in sum.iter_mut().zip(&last.1) {
                    *s = std::array::from_fn(|i| s[i] + c[i] * much);
                }
            }
            pixels.append(&mut sum);
        }
        View { w, h, pixels }
    }

    /// All of a screen, blurred. A blurred picture loses nothing by being small.
    pub fn soft(&self, w: i32, h: i32, blur: f32) -> Soft {
        let by = (blur / 4.0).clamp(1.0, 8.0);
        let m = blur * 3.0;
        let (sw, sh) = (((w as f32 + 2.0 * m) / by).ceil() as usize, ((h as f32 + 2.0 * m) / by).ceil() as usize);
        let from = self.view([-m, -m, sw as f32 * by, sh as f32 * by], sw, sh);
        let mut parts: [Vec<f32>; 3] = std::array::from_fn(|i| from.pixels.iter().map(|p| p[i]).collect());
        parts.iter_mut().for_each(|p| crate::ink::blur(p, sw, sh, blur / by));
        let pixels = (0..sw * sh)
            .map(|i| {
                let c = [parts[0][i], parts[1][i], parts[2][i]];
                // A little more color than there is.
                let gray = 0.072 * c[0] + 0.715 * c[1] + 0.213 * c[2];
                c.map(|v| ((gray + (v - gray) * 1.3).clamp(0.0, 255.0) * 256.0) as u16)
            })
            .collect();
        Soft { by, m, w: sw, h: sh, pixels }
    }
}

impl View {
    /// Between the pixels. The place is counted from the middle of the first.
    pub fn at(&self, x: f32, y: f32) -> Dye {
        let (x, y) = (x.clamp(0.0, self.w as f32 - 1.0), y.clamp(0.0, self.h as f32 - 1.0));
        let (ix, iy) = (x as usize, y as usize);
        let (jx, jy) = ((ix + 1).min(self.w - 1), (iy + 1).min(self.h - 1));
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let p = |x: usize, y: usize| &self.pixels[y * self.w + x];
        std::array::from_fn(|i| (p(ix, iy)[i] * (1.0 - fx) + p(jx, iy)[i] * fx) * (1.0 - fy) + (p(ix, jy)[i] * (1.0 - fx) + p(jx, jy)[i] * fx) * fy)
    }

    /// A little softer.
    pub fn blurred(&self, deviation: f32) -> View {
        let mut parts: [Vec<f32>; 3] = std::array::from_fn(|i| self.pixels.iter().map(|p| p[i]).collect());
        parts.iter_mut().for_each(|p| crate::ink::blur(p, self.w, self.h, deviation));
        View { w: self.w, h: self.h, pixels: (0..self.w * self.h).map(|i| [parts[0][i], parts[1][i], parts[2][i]]).collect() }
    }
}

/// The wallpaper of a screen, blurred and small.
pub struct Soft {
    by: f32,
    m: f32,
    w: usize,
    h: usize,
    pixels: Vec<[u16; 3]>,
}

impl Soft {
    /// At this pixel of the screen.
    pub fn at(&self, x: f32, y: f32) -> Dye {
        let x = ((x + self.m) / self.by - 0.5).clamp(0.0, self.w as f32 - 1.001);
        let y = ((y + self.m) / self.by - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let p = |x: usize, y: usize| &self.pixels[(y * self.w + x).min(self.pixels.len() - 1)];
        let (a, b, c, d) = (p(ix, iy), p(ix + 1, iy), p(ix, iy + 1), p(ix + 1, iy + 1));
        std::array::from_fn(|i| ((a[i] as f32 * (1.0 - fx) + b[i] as f32 * fx) * (1.0 - fy) + (c[i] as f32 * (1.0 - fx) + d[i] as f32 * fx) * fy) / 256.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stripes() -> Wall {
        // Dark above and light below, 4 by 4.
        let pixels = (0..16).flat_map(|i| [if i < 8 { 0u8 } else { 200 }; 3]).collect();
        Wall { image: Some(Image { w: 4, h: 4, pixels }), color: [9.0; 3], at: [0.0, 0.0, 400.0, 400.0], again: false }
    }

    #[test]
    fn a_piece_is_where_it_belongs() {
        let wall = stripes();
        let v = wall.view([0.0, 0.0, 400.0, 400.0], 4, 4);
        assert_eq!((v.pixels[0][0], v.pixels[15][0]), (0.0, 200.0));
        assert_eq!(wall.view([0.0, 0.0, 400.0, 400.0], 1, 1).pixels[0][0], 100.0);
        assert_eq!(wall.view([500.0, 0.0, 10.0, 10.0], 1, 1).pixels[0][0], 9.0);
        assert_eq!(v.at(0.0, 1.5)[0], 100.0);
        let soft = wall.soft(400, 400, 20.0);
        assert!(soft.at(200.0, 100.0)[0] < 5.0 && soft.at(200.0, 300.0)[0] > 195.0);
        assert!((soft.at(200.0, 200.0)[0] - 100.0).abs() < 8.0);
    }
}
