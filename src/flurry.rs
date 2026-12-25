//! Many small flakes, drawn by the graphics card. A plate has to be copied to
//! the screen by the processor, and for flakes all over it that is most of the
//! screen, for every picture. Here only their places go to the card.
use crate::plate::{sheer, Plate};
use mishmish::draw::gpu::Gpu;
use std::f32::consts::PI;
use windows::core::{Interface, Result};
use windows::Win32::Foundation::{HWND as Handle, POINT as Point, RECT as Area};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice2, IDCompositionDesktopDevice, IDCompositionSurface, IDCompositionTarget, IDCompositionVisual2};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM};
use windows_numerics::Matrix3x2;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// One of them: its middle, how large it is, how it is turned and how much of
/// it is there.
#[derive(Clone, Copy)]
pub struct Dot {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub turn: f32,
    pub much: f32,
}

/// Each size is painted as large as it is seen: made much smaller, a large one
/// would lose its edge.
const SIZES: [f32; 8] = [0.7, 1.0, 1.4, 1.9, 2.6, 3.5, 4.7, 6.0];
const TURNS: usize = 8;
const CELL: i32 = 20;

/// What it needs of the card.
struct Brush {
    gpu: Gpu,
    dots: ID2D1Bitmap1,
    batch: ID2D1SpriteBatch,
}

impl Brush {
    fn new() -> Result<Brush> {
        let gpu = Gpu::new(false)?;
        let mut all = Plate::new(CELL * SIZES.len() as i32, CELL * TURNS as i32).ok_or_else(windows::core::Error::empty)?;
        let clip = RECT { left: 0, top: 0, right: all.width, bottom: all.height };
        for (i, r) in SIZES.iter().enumerate() {
            for n in 0..TURNS {
                let at = ((i as f32 + 0.5) * CELL as f32, (n as f32 + 0.5) * CELL as f32);
                crate::snow::draw_speck(&mut all, &clip, at, *r, n as f32 * PI / TURNS as f32, 1.0);
            }
        }
        unsafe {
            let dc: ID2D1DeviceContext3 = gpu.device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let kind = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
            let size = D2D_SIZE_U { width: all.width as u32, height: all.height as u32 };
            let wide = size.width * 4;
            let dots = dc.CreateBitmap(size, Some(all.pixels().as_ptr().cast()), wide, &kind)?;
            Ok(Brush { dots, batch: dc.CreateSpriteBatch()?, gpu })
        }
    }

    /// Clears that part and draws all of them there, `by` further.
    fn paint(&self, dc: &ID2D1DeviceContext3, part: D2D_RECT_F, by: (f32, f32), dots: &[Dot]) -> Result<()> {
        let (mut to, mut from, mut colors) = (Vec::with_capacity(dots.len()), Vec::with_capacity(dots.len()), Vec::with_capacity(dots.len()));
        for d in dots {
            let i = SIZES.iter().position(|s| d.r < s * 1.18).unwrap_or(SIZES.len() - 1);
            let n = (d.turn.rem_euclid(PI) / PI * TURNS as f32).round() as usize % TURNS;
            let half = CELL as f32 / 2.0 * d.r / SIZES[i];
            let (x, y) = (d.x + by.0, d.y + by.1);
            to.push(D2D_RECT_F { left: x - half, top: y - half, right: x + half, bottom: y + half });
            let (left, top) = (i as u32 * CELL as u32, n as u32 * CELL as u32);
            from.push(D2D_RECT_U { left, top, right: left + CELL as u32, bottom: top + CELL as u32 });
            colors.push(D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: d.much.clamp(0.0, 1.0) });
        }
        unsafe {
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::identity());
            // As sprites are drawn, and only then.
            dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            dc.PushAxisAlignedClip(&part, D2D1_ANTIALIAS_MODE_ALIASED);
            dc.Clear(None);
            self.batch.Clear();
            if !dots.is_empty() {
                self.batch.AddSprites(dots.len() as u32, to.as_ptr(), Some(from.as_ptr()), Some(colors.as_ptr()), None, size_of::<D2D_RECT_F>() as u32, size_of::<D2D_RECT_U>() as u32, size_of::<D2D1_COLOR_F>() as u32, 0)?;
                dc.DrawSpriteBatch(&self.batch, 0, dots.len() as u32, &self.dots, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_SPRITE_OPTIONS_CLAMP_TO_SOURCE_RECTANGLE);
            }
            dc.PopAxisAlignedClip();
        }
        Ok(())
    }
}

