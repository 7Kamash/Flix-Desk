//! Behind the hills, neon on the horizon, rays, a reflection, and paint that
//! runs down to the land.
use super::*;

/// White as this sky makes it: a little of its color, more towards the land.
fn sunlit(s: &Scene, x: usize, y: usize, more: f32) -> Dye {
    let low = smooth(-1.6 * s.unit, 0.0, y as f32 - s.line[x]);
    let sky = toned(s.far.pixels[y * s.w + x], 0.80, 1.5);
    mix(s.ink, sky, (0.10 + 0.50 * low) * more)
}

/// Whole numbers that fade as they go down behind the land.
pub fn land(s: &Scene) -> Vec<Dot> {
    s.each_dot(|i, x, y| {
        let shade = s.shade(i, 0.30 * s.unit);
        let low = smooth(-1.1 * s.unit, 0.10 * s.unit, y as f32 - s.line[x]);
        // A little lighter where the light comes from.
        let (_, v) = s.out(x, y);
        let edge = (-v).max(0.0) * smooth(-0.05 * s.unit, 0.0, s.d[i]) * 0.25;
        let c = mix(sunlit(s, x, y, 1.0), [255.0; 3], edge);
        let (c, a) = over((c, s.cover(i) * (1.0 - 0.45 * low)), ([12.0, 6.0, 6.0], shade));
        (c, a * s.sky[i])
    })
}

/// A thin tube of light in the strongest color of the wallpaper. What is
/// before it is lit along its edge.
pub fn horizon(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let color = s.vivid;
    let shine = |far: f32| 0.50 * (-far / (0.10 * u)).exp() + 0.24 * (-far / (0.28 * u)).exp();
    // How much light comes to the edge of the land in each column.
    let lit: Vec<f32> = (0..s.w).map(|x| {
        (-4..=4).map(|k| {
            let px = x as f32 + k as f32 * 0.07 * u;
            let at = s.line[(px.max(0.0) as usize).min(s.w - 1)];
            if at >= s.h as f32 { 0.0 } else { shine((s.off(px, at) + s.half).max(0.0)) }
        }).sum::<f32>() / 9.0
    }).collect();
    s.each_dot(|i, x, y| {
        let far = (s.d[i] + s.half).max(0.0);
        // Nothing of it ends with the picture.
        let end = smooth(0.0, 0.25 * u, (x.min(s.w - 1 - x)).min(y).min(s.h - 1 - y) as f32);
        let core = smooth(0.050 * u, 0.030 * u, far);
        let hot = smooth(0.036 * u, 0.008 * u, far);
        let tube = (mix(color, [255.0; 3], 0.25 + 0.70 * hot), core);
        let glow = (mix(color, [255.0; 3], 0.10), (shine(far) * 1.05).min(0.85) * end);
        let dark = (times(s.far.pixels[i], 0.30), smooth(0.30, 0.75, s.light) * 0.55 * smooth(0.55 * u, 0.0, far) * end);
        let (c, a) = over(tube, over(glow, dark));
        let light = (c, a * s.sky[i]);
        if !s.land {
            return light;
        }
        let deep = y as f32 - s.line[x];
        let rim = lit[x] * (1.5 * (-(deep / (0.022 * u)).powi(2)).exp() + 0.95 * (-deep.max(0.0) / (0.20 * u)).exp()) * (1.0 - s.sky[i]) * end;
        over((mix(color, [255.0; 3], 0.30), rim.min(0.9)), light)
    })
}

