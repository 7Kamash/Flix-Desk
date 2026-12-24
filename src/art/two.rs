//! Fog, stars, water, what is carved into the sky, and layers of paper.
use super::*;
use crate::numbers::points;

/// Something soft, asked for at every few pixels only.
struct Grid {
    step: f32,
    w: usize,
    all: Vec<f32>,
}

impl Grid {
    fn new(s: &Scene, step: usize, f: impl Fn(f32, f32) -> f32) -> Self {
        let (w, h) = (s.w / step + 2, s.h / step + 2);
        Self { step: step as f32, w, all: (0..w * h).map(|i| f((i % w * step) as f32, (i / w * step) as f32)).collect() }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        let (x, y) = (x as f32 / self.step, y as f32 / self.step);
        let (i, u, v) = (y as usize * self.w + x as usize, x.fract(), y.fract());
        let a = &self.all;
        (a[i] * (1.0 - u) + a[i + 1] * u) * (1.0 - v) + (a[i + self.w] * (1.0 - u) + a[i + self.w + 1] * u) * v
    }
}

/// Clouds in the light of the sky, and mist on the land below them.
pub fn fog(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let warp_x = Grid::new(s, 7, |x, y| (cloud(x / u * 2.4, y / u * 2.4) - 0.5) * u * 0.30);
    let warp_y = Grid::new(s, 7, |x, y| (cloud(x / u * 2.4 + 40.0, y / u * 2.4 + 9.0) - 0.5) * u * 0.30);
    let thick = Grid::new(s, 5, |x, y| cloud(x / u * 2.0 + 7.0, y / u * 4.2));
    let wisps = Grid::new(s, 8, |x, y| cloud(x / u * 0.9 + 70.0, y / u * 3.4));
    let side = s.x.max(1.0);
    // Mist lies where the land is calm, and not where it jumps or stands high.
    let near = (u * 0.30) as usize;
    let calm: Vec<(f32, f32)> = (0..s.w)
        .map(|x| {
            let part = &s.line[x.saturating_sub(near)..(x + near + 1).min(s.w)];
            let line = part.iter().sum::<f32>() / part.len() as f32;
            let jump = part.iter().map(|v| (v - line).abs()).sum::<f32>() / part.len() as f32;
            let low = smooth(s.y + s.tall * 0.55, s.y + s.tall * 0.85, line) * smooth(s.y + s.tall + u * 0.35, s.y + s.tall + u * 0.10, line);
            (line, smooth(u * 0.16, u * 0.05, jump) * low)
        })
        .collect();
    // No step between a calm place and the next one.
    let calm: Vec<(f32, f32)> = (0..s.w)
        .map(|x| {
            let part = &calm[x.saturating_sub(near)..(x + near + 1).min(s.w)];
            (calm[x].0, part.iter().map(|v| v.1).sum::<f32>() / part.len() as f32)
        })
        .collect();
    s.each_dot(|i, x, y| {
        let (px, py) = (x as f32, y as f32);
        let far = s.far.pixels[i];
        let mut dot = ([0.0; 3], 0.0);
        if s.d[i] < u * 0.42 && s.sky[i] > 0.0 {
            let e = s.off(px + warp_x.at(x, y), py + warp_y.at(x, y));
            let n = thick.at(x, y);
            // Whole in its middle, torn at its edges.
            let much = smooth(u * 0.10, -u * 0.11, e + (0.5 - n) * u * 0.16) * (0.70 + 0.30 * smooth(0.30, 0.62, n));
            // It is lit from above, and takes the color of the sky below.
            let above = thick.at(x, y.saturating_sub((u * 0.07) as usize));
            let lit = (0.5 + (n - above) * 2.4).clamp(0.0, 1.0);
            let low = smooth(s.y, s.y + s.tall, py);
            let own = mix(s.ink, toned(far, 0.86, 1.1), 0.22 + 0.34 * low);
            let c = mix(mix(own, toned(far, 0.60, 1.0), 0.45), own, lit);
            dot = over((c, much * 0.96), (times(far, 0.42), s.shade(i, u * 0.36) * 1.5));
            dot.1 *= s.sky[i];
        }
        if s.land && calm[x].1 > 0.0 {
            let off = (py - calm[x].0) / u;
            let near = if off < 0.0 { smooth(-0.42, 0.0, off) } else { smooth(0.26, 0.0, off) };
            if near > 0.0 {
                let edge = smooth(0.0, side, px) * smooth(0.0, side, (s.w - 1 - x) as f32);
                let foot = smooth(0.0, u * 0.12, (s.h - 1 - y) as f32);
                let much = near * edge * foot * calm[x].1 * 0.72 * smooth(0.28, 0.66, wisps.at(x, y));
                dot = over((mix(s.ink, toned(far, 0.80, 1.1), 0.45), much), dot);
            }
        }
        dot
    })
}

