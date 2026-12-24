//! The clocks that belong to the wallpaper (src/art), as pictures for the
//! pages: a small one of each to choose from, and one as large as it is on the
//! screen, for arranging the desktop.
use crate::ink::Color;
use crate::numbers::{self, Back, Clock};
use crate::wall::{Lies, Wall};
use crate::{art, plate::Plate};
use mishmish::Picture;
use windows::core::HSTRING;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};

/// How large the small ones are.
pub const SMALL: (usize, usize) = (460, 232);

/// Blue, green, red.
fn dye(hex: &str) -> [f32; 3] {
    let c = Color::read(hex).0;
    [c & 255, c >> 8 & 255, c >> 16 & 255].map(|v| v as f32)
}

/// Pictures are read and written with COM.
fn ready() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn png(width: usize, height: usize, pixels: Vec<u8>) -> Option<Vec<u8>> {
    Picture { width: width as u32, height: height as u32, pixels }.png().ok()
}

fn flat(plate: &mut Plate) -> Vec<u8> {
    plate.pixels().iter().flatten().copied().collect()
}

/// The wallpaper of the first screen, made as small as the pictures are.
fn wallpaper() -> Option<Wall> {
    unsafe {
        let source: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ok()?;
        for i in 0..source.GetMonitorDevicePathCount().ok()? {
            let Ok(id) = source.GetMonitorDevicePathAt(i) else { continue };
            let name = HSTRING::from(id.to_string().unwrap_or_default());
            CoTaskMemFree(Some(id.0 as _));
            // The first screen begins at zero. Those that aren't connected have no place.
            if !source.GetMonitorRECT(&name).is_ok_and(|r| (r.left, r.top) == (0, 0) && r.right > 0) {
                continue;
            }
            let file = source.GetWallpaper(&name).ok()?;
            let path = file.to_string().unwrap_or_default();
            CoTaskMemFree(Some(file.0 as _));
            let (w, h) = SMALL;
            let wall = Wall::open(&Lies { path, position: 4, color: 0, screen: (w as i32, h as i32), offset: (0, 0) });
            if !wall.has_picture() {
                return None;
            }
            let view = wall.view([0.0, 0.0, w as f32, h as f32], w, h);
            return Some(Wall::made(w, h, view.pixels.iter().flatten().map(|v| (v + 0.5) as u8).collect()));
        }
        None
    }
}

/// An evening over hills, for a desktop without a picture.
fn evening() -> Wall {
    let (w, h) = SMALL;
    // From the top down, red first.
    let sky = [(0.0, [44.0, 102.0, 184.0]), (0.45, [143.0, 169.0, 216.0]), (0.72, [242.0, 184.0, 148.0]), (1.0, [242.0, 184.0, 148.0])];
    let hills = [(86.0, 9.0, 47.0, 1.0, [122u8, 74, 69]), (97.0, 7.0, 33.0, 2.4, [74, 42, 44]), (108.0, 5.0, 61.0, 0.3, [208, 154, 104])];
    let mut pixels = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let part = y as f32 / h as f32;
        let i = sky.iter().rposition(|s| s.0 <= part).unwrap_or(0).min(sky.len() - 2);
        let at = (part - sky[i].0) / (sky[i + 1].0 - sky[i].0);
        let above: [u8; 3] = std::array::from_fn(|c| (sky[i].1[c] + (sky[i + 1].1[c] - sky[i].1[c]) * at) as u8);
        for x in 0..w {
            let across = x as f32 / 2.0;
            let hill = hills.iter().rfind(|(base, high, long, from, _)| {
                let edge = base - high * (across / long + from).sin() - high * 0.3 * (across / long * 3.7 + from).sin();
                y as f32 / 2.0 >= edge
            });
            let [r, g, b] = hill.map_or(above, |h| h.4);
            pixels.extend([b, g, r]);
        }
    }
    Wall::made(w, h, pixels)
}

/// One of them on the whole of a small wallpaper.
fn small(wall: &Wall, style: &str, text: &str, ink: [f32; 3], other: [f32; 3]) -> Option<Vec<u8>> {
    let (w, h) = SMALL;
    let (unit, mid, top) = (48.0, w as f32 / 2.0, 26.0);
    let room = h as f32 - top - 22.0;
    let left = mid - numbers::row(text).1 * unit / 2.0;
    let land = numbers::land(wall, unit, mid, top, h as f32);
    let size = numbers::size(style, text, unit, left, room, land.as_ref());
    let back = Back::new(wall, style, unit, mid, top, room);
    let clock = Clock { style, text, unit, left, top, scale: 1.0, ink, other, alpha: 1.0 };
    let mut sheet: Vec<u8> = wall.view([0.0, 0.0, w as f32, h as f32], w, h).pixels.iter().flat_map(|p| [p[0] as u8, p[1] as u8, p[2] as u8, 255]).collect();
    if let Some((mut plate, x, y)) = numbers::draw(&clock, &size, &back, land.as_ref()) {
        let wide = plate.width as usize;
        for (i, p) in plate.pixels().iter().enumerate() {
            let (px, py) = (x + (i % wide) as i32, y + (i / wide) as i32);
            if !(0..w as i32).contains(&px) || !(0..h as i32).contains(&py) {
                continue;
            }
            let at = (py as usize * w + px as usize) * 4;
            for c in 0..3 {
                let below = sheet[at + c] as u32 * (255 - p[3] as u32) / 255;
                sheet[at + c] = (p[c] as u32 + below).min(255) as u8;
            }
        }
    }
    png(w, h, sheet)
}

