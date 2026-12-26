//! A small window that shows one picture, with whatever shines through that,
//! and what is under it: which screen, and how large things are there.
use crate::geom::{v, V2};
use crate::world::{rect, Rect};
use windows::core::{Error, Result, PCWSTR};
use windows::Win32::Foundation::{COLORREF, E_FAIL, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Procedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub struct Film {
    pub window: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    bits: *mut u8,
    size: (i32, i32),
}

impl Film {
    /// Nobody sees it yet. Without `keys` it never takes the keyboard.
    pub fn new(name: PCWSTR, told: Procedure, keys: bool, corner: V2, (wide, high): (u32, u32)) -> Result<Film> {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let here = GetModuleHandleW(None)?.into();
            // From the second time on it is there already, and that is fine.
            RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(told), hInstance: here, lpszClassName: name, ..Default::default() });
            let size = (wide as i32, high as i32);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size.0, biHeight: -size.1, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let before = SelectObject(dc, bitmap.into());
            let quiet = if keys { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE };
            let window = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | quiet, name, PCWSTR::null(), WS_POPUP, corner.x as i32, corner.y as i32, size.0, size.1, None, None, Some(here), None);
            // From here on all of it is cleaned up, whatever happens.
            let film = Film { window: *window.as_ref().unwrap_or(&HWND::default()), dc, bitmap, before, bits: bits.cast(), size };
            window?;
            if bits.is_null() {
                return Err(Error::from(E_FAIL));
            }
            Ok(film)
        }
    }

    /// Blue, green, red and how solid, row by row from the top.
    pub fn pixels(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.size.0 * self.size.1 * 4) as usize) }
    }

    pub fn show(&self, corner: V2, alpha: f32) -> Result<()> {
        let at = POINT { x: corner.x.round() as i32, y: corner.y.round() as i32 };
        let size = SIZE { cx: self.size.0, cy: self.size.1 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(self.window, None, Some(&at), Some(&size), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA) }
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        unsafe {
            if !self.window.is_invalid() {
                let _ = DestroyWindow(self.window);
            }
            SelectObject(self.dc, self.before);
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bitmap.into());
        }
    }
}

/// Where the pointer is.
pub fn hand() -> V2 {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    v(p.x as f32, p.y as f32)
}

/// The screen at this point, or the nearest one.
pub struct Under {
    pub name: String,
    pub all: Rect,
    /// 1 is 100%.
    pub scale: f32,
}

pub fn under(p: V2) -> Under {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: p.x as i32, y: p.y as i32 }, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let _ = GetMonitorInfoW(monitor, (&raw mut info).cast());
        let (mut x, mut y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let r = info.monitorInfo.rcMonitor;
        let long = info.szDevice.iter().position(|c| *c == 0).unwrap_or(info.szDevice.len());
        Under { name: String::from_utf16_lossy(&info.szDevice[..long]), all: rect(r.left as f32, r.top as f32, r.right as f32, r.bottom as f32), scale: x as f32 / 96.0 }
    }
}

/// All of the sheet is on the screen; its shadow need not be.
pub fn inside(all: &Rect, corner: V2, size: V2) -> V2 {
    let off = size * 0.06;
    v(corner.x.min(all.right - size.x + off.x).max(all.left - off.x), corner.y.min(all.bottom - size.y + off.y).max(all.top - off.y))
}
