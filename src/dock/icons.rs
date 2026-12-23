//! The pictures of the dock's items: from an icon's own file, from a program,
//! from a picture, or as Windows shows the thing.
use crate::paint;
use crate::process::wide;
use crate::settings::DockItem;
use windows::core::{Interface, HSTRING};
use windows::Win32::Foundation::SIZE;
use windows::Win32::UI::Shell::{IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::Graphics::Gdi::*;
use std::result::Result::{Err, Ok};
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_IS_PROTOCOL, ASSOCSTR_DEFAULTICON};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const LINE: &str = "-";
pub const BIN: &str = "shell:RecycleBinFolder";

/// A square of colors that are already multiplied by their alpha.
#[derive(Clone)]
pub struct Picture {
    pub size: i32,
    pub pixels: Vec<u32>,
}

pub fn expand(text: &str) -> String {
    if !text.contains('%') {
        return text.into();
    }
    let mut out = vec![0u16; 2048];
    let n = unsafe { ExpandEnvironmentStringsW(wide(text).as_ptr(), out.as_mut_ptr(), out.len() as u32) } as usize;
    if n == 0 || n > out.len() { text.into() } else { String::from_utf16_lossy(&out[..n - 1]) }
}

/// The start of an address, like `steam` or `https`.
pub fn scheme(path: &str) -> Option<&str> {
    let (scheme, _) = path.split_once(':')?;
    (scheme.len() > 1 && scheme != "shell" && !path.starts_with("::") && scheme.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))).then_some(scheme)
}

pub fn load(item: &DockItem, bin_full: bool) -> Option<Picture> {
    if item.path == LINE {
        return None;
    }
    if !item.icon.is_empty() {
        if let Some(picture) = from_spec(&expand(&item.icon)) {
            return Some(picture);
        }
    }
    let path = expand(&item.path);
    if path == BIN {
        return from_spec(&expand(&format!("%SystemRoot%\\System32\\imageres.dll,{}", if bin_full { -54 } else { -55 })));
    }
    if let Some(scheme) = scheme(&path) {
        let mut spec = [0u16; 1024];
        let mut length = spec.len() as u32;
        unsafe { AssocQueryStringW(ASSOCF_IS_PROTOCOL, ASSOCSTR_DEFAULTICON, wide(scheme).as_ptr(), std::ptr::null(), spec.as_mut_ptr(), &mut length) };
        let end = spec.iter().position(|c| *c == 0).unwrap_or(0);
        return from_spec(&expand(String::from_utf16_lossy(&spec[..end]).trim_matches('"'))).or_else(|| from_spec(&expand("%SystemRoot%\\System32\\shell32.dll,13")));
    }
    let own = path.to_lowercase().ends_with(".exe").then(|| from_spec(&path)).flatten();
    // Something that is gone keeps a place, with a blank page.
    own.or_else(|| from_shell(&path)).or_else(|| from_spec(&expand("%SystemRoot%\\System32\\shell32.dll,0")))
}

/// "file" or "file,number", where a number below zero is a name.
pub fn split(spec: &str) -> (&str, i32) {
    let spec = spec.trim().trim_matches('"');
    match spec.rsplit_once(',').and_then(|(file, n)| Some((file, n.trim().parse().ok()?))) {
        Some((file, n)) => (file.trim_matches('"'), n),
        None => (spec, 0),
    }
}

fn from_spec(spec: &str) -> Option<Picture> {
    let (file, index) = split(spec);
    let end = file.rsplit('.').next().unwrap_or("").to_lowercase();
    match end.as_str() {
        "ico" => from_ico(&std::fs::read(file).ok()?),
        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tif" | "tiff" => from_image(file),
        _ => from_module(file, index),
    }
}