/// All of them in the order of `art::ALL`, as files one after the other: each
/// has its length before it, in four bytes. On the wallpaper, if there is one.
pub fn samples(ink: &str, other: &str, text: &str) -> Vec<u8> {
    ready();
    all(&wallpaper().unwrap_or_else(evening), ink, other, text)
}

fn all(wall: &Wall, ink: &str, other: &str, text: &str) -> Vec<u8> {
    let (ink, other) = (dye(ink), dye(other));
    art::ALL.iter().flat_map(|style| {
        // An empty one keeps the others in their places.
        let file = small(wall, style, text, ink, other).unwrap_or_default();
        [(file.len() as u32).to_le_bytes().to_vec(), file].concat()
    }).collect()
}

/// Where a clock is on its screen, in pixels of the screen.
#[derive(serde::Deserialize)]
pub struct Asked {
    style: String,
    text: String,
    unit: f32,
    mid: f32,
    top: f32,
    room: f32,
    /// Of the page.
    height: f32,
    ink: String,
    other: String,
    scale: f32,
}

/// One as it is on the screen: left, top and width of the picture and the
/// height of the numbers, in four bytes each, and then the file. Nothing if
/// there is nothing to draw.
pub fn one(lies: &Lies, a: &Asked) -> Vec<u8> {
    let sane = [a.unit, a.mid, a.top, a.room, a.height, a.scale].iter().all(|v| v.is_finite()) && (4.0..1500.0).contains(&a.unit);
    if !sane || !art::ALL.contains(&a.style.as_str()) || a.text.len() > 8 {
        return Vec::new();
    }
    ready();
    let wall = Wall::open(lies);
    let (style, text, unit) = (a.style.as_str(), a.text.as_str(), a.unit);
    let left = a.mid - numbers::row(text).1 * unit / 2.0;
    let land = numbers::land(&wall, unit, a.mid, a.top, a.height);
    let size = numbers::size(style, text, unit, left, a.room, land.as_ref());
    let back = Back::new(&wall, style, unit, a.mid, a.top, a.room.min(unit * 5.4).max(unit));
    let clock = Clock { style, text, unit, left, top: a.top, scale: a.scale, ink: dye(&a.ink), other: dye(&a.other), alpha: 1.0 };
    let Some((mut plate, x, y)) = numbers::draw(&clock, &size, &back, land.as_ref()) else { return Vec::new() };
    let (w, h) = (plate.width as usize, plate.height as usize);
    let Some(file) = png(w, h, flat(&mut plate)) else { return Vec::new() };
    let mut out: Vec<u8> = [x as f32, y as f32, w as f32, size.h].iter().flat_map(|v| v.to_le_bytes()).collect();
    out.extend(file);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size_of(png: &[u8]) -> (u32, u32) {
        assert!(png.starts_with(b"\x89PNG"));
        let at = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
        (at(16), at(20))
    }

    #[test]
    fn there_is_a_picture_of_every_one() {
        ready();
        let bytes = all(&evening(), "#ffffff", "#ffd9a0", "09:41");
        let (mut files, mut rest) = (Vec::new(), &bytes[..]);
        while !rest.is_empty() {
            let long = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            files.push(&rest[4..4 + long]);
            rest = &rest[4 + long..];
        }
        assert_eq!(files.len(), art::ALL.len());
        for (i, (style, file)) in art::ALL.iter().zip(&files).enumerate() {
            assert_eq!(size_of(file), (SMALL.0 as u32, SMALL.1 as u32), "{style}");
            assert!(files[..i].iter().all(|f| f != file), "{style} looks like another one");
            if let Ok(to) = std::env::var("GB_OUT") {
                std::fs::write(format!("{to}/clock-{style}.png"), file).unwrap();
            }
        }
        if let Ok(to) = std::env::var("GB_OUT") {
            std::fs::write(format!("{to}/clocks.bin"), &bytes).unwrap();
            println!("the desktop has a picture: {}", wallpaper().is_some());
            std::fs::write(format!("{to}/clocks-here.bin"), samples("#ffffff", "#ffd9a0", "09:41")).unwrap();
        }
    }

    #[test]
    fn one_comes_with_its_place() {
        let asked = |style: &str| Asked { style: style.into(), text: "12:30".into(), unit: 84.0, mid: 960.0, top: 100.0, room: 700.0, height: 1040.0, ink: "#ffffff".into(), other: "#ffd9a0".into(), scale: 1.0 };
        let lies = Lies { color: 0x80_60_40, screen: (1920, 1080), ..Lies::default() };
        for style in art::ALL {
            let bytes = one(&lies, &asked(style));
            let at = |i: usize| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
            let (w, h) = size_of(&bytes[16..]);
            assert!(at(0) < 960.0 && at(0) + at(2) > 960.0 && at(1) <= 100.0, "{style}");
            assert!(w as f32 == at(2) && h as f32 >= at(3) && at(3) >= 84.0, "{style}");
            if let Ok(to) = std::env::var("GB_OUT") {
                std::fs::write(format!("{to}/one-{style}.bin"), &bytes).unwrap();
            }
        }
        assert!(one(&lies, &asked("glass")).is_empty());
    }
}
