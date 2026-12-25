//! Pixels that Direct2D draws and a window shows with their alpha. It draws
//! without the graphics card: what stands on the screen for minutes needs no
//! more than its own few pixels in memory.
use crate::process::wide;
use std::cell::OnceCell;
use std::sync::Once;
use windows::core::{Interface, Result};
use windows::Win32::Foundation::RECT as Area;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::HDC as Dc;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

thread_local! {
    static FACTORY: Option<ID2D1Factory1> = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }.ok();
}

pub struct Plate {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    /// Every pixel, row by row.
    bits: *mut [u8; 4],
    pub width: i32,
    pub height: i32,
    /// Made the first time Direct2D draws on it, with the same as a device
    /// context: a plate that is only filled pixel by pixel, as Notchi's shape
    /// in each step of its growing, needs none.
    target: OnceCell<(ID2D1DCRenderTarget, ID2D1DeviceContext)>,
}

fn target() -> Option<(ID2D1DCRenderTarget, ID2D1DeviceContext)> {
    let kind = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        dpiX: 96.0,
        dpiY: 96.0,
        ..Default::default()
    };
    let target = FACTORY.with(|f| unsafe { f.as_ref()?.CreateDCRenderTarget(&kind).ok() })?;
    let d = target.cast().ok()?;
    Some((target, d))
}

impl Plate {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width.max(1), biHeight: -height.max(1), biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            Some(Self { dc, bitmap, old, bits: bits.cast(), width: width.max(1), height: height.max(1), target: OnceCell::new() })
        }
    }

    /// Draws all of it anew.
    pub fn draw(&self, draw: impl FnOnce(&ID2D1DeviceContext) -> Result<()>) -> Result<()> {
        if self.target.get().is_none() {
            let made = target().ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
            let _ = self.target.set(made);
        }
        let (target, d) = self.target.get().unwrap();
        unsafe {
            target.BindDC(Dc(self.dc), &Area { left: 0, top: 0, right: self.width, bottom: self.height })?;
            d.BeginDraw();
            d.Clear(None);
            let drawn = draw(d);
            d.EndDraw(None, None)?;
            drawn
        }
    }

    pub fn pixels(&mut self) -> &mut [[u8; 4]] {
        // Nothing else draws on them meanwhile: this is the only one who can.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize)
        }
    }

    /// Each pixel of this part gets what the function says of its middle.
    pub fn fill(&mut self, part: RECT, color: impl Fn(f32, f32) -> [f32; 4]) {
        let wide = self.width;
        let all = self.pixels();
        for y in part.top..part.bottom {
            for x in part.left..part.right {
                all[(y * wide + x) as usize] = color(x as f32 + 0.5, y as f32 + 0.5).map(|v| (v + 0.5) as u8);
            }
        }
    }

    /// The same over what is there, for a part that may reach out of it.
    pub fn lay(&mut self, [l, t, r, b]: [f32; 4], color: impl Fn(f32, f32) -> [f32; 4]) {
        let (wide, tall) = (self.width, self.height);
        let all = self.pixels();
        for y in (t as i32).max(0)..(b.ceil() as i32).min(tall) {
            for x in (l as i32).max(0)..(r.ceil() as i32).min(wide) {
                let new = color(x as f32 + 0.5, y as f32 + 0.5);
                let old = &mut all[(y * wide + x) as usize];
                let rest = 1.0 - new[3] / 255.0;
                *old = std::array::from_fn(|i| (new[i] + old[i] as f32 * rest + 0.5) as u8);
            }
        }
    }

    /// Something as large as all of it over what is there; whole pixels.
    pub fn over(&mut self, color: impl Fn(i32, i32) -> [f32; 4]) {
        let wide = self.width;
        for (i, old) in self.pixels().iter_mut().enumerate() {
            let new = color(i as i32 % wide, i as i32 / wide);
            if new[3] > 0.0 {
                let rest = 1.0 - new[3] / 255.0;
                *old = std::array::from_fn(|i| (new[i] + old[i] as f32 * rest + 0.5) as u8);
            }
        }
    }

    /// As `show`, when only this part of it is new.
    pub fn show_part(&self, window: HWND, (x, y): (i32, i32), part: &RECT) {
        let (to, from, size) = (POINT { x, y }, POINT { x: 0, y: 0 }, SIZE { cx: self.width, cy: self.height });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let all = UPDATELAYEREDWINDOWINFO { cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32, hdcDst: std::ptr::null_mut(), pptDst: &to, psize: &size, hdcSrc: self.dc, pptSrc: &from, crKey: 0, pblend: &blend, dwFlags: ULW_ALPHA, prcDirty: part };
        unsafe { UpdateLayeredWindowIndirect(window, &all) };
    }

    /// Blue, green, red and alpha of every pixel.
    #[cfg(test)]
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = vec![0u8; (self.width * self.height * 4) as usize];
        unsafe { GetBitmapBits(self.bitmap, out.len() as i32, out.as_mut_ptr().cast()) };
        out
    }

    /// `alpha` from 0 to 1, over all of it.
    pub fn show(&self, window: HWND, (x, y): (i32, i32), alpha: f32) {
        let (to, from, size) = (POINT { x, y }, POINT { x: 0, y: 0 }, SIZE { cx: self.width, cy: self.height });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(window, std::ptr::null_mut(), &to, &size, self.dc, &from, 0, &blend, ULW_ALPHA) };
    }
}

impl Drop for Plate {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// `#RRGGBB` as a number, and how solid.
pub fn tint(rgb: u32, alpha: f32) -> D2D1_COLOR_F {
    let part = |shift: u32| (rgb >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: alpha }
}

/// A window to look at, over all others: the mouse goes through it.
pub fn film() -> HWND {
    clear(0)
}

/// The same for what the graphics card draws: it has no pixels of its own.
pub fn sheer() -> HWND {
    let window = clear(WS_EX_NOREDIRECTIONBITMAP);
    unsafe { SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA) };
    window
}

fn clear(more: u32) -> HWND {
    static CLASS: Once = Once::new();
    let class = wide("FlixDeskFilm");
    unsafe {
        let own = GetModuleHandleW(std::ptr::null());
        CLASS.call_once(|| {
            let mut c: WNDCLASSW = std::mem::zeroed();
            (c.lpszClassName, c.hInstance) = (class.as_ptr(), own);
            c.lpfnWndProc = Some(DefWindowProcW);
            RegisterClassW(&c);
        });
        CreateWindowExW(more | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, class.as_ptr(), wide("Flix Desk").as_ptr(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), own, std::ptr::null())
    }
}