/// The largest picture of an icon: its place in the list and its size. The
/// entries of a file take 16 bytes, those of a program 14.
fn largest(group: &[u8], step: usize) -> Option<(usize, i32)> {
    let count = u16::from_le_bytes(group.get(4..6)?.try_into().ok()?) as usize;
    (0..count)
        .filter_map(|i| {
            let entry = group.get(6 + i * step..6 + (i + 1) * step)?;
            let size = if entry[0] == 0 { 256 } else { entry[0] as i32 };
            Some((size, u16::from_le_bytes([entry[6], entry[7]]), i))
        })
        .max_by_key(|(size, bits, i)| (*size, *bits, -(*i as i32)))
        .map(|(size, _, i)| (i, size))
}

fn from_bits(bits: &[u8], size: i32) -> Option<Picture> {
    unsafe {
        let icon = CreateIconFromResourceEx(bits.as_ptr(), bits.len() as u32, 1, 0x0003_0000, size, size, 0);
        if icon.is_null() {
            return None;
        }
        let picture = from_icon(icon, size);
        DestroyIcon(icon);
        picture
    }
}

fn from_ico(file: &[u8]) -> Option<Picture> {
    let (i, size) = largest(file, 16)?;
    let entry = &file[6 + i * 16..];
    let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
    let (length, start) = (number(8), number(12));
    from_bits(file.get(start..start.checked_add(length)?)?, size)
}

struct Library(HMODULE);
impl Drop for Library {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self.0) };
    }
}

impl Library {
    /// Only its pictures; nothing in it runs.
    fn open(file: &str) -> Option<Self> {
        let module = unsafe { LoadLibraryExW(wide(file).as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE) };
        (!module.is_null()).then_some(Self(module))
    }

    fn resource(&self, kind: *const u16, name: *const u16) -> Option<&[u8]> {
        unsafe {
            let found = FindResourceW(self.0, name, kind);
            let memory = LoadResource(self.0, if found.is_null() { return None } else { found });
            let start = LockResource(memory);
            (!start.is_null()).then(|| std::slice::from_raw_parts(start.cast::<u8>(), SizeofResource(self.0, found) as usize))
        }
    }

    fn icon(&self, index: i32) -> Option<Picture> {
        // The name of a group: a number, or a text of its own.
        type Names = Vec<Result<usize, Vec<u16>>>;
        unsafe extern "system" fn add(_: HMODULE, _: *const u16, name: *const u16, list: isize) -> i32 {
            let name = if name as usize >> 16 == 0 {
                Ok(name as usize)
            } else {
                Err((0..).map(|i| *name.add(i)).take_while(|c| *c != 0).chain([0]).collect())
            };
            (*(list as *mut Names)).push(name);
            1
        }
        let mut names: Names = Vec::new();
        if index < 0 {
            names.push(Ok(index.unsigned_abs() as usize));
        } else {
            unsafe { EnumResourceNamesW(self.0, RT_GROUP_ICON, Some(add), &raw mut names as isize) };
        }
        let name = match names.get(index.max(0) as usize)? {
            Ok(number) => *number as *const u16,
            Err(text) => text.as_ptr(),
        };
        let group = self.resource(RT_GROUP_ICON, name)?;
        let (i, size) = largest(group, 14)?;
        let id = u16::from_le_bytes([group[6 + i * 14 + 12], group[6 + i * 14 + 13]]);
        from_bits(self.resource(RT_ICON, id as usize as *const u16)?, size)
    }
}

fn from_module(file: &str, index: i32) -> Option<Picture> {
    Library::open(file)?.icon(index).or_else(|| {
        // Windows keeps the pictures of its own files in another place.
        let name = file.rsplit(['\\', '/']).next()?;
        Library::open(&expand(&format!("%SystemRoot%\\SystemResources\\{name}.mun")))?.icon(index)
    })
}

/// A drawing surface whose pixels can be read.
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    size: i32,
}

impl Surface {
    fn new(size: i32) -> Self {
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size, biHeight: -size, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            Self { dc, bitmap, old: SelectObject(dc, bitmap), bits: bits.cast(), size }
        }
    }

    fn pixels(&self) -> Vec<u32> {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.bits, (self.size * self.size) as usize).to_vec()
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

