//! The glass clock, as ui/desk/glass.js draws it for the pages. Its numbers
//! are cut from the wallpaper itself, as tall as the sky behind them: they
//! reach down to the mountains, the trees or the roofs, and stand behind them.
//! In the wavy look each number has a height of its own and ends above the
//! land. All lengths are in pixels of the screen.
use crate::art;
use crate::plate::Plate;
use crate::wall::{View, Wall};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::PI;

fn smooth(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ================= the numbers =================
/// For a number one wide: how thick a line is, the room between two numbers
/// and beside the dot, the least height, and what always can be read.
pub const S: f32 = 0.31;
const GAP: f32 = 0.2;
const DOT_GAP: f32 = 0.34;
pub const LEAST: f32 = 1.7;
const READ: f32 = 1.02;

#[derive(Clone, Copy)]
enum Line {
    /// x1, y1, x2, y2
    Straight(f32, f32, f32, f32),
    /// x, y, radius, from, to
    Round(f32, f32, f32, f32, f32),
}
use Line::{Round as O, Straight as I};

fn strokes(n: char, h: f32) -> Vec<Vec<Line>> {
    let (l, r, c, t) = (S / 2.0, (1.0 - S) / 2.0, 0.5, S / 2.0);
    let (e, b) = (1.0 - l, h - l);
    let m = t + (2.35 * r).min((b - t) / 2.0);
    let (top, bottom, hook) = (O(c, t + r, r, PI, 2.0 * PI), O(c, b - r, r, 0.0, PI), O(c, b - r, r, 0.0, PI * 0.96));
    match n {
        '0' => vec![vec![top, I(e, t + r, e, b - r), bottom, I(l, b - r, l, t + r)]],
        '1' => vec![vec![I(0.62, t, 0.62, b), I(0.62, t, l, t + 0.47)]],
        '2' => vec![vec![top, I(e, t + r, e, t + 2.0 * r), I(e, t + 2.0 * r, l, b), I(l, b, e, b)]],
        '3' => vec![vec![top, I(e, t + r, e, m - r), O(c, m - r, r, 0.0, PI / 2.0)], vec![O(c, m + r, r, PI * 1.5, 2.0 * PI), I(e, m + r, e, b - r), hook]],
        '4' => vec![vec![I(0.7, t, l, m + r * 0.5), I(l, m + r * 0.5, 0.7, m + r * 0.5), I(0.7, t, 0.7, b)]],
        '5' => vec![vec![I(e - 0.03, t, l, t), I(l, t, l, t + r * 1.7)], vec![O(c, t + r * 2.2, r, PI * 1.12, 2.0 * PI), I(e, t + r * 2.2, e, b - r), hook]],
        '6' => vec![vec![top, I(l, t + r, l, b - r), bottom, I(e, b - r, e, m + r * 0.6), O(c, m + r * 0.6, r, PI, 2.0 * PI)]],
        '7' => vec![vec![I(l, t, e, t), I(e, t, e, t + r * 0.7), I(e, t + r * 0.7, 0.36, b)]],
        '8' => vec![vec![top, I(e, t + r, e, m - r), O(c, m - r, r, 0.0, PI), I(l, m - r, l, t + r)], vec![O(c, m + r, r, PI, 2.0 * PI), I(e, m + r, e, b - r), bottom, I(l, b - r, l, m + r)]],
        _ => vec![vec![top, I(l, t + r, l, m - r * 0.4), I(e, t + r, e, b - r), hook, O(c, m - r * 0.4, r, 0.0, PI)]],
    }
}

/// Where each number stands, and how wide it is; and how wide all of them
/// are. The dot between hours and minutes is a number of its own.
pub fn row(text: &str) -> (Vec<(char, f32, f32)>, f32) {
    let (mut x, mut list) = (0.0, Vec::<(char, f32, f32)>::new());
    for c in text.chars() {
        let w = match c {
            ':' => S,
            '1' => 0.62 + S / 2.0,
            '4' => 0.7 + S / 2.0,
            _ => 1.0,
        };
        if let Some(last) = list.last() {
            x += if c == ':' || last.0 == ':' { DOT_GAP } else { GAP };
        }
        list.push((c, x, w));
        x += w;
    }
    (list, x)
}

fn far(line: Line, x: f32, y: f32) -> f32 {
    match line {
        I(a, b, c, d) => {
            let (u, v) = (c - a, d - b);
            let long = u * u + v * v;
            let t = (((x - a) * u + (y - b) * v) / if long == 0.0 { 1.0 } else { long }).clamp(0.0, 1.0);
            (x - a - u * t).hypot(y - b - v * t)
        }
        O(a, b, r, from, to) => {
            let mut g = (y - b).atan2(x - a);
            while g < from {
                g += 2.0 * PI;
            }
            if g <= to {
                return ((x - a).hypot(y - b) - r).abs();
            }
            (x - a - r * from.cos()).hypot(y - b - r * from.sin()).min((x - a - r * to.cos()).hypot(y - b - r * to.sin()))
        }
    }
}

/// Places along the lines of the numbers, about so far from each other, from
/// their left upper corner; and which number each belongs to.
pub fn points(text: &str, unit: f32, each: &[f32], every: f32) -> Vec<(f32, f32, usize)> {
    let mut all = Vec::new();
    for (n, (c, x, _)) in row(text).0.into_iter().enumerate() {
        let tall = each[n] / unit;
        let y = (tall * 0.5).min(1.45);
        let parts = if c == ':' { vec![vec![I(S / 2.0, y, S / 2.0, y)]] } else { strokes(c, tall) };
        for line in parts.into_iter().flatten() {
            let long = match line { I(a, b, c, d) => (c - a).hypot(d - b), O(_, _, r, from, to) => r * (to - from) } * unit;
            let count = (long / every).round().max(1.0) as usize;
            for i in 0..=count {
                let t = i as f32 / count as f32;
                let (u, v) = match line {
                    I(a, b, c, d) => (a + (c - a) * t, b + (d - b) * t),
                    O(a, b, r, from, to) => { let (s, c) = (from + (to - from) * t).sin_cos(); (a + r * c, b + r * s) }
                };
                let p = ((x + u) * unit, v * unit, n);
                // Where two lines meet there is one place.
                if !all.iter().any(|q: &(f32, f32, usize)| q.2 == n && (q.0 - p.0).hypot(q.1 - p.1) < every * 0.45) {
                    all.push(p);
                }
            }
        }
    }
    all
}

/// How far each pixel is from the edge of the numbers: less than nothing is
/// inside. `each` is how tall every one of them is.
fn field(text: &str, unit: f32, each: &[f32], pad: f32, w: usize, h: usize) -> Vec<f32> {
    // Large numbers are measured at every other pixel, what is between
    // follows from that.
    if unit > 70.0 {
        let hw = (w >> 1) + 2;
        let half = field_at(text, unit / 2.0, &each.iter().map(|v| v / 2.0).collect::<Vec<_>>(), pad / 2.0, hw, (h >> 1) + 2);
        let mut all = vec![0.0; w * h];
        for y in 0..h {
            let v = (y as f32 / 2.0 - 0.25).max(0.0);
            let (q, fy) = (v as usize, v.fract());
            for x in 0..w {
                let u = (x as f32 / 2.0 - 0.25).max(0.0);
                let (i, fx) = (q * hw + u as usize, u.fract());
                all[y * w + x] = 2.0 * ((half[i] * (1.0 - fx) + half[i + 1] * fx) * (1.0 - fy) + (half[i + hw] * (1.0 - fx) + half[i + hw + 1] * fx) * fy);
            }
        }
        return all;
    }
    field_at(text, unit, each, pad, w, h)
}

thread_local! {
    /// How far from each sign of the last text every pixel near it was, by
    /// all that decides it: from one minute to the next most signs stay.
    static SIGNS: RefCell<HashMap<(char, [u32; 6], usize, usize), Vec<f32>>> = RefCell::default();
}

fn field_at(text: &str, unit: f32, each: &[f32], pad: f32, w: usize, h: usize) -> Vec<f32> {
    let (mut out, reach) = (vec![unit; w * h], pad / unit);
    SIGNS.with_borrow_mut(|kept| {
        let mut used = Vec::new();
        for (n, (c, x, wide)) in row(text).0.into_iter().enumerate() {
            let tall = each[n] / unit;
            let x0 = ((x - reach) * unit + pad).floor().max(0.0) as usize;
            let x1 = (((x + wide + reach) * unit + pad).ceil() as usize).min(w);
            let key = (c, [x, wide, tall, unit, pad, reach].map(f32::to_bits), w, h);
            let near = kept.entry(key).or_insert_with(|| {
                let y = (tall * 0.5).min(1.45);
                let parts = if c == ':' { vec![vec![I(S / 2.0, y, S / 2.0, y + 0.001)]] } else { strokes(c, tall) };
                let mut near = Vec::with_capacity(x1.saturating_sub(x0) * h);
                for py in 0..h {
                    for px in x0..x1 {
                        let (u, v) = ((px as f32 + 0.5 - pad) / unit - x, (py as f32 + 0.5 - pad) / unit);
                        let mut d = 9.0f32;
                        for part in &parts {
                            let e = part.iter().fold(9.0f32, |e, p| e.min(far(*p, u, v)));
                            // Where two strokes meet they flow into each other.
                            let (k, near) = (0.15, (d - e).abs());
                            let m = (k - near).max(0.0) / k;
                            d = d.min(e) - if parts.len() > 1 { m * m * k / 4.0 } else { 0.0 };
                        }
                        near.push((d - S / 2.0) * unit);
                    }
                }
                near
            });
            let mut at = 0;
            for py in 0..h {
                for px in x0..x1 {
                    let (i, s) = (py * w + px, near[at]);
                    at += 1;
                    if s < out[i] {
                        out[i] = s;
                    }
                }
            }
            used.push(key);
        }
        kept.retain(|k, _| used.contains(k));
    });
    out
}

// ================= where the sky ends =================
/// Solves a small system of equations: the smooth colors of the sky.
fn solve(mut a: [[f64; 6]; 6], mut b: [f64; 6]) -> [f64; 6] {
    for i in 0..6 {
        let p = (i..6).fold(i, |p, j| if a[j][i].abs() > a[p][i].abs() { j } else { p });
        a.swap(i, p);
        b.swap(i, p);
        let d = if a[i][i] == 0.0 { 1e-9 } else { a[i][i] };
        for j in i + 1..6 {
            let f = a[j][i] / d;
            for k in i..6 {
                a[j][k] -= f * a[i][k];
            }
            b[j] -= f * b[i];
        }
    }
    for i in (0..6).rev() {
        for k in i + 1..6 {
            b[i] -= a[i][k] * b[k];
        }
        b[i] /= if a[i][i] == 0.0 { 1e-9 } else { a[i][i] };
    }
    b
}

struct Found {
    line: Vec<f32>,
    diff: f32,
    calm: f32,
    wide: f32,
}

impl Found {
    fn quality(&self) -> f32 {
        self.diff * (self.wide * 1.4).min(1.0) / (self.calm + 0.02)
    }
}

/// For each column of a picture, the row where the sky ends and the land
/// begins; nothing for a picture without the two. The sky is smooth, its
/// colors change slowly; the land has other colors or is rougher.
fn skyline(image: &View) -> Option<Vec<f32>> {
    let (w, h, n) = (image.w, image.h, image.w * image.h);
    let (wf, hf) = (w as f32, h as f32);
    let ch: [Vec<f32>; 3] = std::array::from_fn(|c| {
        image.pixels.iter().map(|p| {
            let [b, g, r] = p.map(|v| v.round() / 255.0);
            [0.299 * r + 0.587 * g + 0.114 * b, (r - b) * 0.6, (g - (r + b) / 2.0) * 0.8][c]
        }).collect()
    });
    let (mut rough, mut edge) = (vec![0.0f32; n], vec![0.0f32; n]);
    for y in 0..h {
        for x in 0..w {
            let (l, r) = (y * w + x.saturating_sub(1), y * w + (x + 1).min(w - 1));
            let (u, d) = (y.saturating_sub(1) * w + x, (y + 1).min(h - 1) * w + x);
            let (mut g, mut down) = (0.0, 0.0);
            for c in &ch {
                g += (c[r] - c[l]).powi(2) + (c[d] - c[u]).powi(2);
                down += (c[d] - c[u]).powi(2);
            }
            rough[y * w + x] = (g.sqrt() + 0.004).ln();
            edge[y * w + x] = down.sqrt();
        }
    }
    let terms = |i: usize| {
        let (x, y) = ((i % w) as f64 / w as f64 - 0.5, (i / w) as f64 / h as f64);
        [1.0, x, y, x * x, x * y, y * y]
    };
    let step = ((n as f32 / 9000.0).sqrt().round() as usize).max(1);
    let some: Vec<usize> = (0..h).step_by(step).flat_map(|y| (0..w).step_by(step).map(move |x| y * w + x)).collect();

    let mut best: Option<Found> = None;
    for start in [Some(0.3), Some(0.5), Some(0.7), None] {
        let mut line = vec![start.unwrap_or(0.9) * hf; w];
        if start.is_none() {
            let mut all = edge.clone();
            all.sort_by(f32::total_cmp);
            let cut = all[(n as f32 * 0.9) as usize].max(0.05);
            for x in 0..w {
                if let Some(y) = (2..h).find(|y| edge[y * w + x] > cut) {
                    line[x] = y as f32;
                }
            }
        }
        let mut done = false;
        for _ in 0..5 {
            let (sky, land): (Vec<usize>, Vec<usize>) = some.iter().partition(|i| ((*i / w) as f32) < line[*i % w]);
            if sky.len() < 40 || land.len() < 40 {
                break;
            }
            // The sky: one smooth surface of color, without what sticks out of it.
            let fit: [([f64; 6], f64); 3] = std::array::from_fn(|c| {
                let c = &ch[c];
                let (mut k, mut dev): (Option<[f64; 6]>, f64) = (None, 1.0);
                for _ in 0..3 {
                    let (mut a, mut b) = ([[0.0; 6]; 6], [0.0; 6]);
                    let (mut sum, mut m) = (0.0, 0.0);
                    for &i in &sky {
                        let t = terms(i);
                        let value = c[i] as f64;
                        let mut much = 1.0;
                        if let Some(k) = &k {
                            let e = value - (0..6).map(|j| t[j] * k[j]).sum::<f64>();
                            much = 1.0 / (1.0 + (e / (dev * 1.5)).powi(2));
                            sum += much * e * e;
                            m += much;
                        }
                        for p in 0..6 {
                            b[p] += much * t[p] * value;
                            for q in 0..6 {
                                a[p][q] += much * t[p] * t[q];
                            }
                        }
                    }
                    (0..6).for_each(|p| a[p][p] += 1e-3);
                    dev = if k.is_some() { (sum / m).sqrt().max(0.012) } else { 0.08 };
                    k = Some(solve(a, b));
                }
                (k.unwrap(), dev)
            });
            // The land: a few colors.
            let near = |mids: &[[f32; 3]; 5], i: usize| {
                (0..5).map(|j| (j, (0..3).map(|c| (ch[c][i] - mids[j][c]).powi(2)).sum::<f32>())).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
            };
            let mut mids: [[f32; 3]; 5] = std::array::from_fn(|j| std::array::from_fn(|c| ch[c][land[((j as f32 + 0.5) * land.len() as f32 / 5.0) as usize]]));
            let (mut spread, mut share) = ([0.1f32; 5], [0.2f32; 5]);
            for _ in 0..5 {
                let mut sum = [[0.0f32; 5]; 5];
                for &i in &land {
                    let (m, d) = near(&mids, i);
                    (0..3).for_each(|c| sum[m][c] += ch[c][i]);
                    sum[m][3] += d;
                    sum[m][4] += 1.0;
                }
                for j in 0..5 {
                    if sum[j][4] > 0.0 {
                        mids[j] = std::array::from_fn(|c| sum[j][c] / sum[j][4]);
                    }
                    spread[j] = (sum[j][3] / sum[j][4].max(1.0) / 3.0).sqrt().max(0.02);
                    share[j] = (sum[j][4] / land.len() as f32).max(0.01);
                }
            }
            let feel = |list: &[usize]| {
                let m = list.iter().map(|i| rough[*i]).sum::<f32>() / list.len() as f32;
                let v = list.iter().map(|i| (rough[*i] - m).powi(2)).sum::<f32>() / list.len() as f32;
                (m, v.sqrt().max(0.35))
            };
            let ((ms, vs), (ml, vl)) = (feel(&sky), feel(&land));

            // The line that parts them best, not jumping without a reason.
            let gain: Vec<f32> = (0..n)
                .map(|i| {
                    let t = terms(i);
                    let s: f64 = (0..3).map(|j| {
                        let (k, dev) = &fit[j];
                        let e = (ch[j][i] as f64 - (0..6).map(|q| t[q] * k[q]).sum::<f64>()) / dev;
                        e * e / 2.0 + dev.ln()
                    }).sum();
                    let g: f64 = 1e-9 + (0..5).map(|j| {
                        let v = spread[j] as f64;
                        let d: f64 = (0..3).map(|c| (ch[c][i] as f64 - mids[j][c] as f64).powi(2)).sum();
                        share[j] as f64 * (-d / (2.0 * v * v)).exp() / (v * v * v)
                    }).sum::<f64>();
                    let (a, b) = ((rough[i] - ms) / vs, (rough[i] - ml) / vl);
                    (s + g.ln()).clamp(-5.0, 5.0) as f32 + 0.6 * (a * a / 2.0 + vs.ln() - b * b / 2.0 - vl.ln()).clamp(-3.0, 3.0)
                })
                .collect();
            let (slope, jump) = (hf * 0.012, hf * 0.3);
            let mut from = vec![0u16; w * (h + 1)];
            let mut was = vec![0.0f32; h + 1];
            for x in 0..w {
                let back = &mut from[x * (h + 1)..][..h + 1];
                let mut now = vec![0.0f32; h + 1];
                if x > 0 {
                    let mut near: Vec<u16> = (0..=h as u16).collect();
                    let mut v = was.clone();
                    let mut all = 0;
                    for y in 1..=h {
                        if was[y] < was[all] {
                            all = y;
                        }
                        if v[y - 1] + slope < v[y] {
                            v[y] = v[y - 1] + slope;
                            near[y] = near[y - 1];
                        }
                    }
                    for y in (0..h).rev() {
                        if v[y + 1] + slope < v[y] {
                            v[y] = v[y + 1] + slope;
                            near[y] = near[y + 1];
                        }
                    }
                    for y in 0..=h {
                        let far = was[all] + jump;
                        (now[y], back[y]) = if far < v[y] { (far, all as u16) } else { (v[y], near[y]) };
                    }
                }
                let mut sum = 0.0;
                for y in 0..=h {
                    now[y] += sum - if y > 0 && y < h { 26.0 * edge[y * w + x].min(0.35) } else { 0.0 };
                    if y < h {
                        sum += gain[y * w + x];
                    }
                }
                was = now;
            }
            let mut y = (0..=h).fold(0, |y, k| if was[k] < was[y] { k } else { y });
            let mut next = vec![0.0; w];
            for x in (0..w).rev() {
                next[x] = y as f32;
                y = from[x * (h + 1) + y] as usize;
            }
            let moved = next.iter().zip(&line).map(|(a, b)| (a - b).abs()).sum::<f32>() / wf;
            (line, done) = (next, true);
            if moved < 0.4 {
                break;
            }
        }
        if !done {
            continue;
        }
        // How different is it above and below the line, and how calm is the sky?
        let (mut diff, mut many, mut calm, mut m) = (0.0, 0, 0.0, 0);
        let t = ((hf * 0.05).round() as usize).max(3);
        for x in 0..w {
            let y = line[x].round() as usize;
            for k in (0..y).step_by(3) {
                calm += rough[k * w + x].exp() - 0.004;
                m += 1;
            }
            if y < t || y > h - t {
                continue;
            }
            let d: f32 = ch.iter().map(|c| {
                let (mut a, mut b) = (0.0, 0.0);
                for k in 1..=t {
                    a += c[(y - k) * w + x];
                    b += c[(y + k - 1).min(h - 1) * w + x];
                }
                ((a - b) / t as f32).powi(2)
            }).sum();
            diff += d.sqrt();
            many += 1;
        }
        sun(&mut line, &ch[0], &edge, w, h);
        let found = Found { line, diff: if many > 0 { diff / many as f32 } else { 0.0 }, calm: if m > 0 { calm / m as f32 } else { 1.0 }, wide: many as f32 / wf };
        if best.as_ref().is_none_or(|b| found.quality() > b.quality()) {
            best = Some(found);
        }
    }
    best.filter(|b| b.wide > 0.35 && b.diff > 0.05 && b.diff > b.calm * 1.6).map(|b| b.line)
}

/// A sun or a moon is in the sky: a bright, smooth bump goes from the line.
fn sun(line: &mut [f32], light: &[f32], edge: &[f32], w: usize, h: usize) {
    let (wf, hf) = (w as f32, h as f32);
    // Water that mirrors the sky is not the sky: where the line falls out of
    // the picture, it goes on as beside it.
    let mut a = 0;
    while a < w {
        if line[a] >= hf * 0.97 {
            let b = (a..w).find(|b| line[*b] < hf * 0.97).unwrap_or(w);
            if ((b - a) as f32) < wf * 0.6 {
                let l = if a > 0 { line[a - 1] } else { line[b] };
                let r = if b < w { line[b] } else { l };
                (a..b).for_each(|x| line[x] = l + (r - l) * (x - a + 1) as f32 / (b - a + 1) as f32);
            }
            a = b;
        }
        a += 1;
    }
    let mut a = 1;
    while a < w {
        if line[a - 1] - line[a] >= hf * 0.03 {
            let high = line[a - 1];
            let mut b = a;
            while b < w && ((b - a) as f32) < wf * 0.3 && line[b] < high - hf * 0.03 {
                b += 1;
            }
            if b < w && ((b - a) as f32) < wf * 0.3 {
                let (mut over, mut under, mut n, mut m, mut rise) = (0.0, 0.0, 0, 0, 0.0);
                for x in a..b {
                    let mut y = (line[x] - hf * 0.06).round().max(0.0) as usize;
                    while (y as f32) < line[x] - 2.0 {
                        over += light[y * w + x];
                        n += 1;
                        y += 1;
                    }
                    let mut y = line[x].round() as usize + 2;
                    while (y as f32) < high && y < h {
                        under += light[y * w + x];
                        rise += edge[y * w + x];
                        m += 1;
                        y += 1;
                    }
                }
                if n > 0 && m > 0 && under / m as f32 > over / n as f32 + 0.04 && rise / (m as f32) < 0.05 {
                    let to = line[b];
                    (a..b).for_each(|x| line[x] = high + (to - high) * (x - a + 1) as f32 / (b - a + 1) as f32);
                }
                a = b;
            }
        }
        a += 1;
    }
}

/// How much of the sky each pixel has near the line: a branch or a rock is
/// not a straight cut. `line` is in the picture's rows.
fn matte(image: &View, line: &[f32], t: usize) -> Vec<f32> {
    let (w, h) = (image.w, image.h);
    let mut see = vec![0.0; w * h];
    for x in 0..w {
        let y = line[x];
        let (mut a, mut b, mut n, mut m) = ([0.0f32; 3], [0.0f32; 3], 0.0f32, 0.0f32);
        // The colors of the sky above, and of the land below, around this column.
        for k in -2i32..=2 {
            let c = (x as i32 + k * t as i32).clamp(0, w as i32 - 1) as usize;
            let e = line[c];
            for q in (t..t * 5).step_by(2) {
                let (u, v) = ((e - q as f32).round(), (e + q as f32).round());
                if u >= 0.0 && (u as usize) < h {
                    let p = image.pixels[u as usize * w + c];
                    (0..3).for_each(|i| a[i] += p[i]);
                    n += 1.0;
                }
                if v >= 0.0 && (v as usize) < h {
                    let p = image.pixels[v as usize * w + c];
                    (0..3).for_each(|i| b[i] += p[i]);
                    m += 1.0;
                }
            }
        }
        let g = b.map(|v| v / m.max(1.0));
        let d: [f32; 3] = std::array::from_fn(|i| a[i] / n.max(1.0) - g[i]);
        let size: f32 = d.iter().map(|v| v * v).sum();
        let sure = if n > 0.0 && m > 0.0 { smooth(300.0, 1500.0, size) } else { 0.0 };
        for k in 0..h {
            let (i, from) = (k * w + x, k as f32 + 0.5 - y);
            let away = from / t as f32;
            if away < -2.5 {
                see[i] = 1.0;
                continue;
            }
            if away > 2.5 {
                break;
            }
            let cut = (0.5 - from / (1.5 + (1.0 - sure) * t as f32 * 2.2)).clamp(0.0, 1.0);
            let p = image.pixels[i];
            let like = smooth(0.3, 0.75, (0..3).map(|i| (p[i] - g[i]) * d[i]).sum::<f32>() / if size == 0.0 { 1.0 } else { size });
            // Close to the line the color says it, further away the line does.
            let much = sure * (1.0 - smooth(1.0, 2.5, away.abs()));
            see[i] = like * much + cut * (1.0 - much);
        }
    }
    see
}

// ================= the glass =================
/// How the clock looks now: how tall each number is, and whether the land
/// stands before them.
#[derive(Clone, PartialEq)]
pub struct Size {
    pub h: f32,
    pub each: Vec<f32>,
    behind: bool,
}

/// The land behind a clock in the middle of `mid`, for any time it may show.
#[derive(Clone)]
pub struct Land {
    line: Vec<f32>,
    k: f32,
    x: f32,
}

pub fn land(wall: &Wall, unit: f32, mid: f32, top: f32, height: f32) -> Option<Land> {
    let (w, h) = (unit * 6.2, height - top);
    if !wall.has_picture() || h < unit * 2.0 {
        return None;
    }
    let k = (200.0 / h).min(320.0 / w).min(1.0);
    let line = skyline(&wall.view([mid - w / 2.0, top, w, h], (w * k).round() as usize, (h * k).round() as usize))?;
    Some(Land { line, k, x: mid - w / 2.0 })
}

impl Land {
    /// The heights where it begins below something that is so wide.
    fn below(&self, from: f32, to: f32) -> Vec<f32> {
        let a = ((from - self.x) * self.k).floor().max(0.0) as usize;
        let b = (((to - self.x) * self.k).ceil().max(0.0) as usize).min(self.line.len());
        let mut part = self.line[a.min(b)..b].to_vec();
        part.sort_by(f32::total_cmp);
        part
    }

    /// The same for all of the columns of a picture that begins at `x`.
    fn columns(&self, x: f32, w: usize, pad: f32) -> Vec<f32> {
        (0..w)
            .map(|i| {
                let c = ((x + i as f32 + 0.5 - self.x) * self.k - 0.5).clamp(0.0, self.line.len() as f32 - 1.001);
                let (j, part) = (c as usize, c.fract());
                let (a, b) = (self.line[j], self.line[j + 1]);
                let v = if (a - b).abs() > 6.0 { if part < 0.5 { a } else { b } } else { a + (b - a) * part };
                v / self.k + pad
            })
            .collect()
    }
}

/// How tall the numbers are on that land. A land that would hide more than
/// one of them stays behind them.
pub fn fit(text: &str, unit: f32, left: f32, room: f32, ground: Option<&Land>) -> Size {
    let list = row(text).0;
    let of = |h: f32, behind| Size { h, each: vec![h; list.len()], behind };
    let plain = of(room.min(unit * 2.2), false);
    let Some(ground) = ground else { return plain };
    let ends: Vec<f32> = list.iter().filter(|n| n.0 != ':').map(|(_, x, w)| {
        let part = ground.below(left + x * unit, left + (x + w) * unit);
        part.get((part.len() as f32 * 0.75) as usize).copied().unwrap_or(0.0) / ground.k
    }).collect();
    if ends.iter().filter(|e| **e < unit * 1.5).count() > 1 {
        return plain;
    }
    let most = ends.iter().copied().fold(0.0, f32::max);
    of(room.min(unit * 5.4).min((unit * LEAST).max(most + unit * 0.3)), true)
}

/// All as tall as each other, and above the land: they stand on it, or on
/// water. Without one they are as others are.
pub fn stand(text: &str, unit: f32, left: f32, room: f32, ground: Option<&Land>) -> Size {
    let list = row(text).0;
    let end = ground.map_or(unit * 2.2, |g| list.iter().filter(|n| n.0 != ':').map(|(_, x, w)| {
        let part = g.below(left + x * unit, left + (x + w) * unit);
        part.get((part.len() as f32 * 0.08) as usize).copied().unwrap_or(0.0) / g.k
    }).fold(f32::MAX, f32::min));
    let h = end.min(unit * 3.6).max(unit * LEAST).min(room.max(unit));
    Size { h, each: vec![h; list.len()], behind: false }
}

/// How tall the numbers of a style are.
pub fn size(style: &str, text: &str, unit: f32, left: f32, room: f32, ground: Option<&Land>) -> Size {
    match style {
        "wave" => drape(text, unit, left, room, ground),
        "mirror" | "drip" => stand(text, unit, left, room, ground),
        _ => fit(text, unit, left, room, ground),
    }
}

/// The same for numbers that end above the land, each where the land begins
/// below it. Where that is too high a number is over it, and all there.
pub fn drape(text: &str, unit: f32, left: f32, room: f32, ground: Option<&Land>) -> Size {
    let list = row(text).0;
    let most = room.min(unit * 4.6);
    let mut each: Vec<f32> = list.iter().enumerate().map(|(i, (c, x, w))| {
        if *c == ':' {
            return 0.0;
        }
        // Without a land they stand like an arch.
        let end = ground.map_or(unit * if i > 0 && i < list.len() - 1 { 2.0 } else { 2.3 }, |g| {
            let part = g.below(left + x * unit, left + (x + w) * unit);
            // A single branch doesn't count.
            part.get((part.len() as f32 * 0.08) as usize).copied().unwrap_or(0.0) / g.k - unit * 0.1
        });
        end.min(most).max((unit * LEAST).min(most))
    }).collect();
    // They stay one family: none is much taller than the shortest.
    let tall = each.iter().copied().filter(|v| *v > 0.0).fold(f32::MAX, f32::min) * 1.6;
    each.iter_mut().for_each(|v| *v = v.min(tall));
    for i in 1..list.len().saturating_sub(1) {
        if list[i].0 == ':' {
            each[i] = each[i - 1].min(each[i + 1]);
        }
    }
    Size { h: each.iter().copied().fold(0.0, f32::max), each, behind: false }
}

/// What the clock needs of the wallpaper, for any time that it may show: the
/// picture behind it, and a soft one.
pub struct Back {
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    pixels: Vec<[u8; 3]>,
}

/// How much larger the picture is than the numbers: on each side, and below.
pub fn pad(style: &str, unit: f32) -> (i32, i32) {
    if art::ALL.contains(&style) { art::room(style, unit) } else { ((unit * 0.2).ceil() as i32, (unit * 0.2).ceil() as i32) }
}

impl Back {
    pub fn new(wall: &Wall, style: &str, unit: f32, mid: f32, top: f32, tall: f32) -> Self {
        let (p, below) = pad(style, unit);
        let (p, below) = (p + 1, below + 1);
        let w = (unit * 5.6) as i32 + 2 * p;
        let (x, y, h) = ((mid - w as f32 / 2.0).floor() as i32, top as i32 - p, tall.ceil() as i32 + p + below);
        let sharp = wall.view([x as f32, y as f32, w as f32, h as f32], w as usize, h as usize);
        Self { x, y, w: w as usize, h: h as usize, pixels: sharp.pixels.iter().map(|p| p.map(|v| (v + 0.5) as u8)).collect() }
    }

    fn cut(&self, x: usize, y: usize, w: usize, h: usize) -> View {
        View { w, h, pixels: (y..y + h).flat_map(|row| self.pixels[row * self.w + x..][..w].iter().map(|p| p.map(|v| v as f32))).collect() }
    }
}

pub struct Clock<'a> {
    pub style: &'a str,
    pub text: &'a str,
    pub unit: f32,
    pub left: f32,
    pub top: f32,
    /// How large things are on this screen.
    pub scale: f32,
    /// Blue, green, red.
    pub ink: [f32; 3],
    /// The second color of the desktop, for a wallpaper without colors.
    pub other: [f32; 3],
    pub alpha: f32,
}

