//! Pictures for the windows that no page draws: words in the fonts of the
//! program, lines from the same drawings as in the pages, soft shadows, and
//! glass that shows the wallpaper. Lengths are those of a screen at 100 %.
use crate::plate::{tint, Plate};
use std::cell::RefCell;
use windows::core::{implement, w, IUnknown, Interface, Ref, Result, BOOL, HSTRING};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_numerics::{Matrix3x2, Vector2};

type D = ID2D1DeviceContext;

/// `#RRGGBB` and how solid.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub u32, pub f32);

pub const WHITE: Color = Color(0xFF_FFFF, 1.0);

impl Color {
    pub fn read(hex: &str) -> Self {
        Color(crate::paint::color(hex).unwrap_or(0xFF_FFFF) & 0xFF_FFFF, 1.0)
    }

    pub fn fade(self, by: f32) -> Self {
        Color(self.0, self.1 * by)
    }

    /// As much of this one, and the rest of the other.
    pub fn mix(self, part: f32, other: Color) -> Self {
        let one = |shift: u32| ((self.0 >> shift & 255) as f32 * part + (other.0 >> shift & 255) as f32 * (1.0 - part)).round() as u32;
        Color(one(16) << 16 | one(8) << 8 | one(0), self.1 * part + other.1 * (1.0 - part))
    }
}

// ================= words =================
/// The fonts that come with the program, for the Quran and the hadiths.
const OWN: [&[u8]; 3] = [include_bytes!("../ui/desk/fonts/AmiriQuran.woff2"), include_bytes!("../ui/desk/fonts/ScheherazadeNew.woff2"), include_bytes!("../ui/desk/fonts/NotoNaskhArabic.woff2")];
pub const QURAN: &str = "Amiri Quran";
pub const HADITH: &str = "Scheherazade New";
pub const NASKH: &str = "Noto Naskh Arabic";
/// For lines of text, and for large numbers.
pub const TEXT: &str = "Segoe UI Variable Text";
pub const DISPLAY: &str = "Segoe UI Variable Display";

struct Write {
    factory: IDWriteFactory5,
    own: Option<IDWriteFontCollection1>,
    system: Option<IDWriteFontCollection>,
    digits: Option<IDWriteTypography>,
}

thread_local! {
    static WRITE: RefCell<Option<Write>> = const { RefCell::new(None) };
}

impl Write {
    fn new() -> Result<Self> {
        unsafe {
            let factory: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut system = None;
            let _ = factory.cast::<IDWriteFactory>()?.GetSystemFontCollection(&mut system, false);
            // Numbers as wide as each other, so that nothing moves with the time.
            let digits = factory.CreateTypography()?;
            digits.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES, parameter: 1 })?;
            Ok(Self { own: Self::shared(&factory), factory, system, digits: Some(digits) })
        }
    }

    /// Unpacked once, for all threads that write: the factory is the same for
    /// all of them, and what it makes may be used by any.
    unsafe fn shared(factory: &IDWriteFactory5) -> Option<IDWriteFontCollection1> {
        static FONTS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let raw = *FONTS.get_or_init(|| Self::fonts(factory).map_or(0, |f| f.into_raw() as usize));
        if raw == 0 { None } else { IDWriteFontCollection1::from_raw_borrowed(&(raw as *mut _)).cloned() }
    }

    unsafe fn fonts(factory: &IDWriteFactory5) -> Result<IDWriteFontCollection1> {
        // The factory is one for the whole program, and so is what it reads from.
        static READS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let mut made = None;
        let raw = *READS.get_or_init(|| {
            let loader = factory.CreateInMemoryFontFileLoader().ok().filter(|l| factory.RegisterFontFileLoader(l).is_ok());
            loader.map_or(0, |l| l.into_raw() as usize)
        });
        if raw != 0 {
            made = IDWriteInMemoryFontFileLoader::from_raw_borrowed(&(raw as *mut _)).cloned();
        }
        let loader = made.ok_or_else(windows::core::Error::empty)?;
        let set = factory.CreateFontSetBuilder()?;
        for font in OWN {
            let open = factory.UnpackFontFile(DWRITE_CONTAINER_TYPE_WOFF2, font.as_ptr().cast(), font.len() as u32)?;
            let size = open.GetFileSize()?;
            let (mut at, mut context) = (std::ptr::null_mut(), std::ptr::null_mut());
            open.ReadFileFragment(&mut at, 0, size, &mut context)?;
            let file = loader.CreateInMemoryFontFileReference(factory, at, size as u32, None);
            open.ReleaseFileFragment(context);
            set.AddFontFile(&file?)?;
        }
        factory.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)
    }
}

thread_local! {
    /// Text formats by font, weight, size, line height, direction and wrapping.
    static FORMATS: std::cell::RefCell<std::collections::HashMap<(String, bool, i32, u32, u32, bool, bool), (IDWriteTextFormat, f32)>> = Default::default();
}

fn write<T>(what: impl FnOnce(&Write) -> Result<T>) -> Result<T> {
    WRITE.with_borrow_mut(|w| {
        if w.is_none() {
            *w = Some(Write::new()?);
        }
        what(w.as_ref().unwrap())
    })
}

/// What the person chose for all words: a font, and how bold; empty and 0
/// leave each its own.
#[derive(Clone, PartialEq, Default)]
pub struct Taste {
    pub font: String,
    pub weight: u32,
}