/// Stars along the numbers, with the thin lines of a map of the sky.
pub fn stars(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let sky = s.vivid;
    // By day there is a piece of night behind them.
    let night = 0.22 + 0.60 * smooth(0.20, 0.50, s.light);
    let line = 0.95 * s.scale;
    let mut all = s.each_dot(|i, _, _| {
        let far = s.far.pixels[i];
        let away = (s.d[i] + s.half).abs();
        let dark = night * smooth(u * 0.46, u * 0.02, away);
        let thread = 0.68 * (1.0 - smooth(line * 0.6, line * 1.7, away));
        over((mix(s.ink, sky, 0.30), thread), (toned(far, 0.11, 0.7), dark))
    });
    let mut star = |x: f32, y: f32, r: f32, c: Dye, cross: bool| {
        let reach = r * if cross { 8.0 } else { 4.6 };
        let (x0, x1) = ((x - reach).max(0.0) as usize, ((x + reach).max(0.0) as usize).min(s.w - 1));
        let (y0, y1) = ((y - reach).max(0.0) as usize, ((y + reach).max(0.0) as usize).min(s.h - 1));
        for py in y0..=y1 {
            for px in x0..=x1 {
                let (a, b) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let q = a.hypot(b) / r;
                let core = 1.0 - smooth(0.70, 1.25, q);
                let mut glow = 0.70 * (-q * q / 5.0).exp() * smooth(4.6, 3.0, q);
                if cross {
                    let ray = |along: f32, off: f32| (1.0 - along.abs() / reach).max(0.0).powi(2) * (-(off / (r * 0.26)).powi(2)).exp();
                    glow = glow.max(0.95 * ray(a, b).max(ray(b, a)));
                }
                let to = &mut all[py * s.w + px];
                *to = over((s.ink, core), over((c, glow), *to));
            }
        }
    };
    let tints = [mix(s.ink, sky, 0.45), s.ink, mix(s.ink, [255.0, 214.0, 178.0], 0.5), mix(s.ink, [170.0, 214.0, 255.0], 0.5)];
    // Dust around them.
    let cell = u * 0.17;
    for n in 0..((s.h as f32 / cell) as i32 + 1) * ((s.w as f32 / cell) as i32 + 1) {
        let across = (s.w as f32 / cell) as i32 + 1;
        let (i, j) = (n % across, n / across);
        let (x, y) = ((i as f32 + chance(i, j + 900)) * cell, (j as f32 + chance(i + 900, j)) * cell);
        if x < s.w as f32 && y < s.h as f32 && s.off(x, y) < u * 0.13 {
            star(x, y, u * (0.003 + 0.006 * chance(i + 50, j + 50)), tints[(chance(i, j) * 3.99) as usize], false);
        }
    }
    for (n, (x, y, _)) in points(s.text, u, s.each, u * 0.27).into_iter().enumerate() {
        let k = chance(n as i32, 31);
        star(s.x + x, s.y + y, u * (0.022 + 0.026 * k * k), tints[(chance(n as i32, 77) * 3.99) as usize], k > 0.80);
    }
    all.iter_mut().zip(&s.sky).for_each(|(dot, sky)| dot.1 *= sky);
    all
}