pub fn from_icon(icon: HICON, size: i32) -> Option<Picture> {
    let surface = Surface::new(size);
    if surface.bits.is_null() || unsafe { DrawIconEx(surface.dc, 0, 0, icon, size, size, 0, std::ptr::null_mut(), DI_NORMAL) } == 0 {
        return None;
    }
    let mut pixels = surface.pixels();
    if pixels.iter().all(|p| p >> 24 == 0) {
        // An old icon without alpha: what its mask leaves out is clear.
        let mask = Surface::new(size);
        unsafe { DrawIconEx(mask.dc, 0, 0, icon, size, size, 0, std::ptr::null_mut(), DI_MASK) };
        for (p, m) in pixels.iter_mut().zip(mask.pixels()) {
            *p = if m & 0xFF_FFFF == 0 { *p | 0xFF00_0000 } else { 0 };
        }
    }
    Some(Picture { size, pixels })
}

/// As the shell shows it: folders, apps from the Store, documents.
pub fn from_shell(path: &str) -> Option<Picture> {
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None).ok()?;
        let images: IShellItemImageFactory = item.cast().ok()?;
        let bitmap = images.GetImage(SIZE { cx: 256, cy: 256 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK).ok()?.0 as HBITMAP;
        let mut info: BITMAP = std::mem::zeroed();
        GetObjectW(bitmap, size_of::<BITMAP>() as i32, (&raw mut info).cast());
        let (w, h) = (info.bmWidth, info.bmHeight);
        let mut head: BITMAPINFO = std::mem::zeroed();
        head.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut pixels = vec![0u32; (w * h) as usize];
        let screen = GetDC(std::ptr::null_mut());
        GetDIBits(screen, bitmap, 0, h as u32, pixels.as_mut_ptr().cast(), &mut head, DIB_RGB_COLORS);
        ReleaseDC(std::ptr::null_mut(), screen);
        DeleteObject(bitmap);
        (w == h && w > 0).then_some(Picture { size: w, pixels })
    }
}

fn from_image(file: &str) -> Option<Picture> {
    const SIZE: i32 = 256;
    let mut raw = std::ptr::null_mut();
    unsafe { GdipCreateBitmapFromFile(wide(file).as_ptr(), &mut raw) };
    if raw.is_null() {
        return None;
    }
    let image = paint::Bitmap(raw);
    let (mut w, mut h) = (0, 0);
    let to = Sheet::new(SIZE, SIZE);
    unsafe {
        GdipGetImageWidth(image.0.cast(), &mut w);
        GdipGetImageHeight(image.0.cast(), &mut h);
        let k = SIZE as f32 / w.max(h).max(1) as f32;
        let (w, h) = (w as f32 * k, h as f32 * k);
        to.graphics.smooth();
        GdipDrawImageRect(to.graphics.0, image.0.cast(), (SIZE as f32 - w) / 2.0, (SIZE as f32 - h) / 2.0, w, h);
    }
    Some(to.picture())
}

/// PixelFormat32bppPARGB
const PARGB: i32 = 0x000E_200B;

/// Pixels in memory that GDI+ draws on and that others can read.
pub struct Sheet {
    pub graphics: paint::Graphics,
    pub bitmap: paint::Bitmap,
    pixels: Box<[u32]>,
    size: i32,
}

impl Sheet {
    pub fn new(width: i32, height: i32) -> Self {
        Self::of(vec![0u32; (width * height) as usize].into(), width, height)
    }

    fn of(mut pixels: Box<[u32]>, width: i32, height: i32) -> Self {
        let mut raw = std::ptr::null_mut();
        unsafe { GdipCreateBitmapFromScan0(width, height, width * 4, PARGB, pixels.as_mut_ptr().cast(), &mut raw) };
        let bitmap = paint::Bitmap(raw);
        Self { graphics: paint::Graphics::on(&bitmap), bitmap, pixels, size: width }
    }

    fn picture(self) -> Picture {
        unsafe { GdipFlush(self.graphics.0, FlushIntentionSync) };
        Picture { size: self.size, pixels: self.pixels.to_vec() }
    }
}

impl paint::Graphics {
    /// For pictures in another size than their own.
    pub fn smooth(&self) {
        unsafe {
            GdipSetInterpolationMode(self.0, InterpolationModeHighQualityBicubic);
            GdipSetPixelOffsetMode(self.0, PixelOffsetModeHalf);
        }
    }
}

