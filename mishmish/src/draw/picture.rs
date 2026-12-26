//! Drawing into a picture instead of the screen: for a settings page, and for
//! looking at it without starting it.
use super::gpu::Gpu;
use super::painter::{Doll, Painter};
use crate::body::chutes;
use crate::body::motion::{Chute, Sight};
use crate::body::moves::{self, Stance, BREATH};
use crate::body::pose::Pose;
use crate::body::wear::{aside, tall, thick};
use crate::clothes::ChuteKind;
use crate::look::{EarShape, Look};
use std::path::Path;
use windows::core::Result;
use windows::Win32::Foundation::E_OUTOFMEMORY;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, STREAM_SEEK_END, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows_numerics::Matrix3x2;

/// Blue, green, red and how solid, for each pixel, row by row.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

fn blank(painter: &Painter, width: u32, height: u32, options: D2D1_BITMAP_OPTIONS) -> Result<ID2D1Bitmap1> {
    let kind = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: options, ..Default::default() };
    unsafe { painter.dc.CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &kind) }
}

/// Something to draw on that nobody sees.
pub fn canvas(painter: &Painter, width: u32, height: u32) -> Result<ID2D1Bitmap1> {
    blank(painter, width, height, D2D1_BITMAP_OPTIONS_TARGET)
}

/// What `draw` draws, on nothing.
pub fn take(painter: &mut Painter, width: u32, height: u32, draw: impl FnOnce(&mut Painter) -> Result<()>) -> Result<Picture> {
    unsafe {
        let dc = painter.dc.clone();
        let target = canvas(painter, width, height)?;
        dc.SetTarget(&target);
        dc.BeginDraw();
        dc.Clear(None);
        let drawn = draw(painter);
        let ended = dc.EndDraw(None, None);
        dc.SetTarget(None);
        drawn?;
        ended?;
        let copy = blank(painter, width, height, D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)?;
        copy.CopyFromBitmap(None, &target, None)?;
        let map = copy.Map(D2D1_MAP_OPTIONS_READ)?;
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height as usize {
            pixels.extend_from_slice(std::slice::from_raw_parts(map.bits.add(y * map.pitch as usize), width as usize * 4));
        }
        copy.Unmap()?;
        Ok(Picture { width, height, pixels })
    }
}

/// Any that can draw.
fn painter() -> Result<Painter> {
    Painter::new(&Gpu::new(false).or_else(|_| Gpu::new(true))?)
}

/// `fine` pixels for a unit, and between its feet is that place.
fn view(fine: f32, x: f32, y: f32) -> Matrix3x2 {
    Matrix3x2 { M11: fine, M12: 0.0, M21: 0.0, M22: fine, M31: x, M32: y }
}

/// How much higher than its hair the ears go, in units.
fn ears(look: &Look) -> f32 {
    let high = match look.ears.shape {
        EarShape::Long => 40.0,
        EarShape::Pointed => 14.0,
        _ => 0.0,
    };
    high * (look.ears.size as f32 / 100.0).max(1.0)
}

/// How it looks when it stands there and looks at you, on nothing: for a page
/// where one chooses how it should be. As large as fits into the picture.
pub fn portrait(look: &Look, width: u32, height: u32) -> Result<Picture> {
    portraits(std::slice::from_ref(look), width, height).map(|mut all| all.remove(0))
}

/// The same for many of them at once, which is much faster than one by one.
pub fn portraits(looks: &[Look], width: u32, height: u32) -> Result<Vec<Picture>> {
    let mut painter = painter()?;
    looks
        .iter()
        .map(|look| {
            let (aside, up) = (aside(look), (112.0 + ears(look)).max(80.0 + tall(look)));
            let fine = (width as f32 / (aside * 2.0)).min(height as f32 / (up + 6.0)).max(0.05);
            let doll = Doll::new(look, fine);
            let view = view(fine, width as f32 / 2.0, height as f32 / 2.0 + (up - 6.0) / 2.0 * fine);
            take(&mut painter, width, height, |p| p.creature(&doll, &Pose::default(), &view))
        })
        .collect()
}

/// How it comes down from high up with what `look.clothes.chute` names, or with
/// its shorts if that is none: all of it, open, on nothing.
pub fn portrait_falling(look: &Look, width: u32, height: u32) -> Result<Picture> {
    portraits_falling(std::slice::from_ref(look), width, height).map(|mut all| all.remove(0))
}

