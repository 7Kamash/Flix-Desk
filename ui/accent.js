// The color of the program. The ready-made ones are in style.css and
// notch.css; what goes with a color of the person's own is worked out here,
// so that words on it can be read and it is seen on the dark window.

const toHsl = ([r, g, b]) => {
  [r, g, b] = [r / 255, g / 255, b / 255];
  const top = Math.max(r, g, b), low = Math.min(r, g, b), d = top - low, l = (top + low) / 2;
  const h = !d ? 0 : top === r ? (g - b) / d % 6 : top === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [(h * 60 + 360) % 360, d ? d / (1 - Math.abs(2 * l - 1)) : 0, l];
};
const toRgb = (h, s, l) => [0, 8, 4].map(n => { const k = (n + h / 30) % 12; return Math.round(255 * (l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1)))); });
/// How bright a color is to the eye, from 0 to 1.
const brightness = rgb => rgb.map(v => (v /= 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4).reduce((a, v, i) => a + v * [.2126, .7152, .0722][i], 0);

function accentParts(hex) {
  let [h, s, l] = toHsl([1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)));
  const at = l => brightness(toRgb(h, s, l));
  while (at(l) < .13 && l < .95) l += .01;
  while (at(l) > .55 && l > .05) l -= .01;
  let light = Math.min(.9, l + .15);
  while (at(light) > .72 && light > l) light -= .01;
  const dark = at(l) > .36, warm = h < 70 || h > 320, sky = (by, l) => toRgb((h + (warm ? -by : by * .4) + 360) % 360, s * .6, l);
  return { '--a': toRgb(h, s, l), '--a2': toRgb(h, s, light), '--high': toRgb(h, s, Math.min(light, l + .09)), '--low': toRgb(h, s, l * .74), '--pale': toRgb(h, s, .88),
    '--on': dark ? toRgb(h, s * .8, .08) : [255, 255, 255], '--ink': dark ? toRgb(h, s, .85) : toRgb(h, s, .16), '--sky': sky(45, .3), '--sky-2': sky(80, .2), '--turn': Math.round(h - 29) + 'deg', '--full': Math.min(1, s * 1.15).toFixed(2) };
}
/// Gives `root` the color. In the window --a, --a2, --ink and the sky are
/// numbers, for a transparency beside them; Notchi has only --a and --a2, as
/// colors.
function accentOn(root, accent, notch) {
  const own = /^#[\da-f]{6}$/i.test(accent) ? accentParts(accent) : null, numbers = ['--a', '--a2', '--ink', '--sky', '--sky-2'];
  root.dataset.accent = own ? 'own' : accent;
  for (const k of ['--a', '--a2', ...notch ? [] : ['--high', '--low', '--pale', '--on', '--ink', '--sky', '--sky-2', '--turn', '--full']]) {
    const v = own?.[k];
    if (!v) root.style.removeProperty(k);
    else root.style.setProperty(k, typeof v === 'string' ? v : !notch && numbers.includes(k) ? v.join(' ') : `rgb(${v.join(' ')})`);
  }
}