#[derive(Clone)]
pub struct Font<'a> {
    pub name: &'a str,
    pub size: f32,
    pub weight: u32,
    /// How high a line is, for a font of size 1.
    pub line: f32,
    /// Between the letters.
    pub space: f32,
}

pub fn font(name: &str, size: f32, weight: u32) -> Font<'_> {
    Font { name, size, weight, line: 1.4, space: 0.0 }
}

impl Font<'_> {
    pub fn line(self, line: f32) -> Self {
        Self { line, ..self }
    }

    pub fn space(self, space: f32) -> Self {
        Self { space, ..self }
    }
}

/// Words that are laid out, with the room they need.
#[derive(Clone)]
pub struct Words {
    layout: IDWriteTextLayout,
    pub w: f32,
    pub h: f32,
    /// From their upper edge to the line they stand on.
    pub base: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub lines: u32,
    parts: Vec<(DWRITE_TEXT_RANGE, Color)>,
}

/// Does it start in a script that goes from right to left?
fn backwards(text: &str) -> bool {
    text.chars().find(|c| c.is_alphabetic()).is_some_and(|c| ('\u{590}'..'\u{900}').contains(&c) || ('\u{FB1D}'..'\u{FEFF}').contains(&c))
}

/// In one line, or in as many as this width asks for: then in the middle,
/// and all about as long.
pub fn words(text: &str, font: &Font, taste: &Taste, width: Option<f32>) -> Result<Words> {
    write(|w| unsafe {
        let own = font.name == QURAN || font.name == HADITH || font.name == NASKH;
        let name = HSTRING::from(if own || taste.font.is_empty() { font.name } else { &taste.font });
        // The fonts for the Quran have only the one weight.
        let weight = DWRITE_FONT_WEIGHT(if own { 400 } else if taste.weight > 0 { taste.weight as i32 } else { font.weight as i32 });
        let (rtl, wraps) = (backwards(text), width.is_some());
        // The same kind of words come again and again: their format is kept.
        let key = (name.to_string(), own, weight.0, font.size.to_bits(), font.line.to_bits(), rtl, wraps);
        let (format, base) = match FORMATS.with_borrow(|all| all.get(&key).cloned()) {
            Some(known) => known,
            None => {
                let from: Option<IDWriteFontCollection> = if own { w.own.as_ref().and_then(|c| c.cast().ok()) } else { w.system.clone() };
                let format = w.factory.CreateTextFormat(&name, from.as_ref(), weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, font.size, w!("ar"))?;
                format.SetReadingDirection(if rtl { DWRITE_READING_DIRECTION_RIGHT_TO_LEFT } else { DWRITE_READING_DIRECTION_LEFT_TO_RIGHT })?;
                format.SetWordWrapping(if wraps { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
                // The line of letters is in the middle of its height, as in a page.
                let (up, down) = heights(from.as_ref(), &name, weight).unwrap_or((1.08, 0.25));
                let (high, base) = (font.size * font.line, font.size * ((font.line - up - down) / 2.0 + up));
                format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, high, base)?;
                FORMATS.with_borrow_mut(|all| {
                    if all.len() >= 96 {
                        all.clear();
                    }
                    all.insert(key, (format.clone(), base));
                });
                (format, base)
            }
        };
        let text: Vec<u16> = text.encode_utf16().collect();
        let layout = w.factory.CreateTextLayout(&text, &format, width.unwrap_or(10_000.0), 10_000.0)?;
        let all = DWRITE_TEXT_RANGE { startPosition: 0, length: text.len() as u32 };
        if font.space != 0.0 {
            layout.cast::<IDWriteTextLayout1>()?.SetCharacterSpacing(0.0, font.space, 0.0, all)?;
        }
        if !own {
            layout.SetTypography(w.digits.as_ref(), all)?;
        }
        let size = || -> Result<DWRITE_TEXT_METRICS> {
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            Ok(m)
        };
        let mut m = size()?;
        if let Some(width) = width.filter(|_| m.lineCount > 1) {
            // The smallest width that needs no more lines.
            let (lines, mut low, mut high) = (m.lineCount, width / m.lineCount as f32 * 0.8, width);
            while high - low > 2.0 {
                let middle = (low + high) / 2.0;
                layout.SetMaxWidth(middle)?;
                if size()?.lineCount > lines { low = middle } else { high = middle }
            }
            layout.SetMaxWidth(high.ceil())?;
        }
        if width.is_some() {
            layout.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            m = size()?;
            // What is left over at the sides goes.
            layout.SetMaxWidth((m.widthIncludingTrailingWhitespace + 1.0).min(layout.GetMaxWidth()))?;
        } else {
            layout.SetMaxWidth(m.widthIncludingTrailingWhitespace)?;
        }
        m = size()?;
        Ok(Words { w: layout.GetMaxWidth(), h: m.height, base, lines: m.lineCount, parts: Vec::new(), layout })
    })
}

/// Above and below the line the letters stand on, for a font of size 1.
unsafe fn heights(from: Option<&IDWriteFontCollection>, name: &HSTRING, weight: DWRITE_FONT_WEIGHT) -> Option<(f32, f32)> {
    let (mut at, mut there) = (0, BOOL(0));
    from?.FindFamilyName(name, &mut at, &mut there).ok()?;
    if !there.as_bool() {
        return None;
    }
    let font = from?.GetFontFamily(at).ok()?.GetFirstMatchingFont(weight, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL).ok()?;
    let mut m = DWRITE_FONT_METRICS::default();
    font.GetMetrics(&mut m);
    Some((m.ascent as f32 / m.designUnitsPerEm as f32, m.descent as f32 / m.designUnitsPerEm as f32))
}

impl Words {
    /// Some of the letters in another color, as the number of a verse.
    pub fn part(mut self, from: usize, long: usize, color: Color) -> Self {
        self.parts.push((DWRITE_TEXT_RANGE { startPosition: from as u32, length: long as u32 }, color));
        self
    }
}

impl Words {
    /// No wider than this: what is too much ends in three dots.
    pub fn cut(mut self, width: f32) -> Self {
        if self.w > width {
            let _ = write(|w| unsafe {
                let dots = w.factory.CreateEllipsisTrimmingSign(&self.layout)?;
                self.layout.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dots)?;
                self.layout.SetMaxWidth(width.max(1.0))
            });
            self.w = width.max(1.0);
        }
        self
    }

    /// Only the outlines of the letters, for neon.
    pub fn outline(self, to: &mut Layer, x: f32, y: f32, wide: f32, color: Color) {
        to.push(move |d, _| unsafe {
            let lines = Outlines(d.clone(), wide, color);
            let draw: IDWriteTextRenderer = lines.into();
            self.layout.Draw(None, &draw, x, y)
        });
    }
}