/// Light that comes up from behind the land, and is weaker the higher it is.
pub fn beams(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    // Each column shines upwards.
    let mut rays = vec![0.0f32; s.w * s.h];
    let keep = (-1.0 / (0.20 * u)).exp();
    for x in 0..s.w {
        let mut now = 0.0;
        for y in (0..s.h).rev() {
            let i = y * s.w + x;
            now = now * keep + s.cover(i) * s.sky[i] * (1.0 - keep);
            rays[i] = now;
        }
    }
    let half = |x: usize| (s.line[x] as usize).min(s.h - 1);
    s.each_dot(|i, x, y| {
        let line = half(x);
        // The light of the place where the sky meets the land.
        let warm = toned(mix(s.far.pixels[line * s.w + x], s.vivid, 0.45), 0.84, 1.25);
        let up = ((s.line[x] - y as f32) / s.tall.max(1.0)).clamp(0.0, 1.0);
        let body = 0.97 - 0.62 * up.powf(0.8);
        let end = smooth(0.0, 0.2 * u, x.min(s.w - 1 - x).min(y) as f32);
        let edge = smooth(-0.022 * u, 0.0, s.d[i]) * (0.15 + 0.35 * up);
        let c = mix(mix(warm, s.ink, 0.35 + 0.35 * up), [255.0; 3], edge);
        let inside = (c, s.cover(i) * (body + edge).min(1.0));
        let around = (warm, (rays[i] * 0.85 + 0.26 * (-s.d[i].max(0.0) / (0.11 * u)).exp() * (1.0 - 0.7 * up)) * end);
        let (c, a) = over(inside, over(around, ([10.0, 6.0, 6.0], s.shade(i, 0.35 * u) * end)));
        let light = (c, a * s.sky[i]);
        if !s.land {
            return light;
        }
        // It falls over the edge of the land.
        let deep = y as f32 - s.line[x];
        let here = (0.5 - s.d[line.saturating_sub(2) * s.w + x] / (0.10 * u)).clamp(0.0, 1.0);
        let spill = here * (0.95 * (-(deep / (0.018 * u)).powi(2)).exp() + 0.40 * (-deep.max(0.0) / (0.16 * u)).exp()) * (1.0 - s.sky[i]);
        over((mix(warm, [255.0; 3], 0.35), spill), light)
    })
}

/// The numbers stand on still water, that shows them and the sky.
pub fn mirror(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let base = s.y + s.tall + 0.05 * u;
    let deepest = (s.h as f32 - base - 2.0).max(1.0);
    s.each_dot(|i, x, y| {
        let (px, py) = (x as f32, y as f32);
        let side = smooth(0.0, 0.68 * u, px.min(s.w as f32 - 1.0 - px));
        if py < base {
            let up = ((base - py) / s.tall).clamp(0.0, 1.0);
            let c = mix(s.ink, toned(s.far.pixels[i], 0.82, 1.5), 0.12 + 0.38 * (1.0 - up));
            let line = (mix(s.ink, s.vivid, 0.25), 0.70 * (1.0 - (base - py) / (0.016 * u).max(1.2)).clamp(0.0, 1.0) * side);
            return over(line, over((c, s.cover(i)), ([10.0, 6.0, 6.0], s.shade(i, 0.28 * u))));
        }
        let deep = ((py - base) / deepest).min(1.0);
        // Waves are wider and larger nearer to the one who looks.
        let wave = (0.006 + 0.050 * deep) * u;
        let swing = (cloud(px / (0.9 * u), (py - base) / (u * (0.045 + 0.06 * deep))) - 0.5) * 2.0;
        let (fx, fy) = (px + swing * wave, base - (py - base) / 0.86);
        let soft = 0.8 + 0.05 * u * deep;
        let shape = if fy > 0.0 { smooth(soft, -soft, s.off(fx, fy)) } else { 0.0 };
        let sky = s.soft.at(fx, fy.max(0.0));
        let water = (toned(sky, lightness(sky) * 0.82 + 0.02, 1.15), 0.62 * (1.0 - deep).powf(0.9) * side);
        let glint = smooth(0.62, 0.95, swing.abs()) * 0.16;
        let number = (mix(s.ink, toned(s.far.pixels[i], 0.75, 1.4), 0.30), shape * (0.66 * (1.0 - deep).powf(1.35) + glint * (1.0 - deep)));
        over(number, water)
    })
}

