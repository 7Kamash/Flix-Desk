//! Draws the row of batteries: its strokes, sizes and glow, on GDI+.
use super::{Device, Kind};
use crate::paint::{color, fade, Bitmap, Brush, Font, Graphics, Path};
use crate::process::wide;
use crate::settings::Battery;
use windows_sys::Win32::Graphics::Gdi::HBITMAP;
use windows_sys::Win32::Graphics::GdiPlus::*;

fn bolt(g: &Graphics, x: f32, y: f32, s: f32, color: u32, glow: bool) {
    let points = [(3.6, 0.0), (0.0, 9.0), (2.1, 9.0), (1.0, 16.0), (5.0, 6.5), (2.8, 6.5)].map(|(px, py): (f32, f32)| PointF { X: x + px * s, Y: y + py * s });
    let path = Path::new();
    unsafe { GdipAddPathPolygon(path.0, points.as_ptr(), points.len() as i32) };
    if glow {
        g.line(fade(color, 45), 3.0 * s, &path, false);
    }
    let brush = Brush::new(color);
    unsafe { GdipFillPath(g.0, brush.0.cast(), path.0) };
}

fn icon(g: &Graphics, kind: Kind, x: f32, y: f32, w: f32, s: f32, color: u32, glow: bool) {
    match kind {
        Kind::Laptop => {
            g.stroke(&Path::round_rect(x + 2.4 * s, y + 2.2 * s, w - 4.8 * s, 8.4 * s, 1.6 * s), s, color, glow);
            let foot = Path::new();
            foot.line(x + 0.7 * s, y + 13.0 * s, x + w - 0.7 * s, y + 13.0 * s);
            g.stroke(&foot, s, color, glow);
        }
        Kind::Mouse => {
            let h = 15.0 * s;
            g.stroke(&Path::round_rect(x + 0.6 * s, y + 0.6 * s, w - 1.2 * s, h - 1.2 * s, (w - 1.2 * s) / 2.0), s, color, glow);
            let lines = Path::new();
            lines.line(x + 0.6 * s, y + 5.5 * s, x + w - 0.6 * s, y + 5.5 * s);
            lines.line(x + w / 2.0, y + 0.6 * s, x + w / 2.0, y + 5.5 * s);
            g.stroke(&lines, s, color, glow);
        }
        Kind::Keyboard => {
            let (h, top) = (10.0 * s, y + 2.5 * s);
            g.stroke(&Path::round_rect(x + 0.6 * s, top + 0.6 * s, w - 1.2 * s, h - 1.2 * s, 1.6 * s), s, color, glow);
            let keys = Path::new();
            for row in 0..2 {
                for i in 0..5 {
                    let (kx, ky) = (x + 3.0 * s + i as f32 * 2.4 * s, top + (2.6 + row as f32 * 2.2) * s);
                    keys.line(kx, ky, kx + 0.4 * s, ky);
                }
            }
            keys.line(x + 4.2 * s, top + 7.0 * s, x + w - 4.2 * s, top + 7.0 * s);
            if glow {
                g.line(fade(color, 40), 3.0 * s, &keys, true);
            }
            g.line(color, s.max(1.0), &keys, true);
        }
        Kind::Headset => {
            let band = Path::new();
            unsafe { GdipAddPathArc(band.0, x + 1.6 * s, y + 0.6 * s, w - 3.2 * s, w - 3.2 * s, 180.0, 180.0) };
            g.stroke(&band, s, color, glow);
            let (cy, cw, ch) = (y + w / 2.0 - 1.1 * s, 3.4 * s, 6.2 * s);
            g.stroke(&Path::round_rect(x + 0.6 * s, cy, cw, ch, 1.2 * s), s, color, glow);
            g.stroke(&Path::round_rect(x + w - 0.6 * s - cw, cy, cw, ch, 1.2 * s), s, color, glow);
        }
        Kind::Controller => {
            let (h, top) = (10.0 * s, y + 2.5 * s);
            g.stroke(&Path::round_rect(x + 0.6 * s, top + 0.6 * s, w - 1.2 * s, h - 1.2 * s, (h - 1.2 * s) / 2.0), s, color, glow);
            let (cy, left, right) = (top + h / 2.0, x + 5.0 * s, x + w - 5.0 * s);
            let marks = Path::new();
            marks.line(left - 1.6 * s, cy, left + 1.6 * s, cy);
            marks.line(left, cy - 1.6 * s, left, cy + 1.6 * s);
            marks.line(right - 1.2 * s, cy + 1.1 * s, right - 0.8 * s, cy + 1.1 * s);
            marks.line(right + 0.8 * s, cy - 1.1 * s, right + 1.2 * s, cy - 1.1 * s);
            if glow {
                g.line(fade(color, 40), 3.0 * s, &marks, true);
            }
            g.line(color, (1.1 * s).max(1.0), &marks, true);
        }
        // A battery.
        Kind::Other => {
            let (h, top) = (8.0 * s, y + 3.5 * s);
            g.stroke(&Path::round_rect(x + 0.6 * s, top + 0.6 * s, w - 3.0 * s, h - 1.2 * s, 1.8 * s), s, color, glow);
            let tip = Path::new();
            tip.line(x + w - 0.6 * s, top + 2.8 * s, x + w - 0.6 * s, top + h - 2.8 * s);
            g.line(color, (1.2 * s).max(1.0), &tip, true);
        }
    }
}