/// Draws letters as lines around them.
#[implement(IDWriteTextRenderer)]
struct Outlines(D, f32, Color);

impl IDWritePixelSnapping_Impl for Outlines_Impl {
    fn IsPixelSnappingDisabled(&self, _: *const core::ffi::c_void) -> Result<BOOL> {
        Ok(BOOL(1))
    }

    fn GetCurrentTransform(&self, _: *const core::ffi::c_void, to: *mut DWRITE_MATRIX) -> Result<()> {
        unsafe { *to = DWRITE_MATRIX { m11: 1.0, m22: 1.0, ..Default::default() } };
        Ok(())
    }

    fn GetPixelsPerDip(&self, _: *const core::ffi::c_void) -> Result<f32> {
        Ok(1.0)
    }
}

impl IDWriteTextRenderer_Impl for Outlines_Impl {
    fn DrawGlyphRun(&self, _: *const core::ffi::c_void, x: f32, y: f32, _: DWRITE_MEASURING_MODE, run: *const DWRITE_GLYPH_RUN, _: *const DWRITE_GLYPH_RUN_DESCRIPTION, _: Ref<IUnknown>) -> Result<()> {
        unsafe {
            let (d, run) = (&self.0, &*run);
            let Some(face) = run.fontFace.as_ref() else { return Ok(()) };
            let shape = d.GetFactory()?.CreatePathGeometry()?;
            let to = shape.Open()?;
            let offsets = Some(run.glyphOffsets).filter(|p| !p.is_null());
            face.GetGlyphRunOutline(run.fontEmSize, run.glyphIndices, Some(run.glyphAdvances), offsets, run.glyphCount, run.isSideways.as_bool(), run.bidiLevel % 2 == 1, &to)?;
            to.Close()?;
            let mut was = Matrix3x2::default();
            d.GetTransform(&mut was);
            d.SetTransform(&(Matrix3x2::translation(x, y) * was));
            d.DrawGeometry(&shape, &Ink::Plain(self.2).brush(d, [0.0; 4])?, self.1, &round_ends(d)?);
            d.SetTransform(&was);
        }
        Ok(())
    }

    fn DrawUnderline(&self, _: *const core::ffi::c_void, _: f32, _: f32, _: *const DWRITE_UNDERLINE, _: Ref<IUnknown>) -> Result<()> {
        Ok(())
    }

    fn DrawStrikethrough(&self, _: *const core::ffi::c_void, _: f32, _: f32, _: *const DWRITE_STRIKETHROUGH, _: Ref<IUnknown>) -> Result<()> {
        Ok(())
    }

    fn DrawInlineObject(&self, _: *const core::ffi::c_void, _: f32, _: f32, _: Ref<IDWriteInlineObject>, _: BOOL, _: BOOL, _: Ref<IUnknown>) -> Result<()> {
        Ok(())
    }
}

