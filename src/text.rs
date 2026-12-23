//! Text the way Windows' own programs write it: with DirectWrite, soft and
//! with joined Arabic letters.
use windows::core::{Interface, HSTRING};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::HDC;

pub struct Writer {
    target: ID2D1DCRenderTarget,
    write: IDWriteFactory,
}

/// A font, its size in pixels, and whether it is half bold.
#[derive(Clone, Copy)]
pub struct Style<'a>(pub &'a str, pub f32, pub bool);

/// Does it start in a script that goes from right to left?
fn backwards(text: &str) -> bool {
    text.chars().find(|c| c.is_alphabetic()).is_some_and(|c| ('\u{590}'..'\u{900}').contains(&c) || ('\u{FB1D}'..'\u{FEFF}').contains(&c))
}

impl Writer {
    pub fn new() -> Option<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
            let kind = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let target = factory.CreateDCRenderTarget(&kind).ok()?;
            // Colored edges only look right on a background that is known.
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            Some(Self { target, write })
        }
    }

    fn format(&self, style: Style, backwards: bool, right: bool) -> Option<IDWriteTextFormat> {
        unsafe {
            let weight = if style.2 { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
            let format = self.write.CreateTextFormat(&HSTRING::from(style.0), None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, style.1, &HSTRING::from("")).ok()?;
            let _ = format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let _ = format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = format.SetReadingDirection(if backwards { DWRITE_READING_DIRECTION_RIGHT_TO_LEFT } else { DWRITE_READING_DIRECTION_LEFT_TO_RIGHT });
            let _ = format.SetTextAlignment(if right == backwards { DWRITE_TEXT_ALIGNMENT_LEADING } else { DWRITE_TEXT_ALIGNMENT_TRAILING });
            if let Ok(dots) = self.write.CreateEllipsisTrimmingSign(&format) {
                let _ = format.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots);
            }
            Some(format)
        }
    }

    pub fn width(&self, text: &str, style: Style) -> f32 {
        let measure = || unsafe {
            let layout = self.write.CreateTextLayout(&HSTRING::from(text), &self.format(style, backwards(text), false)?, 10_000.0, 100.0).ok()?;
            let mut size = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut size).ok()?;
            Some(size.widthIncludingTrailingWhitespace.ceil())
        };
        measure().unwrap_or(0.0)
    }

    /// Everything that `write` writes goes on this canvas of that size.
    pub fn on(&self, dc: *mut core::ffi::c_void, width: i32, height: i32, write: impl FnOnce(&Self)) {
        unsafe {
            if self.target.BindDC(HDC(dc), &RECT { left: 0, top: 0, right: width, bottom: height }).is_ok() {
                self.target.BeginDraw();
                write(self);
                let _ = self.target.EndDraw(None, None);
            }
        }
    }

    /// One line in this box (left, top, width, height), at its left or right
    /// side. It ends with dots where the room does.
    pub fn line(&self, text: &str, style: Style, color: u32, area: (f32, f32, f32, f32), right: bool) {
        let part = |shift: u32| (color >> shift & 255) as f32 / 255.0;
        let color = D2D1_COLOR_F { r: part(16), g: part(8), b: part(0), a: part(24) };
        let area = D2D_RECT_F { left: area.0, top: area.1, right: area.0 + area.2, bottom: area.1 + area.3 };
        unsafe {
            let (Some(format), Ok(brush)) = (self.format(style, backwards(text), right), self.target.CreateSolidColorBrush(&color, None)) else { return };
            let Ok(brush) = brush.cast::<ID2D1Brush>() else { return };
            let text: Vec<u16> = text.encode_utf16().collect();
            self.target.DrawText(&text, &format, &area, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, DWRITE_MEASURING_MODE_NATURAL);
        }
    }
}