impl Picture {
    pub fn sheet(&self) -> Sheet {
        Sheet::of(self.pixels.clone().into(), self.size, self.size)
    }

    /// The same in another size.
    pub fn scaled(&self, size: i32) -> Picture {
        if size == self.size {
            return self.clone();
        }
        // Each step at most halves it, so that every pixel counts.
        if size * 2 < self.size {
            return self.halved().scaled(size);
        }
        let (from, to) = (self.sheet(), Sheet::new(size, size));
        to.graphics.smooth();
        unsafe {
            let mut edge = std::ptr::null_mut();
            GdipCreateImageAttributes(&mut edge);
            GdipSetImageAttributesWrapMode(edge, WrapModeTileFlipXY, 0, 0);
            GdipDrawImageRectRectI(to.graphics.0, from.bitmap.0.cast(), 0, 0, size, size, 0, 0, self.size, self.size, UnitPixel, edge, 0, std::ptr::null_mut());
            GdipDisposeImageAttributes(edge);
        }
        to.picture()
    }

    fn halved(&self) -> Picture {
        let (from, size) = (self.size as usize, self.size as usize / 2);
        let pixels = (0..size * size)
            .map(|i| {
                let at = i / size * 2 * from + i % size * 2;
                let four = [at, at + 1, at + from, at + from + 1].map(|k| self.pixels[k]);
                (0..4).map(|c| ((four.iter().map(|p| p >> (c * 8) & 0xFF).sum::<u32>() + 2) / 4) << (c * 8)).sum()
            })
            .collect();
        Picture { size: size as i32, pixels }
    }

    /// The colors as they are, for the panel's canvas: red, green, blue, alpha.
    pub fn rgba(&self) -> Vec<u8> {
        self.pixels
            .iter()
            .flat_map(|p| {
                let a = p >> 24;
                let c = |shift: u32| if a == 0 { 0 } else { ((p >> shift & 0xFF) * 255 / a).min(255) as u8 };
                [c(16), c(8), c(0), a as u8]
            })
            .collect()
    }
}

/// A glossy round light that marks a program that runs.
pub fn light(color: u32) -> Picture {
    const SIZE: i32 = 64;
    let channel = |shift: u32| (color >> shift & 0xFF) as f32;
    let base = [channel(16), channel(8), channel(0)];
    let r = SIZE as f32 / 2.0;
    let pixels = (0..SIZE * SIZE)
        .map(|i| {
            let (x, y) = (((i % SIZE) as f32 + 0.5 - r) / r, ((i / SIZE) as f32 + 0.5 - r) / r);
            let d = (x * x + y * y).sqrt();
            // The ball ends at .84; the rest is its shadow.
            let ball = ((0.84 - d) * 24.0).clamp(0.0, 1.0);
            let shadow = (1.0 - ((d - 0.70) / 0.30).clamp(0.0, 1.0)).powi(2) * 0.45;
            let depth = (d / 0.84).min(1.0);
            // Lit from below, darker at the rim, with a shine on top.
            let glow = (1.0 - ((x * x + (y - 0.45).powi(2)).sqrt() / 0.9)).max(0.0);
            let shade = 0.80 - 0.42 * depth.powi(4) + 0.35 * glow;
            let shine = (1.0 - ((x / 0.52).powi(2) + ((y + 0.42) / 0.30).powi(2))).clamp(0.0, 1.0).sqrt() * (0.85 - (y + 0.72).max(0.0)).clamp(0.0, 0.8);
            let alpha = ball + (1.0 - ball) * shadow;
            let mix = |c: f32| ((c * shade + 60.0 * glow).min(255.0) * (1.0 - shine) + 255.0 * shine) * ball;
            let [red, green, blue] = base.map(|c| mix(c).clamp(0.0, 255.0) as u32);
            ((alpha * 255.0) as u32) << 24 | red << 16 | green << 8 | blue
        })
        .collect();
    Picture { size: SIZE, pixels }
}