// ================= shapes =================
/// A drawing as SVG writes it.
pub fn path(d: &D, text: &str) -> Result<ID2D1PathGeometry> {
    unsafe {
        let shape = d.GetFactory()?.CreatePathGeometry()?;
        let to = shape.Open()?;
        let bytes = text.as_bytes();
        let (mut i, mut command) = (0, b' ');
        let number = |i: &mut usize| -> Option<f32> {
            while *i < bytes.len() && (bytes[*i] == b' ' || bytes[*i] == b',') {
                *i += 1;
            }
            let from = *i;
            let mut dot = false;
            while *i < bytes.len() && (bytes[*i].is_ascii_digit() || bytes[*i] == b'-' && *i == from || bytes[*i] == b'.' && !dot) {
                dot |= bytes[*i] == b'.';
                *i += 1;
            }
            text[from..*i].parse().ok()
        };
        let (mut p, mut start, mut hand, mut open) = (Vector2::default(), Vector2::default(), Vector2::default(), false);
        let v = |x: f32, y: f32| Vector2 { X: x, Y: y };
        loop {
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b',') {
                i += 1;
            }
            if i >= bytes.len() {
                break;
            }
            if bytes[i].is_ascii_alphabetic() {
                command = bytes[i];
                i += 1;
            }
            let near = command.is_ascii_lowercase();
            let o = if near { p } else { v(0.0, 0.0) };
            let mut n = || number(&mut i).unwrap_or(0.0);
            let was = p;
            let mut bent = false;
            match command.to_ascii_uppercase() {
                b'M' => {
                    if open {
                        to.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    p = v(o.X + n(), o.Y + n());
                    start = p;
                    to.BeginFigure(p, D2D1_FIGURE_BEGIN_FILLED);
                    open = true;
                    command = if near { b'l' } else { b'L' };
                    // A single point is a dot.
                    if text[i..].trim_start().starts_with("h.01") {
                        continue;
                    }
                }
                b'Z' => {
                    to.EndFigure(D2D1_FIGURE_END_CLOSED);
                    open = false;
                    p = start;
                }
                kind => {
                    if !open {
                        to.BeginFigure(p, D2D1_FIGURE_BEGIN_FILLED);
                        open = true;
                    }
                    match kind {
                        b'L' => p = v(o.X + n(), o.Y + n()),
                        b'H' => p = v(o.X + n(), p.Y),
                        b'V' => p = v(p.X, o.Y + n()),
                        b'C' | b'S' => {
                            let a = if kind == b'C' { v(o.X + n(), o.Y + n()) } else { hand };
                            let b = v(o.X + n(), o.Y + n());
                            p = v(o.X + n(), o.Y + n());
                            to.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: p });
                            hand = v(2.0 * p.X - b.X, 2.0 * p.Y - b.Y);
                            bent = true;
                        }
                        b'Q' | b'T' => {
                            let a = if kind == b'Q' { v(o.X + n(), o.Y + n()) } else { hand };
                            p = v(o.X + n(), o.Y + n());
                            to.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: a, point2: p });
                            hand = v(2.0 * p.X - a.X, 2.0 * p.Y - a.Y);
                            bent = true;
                        }
                        b'A' => {
                            let size = D2D_SIZE_F { width: n(), height: n() };
                            let turn = n();
                            let (large, sweep) = (n() != 0.0, n() != 0.0);
                            p = v(o.X + n(), o.Y + n());
                            to.AddArc(&D2D1_ARC_SEGMENT { point: p, size, rotationAngle: turn, sweepDirection: if sweep { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE }, arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
                        }
                        _ => break,
                    }
                    if matches!(kind, b'L' | b'H' | b'V') {
                        to.AddLine(if p == was { v(p.X + 0.01, p.Y) } else { p });
                    }
                }
            }
            if !bent {
                hand = p;
            }
        }
        if open {
            to.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        to.Close()?;
        Ok(shape)
    }
}

// ================= photos =================
/// The cover of a song, or a program's picture.
#[derive(Clone)]
pub struct Photo {
    pub w: u32,
    pub h: u32,
    pixels: std::rc::Rc<Vec<u8>>,
}

impl Photo {
    /// Blue, green, red and alpha of each pixel, the colors as dark as they
    /// are thin.
    pub fn new(w: u32, h: u32, pixels: Vec<u8>) -> Option<Self> {
        (w > 0 && h > 0 && pixels.len() == (w * h * 4) as usize).then(|| Self { w, h, pixels: std::rc::Rc::new(pixels) })
    }