/// The same for many of them at once.
pub fn portraits_falling(looks: &[Look], width: u32, height: u32) -> Result<Vec<Picture>> {
    let mut painter = painter()?;
    looks.iter().map(|look| {
        let kind = if look.clothes.chute.is_on() { look.clothes.chute.kind } else { ChuteKind::Shorts };
        // A moment at which its eyes are open.
        let (t, clock) = (2.35, 2.35);
        let swing = chutes::way(kind, clock).rest * 0.6;
        let mut pose = chutes::pose(kind, t, clock, swing);
        pose.lean += swing;
        pose.busy = 1.0;
        let sight = Sight { pose, chute: Some(Chute { kind, out: 1.0, held: 1.0, open: 1.0, down: None, failed: None, swing }), clock, ..Sight::default() };
        let draw = |p: &mut Painter, fine: f32, x: f32, y: f32| {
            let (doll, view) = (Doll::new(look, fine), view(fine, x, y));
            p.behind(&sight, look, &view).and_then(|_| p.creature(&doll, &sight.pose, &view)).and_then(|_| p.around(&sight, look, &view))
        };
        // Once small, to see how much room it takes.
        const SMALL: u32 = 400;
        let small = take(&mut painter, SMALL, SMALL, |p| draw(p, 1.0, 200.0, 280.0))?;
        let (mut low, mut high) = ((SMALL, SMALL), (0, 0));
        for (i, _) in small.pixels.chunks_exact(4).enumerate().filter(|(_, p)| p[3] > 0) {
            let (x, y) = (i as u32 % SMALL, i as u32 / SMALL);
            (low, high) = ((low.0.min(x), low.1.min(y)), (high.0.max(x + 1), high.1.max(y + 1)));
        }
        let (wide, tall) = ((high.0 - low.0) as f32 + 3.0, (high.1 - low.1) as f32 + 3.0);
        let fine = ((width as f32 - 4.0) / wide).min((height as f32 - 4.0) / tall).max(0.05);
        let middle = ((low.0 + high.0) as f32 / 2.0 - 200.0, (low.1 + high.1) as f32 / 2.0 - 280.0);
        take(&mut painter, width, height, |p| draw(p, fine, width as f32 / 2.0 - middle.0 * fine, height as f32 / 2.0 - middle.1 * fine))
    }).collect()
}

/// How it sleeps, for whoever shows its bed: one breath of it in `frames`
/// pictures of the same size, on nothing, that go around in `BREATH` seconds.
/// They are `high` pixels high and as wide as that takes. It lies on their
/// lower edge, on its back and with its head on the left.
pub fn asleep(look: &Look, high: u32, frames: u32) -> Result<Vec<Picture>> {
    let (high, frames) = (high.clamp(16, 2048), frames.clamp(1, 240));
    let mut painter = painter()?;
    let poses: Vec<Stance> = (0..frames).map(|n| moves::sleep(9.0, BREATH * n as f32 / frames as f32, 1.0, thick(look))).collect();
    let put = |p: &mut Painter, doll: &Doll, s: &Stance, fine: f32, x: f32, y: f32| p.creature(doll, &s.pose, &view(fine, x + s.aside * fine, y - s.lift * fine));
    // All of them on top of each other show how much room they take.
    let guess = high as f32 / 60.0;
    let (wide, doll) = ((300.0 * guess).ceil() as u32, Doll::new(look, guess));
    let middle = wide as f32 / 2.0;
    let all = take(&mut painter, wide, wide, |p| poses.iter().step_by(frames.div_ceil(6) as usize).try_for_each(|s| put(p, &doll, s, guess, middle, middle)))?;
    let solid = |x: u32, y: u32| all.pixels[((y * wide + x) * 4 + 3) as usize] > 6;
    let row = |y: &u32| (0..wide).any(|x| solid(x, *y));
    let column = |x: &u32| (0..wide).any(|y| solid(*x, y));
    let ends = |a: Option<u32>, b: Option<u32>| (a.unwrap_or(0) as f32, b.map_or(1, |b| b + 1) as f32);
    let (top, bottom) = ends((0..wide).find(row), (0..wide).rev().find(row));
    let (left, right) = ends((0..wide).find(column), (0..wide).rev().find(column));
    // From there to the size that was asked for, with a pixel to spare.
    let by = (high as f32 - 1.0) / (bottom - top).max(1.0);
    let (fine, width) = (guess * by, ((right - left) * by).ceil() as u32 + 2);
    let doll = Doll::new(look, fine);
    let (x, y) = ((middle - left) * by + 1.0, high as f32 - (bottom - middle) * by);
    poses.iter().map(|s| take(&mut painter, width, high, |p| put(p, &doll, s, fine, x, y))).collect()
}