/// How large the drawing of the battery itself is: with the number inside, or
/// next to it.
fn body(inside: bool) -> (f32, f32) {
    if inside { (27.0, 14.0) } else { (22.5, 11.5) }
}

/// A battery as phones and laptops draw it. The number inside turns dark where
/// the battery is full behind it.
fn pill(g: &Graphics, item: &Item, x: f32, middle: f32, s: f32, inside: Option<(&Font, *mut GpStringFormat, u32)>) {
    let (w, h) = body(inside.is_some());
    let (w, h, level) = (w * s, h * s, item.percent.min(100) as f32 / 100.0);
    let y = (middle - h / 2.0).round();
    let tip = Path::new();
    unsafe {
        GdipAddPathArc(tip.0, x + w - 0.4 * s, y + h / 2.0 - 2.1 * s, 3.0 * s, 4.2 * s, -90.0, 180.0);
        GdipClosePathFigure(tip.0);
        let brush = Brush::new(fade(item.color, 120));
        GdipFillPath(g.0, brush.0.cast(), tip.0);
    }
    let clip = |x: f32, w: f32| unsafe { GdipSetClipRect(g.0, x, y - s, w, h + 2.0 * s, CombineModeReplace) };
    let fill = |path: &Path, color: u32| {
        let brush = Brush::new(color);
        unsafe { GdipFillPath(g.0, brush.0.cast(), path.0) };
    };
    let Some((font, format, text)) = inside else {
        let edge = 1.1 * s;
        g.line(fade(item.color, 130), edge, &Path::round_rect(x + edge / 2.0, y + edge / 2.0, w - edge - 0.4 * s, h - edge, 3.3 * s), false);
        let (gap, most) = (2.1 * s, w - 4.6 * s);
        // Even a nearly empty one shows a little.
        clip(x + gap, (most * level).max(1.6 * s));
        fill(&Path::round_rect(x + gap, y + gap, most, h - 2.0 * gap, 1.7 * s), item.color);
        unsafe { GdipResetClip(g.0) };
        if item.device.charging {
            charging(g, x + (w - 0.4 * s) / 2.0, middle, s * 0.86, item.color);
        }
        return;
    };
    let (body, full) = (Path::round_rect(x, y, w - s, h, 4.3 * s), (w - s) * level);
    fill(&body, fade(item.color, 78));
    clip(x, full);
    fill(&body, item.color);
    let bolt_width = if item.device.charging { 5.4 * s } else { 0.0 };
    let digits = item.percent.to_string();
    let width = g.text_width(&digits, font, format);
    let at = RectF { X: x + (w - s - width - bolt_width) / 2.0, Y: middle - 7.35 * s, Width: 0.0, Height: 0.0 };
    let [r, gr, b] = [16, 8, 0].map(|k| (item.color >> k & 255) as f32);
    let dark = if 0.299 * r + 0.587 * gr + 0.114 * b > 120.0 { 0xFF10_1214 } else { 0xFFFF_FFFF };
    for (from, wide_, color) in [(x, full, dark), (x + full, w * 2.0, text)] {
        clip(from, wide_);
        let brush = Brush::new(color);
        unsafe { GdipDrawString(g.0, wide(&digits).as_ptr(), -1, font.0, &at, format, brush.0.cast()) };
        if bolt_width > 0.0 {
            bolt(g, at.X + width + 0.9 * s, middle - 4.6 * s, s * 0.58, color, false);
        }
    }
    unsafe { GdipResetClip(g.0) };
}