    /// From a file's bytes, no larger than `most` pixels. It needs COM on
    /// this thread.
    pub fn read(bytes: &[u8], most: u32) -> Option<Self> {
        use windows::Win32::Graphics::Imaging::*;
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
        let go = || -> Result<Self> {
            unsafe {
                let maker: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
                let stream = maker.CreateStream()?;
                stream.InitializeFromMemory(bytes)?;
                let frame = maker.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
                let (mut w, mut h) = (0, 0);
                frame.GetSize(&mut w, &mut h)?;
                let s = (most as f32 / w.max(h).max(1) as f32).min(1.0);
                let (w, h) = (((w as f32 * s) as u32).max(1), ((h as f32 * s) as u32).max(1));
                let small = maker.CreateBitmapScaler()?;
                small.Initialize(&frame, w, h, WICBitmapInterpolationModeFant)?;
                let to = maker.CreateFormatConverter()?;
                to.Initialize(&small, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
                let mut pixels = vec![0; (w * h * 4) as usize];
                to.CopyPixels(std::ptr::null(), w * 4, &mut pixels)?;
                Ok(Self { w, h, pixels: std::rc::Rc::new(pixels) })
            }
        };
        go().ok()
    }

    /// How far down the first solid pixel of this column is.
    pub fn top(&self, x: u32) -> Option<u32> {
        (x < self.w).then(|| (0..self.h).find(|y| self.pixels[((y * self.w + x) * 4 + 3) as usize] > 150)).flatten()
    }

    /// Only its colors, for behind something.
    pub fn soft(&self, deviation: f32) -> Self {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut out = vec![255u8; w * h * 4];
        for c in 0..3 {
            let mut one: Vec<f32> = self.pixels.iter().skip(c).step_by(4).map(|v| *v as f32).collect();
            blur(&mut one, w, h, deviation);
            // Outside of it nothing is, so the edges would be dark.
            let mut there = vec![1.0; w * h];
            blur(&mut there, w, h, deviation);
            for (i, v) in one.iter().enumerate() {
                out[i * 4 + c] = (v / there[i].max(0.01)).clamp(0.0, 255.0) as u8;
            }
        }
        Self { w: self.w, h: self.h, pixels: std::rc::Rc::new(out) }
    }
}

// ================= a picture in layers =================
type Stroke = Box<dyn Fn(&D, &Matrix3x2) -> Result<()>>;

/// Where a shadow falls, how soft it is and how dark; also a light, in a color.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadow(pub f32, pub f32, pub f32, pub Color);
pub const fn shade(y: f32, soft: f32, dark: f32) -> Shadow {
    Shadow(0.0, y, soft, Color(0, dark))
}

/// What is drawn together and has one shadow.
#[derive(Default)]
pub struct Layer {
    strokes: Vec<Stroke>,
    pub shadows: Vec<Shadow>,
}

/// A box of glass: the blurred wallpaper, a film of color, and a thin edge.
#[derive(Clone, PartialEq, Debug)]
pub struct Glass {
    pub at: [f32; 4],
    pub round: f32,
    pub film: Color,
    pub edge: Color,
    pub blur: f32,
}

#[derive(Default)]
pub struct Picture {
    pub w: f32,
    pub h: f32,
    /// Room around it, for shadows.
    pub pad: f32,
    pub glass: Vec<Glass>,
    pub layers: Vec<Layer>,
    /// How solid everything but the glass is.
    pub alpha: f32,
}

#[derive(Clone)]
pub enum Ink {
    Plain(Color),
    /// From the top to the bottom of what it fills.
    Down(Vec<(f32, Color)>),
    /// From the left to the right.
    Along(Vec<(f32, Color)>),
}

impl From<Color> for Ink {
    fn from(c: Color) -> Self {
        Ink::Plain(c)
    }
}

impl Ink {
    pub fn fade(&self, by: f32) -> Ink {
        let all = |s: &[(f32, Color)]| s.iter().map(|(at, c)| (*at, c.fade(by))).collect();
        match self {
            Ink::Plain(c) => Ink::Plain(c.fade(by)),
            Ink::Down(s) => Ink::Down(all(s)),
            Ink::Along(s) => Ink::Along(all(s)),
        }
    }

    fn brush(&self, d: &D, [l, t, r, b]: [f32; 4]) -> Result<ID2D1Brush> {
        let (stops, end) = match self {
            Ink::Plain(c) => return unsafe { d.CreateSolidColorBrush(&tint(c.0, c.1), None)?.cast() },
            Ink::Down(stops) => (stops, Vector2 { X: l, Y: b }),
            Ink::Along(stops) => (stops, Vector2 { X: r, Y: t }),
        };
        let stops: Vec<_> = stops.iter().map(|(at, c)| D2D1_GRADIENT_STOP { position: *at, color: tint(c.0, c.1) }).collect();
        unsafe {
            let stops = ID2D1RenderTarget::CreateGradientStopCollection(d, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            d.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: l, Y: t }, endPoint: end }, None, &stops)?.cast()
        }
    }
}

impl Layer {
    pub fn new(shadows: &[Shadow]) -> Self {
        Self { strokes: Vec::new(), shadows: shadows.to_vec() }
    }

    /// Draws it on something that is there already.
    pub fn run(&self, d: &D, to: &Matrix3x2) -> Result<()> {
        self.strokes.iter().try_for_each(|s| s(d, to))
    }

    /// Until `unclip` only this part is drawn on.
    pub fn clip(&mut self, [l, t, r, b]: [f32; 4]) {
        self.push(move |d, _| unsafe {
            d.PushAxisAlignedClip(&D2D_RECT_F { left: l, top: t, right: r, bottom: b }, D2D1_ANTIALIAS_MODE_ALIASED);
            Ok(())
        });
    }