impl Picture {
    pub fn save(&self, to: &Path) -> Result<()> {
        Ok(std::fs::write(to, self.png()?)?)
    }

    /// As a file, but in memory.
    pub fn png(&self) -> Result<Vec<u8>> {
        // Files keep colors that aren't darkened by what shines through.
        let mut plain = self.pixels.clone();
        for p in plain.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let stream = SHCreateMemStream(None).ok_or(windows::core::Error::from(E_OUTOFMEMORY))?;
            let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
            encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
            let mut frame = None;
            encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
            let frame = frame.unwrap();
            frame.Initialize(None)?;
            frame.SetSize(self.width, self.height)?;
            let mut format = GUID_WICPixelFormat32bppBGRA;
            frame.SetPixelFormat(&mut format)?;
            frame.WritePixels(self.height, self.width * 4, &plain)?;
            frame.Commit()?;
            encoder.Commit()?;
            let mut long = 0;
            stream.Seek(0, STREAM_SEEK_END, Some(&mut long))?;
            stream.Seek(0, STREAM_SEEK_SET, None)?;
            let mut file = vec![0u8; long as usize];
            stream.Read(file.as_mut_ptr().cast(), long as u32, None).ok()?;
            Ok(file)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::pose::{Arm, Foot};
    use crate::clothes::{wardrobe, Outfit};
    use crate::geom::v;

    /// The usual look with this on.
    fn wearing(clothes: &str) -> Look {
        crate::settings::read_over(&Look::default(), &format!(r#"{{ "clothes": {clothes} }}"#))
    }

    #[test]
    fn every_kind_is_seen_and_fits_into_the_picture() {
        let (w, h) = (130u32, 160u32);
        let mut looks = vec![("nothing".to_string(), Look::default())];
        for shelf in wardrobe().iter().filter(|s| s.key != "chute") {
            looks.extend(shelf.kinds.iter().map(|k| (format!("{} {}", shelf.key, k.key), wearing(&format!(r#"{{ "{}": {{ "kind": "{}" }} }}"#, shelf.key, k.key)))));
        }
        looks.extend(Outfit::ALL[1..].iter().map(|o| (format!("{o:?}"), Look { clothes: o.clothes(), ..Look::default() })));
        let all = portraits(&looks.iter().map(|l| l.1.clone()).collect::<Vec<_>>(), w, h).unwrap();
        let solid = |p: &Picture, x: u32, y: u32| p.pixels[((y * w + x) * 4 + 3) as usize];
        let cut: Vec<&str> = all.iter().zip(&looks).filter(|(p, _)| (0..w).any(|x| solid(p, x, 0).max(solid(p, x, h - 1)) > 0) || (0..h).any(|y| solid(p, 0, y).max(solid(p, w - 1, y)) > 0)).map(|(_, l)| l.0.as_str()).collect();
        assert!(cut.is_empty(), "cut off: {cut:?}");
        // Some of them are drawn smaller, for what is on them.
        let same: Vec<&str> = all.iter().zip(&looks).skip(1).filter(|(p, _)| p.pixels.iter().zip(&all[0].pixels).filter(|(a, b)| a.abs_diff(**b) > 24).count() < 60).map(|(_, l)| l.0.as_str()).collect();
        assert!(same.is_empty(), "nothing is seen of: {same:?}");
    }

    #[test]
    fn it_falls_with_each_of_them_in_a_picture_of_its_own() {
        let (w, h) = (120u32, 150u32);
        let kinds = <ChuteKind as crate::clothes::Kind>::ALL;
        let looks: Vec<Look> = kinds.iter().map(|k| { let mut l = Look::default(); l.clothes.chute = crate::clothes::Wear::of(*k); l }).collect();
        let all = portraits_falling(&looks, w, h).unwrap();
        let solid = |p: &Picture, x: u32, y: u32| p.pixels[((y * w + x) * 4 + 3) as usize];
        for (n, (p, kind)) in all.iter().zip(kinds).enumerate() {
            let edge = (0..w).map(|x| solid(p, x, 0).max(solid(p, x, h - 1))).chain((0..h).map(|y| solid(p, 0, y).max(solid(p, w - 1, y)))).max();
            assert!(edge < Some(24), "{kind:?} is cut off");
            for (q, other) in all[..n].iter().zip(kinds) {
                assert!(p.pixels.iter().zip(&q.pixels).filter(|(a, b)| a.abs_diff(**b) > 24).count() > 900, "{kind:?} looks like {other:?}");
            }
            // Both colors are seen.
            for colors in [("#20C040", ""), ("", "#20C040")] {
                let mut look = Look::default();
                look.clothes.chute = crate::clothes::Wear::in_colors(*kind, colors.0, colors.1);
                let dyed = portrait_falling(&look, w, h).unwrap();
                assert!(p.pixels.iter().zip(&dyed.pixels).filter(|(a, b)| a.abs_diff(**b) > 16).count() > 60, "{kind:?} in {colors:?}");
            }
        }
        assert!(portrait_falling(&Look::default(), w, h).unwrap().pixels == all[0].pixels, "the shorts, if none is chosen");
    }

    #[test]
    fn long_dirty_and_old_fur_is_seen_and_fits_into_the_picture() {
        use crate::look::Lived;
        let (w, h) = (150u32, 180u32);
        let lived = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 1.0, 1.0)];
        for length in [10, 50, 100] {
            let looks: Vec<Look> = lived.iter().map(|(hair, dirt, old)| { let mut l = Look { lived: Lived::of(*hair, *dirt, *old), ..Look::default() }; l.fur.length = length; l }).collect();
            let all = portraits(&looks, w, h).unwrap();
            let solid = |p: &Picture, x: u32, y: u32| p.pixels[((y * w + x) * 4 + 3) as usize];
            for (n, p) in all.iter().enumerate() {
                let edge = (0..w).map(|x| solid(p, x, 0).max(solid(p, x, h - 1))).chain((0..h).map(|y| solid(p, 0, y).max(solid(p, w - 1, y)))).max();
                assert_eq!(edge, Some(0), "{length}, {:?} is cut off", lived[n]);
                assert!(n == 0 || p.pixels.iter().zip(&all[0].pixels).filter(|(a, b)| a.abs_diff(**b) > 16).count() > 2000, "{length}, {:?}", lived[n]);
            }
            let many = |p: &Picture| p.pixels.iter().skip(3).step_by(4).filter(|a| **a > 128).count();
            assert!(many(&all[1]) > many(&all[0]) * 104 / 100, "{length}: longer fur takes more room");
        }
    }

    /// What a picture costs, in what it does most of the time.
    #[test]
    #[ignore]
    fn what_a_picture_costs() {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};
        let busy = || {
            let mut t = [FILETIME::default(); 4];
            let [a, b, k, u] = &mut t;
            unsafe { GetThreadTimes(GetCurrentThread(), a, b, k, u).unwrap() };
            [t[2], t[3]].map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7).iter().sum::<f64>()
        };
        let mut painter = painter().unwrap();
        let look = Look::default();
        let doll = Doll::new(&look, 1.4);
        let looks = |t: f32| { let mut p = moves::stand(t); p.head = crate::geom::v((t * 1.3).sin() * 0.4, (t * 0.9).sin() * 0.2); p };
        let ways: [(&str, &dyn Fn(f32) -> Pose); 5] = [("breathing", &moves::stand), ("looking around", &looks), ("walking", &|t| moves::walk(t * 60.0, 1.0, false)), ("sitting", &|t| moves::sit(t, true)), ("held", &|t| moves::held(t, 0.5))];
        let target = canvas(&painter, 420, 330).unwrap();
        println!("{} locks", doll.locks());
        for (name, pose) in ways {
            let dc = painter.dc.clone();
            unsafe { dc.SetTarget(&target) };
            let mut spent = [0.0; 3];
            let mut begun = (busy(), std::time::Instant::now());
            for n in 0..420 {
                if n == 20 {
                    (spent, begun) = ([0.0; 3], (busy(), std::time::Instant::now()));
                }
                let s = Sight { pose: pose(n as f32 / 60.0), above: Some(0.0), clock: n as f32 / 60.0, ..Sight::default() };
                let to = view(1.4, 210.0, 300.0);
                unsafe { dc.BeginDraw(); dc.Clear(None) };
                let at = std::time::Instant::now();
                painter.shadow(&s, &to).and_then(|_| painter.behind(&s, &look, &to)).unwrap();
                spent[0] += at.elapsed().as_secs_f64();
                let at = std::time::Instant::now();
                painter.creature(&doll, &s.pose, &to).unwrap();
                spent[1] += at.elapsed().as_secs_f64();
                let at = std::time::Instant::now();
                painter.around(&s, &look, &to).unwrap();
                unsafe { dc.EndDraw(None, None).unwrap() };
                spent[2] += at.elapsed().as_secs_f64();
            }
            println!("{name}: {:.2} ms of the thread, {:.2} ms in all: behind {:.2}, creature {:.2}, end {:.2}", (busy() - begun.0) * 2.5, begun.1.elapsed().as_secs_f64() * 2.5, spent[0] * 2.5, spent[1] * 2.5, spent[2] * 2.5);
        }
        unsafe { painter.dc.SetTarget(None) };
    }

    fn alone(painter: &mut Painter, doll: &Doll, pose: &Pose, to: &Matrix3x2) {
        take(painter, 300, 300, |p| p.creature(doll, pose, to)).unwrap();
    }

    /// Locks that were combed for the picture before are as good as new ones.
    #[test]
    fn what_was_combed_before_looks_the_same_and_is_combed_seldom() {
        let look = Look::default();
        let fine = 1.4;
        let doll = Doll::new(&look, fine);
        let (mut one, to) = (painter().unwrap(), view(fine, 150.0, 260.0));
        let parts = { alone(&mut one, &doll, &moves::stand(0.0), &to); one.combings };
        assert!(parts > 5);
        // Two breaths, 60 pictures a second.
        for n in 1..=240 {
            alone(&mut one, &doll, &moves::stand(n as f32 / 60.0), &to);
        }
        assert!(one.combings < parts * 241 / 3, "{} of {}", one.combings, parts * 241);
        // A picture again is no work at all.
        let was = one.combings;
        alone(&mut one, &doll, &moves::stand(4.0), &to);
        assert_eq!(one.combings, was);
        let mut most = (0u8, 0.0f64);
        for n in 0..24 {
            let pose = if n < 12 { moves::stand(4.0 + n as f32 / 60.0) } else { moves::walk(n as f32 * 0.4, 1.0, false) };
            let mut fresh = painter().unwrap();
            let [a, b] = [&mut one, &mut fresh].map(|p| take(p, 300, 300, |p| p.creature(&doll, &pose, &to)).unwrap());
            let off = || a.pixels.iter().zip(&b.pixels).map(|(a, b)| a.abs_diff(*b));
            most = (most.0.max(off().max().unwrap()), most.1.max(off().map(|d| d as f64).sum::<f64>() / a.pixels.len() as f64));
        }
        println!("off by {} at most, {:.3} on average", most.0, most.1);
        assert!(most.1 < 0.25, "{most:?}");
        // Another look is combed at once.
        let was = one.combings;
        alone(&mut one, &Doll::new(&look, fine), &moves::stand(4.0), &to);
        assert_eq!(one.combings, was + parts);
    }

    /// Long caps from all sides, and one after the other as on the screen: for
    /// the eye, and to compare with another version.
    #[test]
    #[ignore]
    fn its_long_caps() {
        let mut painter = painter().unwrap();
        for (name, clothes) in [("nightcap", r#"{"hat":{"kind":"nightcap"},"shirt":{"kind":"pajama"},"trousers":{"kind":"pajama"},"shoes":{"kind":"bunny"},"hand":{"kind":"teddy"}}"#), ("santa", r#"{"hat":{"kind":"santa"},"shirt":{"kind":"pajama"}}"#)] {
            let look = wearing(clothes);
            let doll = Doll::new(&look, 1.8);
            for (way, pose) in [("turns", (&|i: usize| { let mut p = moves::stand(0.4); p.turn = i as f32 * 0.52; p.head = crate::geom::v((i as f32 * 1.7).sin() * 0.5, (i as f32).cos() * 0.3); p }) as &dyn Fn(usize) -> Pose), ("walks", &|i| moves::walk(i as f32 * 1.9, 1.0, false)), ("breathes", &|i| moves::stand(i as f32 / 12.0))] {
                let picture = take(&mut painter, 1560, 660, |p| (0..12).try_for_each(|i| p.creature(&doll, &pose(i), &view(1.8, 130.0 + (i % 6) as f32 * 260.0, 310.0 + (i / 6) as f32 * 325.0)))).unwrap();
                if let Some(to) = std::env::var_os("MM_OUT") {
                    picture.save(&Path::new(&to).join(format!("{name}_{way}.png"))).unwrap();
                }
            }
        }
    }

    /// Its years on one sheet, for the eye.
    #[test]
    #[ignore]
    fn its_years() {
        use crate::look::Lived;
        let (w, h) = (300u32, 360u32);
        let looks: Vec<Look> = [0.0, 0.25, 0.5, 0.75, 1.0].map(|old| Look { lived: Lived::of(0.0, 0.0, old), ..Look::default() }).to_vec();
        let all = portraits(&looks, w, h).unwrap();
        let mut sheet = Picture { width: w * 5, height: h, pixels: vec![0; (w * 5 * h * 4) as usize] };
        for (n, one) in all.iter().enumerate() {
            for row in 0..h {
                let (from, at) = ((row * w * 4) as usize, ((row * w * 5 + n as u32 * w) * 4) as usize);
                sheet.pixels[at..at + w as usize * 4].copy_from_slice(&one.pixels[from..from + w as usize * 4]);
            }
        }
        sheet.save(std::path::Path::new(&format!("{}/years.png", std::env::var("MM_OUT").unwrap()))).unwrap();
    }

    /// How it walks when young, and very old with its cane, for the eye.
    #[test]
    #[ignore]
    fn its_old_walk() {
        use crate::body::{habits, moves};
        use crate::look::Lived;
        let (w, h) = (210u32, 230u32);
        let mut painter = painter().unwrap();
        let mut sheet = Picture { width: w * 6, height: h * 2, pixels: vec![0; (w * 6 * h * 2 * 4) as usize] };
        for (line, old) in [0.0f32, 1.0].into_iter().enumerate() {
            let look = Look { lived: Lived::of(0.0, 0.0, old), ..Look::default() };
            let doll = Doll::new(&look, 1.4);
            for n in 0..6usize {
                let pose = habits::stoop(moves::walk_aged(n as f32 * 27.0 * (1.0 - 0.48 * old) / 6.0, 1.0, false, old), old);
                let mut pose = pose;
                if old > 0.7 {
                    pose.arms[1] = crate::body::pose::Arm { up: 0.30, forward: pose.arms[1].forward * 0.4 + 0.30, bend: 0.10, more: 0.0 };
                }
                let s = Sight { pose, above: Some(0.0), cane: if old > 0.7 { 1.0 } else { 0.0 }, ..Sight::default() };
                let to = view(1.4, w as f32 / 2.0, h as f32 - 16.0);
                let one = take(&mut painter, w, h, |p| p.shadow(&s, &to).and_then(|_| p.behind(&s, &look, &to)).and_then(|_| p.creature(&doll, &s.pose, &to)).and_then(|_| p.around(&s, &look, &to))).unwrap();
                for row in 0..h {
                    let (from, at) = ((row * w * 4) as usize, (((line as u32 * h + row) * w * 6 + n as u32 * w) * 4) as usize);
                    sheet.pixels[at..at + w as usize * 4].copy_from_slice(&one.pixels[from..from + w as usize * 4]);
                }
            }
        }
        sheet.save(std::path::Path::new(&format!("{}/walk.png", std::env::var("MM_OUT").unwrap()))).unwrap();
    }

    /// Everything of its fur and its habits on one sheet, for the eye.
    #[test]
    fn its_habits_can_be_drawn() {
        use crate::body::habits;
        use crate::look::Lived;
        use crate::wish::Show;
        let (w, h, across) = (320u32, 236u32, 8u32);
        let mut painter = painter().unwrap();
        let shows = [Show::Trim, Show::Blow, Show::Groom, Show::Dust, Show::Peekaboo, Show::Drum, Show::Butterfly, Show::Bubbles, Show::Juggle, Show::Ache, Show::Snow, Show::Shiver, Show::Fire];
        let mut all: Vec<Picture> = Vec::new();
        let mut put = |lived: Lived, s: &Sight, painter: &mut Painter| {
            let look = Look { lived, ..Look::default() };
            let doll = Doll::new(&look, 1.4);
            let to = view(1.4, w as f32 / 2.0, h as f32 - 16.0);
            let one = take(painter, w, h, |p| p.shadow(s, &to).and_then(|_| p.behind(s, &look, &to)).and_then(|_| p.creature(&doll, &s.pose, &to)).and_then(|_| p.around(s, &look, &to)).and_then(|_| p.over(&doll, s, &to))).unwrap();
            assert!(one.pixels.iter().skip(3).step_by(4).filter(|a| **a > 0).count() > 3000);
            all.push(one);
        };
        for (hair, dirt, old) in [(0.0, 0.0, 0.0), (0.5, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 0.5, 0.0), (0.0, 1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 1.0)] {
            let pose = habits::stoop(moves::stand(0.0), old);
            put(Lived::of(hair, dirt, old), &Sight { pose, above: Some(0.0), cane: old, ..Sight::default() }, &mut painter);
        }
        for show in shows {
            let long = habits::long(show);
            let times = match show {
                Show::Snow => 24,
                Show::Trim | Show::Fire => 16,
                _ => 8,
            };
            for n in 0..times {
                let t = long * (n as f32 + 0.5) / times as f32;
                let stance = moves::show(show, t);
                let hair = if show == Show::Trim { 1.0 - habits::shorn(t) } else if show == Show::Blow { 1.0 } else { 0.0 };
                let lived = Lived::of(hair, if show == Show::Dust { 0.8 } else { 0.0 }, if show == Show::Ache { 1.0 } else { 0.0 });
                put(lived, &Sight { pose: stance.pose, above: Some(0.0), show: Some((show, t)), clock: t, ..Sight::default() }, &mut painter);
            }
        }
        for n in 0..8 {
            let t = habits::SKID * (n as f32 + 0.5) / 8.0;
            put(Lived::default(), &Sight { pose: habits::skid(moves::climb(20.0, 1.0), t), ..Sight::default() }, &mut painter);
        }
        if let Ok(to) = std::env::var("MM_OUT") {
            let rows = all.len() as u32 / across;
            let mut sheet = Picture { width: w * across, height: h * rows, pixels: vec![0; (w * across * h * rows * 4) as usize] };
            for (n, one) in all.iter().enumerate() {
                let (x, y) = (n as u32 % across * w, n as u32 / across * h);
                for row in 0..h {
                    let from = (row * w * 4) as usize;
                    let at = (((y + row) * w * across + x) * 4) as usize;
                    sheet.pixels[at..at + w as usize * 4].copy_from_slice(&one.pixels[from..from + w as usize * 4]);
                }
            }
            sheet.save(std::path::Path::new(&format!("{to}/habits.png"))).unwrap();
        }
    }

    /// How it writes, shows and pins its sheet, for the eye.
    #[test]
    fn its_note_can_be_drawn() {
        note_drawn(0, "note");
        note_drawn(crate::sayings::tell("اشرب الدواء بعد الأكل 💊").unwrap(), "told");
    }

    fn note_drawn(saying: u16, name: &str) {
        use crate::body::note;
        use crate::wish::Show;
        let (w, h, across) = (400u32, 380u32, 6u32);
        let mut painter = painter().unwrap();
        let look = Look::default();
        let doll = Doll::new(&look, 1.8);
        let to = view(1.8, w as f32 / 2.0, h as f32 - 60.0);
        let times = [0.3, 0.6, 1.4, 2.6, 4.0, 5.9, 6.5, 6.9, 7.6, 8.6, 9.9, 10.5, 10.8, 11.1, 11.32, 11.45, 11.8, 12.1, 12.3, 12.6, 12.9, 13.1, 13.3, 13.45];
        let mut sheet = Picture { width: w * across, height: h * (times.len() as u32).div_ceil(across), pixels: vec![255; (w * across * h * (times.len() as u32).div_ceil(across) * 4) as usize] };
        for (n, t) in times.into_iter().map(|t| note::when(saying, t)).enumerate() {
            let s = Sight { pose: note::pose(saying, note::at(saying, t)).pose, above: Some(0.0), show: Some((Show::Note(saying), t)), clock: t, ..Sight::default() };
            let one = take(&mut painter, w, h, |p| p.shadow(&s, &to).and_then(|_| p.behind(&s, &look, &to)).and_then(|_| p.creature(&doll, &s.pose, &to)).and_then(|_| p.around(&s, &look, &to)).and_then(|_| p.over(&doll, &s, &to))).unwrap();
            // The sheet is yellow, and there from soon after it began.
            assert!(one.pixels.chunks(4).filter(|p| p[2] > 235 && p[1] > 190 && p[0] < 150).count() > if t > 0.5 { 1200 } else { 0 }, "{t}");
            let (x, y) = (n as u32 % across * w, n as u32 / across * h);
            for i in 0..(w * h) as usize {
                let (from, at) = (i * 4, (((y + i as u32 / w) * w * across + x + i as u32 % w) * 4) as usize);
                let a = one.pixels[from + 3] as u32;
                for c in 0..3 {
                    sheet.pixels[at + c] = (one.pixels[from + c] as u32 + 200 * (255 - a) / 255).min(255) as u8;
                }
            }
        }
        if let Ok(to) = std::env::var("MM_OUT") {
            sheet.save(std::path::Path::new(&format!("{to}/{name}.png"))).unwrap();
        }
    }

    #[test]
    fn every_kind_can_be_drawn_in_every_pose() {
        let mut painter = painter().unwrap();
        let base = Pose::default();
        let up = Arm { up: 1.9, bend: 0.5, ..Arm::default() };
        let mut poses: Vec<Pose> = [0.0f32, 0.8, 1.57, 2.4, 3.14, -0.8, -1.57, -2.4].iter().map(|turn| Pose { turn: *turn, ..base }).collect();
        poses.extend([
            Pose { up: -8.0, feet: [Foot { forward: 14.0, up: 0.0, sole: 1.0 }; 2], ..base },
            Pose { arms: [up; 2], head: v(0.6, -0.35), tilt: 0.3, ..base },
            Pose { turn: 1.2, head: v(-0.5, 0.35), feet: [Foot { forward: -8.0, up: 3.0, sole: 0.3 }, Foot { forward: 8.0, up: 0.0, sole: 0.0 }], ..base },
            moves::sleep(9.0, 0.4, 1.0, 4.0).pose,
            moves::sleep(30.0, 1.4, -1.0, 4.0).pose,
        ]);
        for shelf in wardrobe().iter().filter(|s| s.key != "chute") {
            for kind in &shelf.kinds {
                let doll = Doll::new(&wearing(&format!(r#"{{ "{}": {{ "kind": "{}" }} }}"#, shelf.key, kind.key)), 0.7);
                let drawn = take(&mut painter, 140, 140, |p| poses.iter().try_for_each(|pose| p.creature(&doll, pose, &view(0.7, 70.0, 110.0))));
                assert!(drawn.is_ok(), "{} {}", shelf.key, kind.key);
            }
        }
    }

    #[test]
    fn a_portrait_is_a_picture_with_it_in_the_middle_and_nothing_around() {
        let (w, h) = (160u32, 200u32);
        let one = portrait(&Look::default(), w, h).unwrap();
        let solid = |x: u32, y: u32| one.pixels[((y * w + x) * 4 + 3) as usize];
        assert_eq!((one.width, one.height, one.pixels.len()), (w, h, (w * h * 4) as usize));
        assert!(solid(w / 2, h / 2) == 255 && solid(1, 1) == 0 && solid(w - 2, h - 2) == 0);
        let edge = (0..w).map(|x| solid(x, 0).max(solid(x, h - 1))).chain((0..h).map(|y| solid(0, y).max(solid(w - 1, y)))).max();
        assert_eq!(edge, Some(0), "all of it is in the picture");
        assert_eq!(one.png().unwrap()[..8], [0x89, b'P', b'N', b'G', 13, 10, 26, 10]);
        let two = portraits(&[Look::default(), Look { clothes: crate::clothes::Outfit::Party.clothes(), ..Look::default() }], w, h).unwrap();
        assert!(two[0].pixels == one.pixels && two[1].pixels != one.pixels);
    }

    #[test]
    fn in_its_bed_it_lies_on_its_back_and_one_breath_goes_around() {
        for look in [Look::default(), Look { clothes: crate::clothes::Outfit::Winter.clothes(), ..Look::default() }] {
            let all = asleep(&look, 66, 16).unwrap();
            let (w, h) = (all[0].width, 66);
            assert!(all.len() == 16 && all.iter().all(|p| (p.width, p.height, p.pixels.len()) == (w, h, (w * h * 4) as usize)));
            assert!((90..=140).contains(&w), "{w} wide");
            let solid = |p: &Picture, x: u32, y: u32| p.pixels[((y * w + x) * 4 + 3) as usize];
            for p in &all {
                let edge = (0..h).map(|y| solid(p, 0, y).max(solid(p, w - 1, y))).max();
                assert!(edge < Some(40), "nothing is cut off");
                assert!((0..w).any(|x| solid(p, x, h - 3) > 200), "it lies on the lower edge");
            }
            // The next one is always a little different, and the last leads to the first.
            let off = |a: &Picture, b: &Picture| a.pixels.iter().zip(&b.pixels).map(|(a, b)| a.abs_diff(*b) as f32).sum::<f32>() / a.pixels.len() as f32;
            let steps: Vec<f32> = (0..16).map(|n| off(&all[n], &all[(n + 1) % 16])).collect();
            let most = steps.iter().copied().fold(0.0, f32::max);
            assert!(most < off(&all[4], &all[12]) && most > 0.0, "{steps:?}");
        }
    }
}