/// The numbers, and where the picture begins on the screen.
pub fn draw(clock: &Clock, size: &Size, back: &Back, land: Option<&Land>) -> Option<(Plate, i32, i32)> {
    let Clock { style, text, unit, left, top, scale, ink, other, alpha } = *clock;
    let (p, below) = pad(style, unit);
    let (x, y) = (left.floor() as i32 - p, top as i32 - p);
    let (w, h) = ((row(text).1 * unit + p as f32 * 2.0).ceil() as usize, (size.h + (p + below) as f32).ceil() as usize);
    let (cx, cy) = ((x - back.x).max(0) as usize, (y - back.y).max(0) as usize);
    let (w, h) = (w.min(back.w.saturating_sub(cx)), h.min(back.h.saturating_sub(cy)));
    if w == 0 || h == 0 {
        return None;
    }
    let sharp = back.cut(cx, cy, w, h);
    let soft = sharp.blurred(unit * 0.03);
    let mut see = None;
    if let Some(land) = land.filter(|_| size.behind) {
        let line = land.columns(x as f32, w, p as f32);
        let mut m = matte(&sharp, &line, ((1.6 / land.k).round() as usize).max(3));
        // What makes a number readable is always there, also in front of a mountain.
        for q in 0..h {
            let keep = 1.0 - smooth(READ * unit, (READ + 0.4) * unit, q as f32 - p as f32);
            m[q * w..][..w].iter_mut().for_each(|v| *v = v.max(keep));
        }
        see = Some(m);
    }
    if art::ALL.contains(&style) {
        // Numbers that are before the land have none, but what runs down may reach it.
        let land = land.filter(|_| size.behind || style == "drip");
        let line = land.map_or_else(|| vec![p as f32 + size.h; w], |l| l.columns(x as f32, w, p as f32));
        let far = sharp.blurred(unit * 0.45);
        let numbers: Vec<_> = (p as usize..(p as usize + size.h as usize).min(h)).step_by(4).flat_map(|y| far.pixels[y * w..][..w].iter().step_by(4)).collect();
        let light = numbers.iter().map(|c| art::lightness(**c)).sum::<f32>() / numbers.len().max(1) as f32;
        let scene = art::Scene {
            w, h, text, unit, scale, half: art::half(unit), x: left - x as f32, y: p as f32, each: &size.each, tall: size.h,
            d: field(text, unit, &size.each, p as f32, w, h),
            sky: see.unwrap_or_else(|| vec![1.0; w * h]),
            line, land: land.is_some(), vivid: art::vivid(&soft, other), light, sharp, soft, far, ink,
        };
        let mut plate = Plate::new(w as i32, h as i32)?;
        for (out, (c, a)) in plate.pixels().iter_mut().zip(art::paint(style, &scene)) {
            let a = (a * alpha).clamp(0.0, 1.0);
            *out = [c[0] * a, c[1] * a, c[2] * a, a * 255.0].map(|v| (v.clamp(0.0, a * 255.0) + 0.5) as u8);
        }
        return Some((plate, x, y));
    }
    let mut plate = Plate::new(w as i32, h as i32)?;
    let d = field(text, unit, &size.each, p as f32, w, h);
    let s = S * unit;
    let (half, bend, line, deep_soft) = (s / 2.0, s * 0.62, 1.05 * scale, 10.0 * scale);
    let (sx, sy) = ((1.2 * scale).round() as usize, (4.0 * scale).round() as usize);
    for (i, out) in plate.pixels().iter_mut().enumerate() {
        let (px, py) = (i % w, i / w);
        let free = see.as_ref().map_or(1.0, |s| s[i]) * alpha;
        if free <= 0.0 {
            continue;
        }
        let (e, cover) = (d[i], (0.5 - d[i]).clamp(0.0, 1.0));
        // The shadow on the sky, away from the light.
        let j = py.saturating_sub(sy) * w + px.saturating_sub(sx);
        let dark = if e < deep_soft * 2.0 { 0.26 * (1.0 - smooth(-deep_soft * 0.5, deep_soft, d[j])) } else { 0.0 };
        if cover == 0.0 && dark < 0.004 {
            continue;
        }
        let mut c = [0.0f32; 3];
        if cover > 0.0 {
            let (l, r) = (d[py * w + px.saturating_sub(1)], d[py * w + (px + 1).min(w - 1)]);
            let (u, v) = (d[py.saturating_sub(1) * w + px], d[(py + 1).min(h - 1) * w + px]);
            let long = (r - l).hypot(v - u);
            let long = if long == 0.0 { 1.0 } else { long };
            let (nx, ny) = ((r - l) / long, (v - u) / long);
            // A line of glass is round, highest in its middle: how far in it
            // is, and how level it is there.
            let deep = (-e).max(0.0);
            let side = 1.0 - (deep / half).clamp(0.0, 1.0);
            let (flat, edge) = ((1.0 - side * side * 0.96).sqrt(), side * side * side);
            // It shows the wallpaper from beside it, as a lens does, each
            // color a little differently.
            let by = bend * edge;
            let at = |c: usize, by: f32| soft.at(px as f32 + nx * by, py as f32 + ny * by)[c];
            c = [at(0, by * 0.88), at(1, by), at(2, by * 1.14)];
            let light = (0.299 * c[2] + 0.587 * c[1] + 0.114 * c[0]) / 255.0;
            let bright = smooth(0.55, 0.95, light);
            let (lift, gray) = (1.05 + 0.1 * (1.0 - bright), light * 255.0);
            let lit = -(nx * 0.45 + ny * 0.893);
            let rim = (-((deep - line * 0.75).powi(2)) / (line * line * 0.8)).exp();
            // The light runs along each line, on the side that faces it.
            let shine = (-nx * side * 0.4 - ny * side * 0.62 + flat * 0.675).max(0.0).powi(22);
            let shade = (edge * (-lit).max(0.0) * 0.2 + (-((deep - line * 3.0).powi(2)) / (line * line * 2.2)).exp() * (0.05 + 0.16 * bright) + bright * (0.05 + 0.16 * side)).clamp(0.0, 0.6);
            let glow = (0.13 + 0.05 * (1.0 - bright) + edge * (0.1 + 0.14 * lit.max(0.0)) + shine * 0.3 + rim * (0.24 + 0.66 * lit.max(0.0).powf(1.3) + 0.4 * (-lit).max(0.0).powi(2))).clamp(0.0, 0.97);
            c = std::array::from_fn(|i| {
                let v = (gray + (c[i] - gray) * 1.22) * lift * (1.0 - shade);
                (v + (ink[i] - v) * glow).clamp(0.0, 255.0)
            });
        }
        let a = cover + dark * (1.0 - cover);
        *out = [c[0] * cover * free, c[1] * cover * free, c[2] * cover * free, a * free * 255.0].map(|v| (v + 0.5) as u8);
    }
    Some((plate, x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wall::Lies;

    /// field_at as it was before each sign was kept.
    fn field_anew(text: &str, unit: f32, each: &[f32], pad: f32, w: usize, h: usize) -> Vec<f32> {
        let (mut out, reach) = (vec![unit; w * h], pad / unit);
        for (n, (c, x, wide)) in row(text).0.into_iter().enumerate() {
            let tall = each[n] / unit;
            let y = (tall * 0.5).min(1.45);
            let parts = if c == ':' { vec![vec![I(S / 2.0, y, S / 2.0, y + 0.001)]] } else { strokes(c, tall) };
            let x0 = ((x - reach) * unit + pad).floor().max(0.0) as usize;
            let x1 = (((x + wide + reach) * unit + pad).ceil() as usize).min(w);
            for py in 0..h {
                for px in x0..x1 {
                    let (u, v) = ((px as f32 + 0.5 - pad) / unit - x, (py as f32 + 0.5 - pad) / unit);
                    let mut d = 9.0f32;
                    for part in &parts {
                        let e = part.iter().fold(9.0f32, |e, p| e.min(far(*p, u, v)));
                        let (k, near) = (0.15, (d - e).abs());
                        let m = (k - near).max(0.0) / k;
                        d = d.min(e) - if parts.len() > 1 { m * m * k / 4.0 } else { 0.0 };
                    }
                    let (i, s) = (py * w + px, (d - S / 2.0) * unit);
                    if s < out[i] {
                        out[i] = s;
                    }
                }
            }
        }
        out
    }

    #[test]
    fn kept_signs_make_the_same_numbers() {
        // One minute after the other, and the hour that turns.
        for (unit, pad) in [(40.0, 9.0), (90.0, 18.0)] {
            for text in ["10:41", "10:42", "10:42", "9:59", "10:00", "12:07", "1:07"] {
                let each = vec![unit * 1.7; text.chars().count()];
                let (w, h) = ((row(text).1 * unit + pad * 2.0).ceil() as usize, (unit * 1.7 + pad * 2.0).ceil() as usize);
                assert!(field_at(text, unit, &each, pad, w, h) == field_anew(text, unit, &each, pad, w, h), "{text} at {unit}");
            }
        }
    }

    #[test]
    fn a_hill_is_found() {
        // A bright sky over a rough, dark hill.
        let (w, h) = (120, 90);
        let hill = |x: usize| 55.0 - 12.0 * (x as f32 / 20.0).sin();
        let pixels = (0..w * h).map(|i| {
            let (x, y) = (i % w, i / w);
            if (y as f32) < hill(x) { [230.0 - y as f32 * 0.4, 180.0, 140.0] } else { [30.0 + (i * 7919 % 41) as f32, 60.0 + (i * 104729 % 37) as f32, 40.0] }
        }).collect();
        let line = skyline(&View { w, h, pixels }).unwrap();
        let off = (0..w).map(|x| (line[x] - hill(x)).abs()).sum::<f32>() / w as f32;
        assert!(off < 1.5, "{off}");
        assert!(skyline(&View { w, h, pixels: vec![[90.0; 3]; w * h] }).is_none());
    }

    #[test]
    fn numbers_fit_their_room() {
        let size = fit("10:24", 80.0, 0.0, 500.0, None);
        assert_eq!((size.h, size.each.len()), (176.0, 5));
        let size = drape("10:24", 80.0, 0.0, 500.0, None);
        assert_eq!((size.each[0], size.each[1], size.each[2]), (184.0, 160.0, 160.0));
        assert!(drape("10:24", 80.0, 0.0, 90.0, None).h <= 90.0);
        assert_eq!(row("11").1, 2.0 * (0.62 + S / 2.0) + GAP);
    }

    /// Every one of them at every size, in the corner of the screen and on a
    /// wallpaper without a picture: it is there, and doesn't end with a hard edge.
    #[test]
    fn every_look_everywhere() {
        for color in [0, 0x20_30_40, 0xff_ff_ff] {
            let wall = Wall::open(&Lies { path: "".into(), position: 4, color, screen: (800, 600), offset: (0, 0) });
            for (unit, text) in [(18.0, "11:11"), (61.5, "20:48"), (120.0, "09:35")] {
                let (mid, top) = (row(text).1 * unit / 2.0, 0.0);
                let lands = [None, Some(Land { line: (0..320).map(|i| 150.0 + (i % 40) as f32).collect(), k: 1.0, x: -20.0 }), Some(Land { line: vec![4.0; 320], k: 1.0, x: -20.0 })];
                for land in &lands {
                    for style in art::ALL {
                        let size = size(style, text, unit, 0.0, 500.0, land.as_ref());
                        let back = Back::new(&wall, style, unit, mid, top, 500.0);
                        let clock = Clock { style, text, unit, left: 0.0, top, scale: 1.0, ink: [255.0; 3], other: [60.0, 160.0, 255.0], alpha: 1.0 };
                        let (mut plate, ..) = draw(&clock, &size, &back, land.as_ref()).unwrap();
                        let (w, h) = (plate.width as usize, plate.height as usize);
                        let dots = plate.pixels();
                        assert!(dots.iter().filter(|p| p[3] > 60).count() as f32 > unit * unit * 0.12, "{style} {unit} {color:x}");
                        assert!(dots.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])), "{style}");
                        let edge = (0..h).flat_map(|y| [y * w, y * w + w - 1]).chain(0..w).chain((h - 1) * w..h * w).map(|i| dots[i][3]).max().unwrap();
                        assert!(edge < 60, "{style} {unit} ends hard: {edge}");
                    }
                }
            }
        }
    }

    /// GB_WALLS are pictures with ; between them, GB_OUT is where every clock
    /// on each of them goes, GB_STYLES are the styles.
    #[test]
    #[ignore]
    fn clocks_on_pictures() {
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); };
        let styles = std::env::var("GB_STYLES").unwrap_or_else(|_| art::ALL.join(","));
        for (n, path) in std::env::var("GB_WALLS").unwrap().split(';').enumerate() {
            let wall = Wall::open(&Lies { path: path.into(), position: 4, color: 0, screen: (1920, 1080), offset: (0, 0) });
            let (unit, mid, top, text) = (110.0, 960.0, 140.0, std::env::var("GB_TIME").unwrap_or("10:26".into()));
            let land = land(&wall, unit, mid, top, 1080.0);
            for style in styles.split(',') {
                let left = mid - row(&text).1 * unit / 2.0;
                let size = size(style, &text, unit, left, 640.0, land.as_ref());
                let back = Back::new(&wall, style, unit, mid, top, 640.0);
                let begun = std::time::Instant::now();
                let (mut plate, x, y) = draw(&Clock { style, text: &text, unit, left, top, scale: 1.0, ink: [255.0; 3], other: [60.0, 160.0, 255.0], alpha: 1.0 }, &size, &back, land.as_ref()).unwrap();
                println!("{n} {style} {:?} tall {} land {}", begun.elapsed(), size.h, land.is_some());
                // A part of the screen, 800 by 880.
                let mut view = wall.view([560.0, 40.0, 800.0, 880.0], 800, 880);
                let (pw, ph) = (plate.width, plate.height);
                for (i, p) in plate.pixels().iter().enumerate() {
                    let (px, py) = (x + i as i32 % pw - 560, y + i as i32 / pw - 40);
                    if (0..800).contains(&px) && (0..880).contains(&py) && ph > 0 {
                        let to = &mut view.pixels[(py * 800 + px) as usize];
                        *to = std::array::from_fn(|c| p[c] as f32 + to[c] * (1.0 - p[3] as f32 / 255.0));
                    }
                }
                let all: Vec<u8> = view.pixels.iter().flat_map(|c| [c[0] as u8, c[1] as u8, c[2] as u8, 255]).collect();
                std::fs::write(format!("{}/art-{n}-{style}.bin", std::env::var("GB_OUT").unwrap()), all).unwrap();
            }
        }
    }
}