    /// All of another layer, but only what is in this box with round corners.
    pub fn rounded(&mut self, other: Layer, [l, t, r, b]: [f32; 4], round: f32) {
        self.push(move |d, to| unsafe {
            let rect = D2D_RECT_F { left: l, top: t, right: r, bottom: b };
            let shape: ID2D1Geometry = d.GetFactory()?.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect, radiusX: round, radiusY: round })?.cast()?;
            // Said as it is, so that nothing has to be given back by hand.
            let how = D2D1_LAYER_PARAMETERS1 { contentBounds: rect, geometricMask: std::mem::ManuallyDrop::new(Some(shape)), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1.0, ..Default::default() };
            d.PushLayer(&how, None);
            let done = other.run(d, to);
            d.PopLayer();
            drop(std::mem::ManuallyDrop::into_inner(how.geometricMask));
            done
        });
    }

    /// All of another layer, moved and sized by this, and so solid.
    pub fn within(&mut self, other: Layer, by: Matrix3x2, solid: f32) {
        self.push(move |d, to| unsafe {
            let all = by * *to;
            d.SetTransform(&all);
            if solid < 1.0 {
                let all = D2D_RECT_F { left: -1e6, top: -1e6, right: 1e6, bottom: 1e6 };
                d.PushLayer(&D2D1_LAYER_PARAMETERS1 { contentBounds: all, maskTransform: Matrix3x2::identity(), opacity: solid, ..Default::default() }, None);
            }
            let done = other.run(d, &all);
            if solid < 1.0 {
                d.PopLayer();
            }
            d.SetTransform(to);
            done
        });
    }

    pub fn unclip(&mut self) {
        self.push(|d, _| unsafe {
            d.PopAxisAlignedClip();
            Ok(())
        });
    }

    /// A photo that fills this box, with round corners.
    pub fn photo(&mut self, photo: &Photo, at: [f32; 4], round: f32, alpha: f32) {
        let photo = photo.clone();
        self.push(move |d, _| unsafe {
            let kind = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
            let bitmap = ID2D1RenderTarget::CreateBitmap(d, D2D_SIZE_U { width: photo.w, height: photo.h }, Some(photo.pixels.as_ptr().cast()), photo.w * 4, &kind)?;
            let brush = d.CreateBitmapBrush(&bitmap, None, None)?;
            let (w, h) = (at[2] - at[0], at[3] - at[1]);
            let s = (w / photo.w as f32).max(h / photo.h as f32);
            brush.SetInterpolationMode(D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
            brush.SetOpacity(alpha);
            brush.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: at[0] + (w - photo.w as f32 * s) / 2.0, M32: at[1] + (h - photo.h as f32 * s) / 2.0 });
            d.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: at[0], top: at[1], right: at[2], bottom: at[3] }, radiusX: round, radiusY: round }, &brush);
            Ok(())
        });
    }

    /// All of it as pixels, `k` times as large: what is in this box.
    pub fn still(&self, k: f32, [l, t, r, b]: [f32; 4]) -> Option<Photo> {
        let mut plate = Plate::new(((r - l) * k).ceil() as i32, ((b - t) * k).ceil() as i32)?;
        let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: -l * k, M32: -t * k };
        plate
            .draw(|d| {
                unsafe {
                    d.SetTransform(&to);
                    d.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                }
                self.run(d, &to)
            })
            .ok()?;
        let (w, h) = (plate.width as u32, plate.height as u32);
        Photo::new(w, h, plate.pixels().as_flattened().to_vec())
    }

    /// Such pixels with their corner here, as large as they are. `whole`: not
    /// between two pixels of the screen.
    pub fn lay(&mut self, photo: &Photo, x: f32, y: f32, whole: bool) {
        let photo = photo.clone();
        self.push(move |d, to| unsafe {
            let kind = D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 };
            let bitmap = ID2D1RenderTarget::CreateBitmap(d, D2D_SIZE_U { width: photo.w, height: photo.h }, Some(photo.pixels.as_ptr().cast()), photo.w * 4, &kind)?;
            let (mut x, mut y) = (x * to.M11 + to.M31, y * to.M22 + to.M32);
            if whole {
                (x, y) = (x.round(), y.round());
            }
            d.SetTransform(&Matrix3x2::identity());
            let at = D2D_RECT_F { left: x, top: y, right: x + photo.w as f32, bottom: y + photo.h as f32 };
            let how = if whole { D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR } else { D2D1_BITMAP_INTERPOLATION_MODE_LINEAR };
            ID2D1RenderTarget::DrawBitmap(d, &bitmap, Some(&at), 1.0, how, None);
            d.SetTransform(to);
            Ok(())
        });
    }

    pub fn push(&mut self, stroke: impl Fn(&D, &Matrix3x2) -> Result<()> + 'static) {
        self.strokes.push(Box::new(stroke));
    }

    pub fn words(&mut self, words: Words, x: f32, y: f32, ink: impl Into<Ink>) {
        let ink = ink.into();
        self.push(move |d, _| unsafe {
            for (range, color) in &words.parts {
                words.layout.SetDrawingEffect(&Ink::Plain(*color).brush(d, [0.0; 4])?, *range)?;
            }
            let brush = ink.brush(d, [x, y, x + words.w, y + words.h])?;
            d.DrawTextLayout(Vector2 { X: x, Y: y }, &words.layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            Ok(())
        });
    }

    /// A drawing of 24 by 24, or of another size, in this square.
    pub fn sign(&mut self, text: &str, of: f32, [x, y, size]: [f32; 3], line: Option<(Color, f32)>, fill: Option<Color>) {
        self.turned(text, of, [x, y, size], 0.0, line, fill);
    }

    /// The same, turned around its middle by degrees; 180 also mirrors an arrow.
    pub fn turned(&mut self, text: &str, of: f32, [x, y, size]: [f32; 3], turn: f32, line: Option<(Color, f32)>, fill: Option<Color>) {
        let text = text.to_owned();
        self.push(move |d, to| unsafe {
            let s = size / of;
            let own = Matrix3x2::rotation_around(turn, Vector2 { X: of / 2.0, Y: of / 2.0 }) * Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x, M32: y };
            d.SetTransform(&(own * *to));
            let shape = path(d, &text)?;
            if let Some(c) = fill {
                d.FillGeometry(&shape, &Ink::Plain(c).brush(d, [0.0; 4])?, None);
            }
            if let Some((c, wide)) = line {
                d.DrawGeometry(&shape, &Ink::Plain(c).brush(d, [0.0; 4])?, wide, &round_ends(d)?);
            }
            d.SetTransform(to);
            Ok(())
        });
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), wide: f32, color: Color) {
        self.push(move |d, _| unsafe {
            d.DrawLine(Vector2 { X: from.0, Y: from.1 }, Vector2 { X: to.0, Y: to.1 }, &Ink::Plain(color).brush(d, [0.0; 4])?, wide, &round_ends(d)?);
            Ok(())
        });
    }

    pub fn area(&mut self, at: [f32; 4], round: f32, ink: impl Into<Ink>) {
        let ink = ink.into();
        self.push(move |d, _| unsafe {
            let r = round.min((at[2] - at[0]) / 2.0).min((at[3] - at[1]) / 2.0).max(0.0);
            d.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: at[0], top: at[1], right: at[2], bottom: at[3] }, radiusX: r, radiusY: r }, &ink.brush(d, at)?);
            Ok(())
        });
    }

    /// Only its edge, inside of it.
    pub fn frame(&mut self, at: [f32; 4], round: f32, wide: f32, color: Color) {
        self.push(move |d, _| unsafe {
            let (r, h) = (round.min((at[2] - at[0]) / 2.0).min((at[3] - at[1]) / 2.0), wide / 2.0);
            let rect = D2D_RECT_F { left: at[0] + h, top: at[1] + h, right: at[2] - h, bottom: at[3] - h };
            d.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r - h, radiusY: r - h }, &Ink::Plain(color).brush(d, at)?, wide, None);
            Ok(())
        });
    }

    /// A light that gets weaker to its edge.
    pub fn glow(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.push(move |d, _| unsafe {
            let stops = [(0.0, 1.0), (0.35, 0.55), (0.7, 0.16), (1.0, 0.0)].map(|(at, a)| D2D1_GRADIENT_STOP { position: at, color: tint(color.0, color.1 * a) });
            let stops = ID2D1RenderTarget::CreateGradientStopCollection(d, &stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
            let brush = d.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: x, Y: y }, gradientOriginOffset: Vector2::default(), radiusX: r, radiusY: r }, None, &stops)?;
            d.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: r, radiusY: r }, &brush);
            Ok(())
        });
    }

    pub fn dot(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.push(move |d, _| unsafe {
            d.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: r, radiusY: r }, &Ink::Plain(color).brush(d, [0.0; 4])?);
            Ok(())
        });
    }
}

