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
    let font = Font::new(&b.font, 12.0 * s);
    let mut format = std::ptr::null_mut();
    unsafe { GdipStringFormatGetGenericTypographic(&mut format) };
    let scratch = Bitmap::new(1, 1);
    let measure = Graphics::on(&scratch);

    let items: Vec<Item> = devices
        .iter()
        .map(|device| {
            let percent = device.percent.unwrap_or(0);
            let text = format!("{percent}%");
            let text_width = if b.percent { measure.text_width(&text, &font, format) } else { 0.0 };
            let icon = if !b.icons { 0.0 } else { s * match device.kind { Kind::Mouse => 10.5, Kind::Keyboard => 15.5, Kind::Headset => 14.0, Kind::Controller => 16.5, Kind::Other => 14.0 } };
            let bar_only = if !b.percent && b.bar { 24.0 * s } else { 0.0 };
            let bolt = if device.charging && icon > 0.0 { 6.0 * s } else { 0.0 };
            let gap = if icon > 0.0 && (text_width > 0.0 || bar_only > 0.0) { 6.5 * s } else { 0.0 };
            let own = match device.kind { Kind::Mouse => &b.mouse_color, Kind::Keyboard => &b.keyboard_color, Kind::Headset => &b.headset_color, Kind::Controller => &b.controller_color, Kind::Other => &b.other_color };
            let color = if percent as u32 <= b.low_level { color(&b.low_color).unwrap_or(0xFFFF_5050) } else { color(own).unwrap_or(accent) };
            Item { device, percent, icon, bolt, text, text_width, width: icon + bolt + gap + text_width.max(bar_only), color }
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
    let middle = height as f32 / 2.0;
    let mut x = 4.0 * s;
    for item in &items {
        let mut tx = x;
        if item.icon > 0.0 {
            icon(&g, item.device.kind, x, middle - 9.0 * s, item.icon, s, item.color, b.glow);
            if item.bolt > 0.0 {
                bolt(&g, x + item.icon + 1.2 * s, middle - 8.0 * s, s, item.color, b.glow);
            }
            tx = x + item.icon + item.bolt + 6.5 * s;
        }
        if item.text_width > 0.0 {
            let brush = Brush::new(color(&b.text_color).unwrap_or(0xFFFF_FFFF));
            let at = RectF { X: tx, Y: middle - 12.0 * s, Width: 0.0, Height: 0.0 };
            unsafe { GdipDrawString(g.0, wide(&item.text).as_ptr(), -1, font.0, &at, format, brush.0.cast()) };
        }
        if b.bar {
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