/// Clear water: each line shows what is behind it the other way round.
pub fn water(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let (mut d, mut thick) = (s.d.clone(), vec![s.half; s.w * s.h]);
    // A few drops beside the numbers.
    let cell = u * 0.21;
    for j in 0..(s.h as f32 / cell) as i32 {
        for i in 0..(s.w as f32 / cell) as i32 {
            let r = u * (0.018 + 0.040 * chance(i + 5, j + 11).powi(2));
            let (x, y) = ((i as f32 + 0.25 + 0.5 * chance(i, j)) * cell, (j as f32 + 0.25 + 0.5 * chance(i + 70, j)) * cell);
            let off = s.off(x, y);
            if chance(i + 300, j + 7) > 0.34 || off < r + u * 0.045 || off > u * 0.24 {
                continue;
            }
            let reach = r + u * 0.10;
            for py in (y - reach).max(0.0) as usize..((y + reach) as usize).min(s.h) {
                for px in (x - reach).max(0.0) as usize..((x + reach) as usize).min(s.w) {
                    // A little longer than wide, as drops that hang are.
                    let e = (px as f32 + 0.5 - x).hypot((py as f32 + 0.5 - y) * 0.86) - r;
                    let k = py * s.w + px;
                    if e < d[k] {
                        (d[k], thick[k]) = (e, r);
                    }
                }
            }
        }
    }
    let at = |x: usize, y: usize| d[y.min(s.h - 1) * s.w + x.min(s.w - 1)];
    let (sx, sy) = ((u * 0.025) as usize, (u * 0.055) as usize);
    s.each_dot(|i, x, y| {
        let far = s.far.pixels[i];
        let e = d[i];
        if e > u * 0.2 || s.sky[i] <= 0.0 {
            return ([0.0; 3], 0.0);
        }
        // Its shadow, away from the light.
        let shadow = 0.46 * (1.0 - smooth(-u * 0.05, u * 0.09, at(x.saturating_sub(sx), y.saturating_sub(sy))));
        let mut dot = (toned(far, 0.06, 0.5), shadow);
        let cover = (0.5 - e).clamp(0.0, 1.0);
        if cover > 0.0 {
            let (a, b) = (at(x + 1, y) - at(x.saturating_sub(1), y), at(x, y + 1) - at(x, y.saturating_sub(1)));
            let long = a.hypot(b).max(1e-4);
            let (nx, ny) = (a / long, b / long);
            // How far out from its middle, 1 at its edge.
            let q = (1.0 + e / thick[i]).clamp(0.0, 1.0);
            let by = q * (thick[i] * 1.6 + u * 0.42 * q * q);
            let mut c = s.sharp.at(x as f32 - nx * by, y as f32 - ny * by);
            c = toned(c, (lightness(c) * 1.12 + 0.10 * smooth(0.45, 0.15, s.light) + 0.03).min(1.0), 1.25);
            // Light comes from the upper left, goes through, and gathers at
            // the other side.
            let lit = -(nx * 0.50 + ny * 0.866);
            let rim = smooth(0.62, 1.0, q);
            c = times(c, 1.0 - rim * (0.30 + 0.34 * lit.max(0.0)));
            let gather = (-lit).max(0.0).powf(1.4) * smooth(0.30, 0.78, q) * smooth(1.0, 0.86, q);
            c = mix(c, mix(s.ink, toned(far, 0.85, 1.2), 0.35), gather * 0.80);
            let spot = (-((q - 0.56) / 0.13).powi(2)).exp() * (nx * -0.62 + ny * -0.785).max(0.0).powi(3);
            let edge = (-((e + 1.1 * s.scale) / (0.9 * s.scale)).powi(2)).exp();
            c = mix(c, s.ink, (spot * 0.92 + edge * (0.36 + 0.44 * (-lit).max(0.0))).min(0.95));
            dot = over((c, cover), dot);
        }
        (dot.0, dot.1 * s.sky[i])
    })
}