pub unsafe fn round_ends(d: &D) -> Result<ID2D1StrokeStyle> {
    let how = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 4.0, ..Default::default() };
    d.GetFactory()?.CreateStrokeStyle(&how, None)
}

/// What is behind the glass: the color of the wallpaper there, blurred so
/// much. The place is in pixels of the picture.
pub type Behind<'a> = &'a dyn Fn(f32, f32, f32) -> [f32; 3];
/// How much of the glass is there: less where an icon of the desktop is.
pub type Here<'a> = &'a dyn Fn(f32, f32) -> f32;

impl Picture {
    pub fn size(&self, k: f32) -> (i32, i32) {
        (((self.w + 2.0 * self.pad) * k).ceil() as i32, ((self.h + 2.0 * self.pad) * k).ceil() as i32)
    }

    /// Draws it `k` times as large on a new plate.
    pub fn draw(&self, k: f32, behind: Behind, here: Here) -> Option<Plate> {
        let (w, h) = self.size(k);
        let mut plate = Plate::new(w, h)?;
        let o = self.pad * k;
        for g in &self.glass {
            let [l, t, r, b] = g.at.map(|v| (v * k + o).round());
            let (round, thin) = ((g.round * k).min((r - l) / 2.0).min((b - t) / 2.0), k.round().max(1.0));
            let (cx, cy, hx, hy) = ((l + r) / 2.0, (t + b) / 2.0, (r - l) / 2.0, (b - t) / 2.0);
            plate.lay([l, t, r, b], |x, y| {
                let (dx, dy) = ((x - cx).abs() - hx + round, (y - cy).abs() - hy + round);
                let out = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round;
                let cover = (0.5 - out).clamp(0.0, 1.0);
                if cover == 0.0 {
                    return [0.0; 4];
                }
                let (mut c, mut a) = ([0.0; 3], 0.0);
                if g.blur > 0.0 {
                    a = here(x, y);
                    c = behind(x, y, g.blur).map(|v| v * a);
                }
                let mut film = |Color(rgb, alpha): Color| {
                    c = std::array::from_fn(|i| (rgb >> (i * 8) & 255) as f32 * alpha + c[i] * (1.0 - alpha));
                    a = alpha + a * (1.0 - alpha);
                };
                film(g.film);
                film(g.edge.fade((out + thin + 0.5).clamp(0.0, 1.0)));
                [c[0] * cover, c[1] * cover, c[2] * cover, 255.0 * a * cover]
            });
        }
        let to = Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: o, M32: o };
        for layer in &self.layers {
            let mut own = Plate::new(w, h)?;
            own.draw(|d| {
                unsafe {
                    d.SetTransform(&to);
                    d.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                }
                layer.strokes.iter().try_for_each(|s| s(d, &to))
            })
            .ok()?;
            for Shadow(x, y, soft, color) in &layer.shadows {
                let mut dark: Vec<f32> = own.pixels().iter().map(|p| p[3] as f32).collect();
                // As a page has it: the width of the blur is twice its deviation.
                blur(&mut dark, w as usize, h as usize, soft * k / 2.0);
                let (sx, sy) = ((x * k).round() as i32, (y * k).round() as i32);
                let ink = [color.0 & 255, color.0 >> 8 & 255, color.0 >> 16 & 255].map(|v| v as f32 / 255.0);
                let much = color.1 * self.alpha;
                plate.over(|x, y| {
                    let (x, y) = (x - sx, y - sy);
                    let a = if x < 0 || y < 0 || x >= w || y >= h { 0.0 } else { dark[(y * w + x) as usize] * much };
                    [ink[0] * a, ink[1] * a, ink[2] * a, a]
                });
            }
            let alpha = self.alpha;
            let from = own.pixels();
            plate.over(|x, y| from[(y * w + x) as usize].map(|v| v as f32 * alpha));
        }
        Some(plate)
    }
}

