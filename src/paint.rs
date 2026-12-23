//! Drawing on GDI+, for what Flix Desk shows outside its own window.
use crate::process::wide;
use windows_sys::Win32::Graphics::GdiPlus::*;

/// PixelFormat32bppARGB
pub const ARGB: i32 = 0x0026_200A;

/// Starts GDI+ for this program, once.
pub fn start() {
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    let mut token = 0;
    unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
}

macro_rules! owned {
    ($name:ident, $raw:ty, $free:ident) => {
        pub struct $name(pub *mut $raw);
        impl Drop for $name {
            fn drop(&mut self) {
                unsafe { $free(self.0.cast()) };
            }
        }
    };
}
owned!(Bitmap, GpBitmap, GdipDisposeImage);
owned!(Graphics, GpGraphics, GdipDeleteGraphics);
owned!(Path, GpPath, GdipDeletePath);
owned!(Pen, GpPen, GdipDeletePen);
owned!(Brush, GpSolidFill, GdipDeleteBrush);
owned!(Family, GpFontFamily, GdipDeleteFontFamily);
owned!(Font, GpFont, GdipDeleteFont);

/// `#RRGGBB` as an opaque ARGB number.
pub fn color(text: &str) -> Option<u32> {
    let hex = text.trim().strip_prefix('#').filter(|h| h.len() == 6)?;
    u32::from_str_radix(hex, 16).ok().map(|c| 0xFF00_0000 | c)
}

pub fn fade(color: u32, alpha: u32) -> u32 {
    color & 0x00FF_FFFF | alpha << 24
}

impl Bitmap {
    pub fn new(width: i32, height: i32) -> Self {
        let mut raw = std::ptr::null_mut();
        unsafe { GdipCreateBitmapFromScan0(width, height, 0, ARGB, std::ptr::null(), &mut raw) };
        Self(raw)
    }
}

impl Graphics {
    pub fn on(bitmap: &Bitmap) -> Self {
        let mut raw = std::ptr::null_mut();
        unsafe {
            GdipGetImageGraphicsContext(bitmap.0.cast(), &mut raw);
            GdipSetTextRenderingHint(raw, TextRenderingHintAntiAlias);
        }
        Self(raw)
    }

    pub fn text_width(&self, text: &str, font: &Font, format: *mut GpStringFormat) -> f32 {
        let text = wide(text);
        let area = RectF { X: 0.0, Y: 0.0, Width: 1000.0, Height: 999_999.0 };
        let mut out = RectF::default();
        unsafe { GdipMeasureString(self.0, text.as_ptr(), -1, font.0, &area, format, &mut out, std::ptr::null_mut(), std::ptr::null_mut()) };
        out.Width
    }

    pub fn rect(&self, color: u32, x: f32, y: f32, w: f32, h: f32) {
        let brush = Brush::new(color);
        unsafe { GdipFillRectangle(self.0, brush.0.cast(), x, y, w, h) };
    }

    pub fn line(&self, color: u32, width: f32, path: &Path, round: bool) {
        let mut raw = std::ptr::null_mut();
        unsafe {
            GdipCreatePen1(color, width, UnitWorld, &mut raw);
            let pen = Pen(raw);
            GdipSetPenLineJoin(pen.0, LineJoinRound);
            if round {
                GdipSetPenStartCap(pen.0, LineCapRound);
                GdipSetPenEndCap(pen.0, LineCapRound);
            }
            GdipDrawPath(self.0, pen.0, path.0);
        }
    }

    /// An outline, with a soft light around it.
    pub fn stroke(&self, path: &Path, s: f32, color: u32, glow: bool) {
        if glow {
            self.line(fade(color, 18), 5.0 * s, path, true);
            self.line(fade(color, 40), 3.2 * s, path, true);
        }
        self.line(color, (1.25 * s).max(1.2), path, true);
    }
}

impl Brush {
    pub fn new(color: u32) -> Self {
        let mut raw = std::ptr::null_mut();
        unsafe { GdipCreateSolidFill(color, &mut raw) };
        Self(raw)
    }
}

impl Font {
    pub fn new(name: &str, size: f32) -> Self {
        let mut family = std::ptr::null_mut();
        let mut raw = std::ptr::null_mut();
        unsafe {
            GdipCreateFontFamilyFromName(wide(name).as_ptr(), std::ptr::null_mut(), &mut family);
            if family.is_null() {
                GdipGetGenericFontFamilySansSerif(&mut family);
            }
            let family = Family(family);
            GdipCreateFont(family.0, size, FontStyleRegular, UnitPixel, &mut raw);
        }
        Self(raw)
    }
}

impl Path {
    pub fn new() -> Self {
        let mut raw = std::ptr::null_mut();
        unsafe { GdipCreatePath(FillModeAlternate, &mut raw) };
        Self(raw)
    }

    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        unsafe {
            GdipStartPathFigure(self.0);
            GdipAddPathLine(self.0, x1, y1, x2, y2);
        }
    }

    pub fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        let path = Self::new();
        let d = r * 2.0;
        unsafe {
            GdipAddPathArc(path.0, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(path.0, x + w - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(path.0, x + w - d, y + h - d, d, d, 0.0, 90.0);
            GdipAddPathArc(path.0, x, y + h - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(path.0);
        }
        path
    }
}