/// Sunk into the sky: the upper edge throws a shadow, the lower one is lit.
pub fn carved(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    // A dark sky has a lit floor, a bright one a dark floor.
    let night = smooth(0.34, 0.16, s.light);
    let (ox, oy) = (u * 0.034, u * 0.062);
    let lip = 1.5 * s.scale;
    s.each_dot(|i, x, y| {
        let e = s.d[i];
        if e > u * 0.16 || s.sky[i] <= 0.0 {
            return ([0.0; 3], 0.0);
        }
        let (px, py) = (x as f32, y as f32);
        let (soft, far) = (s.soft.pixels[i], s.far.pixels[i]);
        let (nx, ny) = s.out(x, y);
        // To the lower right, where the light falls on the wall.
        let lit = nx * 0.48 + ny * 0.877;
        let bright = mix(s.ink, toned(far, 0.82, 1.3), 0.35);
        let cover = s.cover(i);
        // The edge around it.
        let ring = (-((e - lip * 0.5) / lip).powi(2)).exp();
        let rise = 0.20 * (1.0 - smooth(0.0, u * 0.13, e)) * lit.max(0.0);
        let mut dot = over((bright, ring * ((0.16 + 0.22 * night) + (0.70 - 0.22 * night) * lit.max(0.0))), (bright, rise));
        if cover > 0.0 {
            let floor = mix(toned(soft, lightness(soft) * 0.40, 1.15), toned(mix(far, s.vivid, 0.30), 0.40 + 0.5 * s.light, 0.95), night);
            // What the upper left edge keeps from the light.
            let hid = smooth(-u * 0.125, u * 0.02, s.off(px - ox, py - oy));
            let near = smooth(-u * 0.05, 0.0, s.off(px - ox * 0.35, py - oy * 0.35));
            let mut c = times(floor, (1.0 - 0.62 * hid) * (1.0 - 0.45 * near));
            // And what the lower one gives back.
            let back = smooth(-u * 0.12, 0.0, e) * lit.max(0.0);
            c = mix(c, bright, 0.26 * back * (1.0 - hid));
            dot = over((c, cover), dot);
        }
        (dot.0, dot.1 * s.sky[i])
    })
}

/// Four sheets of paper in the colors of the picture, each cut a little
/// narrower than the one above it.
pub fn paper(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let foot = s.y + s.tall;
    // Its colors change from one side to the other as the picture does.
    let rows = |x: usize| {
        let line = s.line[x].clamp(s.y, s.h as f32 - 1.0);
        let at = |y: f32| s.far.pixels[(y.clamp(0.0, s.h as f32 - 1.0)) as usize * s.w + x];
        let all = [at(line.min(foot) - u * 0.15), at(s.y + (line - s.y) * 0.5), at(s.y), at(line + u * 0.35)];
        [(0, 0.90, 1.5), (1, 0.68, 1.6), (2, 0.44, 1.6), (3, 0.20, 1.3)].map(|(n, light, color)| toned(mix(all[n], s.vivid, 0.10), light, color))
    };
    let colors: Vec<[Dye; 4]> = (0..s.w).map(rows).collect();
    let edges = [0.0, -0.25, -0.50, -0.75].map(|v| v * s.half);
    let (ox, oy) = (u * 0.007, u * 0.015);
    let wide = u * 0.016;
    s.each_dot(|i, x, y| {
        let e = s.d[i];
        if e > u * 0.18 || s.sky[i] <= 0.0 {
            return ([0.0; 3], 0.0);
        }
        let (px, py) = (x as f32, y as f32);
        let from = s.off(px - ox, py - oy);
        let shadow = 0.50 * (1.0 - smooth(-u * 0.03, u * 0.10, s.off(px - ox * 2.8, py - oy * 3.2)));
        let mut dot = (toned(s.far.pixels[i], 0.05, 0.6), shadow);
        let lit = { let (nx, ny) = s.out(x, y); -(nx * 0.48 + ny * 0.877) };
        for (n, edge) in edges.into_iter().enumerate() {
            let cover = (0.5 - (e - edge)).clamp(0.0, 1.0);
            if cover <= 0.0 {
                break;
            }
            let mut c = colors[x][n];
            if n > 0 {
                // The sheet above keeps the light away next to its edge.
                c = times(c, 1.0 - 0.42 * smooth(-wide * 1.5, wide * 0.6, from - edge));
            }
            // Cut paper has a light edge: above on the first, below in the holes.
            let side = if n == 0 { lit } else { -lit };
            let cut = (-((e - edge + 0.9 * s.scale) / (0.8 * s.scale)).powi(2)).exp();
            c = mix(c, s.ink, cut * (0.04 + 0.26 * side.max(0.0)));
            dot = over((c, cover), dot);
        }
        (dot.0, dot.1 * s.sky[i])
    })
}