/// Three times the mean of what is around each: nearly the bell curve of that
/// deviation.
pub fn blur(all: &mut [f32], w: usize, h: usize, deviation: f32) {
    if deviation < 0.3 || w == 0 || h == 0 {
        return;
    }
    let wide = ((4.0 * deviation * deviation + 1.0).sqrt() / 2.0 - 0.5).max(0.5);
    let mut line = vec![0.0; w.max(h)];
    for _ in 0..3 {
        for y in 0..h {
            mean(&mut all[y * w..][..w], &mut line, 1, w, wide);
        }
        for x in 0..w {
            mean(&mut all[x..], &mut line, w, h, wide);
        }
    }
}

/// The mean of `wide` to both sides, also when that is no whole number.
fn mean(all: &mut [f32], line: &mut [f32], step: usize, n: usize, wide: f32) {
    let (r, part) = (wide as i32, wide.fract());
    let at = |line: &[f32], i: i32| line[i.clamp(0, n as i32 - 1) as usize];
    for i in 0..n {
        line[i] = all[i * step];
    }
    let mut sum: f32 = (-r..=r).map(|i| at(line, i)).sum();
    let all_of = 2.0 * wide + 1.0;
    for i in 0..n as i32 {
        all[i as usize * step] = (sum + part * (at(line, i - r - 1) + at(line, i + r + 1))) / all_of;
        sum += at(line, i + r + 1) - at(line, i - r);
    }
}

/// A few words on a small window of their own, over everything. `place` has
/// the window's size and says where it goes.
pub fn label(text: &str, size: f32, k: f32, taste: &Taste, place: impl Fn(i32, i32) -> (i32, i32)) -> Option<windows_sys::Win32::Foundation::HWND> {
    let words = words(text, &font(TEXT, size, 400), taste, None).ok()?;
    let (px, py) = (size * 1.2, size * 0.5);
    let (w, h) = (words.w + 2.0 * px, words.h + 2.0 * py);
    let mut layer = Layer::new(&[shade(1.0, 6.0, 0.3)]);
    layer.words(words, px, py, WHITE);
    let glass = Glass { at: [0.0, 0.0, w, h], round: 99.0, film: Color(0x16_1618, 0.9), edge: WHITE.fade(0.16), blur: 0.0 };
    let picture = Picture { w, h, glass: vec![glass], layers: vec![layer], alpha: 1.0, ..Default::default() };
    let plate = picture.draw(k, &|_, _, _| [0.0; 3], &|_, _| 1.0)?;
    let window = crate::plate::film();
    plate.show(window, place(plate.width, plate.height), 1.0);
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(window, windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE) };
    Some(window)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_threads_have_the_same_fonts() {
        let own = || write(|w| Ok(w.own.as_ref().map(|f| (f.as_raw() as usize, unsafe { f.GetFontFamilyCount() })))).unwrap().unwrap();
        let (here, there) = (own(), std::thread::spawn(own).join().unwrap());
        assert_eq!(here, there);
        assert!(here.1 >= 3);
    }

    #[test]
    fn soft_things_keep_their_sum() {
        let mut one = vec![0.0; 41 * 41];
        one[20 * 41 + 20] = 1000.0;
        blur(&mut one, 41, 41, 3.0);
        assert!((one.iter().sum::<f32>() - 1000.0).abs() < 0.5);
        let deviation = (one.iter().enumerate().map(|(i, v)| v * ((i % 41) as f32 - 20.0).powi(2)).sum::<f32>() / 1000.0).sqrt();
        assert!((deviation - 3.0).abs() < 0.2, "{deviation}");
    }

    #[test]
    fn colors_mix() {
        assert_eq!(Color(0xFF0000, 1.0).mix(0.5, Color(0x0000FF, 0.0)), Color(0x800080, 0.5));
        assert_eq!(Color::read("#72d9f3").0, 0x72D9F3);
    }

    #[test]
    fn words_have_their_size() {
        let taste = Taste::default();
        let one = words("10:24", &font(DISPLAY, 112.0, 200).line(1.0), &taste, None).unwrap();
        assert!(one.w > 200.0 && one.w < 330.0 && one.h == 112.0, "{} {}", one.w, one.h);
        let verse = words("وَٱلضُّحَىٰ وَٱلَّيۡلِ إِذَا سَجَىٰ مَا وَدَّعَكَ رَبُّكَ وَمَا قَلَىٰ وَلَلۡأٓخِرَةُ خَيۡرٞ لَّكَ مِنَ ٱلۡأُولَىٰ", &font(QURAN, 40.0, 400).line(2.15), &taste, Some(500.0)).unwrap();
        assert!(verse.lines >= 2 && verse.h == verse.lines as f32 * 86.0 && verse.w <= 500.0, "{} {} {}", verse.lines, verse.h, verse.w);
        // It is the font of the program, not one that Windows put in its place.
        write(|w| unsafe {
            assert!(heights(w.own.as_ref().and_then(|c| c.cast().ok()).as_ref(), &HSTRING::from(QURAN), DWRITE_FONT_WEIGHT_NORMAL).is_some());
            Ok(())
        })
        .unwrap();
    }
}
