// The glass clock. Its numbers are cut from the wallpaper itself, as tall as
// the sky behind them: they reach down to the mountains, the trees or the
// roofs, and stand behind them. In the wavy look each number has a height of
// its own and ends above the land, so that nothing of it is hidden. Drawn once
// a minute, so it costs nothing at rest.
(() => {
  const clamp = (v, a, b) => v < a ? a : v > b ? b : v, PI = Math.PI;
  const smooth = (a, b, v) => { const t = clamp((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
  const sheet = (w, h) => { const c = document.createElement('canvas'); c.width = Math.max(1, Math.round(w)); c.height = Math.max(1, Math.round(h)); return c; };
  const pen = c => c.getContext('2d', { willReadFrequently: true });

  // ================= the numbers =================
  // For a number one wide. Lines are [x1, y1, x2, y2], arcs [x, y, radius, from, to].
  const S = .31, GAP = .2, DOT_GAP = .34, LEAST = 1.7, READ = 1.02;
  function strokes(n, h) {
    const l = S / 2, r = (1 - S) / 2, R = 1 - l, c = .5, T = l, B = h - l, M = T + Math.min(2.35 * r, (B - T) / 2);
    const top = [c, T + r, r, PI, 2 * PI], bottom = [c, B - r, r, 0, PI], hook = [c, B - r, r, 0, PI * .96];
    switch (n) {
      case 0: return [[top, [R, T + r, R, B - r], bottom, [l, B - r, l, T + r]]];
      case 1: return [[[.62, T, .62, B], [.62, T, l, T + .47]]];
      case 2: return [[top, [R, T + r, R, T + 2 * r], [R, T + 2 * r, l, B], [l, B, R, B]]];
      case 3: return [[top, [R, T + r, R, M - r], [c, M - r, r, 0, PI / 2]], [[c, M + r, r, PI * 1.5, 2 * PI], [R, M + r, R, B - r], hook]];
      case 4: return [[[.7, T, l, M + r * .5], [l, M + r * .5, .7, M + r * .5], [.7, T, .7, B]]];
      case 5: return [[[R - .03, T, l, T], [l, T, l, T + r * 1.7]], [[c, T + r * 2.2, r, PI * 1.12, 2 * PI], [R, T + r * 2.2, R, B - r], hook]];
      case 6: return [[top, [l, T + r, l, B - r], bottom, [R, B - r, R, M + r * .6], [c, M + r * .6, r, PI, 2 * PI]]];
      case 7: return [[[l, T, R, T], [R, T, R, T + r * .7], [R, T + r * .7, .36, B]]];
      case 8: return [[top, [R, T + r, R, M - r], [c, M - r, r, 0, PI], [l, M - r, l, T + r]], [[c, M + r, r, PI, 2 * PI], [R, M + r, R, B - r], bottom, [l, B - r, l, M + r]]];
      default: return [[top, [l, T + r, l, M - r * .4], [R, T + r, R, B - r], hook, [c, M - r * .4, r, 0, PI]]];
    }
  }
  /// Where each number stands. The dot between hours and minutes is a number of its own.
  function row(text) {
    let x = 0; const list = [];
    for (const c of text) {
      const w = c === ':' ? S : c === '1' ? .62 + S / 2 : c === '4' ? .7 + S / 2 : 1;
      if (list.length) x += c === ':' || list.at(-1).c === ':' ? DOT_GAP : GAP;
      list.push({ c, x, w }); x += w;
    }
    return { list, width: x };
  }
  function far(p, x, y) {
    if (p.length === 4) {
      const [a, b, c, d] = p, u = c - a, v = d - b, t = clamp(((x - a) * u + (y - b) * v) / (u * u + v * v || 1), 0, 1);
      return Math.sqrt((x - a - u * t) ** 2 + (y - b - v * t) ** 2);
    }
    const [a, b, r, from, to] = p; let g = Math.atan2(y - b, x - a);
    while (g < from) g += 2 * PI;
    if (g <= to) return Math.abs(Math.sqrt((x - a) ** 2 + (y - b) ** 2) - r);
    return Math.min(Math.hypot(x - a - r * Math.cos(from), y - b - r * Math.sin(from)), Math.hypot(x - a - r * Math.cos(to), y - b - r * Math.sin(to)));
  }
  /// How far each pixel is from the edge of the numbers: less than nothing is
  /// inside. each: how tall every one of them is, if they are not all `h`.
  function field(text, unit, h, each, pad, W, H) {
    // Large numbers are measured at every other pixel, what is between follows from that.
    if (unit > 70) {
      const w = (W >> 1) + 2, half = field.at(text, unit / 2, h / 2, each?.map(v => v / 2), pad / 2, w, (H >> 1) + 2), all = new Float32Array(W * H);
      for (let y = 0; y < H; y++) {
        const v = Math.max(0, y / 2 - .25), q = v | 0, fy = v - q;
        for (let x = 0; x < W; x++) { const u = Math.max(0, x / 2 - .25), p = u | 0, fx = u - p, i = q * w + p; all[y * W + x] = 2 * ((half[i] * (1 - fx) + half[i + 1] * fx) * (1 - fy) + (half[i + w] * (1 - fx) + half[i + w + 1] * fx) * fy); }
      }
      return all;
    }
    return field.at(text, unit, h, each, pad, W, H);
  }
  field.at = (text, unit, h, each, pad, W, H) => {
    const out = new Float32Array(W * H).fill(unit), reach = pad / unit;
    for (const [n, { c, x, w }] of row(text).list.entries()) {
      const tall = (each ? each[n] : h) / unit, parts = c === ':' ? [[[S / 2, Math.min(tall * .5, 1.45), S / 2, Math.min(tall * .5, 1.45) + .001]]] : strokes(+c, tall);
      const x0 = Math.max(0, Math.floor((x - reach) * unit + pad)), x1 = Math.min(W, Math.ceil((x + w + reach) * unit + pad));
      for (let py = 0; py < H; py++) for (let px = x0; px < x1; px++) {
        const u = (px + .5 - pad) / unit - x, v = (py + .5 - pad) / unit; let d = 9;
        for (const part of parts) {
          let e = 9;
          for (const p of part) e = Math.min(e, far(p, u, v));
          // Where two strokes meet they flow into each other.
          const k = .15, m = Math.max(0, k - Math.abs(d - e)) / k;
          d = Math.min(d, e) - (parts.length > 1 ? m * m * k / 4 : 0);
        }
        const i = py * W + px, s = (d - S / 2) * unit;
        if (s < out[i]) out[i] = s;
      }
    }
    return out;
  };

  // ================= where the sky ends =================
  /// Solves a small system of equations (the smooth colors of the sky).
  function solve(A, b) {
    const n = b.length;
    for (let i = 0; i < n; i++) {
      let p = i; for (let j = i + 1; j < n; j++) if (Math.abs(A[j][i]) > Math.abs(A[p][i])) p = j;
      [A[i], A[p]] = [A[p], A[i]]; [b[i], b[p]] = [b[p], b[i]];
      const d = A[i][i] || 1e-9;
      for (let j = i + 1; j < n; j++) { const f = A[j][i] / d; if (f) { for (let k = i; k < n; k++) A[j][k] -= f * A[i][k]; b[j] -= f * b[i]; } }
    }
    for (let i = n - 1; i >= 0; i--) { for (let k = i + 1; k < n; k++) b[i] -= A[i][k] * b[k]; b[i] /= A[i][i] || 1e-9; }
    return b;
  }
  /// For each column of a picture, the row where the sky ends and the land
  /// begins; null for a picture without the two. The sky is smooth, its colors
  /// change slowly; the land has other colors or is rougher.
  function skyline(image) {
    const { width: W, height: H, data } = image, N = W * H, ch = [0, 1, 2].map(() => new Float32Array(N)), rough = new Float32Array(N), edge = new Float32Array(N);
    for (let i = 0; i < N; i++) { const r = data[i * 4] / 255, g = data[i * 4 + 1] / 255, b = data[i * 4 + 2] / 255; ch[0][i] = .299 * r + .587 * g + .114 * b; ch[1][i] = (r - b) * .6; ch[2][i] = (g - (r + b) / 2) * .8; }
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
      const i = y * W + x, l = y * W + Math.max(0, x - 1), r = y * W + Math.min(W - 1, x + 1), u = Math.max(0, y - 1) * W + x, d = Math.min(H - 1, y + 1) * W + x;
      let g = 0, down = 0; for (const c of ch) { g += (c[r] - c[l]) ** 2 + (c[d] - c[u]) ** 2; down += (c[d] - c[u]) ** 2; }
      rough[i] = Math.log(Math.sqrt(g) + .004); edge[i] = Math.sqrt(down);
    }
    const terms = i => { const x = (i % W) / W - .5, y = Math.floor(i / W) / H; return [1, x, y, x * x, x * y, y * y]; };
    const step = Math.max(1, Math.round(Math.sqrt(N / 9000)));
    const some = []; for (let y = 0; y < H; y += step) for (let x = 0; x < W; x += step) some.push(y * W + x);

    /// A sun or a moon is in the sky: a bright, smooth bump goes from the line.
    const sun = line => {
      // Water that mirrors the sky is not the sky: where the line falls out of the picture, it goes on as beside it.
      for (let a = 0; a < W; a++) {
        if (line[a] < H * .97) continue;
        let b = a; while (b < W && line[b] >= H * .97) b++;
        if (b - a < W * .6) { const l = a ? line[a - 1] : line[b], r = b < W ? line[b] : l; for (let x = a; x < b; x++) line[x] = l + (r - l) * (x - a + 1) / (b - a + 1); }
        a = b;
      }
      for (let a = 1; a < W; a++) {
        if (line[a - 1] - line[a] < H * .03) continue;
        let b = a; while (b < W && b - a < W * .3 && line[b] < line[a - 1] - H * .03) b++;
        if (b >= W || b - a >= W * .3) continue;
        let over = 0, under = 0, n = 0, m = 0, rise = 0;
        for (let x = a; x < b; x++) {
          for (let y = Math.max(0, Math.round(line[x] - H * .06)); y < line[x] - 2; y++) over += ch[0][y * W + x], n++;
          for (let y = Math.round(line[x]) + 2; y < line[a - 1]; y++) under += ch[0][y * W + x], rise += edge[y * W + x], m++;
        }
        if (n && m && under / m > over / n + .04 && rise / m < .05) for (let x = a; x < b; x++) line[x] = line[a - 1] + (line[b] - line[a - 1]) * (x - a + 1) / (b - a + 1);
        a = b;
      }
    };
    let best = null;
    for (const start of [.3, .5, .7, 'edges']) {
      let line = new Float32Array(W).fill(typeof start === 'number' ? start * H : H * .9);
      if (start === 'edges') {
        const all = Float32Array.from(edge).sort(), cut = Math.max(.05, all[Math.floor(N * .9)]);
        for (let x = 0; x < W; x++) for (let y = 2; y < H; y++) if (edge[y * W + x] > cut) { line[x] = y; break; }
      }
      let cost = Infinity;
      for (let turn = 0; turn < 5; turn++) {
        const sky = [], land = [];
        for (const i of some) (Math.floor(i / W) < line[i % W] ? sky : land).push(i);
        if (sky.length < 40 || land.length < 40) break;
        // the sky: one smooth surface of color, without what sticks out of it
        const fit = ch.map(c => {
          let k = null, dev = 1;
          for (let again = 0; again < 3; again++) {
            const A = Array.from({ length: 6 }, () => new Array(6).fill(0)), b = new Array(6).fill(0);
            let sum = 0, n = 0;
            for (const i of sky) {
              const t = terms(i), e = k ? c[i] - t.reduce((s, v, j) => s + v * k[j], 0) : 0, w = k ? 1 / (1 + (e / (dev * 1.5)) ** 2) : 1;
              if (k) { sum += w * e * e; n += w; }
              for (let p = 0; p < 6; p++) { b[p] += w * t[p] * c[i]; for (let q = 0; q < 6; q++) A[p][q] += w * t[p] * t[q]; }
            }
            for (let p = 0; p < 6; p++) A[p][p] += 1e-3;
            if (k) dev = Math.max(.012, Math.sqrt(sum / n));
            else dev = .08;
            k = solve(A, b);
          }
          return { k, dev };
        });
        // the land: a few colors
        let mids = Array.from({ length: 5 }, (_, j) => ch.map(c => c[land[Math.floor((j + .5) * land.length / 5)]])), spread = mids.map(() => .1), share = mids.map(() => .2);
        for (let again = 0; again < 5; again++) {
          const sum = mids.map(() => [0, 0, 0, 0, 0]);
          for (const i of land) {
            let m = 0, near = Infinity; mids.forEach((q, j) => { const d = (ch[0][i] - q[0]) ** 2 + (ch[1][i] - q[1]) ** 2 + (ch[2][i] - q[2]) ** 2; if (d < near) near = d, m = j; });
            const q = sum[m]; q[0] += ch[0][i]; q[1] += ch[1][i]; q[2] += ch[2][i]; q[3] += near; q[4]++;
          }
          mids = mids.map((m, j) => sum[j][4] ? [0, 1, 2].map(k => sum[j][k] / sum[j][4]) : m);
          spread = sum.map(q => Math.max(.02, Math.sqrt(q[3] / Math.max(1, q[4]) / 3))); share = sum.map(q => Math.max(.01, q[4] / land.length));
        }
        const feel = list => { let m = 0, v = 0; for (const i of list) m += rough[i]; m /= list.length; for (const i of list) v += (rough[i] - m) ** 2; return [m, Math.max(.35, Math.sqrt(v / list.length))]; };
        const [ms, vs] = feel(sky), [ml, vl] = feel(land);

        // the line that parts them best, not jumping without a reason
        const gain = new Float32Array(N);
        for (let i = 0; i < N; i++) {
          const x = (i % W) / W - .5, y = Math.floor(i / W) / H; let s = 0;
          for (let j = 0; j < 3; j++) { const { k, dev } = fit[j], e = (ch[j][i] - k[0] - k[1] * x - k[2] * y - k[3] * x * x - k[4] * x * y - k[5] * y * y) / dev; s += e * e / 2 + Math.log(dev); }
          let g = 1e-9; for (let j = 0; j < 5; j++) { const v = spread[j], q = mids[j]; g += share[j] * Math.exp(-((ch[0][i] - q[0]) ** 2 + (ch[1][i] - q[1]) ** 2 + (ch[2][i] - q[2]) ** 2) / (2 * v * v)) / (v * v * v); }
          const a = (rough[i] - ms) / vs, b = (rough[i] - ml) / vl;
          gain[i] = clamp(s + Math.log(g), -5, 5) + .6 * clamp(a * a / 2 + Math.log(vs) - b * b / 2 - Math.log(vl), -3, 3);
        }
        const from = Array.from({ length: W }, () => new Int16Array(H + 1)); let was = new Float32Array(H + 1);
        const slope = H * .012, jump = H * .3;
        for (let x = 0; x < W; x++) {
          const now = new Float32Array(H + 1), back = from[x]; let low = 0;
          if (x) {
            const near = Int16Array.from({ length: H + 1 }, (_, y) => y), v = was.slice(); let all = 0;
            for (let y = 1; y <= H; y++) { if (was[y] < was[all]) all = y; if (v[y - 1] + slope < v[y]) v[y] = v[y - 1] + slope, near[y] = near[y - 1]; }
            for (let y = H - 1; y >= 0; y--) if (v[y + 1] + slope < v[y]) v[y] = v[y + 1] + slope, near[y] = near[y + 1];
            for (let y = 0; y <= H; y++) { const far = was[all] + jump; if (far < v[y]) v[y] = far, near[y] = all; now[y] = v[y]; back[y] = near[y]; }
          }
          let sum = 0;
          for (let y = 0; y <= H; y++) { now[y] += sum - (y && y < H ? 26 * Math.min(.35, edge[y * W + x]) : 0); if (y < H) sum += gain[y * W + x]; }
          was = now;
        }
        let y = 0; for (let k = 1; k <= H; k++) if (was[k] < was[y]) y = k;
        const next = new Float32Array(W), value = was[y] / N;
        for (let x = W - 1; x >= 0; x--) { next[x] = y; y = from[x][y]; }
        const moved = next.reduce((s, v, x) => s + Math.abs(v - line[x]), 0) / W;
        line = next; cost = value;
        if (moved < .4) break;
      }
      if (cost === Infinity) continue;
      // How different is it above and below the line, and how calm is the sky?
      let diff = 0, n = 0, calm = 0, m = 0; const t = Math.max(3, Math.round(H * .05));
      for (let x = 0; x < W; x++) {
        const y = Math.round(line[x]);
        for (let k = 0; k < y; k += 3) calm += Math.exp(rough[k * W + x]) - .004, m++;
        if (y < t || y > H - t) continue;
        let d = 0; for (const c of ch) { let a = 0, b = 0; for (let k = 1; k <= t; k++) a += c[(y - k) * W + x], b += c[Math.min(H - 1, y + k - 1) * W + x]; d += ((a - b) / t) ** 2; }
        diff += Math.sqrt(d); n++;
      }
      sun(line);
      const found = { line, cost, diff: n ? diff / n : 0, calm: m ? calm / m : 1, wide: n / W };
      if (!best || quality(found) > quality(best)) best = found;
    }
    return best && best.wide > .35 && best.diff > .05 && best.diff > best.calm * 1.6 ? best : best && Object.assign(best, { none: true });
  }
  const quality = f => f.diff * Math.min(1, f.wide * 1.4) / (f.calm + .02);

  /// How much of the sky each pixel has near the line: a branch or a rock is
  /// not a straight cut. `line` is in the picture's rows.
  function matte(image, line, t) {
    const { width: W, height: H, data } = image, see = new Float32Array(W * H), far = t * 5;
    for (let x = 0; x < W; x++) {
      const y = line[x], a = [0, 0, 0], b = [0, 0, 0]; let n = 0, m = 0;
      // the colors of the sky above, and of the land below, around this column
      for (let k = -2; k <= 2; k++) {
        const c = clamp(x + k * t, 0, W - 1), e = line[c];
        for (let q = t; q < far; q += 2) {
          const u = Math.round(e - q), v = Math.round(e + q);
          if (u >= 0) { const i = (u * W + c) * 4; a[0] += data[i]; a[1] += data[i + 1]; a[2] += data[i + 2]; n++; }
          if (v < H) { const i = (v * W + c) * 4; b[0] += data[i]; b[1] += data[i + 1]; b[2] += data[i + 2]; m++; }
        }
      }
      const s = a.map(v => v / (n || 1)), g = b.map(v => v / (m || 1)), d = s.map((v, j) => v - g[j]), size = d[0] ** 2 + d[1] ** 2 + d[2] ** 2;
      const sure = n && m ? smooth(300, 1500, size) : 0;
      for (let k = 0; k < H; k++) {
        const i = k * W + x, away = (k + .5 - y) / t, cut = clamp(.5 - (k + .5 - y) / (1.5 + (1 - sure) * t * 2.2), 0, 1);
        if (away < -2.5) { see[i] = 1; continue; }
        if (away > 2.5) break;
        const p = i * 4, like = smooth(.3, .75, ((data[p] - g[0]) * d[0] + (data[p + 1] - g[1]) * d[1] + (data[p + 2] - g[2]) * d[2]) / (size || 1));
        // Close to the line the color says it, further away the line does.
        const w = sure * (1 - smooth(1, 2.5, Math.abs(away)));
        see[i] = like * w + cut * (1 - w);
      }
    }
    return see;
  }

  // ================= the glass =================
  /// Paints the numbers. back: the wallpaper behind the sheet, soft; see: how
  /// much of each pixel is free (null for all); ink: the color of the glass.
  function paint(canvas, { text, unit, h, each, pad, back, see, ink, dpr = 1 }) {
    const W = back.width, H = back.height, d = field(text, unit, h, each, pad, W, H), B = back.data, s = S * unit;
    canvas.width = W; canvas.height = H;
    const x2d = canvas.getContext('2d'), out = x2d.createImageData(W, H), O = out.data;
    const half = s / 2, bend = s * .62, line = 1.05 * dpr, sx = Math.round(1.2 * dpr), sy = Math.round(4 * dpr), soft = 10 * dpr;
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
      const i = y * W + x, free = see ? see[i] : 1;
      if (free <= 0) continue;
      const e = d[i], cover = clamp(.5 - e, 0, 1);
      // the shadow on the sky, away from the light
      const j = Math.max(0, y - sy) * W + Math.max(0, x - sx), dark = e < soft * 2 ? .26 * (1 - smooth(-soft * .5, soft, d[j])) : 0;
      if (!cover && dark < .004) continue;
      let r = 0, g = 0, b = 0;
      if (cover) {
        const l = d[y * W + Math.max(0, x - 1)], q = d[y * W + Math.min(W - 1, x + 1)], u = d[Math.max(0, y - 1) * W + x], v = d[Math.min(H - 1, y + 1) * W + x];
        let nx = q - l, ny = v - u; const n = Math.sqrt(nx * nx + ny * ny) || 1; nx /= n; ny /= n;
        // A line of glass is round, highest in its middle: t is how far in, flat how level it is there.
        const deep = Math.max(0, -e), t = clamp(deep / half, 0, 1), side = 1 - t, flat = Math.sqrt(1 - side * side * .96), edge = side * side * side;
        // It shows the wallpaper from beside it, as a lens does, each color a little differently.
        const at = (c, by) => {
          const px = clamp(x + nx * by, 0, W - 1.01), py = clamp(y + ny * by, 0, H - 1.01), ix = px | 0, iy = py | 0, fx = px - ix, fy = py - iy, p = (iy * W + ix) * 4 + c, w = W * 4;
          return (B[p] * (1 - fx) + B[p + 4] * fx) * (1 - fy) + (B[p + w] * (1 - fx) + B[p + w + 4] * fx) * fy;
        };
        const by = bend * edge;
        r = at(0, by * 1.14); g = at(1, by); b = at(2, by * .88);
        const light = (.299 * r + .587 * g + .114 * b) / 255, bright = smooth(.55, .95, light), lift = 1.05 + .1 * (1 - bright), gray = light * 255;
        r = (gray + (r - gray) * 1.22) * lift; g = (gray + (g - gray) * 1.22) * lift; b = (gray + (b - gray) * 1.22) * lift;
        const lit = -(nx * .45 + ny * .893), rim = Math.exp(-((deep - line * .75) ** 2) / (line * line * .8));
        // The light runs along each line, on the side that faces it.
        const shine = Math.max(0, -nx * side * .4 - ny * side * .62 + flat * .675) ** 22;
        const shade = clamp(edge * Math.max(0, -lit) * .2 + Math.exp(-((deep - line * 3) ** 2) / (line * line * 2.2)) * (.05 + .16 * bright) + bright * (.05 + .16 * side), 0, .6);
        const glow = clamp(.13 + .05 * (1 - bright) + edge * (.1 + .14 * Math.max(0, lit)) + shine * .3 + rim * (.24 + .66 * Math.max(0, lit) ** 1.3 + .4 * Math.max(0, -lit) ** 2), 0, .97);
        const z = 1 - shade; r *= z; g *= z; b *= z;
        r += (ink[0] - r) * glow; g += (ink[1] - g) * glow; b += (ink[2] - b) * glow;
      }
      const a = cover + dark * (1 - cover), o = i * 4;
      O[o] = r * cover / a; O[o + 1] = g * cover / a; O[o + 2] = b * cover / a; O[o + 3] = a * free * 255;
    }
    x2d.putImageData(out, 0, 0);
  }

  // ================= the numbers in their place =================
  /// A piece of the desktop as the wallpaper shows it. wall: { image, x, y, w, h, repeat, color }.
  function view(wall, x, y, w, h, k, blur = 0) {
    const c = sheet(w * k, h * k), p = pen(c);
    p.fillStyle = wall.color || '#000'; p.fillRect(0, 0, c.width, c.height);
    if (!wall.image) return p.getImageData(0, 0, c.width, c.height);
    p.imageSmoothingQuality = 'high'; if (blur) p.filter = `blur(${blur * k}px)`;
    const put = (a, b) => p.drawImage(wall.image, (a - x) * k, (b - y) * k, wall.w * k, wall.h * k);
    if (wall.repeat) for (let a = wall.x; a < x + w; a += wall.w) for (let b = wall.y; b < y + h; b += wall.h) put(a, b);
    else put(wall.x, wall.y);
    return p.getImageData(0, 0, c.width, c.height);
  }
  /// The land behind a clock in the middle of `mid`, for any time it may show.
  /// o: { wall, unit, mid, top, height }, all in the page's pixels.
  function land({ wall, unit, mid, top, height }) {
    const w = unit * 6.2, h = height - top, k = Math.min(1, 200 / h, 320 / w);
    if (!wall.image || h < unit * 2) return null;
    const found = skyline(view(wall, mid - w / 2, top, w, h, k));
    return found && !found.none ? { line: found.line, k, x: mid - w / 2 } : null;
  }
  /// How tall the numbers are on that land. A land that would hide more than one of them stays behind them.
  function fit(text, unit, left, room, ground) {
    const plain = { h: Math.min(room, unit * 2.2), ground: null }; if (!ground) return plain;
    const { line, k, x } = ground, ends = row(text).list.filter(n => n.c !== ':').map(n => {
      const a = Math.max(0, Math.floor((left - x + n.x * unit) * k)), b = Math.ceil((left - x + (n.x + n.w) * unit) * k), part = [...line.slice(a, b)].sort((p, q) => p - q);
      return (part[Math.floor(part.length * .75)] ?? 0) / k;
    });
    if (ends.filter(e => e < unit * 1.5).length > 1) return plain;
    return { h: Math.min(room, unit * 5.4, Math.max(unit * LEAST, Math.max(...ends) + unit * .3)), ground };
  }
  /// The same for numbers that end above the land, each where the land begins
  /// below it. Where that is too high a number is over it, and all there.
  function drape(text, unit, left, room, ground) {
    const { list } = row(text), last = list.length - 1, most = Math.min(room, unit * 4.6);
    const each = list.map((n, i) => {
      if (n.c === ':') return 0;
      // Without a land they stand like an arch.
      let end = unit * (i && i < last ? 2 : 2.3);
      if (ground) {
        const { line, k, x } = ground, part = [...line.slice(Math.max(0, Math.floor((left - x + n.x * unit) * k)), Math.ceil((left - x + (n.x + n.w) * unit) * k))].sort((p, q) => p - q);
        // A single branch doesn't count.
        end = (part[Math.floor(part.length * .08)] ?? 0) / k - unit * .1;
      }
      return clamp(end, unit * LEAST, most);
    });
    // They stay one family: none is much taller than the shortest.
    const tall = Math.min(...each.filter(Boolean)) * 1.6;
    each.forEach((v, i) => each[i] = Math.min(v, tall));
    list.forEach((n, i) => { if (n.c === ':') each[i] = Math.min(each[i - 1], each[i + 1]); });
    return { h: Math.max(...each), each };
  }
  /// Draws the clock as fit() or drape() measured it. The sheet is `pad` larger on each side.
  function draw(canvas, o, { h, ground, each }, pad) {
    const { width } = row(o.text), d = o.dpr, w = width * o.unit + pad * 2, tall = h + pad * 2, x = o.left - pad, y = o.top - pad;
    let see = null;
    if (ground) {
      const { line, k, x: x0 } = ground;
      const sharp = view(o.wall, x, y, w, tall, d), W = sharp.width, H = sharp.height;
      const at = Float32Array.from({ length: W }, (_, i) => { const c = clamp((x + (i + .5) / d - x0) * k - .5, 0, line.length - 1.001), j = c | 0, a = line[j], b = line[j + 1], v = Math.abs(a - b) > 6 ? (c - j < .5 ? a : b) : a + (b - a) * (c - j); return (v / k + pad) * d; });
      see = matte(sharp, at, Math.max(3, Math.round(1.6 / k * d)));
      // What makes a number readable is always there, also in front of a mountain.
      for (let q = 0; q < H; q++) { const keep = 1 - smooth(READ * o.unit, (READ + .4) * o.unit, q / d - pad); if (keep > 0) for (let p = 0; p < W; p++) { const i = q * W + p; if (see[i] < keep) see[i] = keep; } }
    }
    paint(canvas, { text: o.text, unit: o.unit * d, h: h * d, each: each?.map(v => v * d), pad: pad * d, back: view(o.wall, x, y, w, tall, d, o.unit * .03), see, ink: o.ink, dpr: d });
  }

  /// For the panel's gallery, which has no wallpaper behind it: an evening over the hills.
  function sample(el, text, ink, wavy) {
    if (el.dataset.of === text + ink) return;
    el.dataset.of = text + ink;
    const w = 230, h = 116, k = 2, scene = sheet(w * k, h * k), p = pen(scene), sky = p.createLinearGradient(0, 0, 0, h * k);
    [[0, '#2c66b8'], [.45, '#8fa9d8'], [.72, '#f2b894']].forEach(s => sky.addColorStop(...s)); p.fillStyle = sky; p.fillRect(0, 0, w * k, h * k);
    for (const [base, high, long, at, color] of [[86, 9, 47, 1, '#7a4a45'], [97, 7, 33, 2.4, '#4a2a2c'], [108, 5, 61, .3, '#d09a68']]) {
      p.fillStyle = color; p.beginPath(); p.moveTo(0, h * k);
      for (let x = 0; x <= w; x += 2) p.lineTo(x * k, (base - high * Math.sin(x / long + at) - high * .3 * Math.sin(x / long * 3.7 + at)) * k);
      p.lineTo(w * k, h * k); p.fill();
    }
    const unit = 24, wall = { image: scene, x: 0, y: 0, w, h }, left = (w - row(text).width * unit) / 2, top = 14, pad = 5, numbers = sheet(1, 1);
    const x0 = w / 2 - unit * 3, line = Float32Array.from({ length: unit * 6 }, (_, i) => 86 - 9 * Math.sin((x0 + i) / 47 + 1) - 2.7 * Math.sin((x0 + i) / 47 * 3.7 + 1) - top);
    draw(numbers, { wall, text, unit, left, top, dpr: k, ink }, (wavy ? drape : fit)(text, unit, left, 90, { line, k: 1, x: x0 }), pad);
    p.drawImage(numbers, Math.round((left - pad) * k), (top - pad) * k);
    el.replaceChildren(scene);
  }

  globalThis.DeskGlass = { row, land, fit, drape, draw, sample, LEAST };
})();
