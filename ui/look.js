// The color, the font and the weight that every page takes from the settings:
// for the window, the desktop, the control center and Notchi.
globalThis.Look = (() => {
  const isHex = c => /^#[\da-f]{6}$/i.test(c ?? '');
  const parts = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
  const mix = (a, b, much) => a.map((v, i) => Math.round(v + (b[i] - v) * much));
  const hex = c => '#' + c.map(v => v.toString(16).padStart(2, '0')).join('');
  const bright = ([r, g, b]) => .299 * r + .587 * g + .114 * b > 150;
  const WHITE = [255, 255, 255], BLACK = [0, 0, 0], NIGHT = [18, 16, 30];

  /// How far the mark, which is orange, has to turn to be of this color.
  function turn([r, g, b]) {
    const most = Math.max(r, g, b), span = most - Math.min(r, g, b);
    if (!span) return 0;
    const hue = 60 * (most === r ? (g - b) / span : most === g ? 2 + (b - r) / span : 4 + (r - g) / span);
    return Math.round((hue - 29 + 360) % 360);
  }

  /// The names that the style sheets know, worked out from one color.
  function shades(own) {
    const c = parts(own), light = bright(c);
    return {
      '--a': c.join(' '), '--a2': mix(c, WHITE, .4).join(' '), '--high': hex(mix(c, WHITE, .25)), '--low': hex(mix(c, BLACK, .25)), '--pale': hex(mix(c, WHITE, .7)),
      '--on': light ? '#14161c' : '#fff', '--ink': (light ? WHITE : mix(c, BLACK, .65)).join(' '),
      '--sky': mix(c, NIGHT, .6).join(' '), '--sky-2': mix(c, NIGHT, .8).join(' '), '--turn': turn(c) + 'deg', '--sat': Math.max(...c) - Math.min(...c) < 16 ? 0 : 1,
    };
  }
  const NAMES = Object.keys(shades('#000000'));

  /// `accent` is one of the five names, or a color of the person's own.
  function accent(root, accent, notch) {
    const own = isHex(accent);
    root.dataset.accent = own ? 'own' : accent;
    // Notchi has the first two as whole colors, and an --ink of its own.
    const all = !own ? {} : notch ? { '--a': accent, '--a2': hex(mix(parts(accent), WHITE, .4)), '--on': bright(parts(accent)) ? '#14161c' : '#fff' } : shades(accent);
    for (const k of notch ? ['--a', '--a2', '--on'] : NAMES) k in all ? root.style.setProperty(k, all[k]) : root.style.removeProperty(k);
  }

  /// An empty font and a weight of 0 leave each page as it was drawn.
  function text(root, { font, weight } = {}) {
    font ? root.style.setProperty('--font', JSON.stringify(font)) : root.style.removeProperty('--font');
    weight ? root.style.setProperty('--weight', weight) : root.style.removeProperty('--weight');
    root.classList.toggle('weighted', !!weight);
  }
  return { isHex, accent, text };
})();