/// A window as large as a screen, with nothing in it but flakes.
pub struct Flurry {
    pub window: HWND,
    brush: Brush,
    device: IDCompositionDesktopDevice,
    surface: IDCompositionSurface,
    size: (i32, i32),
    /// Where the last ones are.
    drawn: Option<RECT>,
    _visual: IDCompositionVisual2,
    _target: IDCompositionTarget,
}

impl Flurry {
    pub fn new(on: RECT) -> Result<Flurry> {
        let brush = Brush::new()?;
        let size = (on.right - on.left, on.bottom - on.top);
        let window = sheer();
        let made = (|| unsafe {
            let device: IDCompositionDesktopDevice = DCompositionCreateDevice2(&brush.gpu.device)?;
            let target = device.CreateTargetForHwnd(Handle(window), true)?;
            let visual = device.CreateVisual()?;
            let surface = device.CreateSurface(size.0 as u32, size.1 as u32, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
            visual.SetContent(&surface)?;
            target.SetRoot(&visual)?;
            Ok((device, target, visual, surface))
        })();
        let (device, target, visual, surface) = match made {
            Ok(all) => all,
            Err(e) => {
                unsafe { DestroyWindow(window) };
                return Err(e);
            }
        };
        let mut new = Flurry { window, brush, device, surface, size, drawn: Some(RECT { left: 0, top: 0, right: size.0, bottom: size.1 }), _visual: visual, _target: target };
        // Nothing is in it before it is seen.
        new.draw(&[])?;
        unsafe { SetWindowPos(window, HWND_TOPMOST, on.left, on.top, size.0, size.1, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
        Ok(new)
    }

    /// These, and none of those before. From the corner of the screen.
    pub fn draw(&mut self, dots: &[Dot]) -> Result<()> {
        let now = dots.iter().map(|d| { let r = d.r * 1.4 + 3.0; [d.x - r, d.y - r, d.x + r, d.y + r] }).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        let now = now.map(|[l, t, r, b]| RECT { left: (l as i32).max(0), top: (t as i32).max(0), right: (r.ceil() as i32).min(self.size.0), bottom: (b.ceil() as i32).min(self.size.1) }).filter(|r| r.right > r.left && r.bottom > r.top);
        let part = match (self.drawn, now) {
            (Some(a), Some(b)) => RECT { left: a.left.min(b.left), top: a.top.min(b.top), right: a.right.max(b.right), bottom: a.bottom.max(b.bottom) },
            (a, b) => match a.or(b) {
                Some(one) => one,
                None => return Ok(()),
            },
        };
        unsafe {
            let mut corner = Point::default();
            let dc: ID2D1DeviceContext = self.surface.BeginDraw(Some(&Area { left: part.left, top: part.top, right: part.right, bottom: part.bottom }), &mut corner)?;
            let (x, y) = (corner.x as f32, corner.y as f32);
            let area = D2D_RECT_F { left: x, top: y, right: x + (part.right - part.left) as f32, bottom: y + (part.bottom - part.top) as f32 };
            let painted = dc.cast().and_then(|dc| self.brush.paint(&dc, area, (x - part.left as f32, y - part.top as f32), dots));
            self.surface.EndDraw()?;
            painted?;
            self.device.Commit()?;
        }
        self.drawn = now;
        Ok(())
    }
}

impl Drop for Flurry {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.window) };
    }
}

/// The pixels of such a picture, as the card makes them.
#[cfg(test)]
pub fn pixels(wide: u32, tall: u32, dots: &[Dot]) -> Result<Vec<u8>> {
    let brush = Brush::new()?;
    unsafe {
        let dc: ID2D1DeviceContext3 = brush.gpu.device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let kind = |options| D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: options, ..Default::default() };
        let size = D2D_SIZE_U { width: wide, height: tall };
        let to = dc.CreateBitmap(size, None, 0, &kind(D2D1_BITMAP_OPTIONS_TARGET))?;
        let read = dc.CreateBitmap(size, None, 0, &kind(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW))?;
        dc.SetTarget(&to);
        dc.BeginDraw();
        brush.paint(&dc, D2D_RECT_F { left: 0.0, top: 0.0, right: wide as f32, bottom: tall as f32 }, (0.0, 0.0), dots)?;
        dc.EndDraw(None, None)?;
        read.CopyFromBitmap(None, &to, None)?;
        let all = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let out = (0..tall).flat_map(|y| std::slice::from_raw_parts(all.bits.add((y * all.pitch) as usize), wide as usize * 4).to_vec()).collect();
        read.Unmap()?;
        Ok(out)
    }
}