/// Thick paint in the colors of the sky. It runs down until it is on the land.
pub fn drip(s: &Scene) -> Vec<Dot> {
    let u = s.unit;
    let mut d = s.d.clone();
    let foot = s.y + s.tall;
    let near = |a: f32, b: f32, k: f32| { let m = (k - (a - b).abs()).max(0.0) / k; a.min(b) - m * m * k * 0.25 };
    for (n, (c, x, _)) in crate::numbers::row(s.text).0.into_iter().enumerate() {
        // Where paint gathers at the foot of each number.
        let from: &[f32] = match c { '0' | '6' | '8' => &[0.34, 0.68], '1' => &[0.62], '2' => &[0.24, 0.56, 0.84], '3' | '5' | '9' => &[0.42, 0.70], '4' => &[0.70], '7' => &[0.36], _ => &[] };
        for (j, at) in from.iter().enumerate() {
            let luck = chance(n as i32 * 7 + j as i32 * 3 + c as i32, 11);
            let px = s.x + (x + at) * u;
            let ground = s.line[(px.max(0.0) as usize).min(s.w - 1)];
            let long = (0.28 + 0.55 * luck) * u;
            let lands = s.land && ground > foot - 0.2 * u && (foot + long > ground || luck > 0.45) && ground < s.h as f32 - 0.12 * u;
            let (top, end) = (foot - 0.17 * u, if lands { ground.max(foot + 0.10 * u) } else { (foot + long).min(s.h as f32 - 0.12 * u) });
            let (wide, bulb) = ((0.040 + 0.022 * luck) * u, (0.062 + 0.026 * luck) * u);
            let (x0, x1) = ((px - 0.55 * u).max(0.0) as usize, ((px + 0.55 * u) as usize).min(s.w));
            for y in (top - 0.2 * u).max(0.0) as usize..((end + 0.40 * u) as usize).min(s.h) {
                for x in x0..x1 {
                    let (vx, vy) = (x as f32 + 0.5 - px, y as f32 + 0.5);
                    let t = ((vy - top) / (end - top)).clamp(0.0, 1.0);
                    let thick = wide * (1.25 - 0.45 * smooth(0.0, 0.5, t));
                    let mut e = vx.hypot(vy - vy.clamp(top, end)) - thick;
                    if lands {
                        // A puddle, flat on the land.
                        let (rx, ry) = ((0.17 + 0.12 * luck) * u, 0.040 * u);
                        let r = (vx / rx).hypot((vy - end) / ry);
                        let steep = (vx / (rx * rx)).hypot((vy - end) / (ry * ry)).max(1.0 / rx);
                        e = near(e, r * (r - 1.0) / steep, 0.09 * u);
                    } else {
                        e = near(e, (vx).hypot((vy - end) * 0.86) - bulb, 0.10 * u);
                    }
                    let i = y * s.w + x;
                    d[i] = near(d[i], e, 0.13 * u);
                }
            }
        }
    }
    let at = |x: f32, y: f32| d[(y.clamp(0.0, s.h as f32 - 1.0) as usize) * s.w + x.clamp(0.0, s.w as f32 - 1.0) as usize];
    let bottom = s.h as f32;
    let sample = |x: usize, y: f32| s.far.pixels[(y.clamp(0.0, bottom - 1.0) as usize) * s.w + x];
    s.each_dot(|i, x, y| {
        let (px, py) = (x as f32, y as f32);
        let cover = (0.5 - d[i]).clamp(0.0, 1.0);
        let fall = smooth(0.12 * u, -0.05 * u, at(px - 0.02 * u, py - 0.06 * u)) * 0.34;
        if cover == 0.0 {
            return ([14.0, 6.0, 10.0], fall);
        }
        let (gx, gy) = (at(px + 1.0, py) - at(px - 1.0, py), at(px, py + 1.0) - at(px, py - 1.0));
        let long = gx.hypot(gy).max(1e-4);
        let deep = (-d[i]).max(0.0);
        let side = 1.0 - (deep / s.half).clamp(0.0, 1.0);
        let (nx, ny, nz) = (gx / long * side, gy / long * side, (1.0 - side * side * 0.97).sqrt());
        // From the strongest color above to that of the sky just over the land.
        let down = ((py - s.y) / (foot + 0.5 * u - s.y)).clamp(0.0, 1.0);
        let high = toned(mix(s.vivid, s.ink, 0.08), if s.light < 0.5 { 0.70 } else { 0.56 }, 1.25);
        let low = toned(mix(sample(x, s.line[x] - 0.25 * u), s.vivid, 0.25), if s.light < 0.5 { 0.60 } else { 0.44 }, 1.9);
        let c = mix(high, low, smooth(0.0, 1.0, down));
        let light = (-nx * 0.42 - ny * 0.66 + nz * 0.62).max(0.0);
        let c = mix(times(c, 0.52 + 0.62 * light), [255.0; 3], (light.powi(26) * 0.85).min(1.0));
        // The sky above it is seen on its lower side again.
        let back = (ny * 0.9).max(0.0) * side * 0.35;
        over((mix(c, toned(sample(x, s.y), 0.7, 1.4), back), cover), ([14.0, 6.0, 10.0], fall))
    })
}