/// The bolt over a battery, with a rim cut out around it.
fn charging(g: &Graphics, cx: f32, cy: f32, s: f32, color: u32) {
    let (x, y) = (cx - 2.5 * s, cy - 8.0 * s);
    let points = [(3.6, 0.0), (0.0, 9.0), (2.1, 9.0), (1.0, 16.0), (5.0, 6.5), (2.8, 6.5)].map(|(px, py): (f32, f32)| PointF { X: x + px * s, Y: y + py * s });
    let path = Path::new();
    unsafe {
        GdipAddPathPolygon(path.0, points.as_ptr(), points.len() as i32);
        GdipSetCompositingMode(g.0, CompositingModeSourceCopy);
        g.line(0x0100_0000, 3.0 * s, &path, true);
        GdipSetCompositingMode(g.0, CompositingModeSourceOver);
        let brush = Brush::new(color);
        GdipFillPath(g.0, brush.0.cast(), path.0);
    }
}

struct Item<'a> {
    device: &'a Device,
    percent: u8,
    icon: f32,
    bolt: f32,
    text: String,
    text_width: f32,
    width: f32,
    color: u32,
}

/// One row, as tall as the taskbar. The caller deletes the bitmap.
pub fn row(devices: &[Device], b: &Battery, dpi: f32, height: i32) -> (HBITMAP, i32) {
    let s = dpi * b.scale as f32 / 100.0;
    let accent = color(&b.color).unwrap_or(0xFF39_E039);
    let (line, inside) = (b.look == "line", b.look == "inside" && b.bar);
    let font = Font::new(&b.font, s * if line { 12.0 } else if inside { 11.0 } else { 13.0 });
    let mut format = std::ptr::null_mut();
    unsafe { GdipStringFormatGetGenericTypographic(&mut format) };
    let scratch = Bitmap::new(1, 1);
    let measure = Graphics::on(&scratch);

    let items: Vec<Item> = devices
        .iter()
        .map(|device| {
            let percent = device.percent.unwrap_or(0);
            let text = format!("{percent}%");
            let text_width = if b.percent && !inside { measure.text_width(&text, &font, format) } else { 0.0 };
            let icon = if !b.icons { 0.0 } else { s * match device.kind { Kind::Laptop => 17.0, Kind::Mouse => 10.5, Kind::Keyboard => 15.5, Kind::Headset => 14.0, Kind::Controller => 16.5, Kind::Other => 14.0 } };
            let bar_only = if line && !b.percent && b.bar { 24.0 * s } else { 0.0 };
            // The battery has its own bolt.
            let bolt = if device.charging && icon > 0.0 && (line || !b.bar) { 6.0 * s } else { 0.0 };
            let gap = if icon > 0.0 && (text_width > 0.0 || bar_only > 0.0) { 6.5 * s } else { 0.0 };
            let own = match device.kind { Kind::Laptop => &b.laptop_color, Kind::Mouse => &b.mouse_color, Kind::Keyboard => &b.keyboard_color, Kind::Headset => &b.headset_color, Kind::Controller => &b.controller_color, Kind::Other => &b.other_color };
            let color = if percent as u32 <= b.low_level { color(&b.low_color).unwrap_or(0xFFFF_5050) } else { color(own).unwrap_or(accent) };
            let mut width = icon + bolt + gap + text_width.max(bar_only);
            if !line && b.bar {
                width += (body(inside).0 + 1.6) * s + if width > 0.0 { 5.5 * s } else { 0.0 };
            }
            Item { device, percent, icon, bolt, text, text_width, width, color }
        })
        .collect();

    let space = b.spacing as f32 * dpi;
    let total = items.iter().map(|i| i.width).sum::<f32>() + space * items.len().saturating_sub(1) as f32;
    let width = (total.ceil() as i32 + (8.0 * s).ceil() as i32).max(1);
    let bitmap = Bitmap::new(width, height);
    let g = Graphics::on(&bitmap);
    unsafe {
        // Next to invisible, and that keeps the whole row clickable.
        GdipGraphicsClear(g.0, 0x0100_0000);
        GdipSetSmoothingMode(g.0, SmoothingModeAntiAlias);
    }
    // Windows has its own icons and the clock a little above the middle.
    let middle = height as f32 / 2.0 - if line { 0.0 } else { 1.5 * s };
    let mut x = 4.0 * s;
    let text_color = color(&b.text_color).unwrap_or(0xFFFF_FFFF);
    for item in &items {
        let mut tx = x;
        if item.icon > 0.0 {
            icon(&g, item.device.kind, x, middle - if line { 9.0 } else { 7.5 } * s, item.icon, s, item.color, b.glow);
            if item.bolt > 0.0 {
                bolt(&g, x + item.icon + 1.2 * s, middle - 8.0 * s, s, item.color, b.glow);
            }
            tx = x + item.icon + item.bolt + if line { 6.5 } else { 5.5 } * s;
        }
        if item.text_width > 0.0 {
            let brush = Brush::new(text_color);
            let at = RectF { X: tx, Y: middle - if line { 12.0 } else { 8.7 } * s, Width: 0.0, Height: 0.0 };
            unsafe { GdipDrawString(g.0, wide(&item.text).as_ptr(), -1, font.0, &at, format, brush.0.cast()) };
        }
        if b.bar && !line {
            pill(&g, item, x + item.width - (body(inside).0 + 1.6) * s, middle, s, (inside && b.percent).then_some((&font, format, text_color)));
        } else if b.bar {
            let w = if item.text_width > 0.0 { item.text_width } else { 24.0 * s };
            let (y, h) = (middle + 4.5 * s, (2.0 * s).max(2.0));
            g.rect(0x9696_9696, tx, y, w, h);
            g.rect(item.color, tx, y, w * item.percent.min(100) as f32 / 100.0, h);
        }
        x += item.width + space;
    }
    drop(g);
    let mut out = std::ptr::null_mut();
    unsafe { GdipCreateHBITMAPFromBitmap(bitmap.0, &mut out, 0) };
    (out, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws every look into a picture, to be looked at:
    /// cargo test pictures -- --ignored
    #[test]
    #[ignore]
    fn pictures() {
        crate::paint::start();
        let device = |kind, percent, charging| Device::sample(kind, percent, charging);
        let devices = [device(Kind::Laptop, 77, false), device(Kind::Laptop, 64, true), device(Kind::Mouse, 55, false), device(Kind::Keyboard, 100, false), device(Kind::Headset, 34, true), device(Kind::Controller, 12, false), device(Kind::Other, 3, false)];
        let sheet = Bitmap::new(1500, 520);
        let g = Graphics::on(&sheet);
        g.rect(0xFF14_1B22, 0.0, 0.0, 1500.0, 520.0);
        let mut y = 0.0;
        for (look, dpi, tint) in [("pill", 1.0, "#e3e3e3"), ("inside", 1.0, "#e3e3e3"), ("line", 1.0, "#e3e3e3"), ("pill", 1.5, "#39E039"), ("inside", 1.5, "#39E039")] {
            let mut b = crate::settings::Settings::defaults().battery;
            (b.look, b.color) = (look.into(), tint.into());
            let (bitmap, _) = row(&devices, &b, dpi, (48.0 * dpi) as i32);
            let mut image = std::ptr::null_mut();
            unsafe {
                GdipCreateBitmapFromHBITMAP(bitmap, std::ptr::null_mut(), &mut image);
                let (mut w, mut h) = (0, 0);
                GdipGetImageWidth(image.cast(), &mut w);
                GdipGetImageHeight(image.cast(), &mut h);
                let mut area = windows_sys::Win32::Graphics::Gdi::BITMAP { ..std::mem::zeroed() };
                windows_sys::Win32::Graphics::Gdi::GetObjectW(bitmap.cast(), size_of_val(&area) as i32, (&raw mut area).cast());
                let mut with_alpha = std::ptr::null_mut();
                // PixelFormat32bppPARGB
                GdipCreateBitmapFromScan0(w as i32, h as i32, area.bmWidthBytes, 0x000E_200B, area.bmBits as *const u8, &mut with_alpha);
                GdipImageRotateFlip(with_alpha.cast(), RotateNoneFlipY);
                GdipDrawImageRectI(g.0, with_alpha.cast(), 10, y as i32, w as i32, h as i32);
                GdipDisposeImage(with_alpha.cast());
                GdipDisposeImage(image.cast());
            }
            y += 60.0 * dpi + 20.0;
        }
        let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
        let file = std::env::temp_dir().join("flix-desk-batteries.png");
        unsafe { GdipSaveImageToFile(sheet.0.cast(), wide(&file.to_string_lossy()).as_ptr(), &png, std::ptr::null()) };
        assert!(file.exists());
    }
}
