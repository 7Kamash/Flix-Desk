// Choosing any color: a small card beside the button that was pressed. What it
// is for changes color while the pointer moves; a click anywhere else closes it.

/// Hue from 0 to 360, the rest from 0 to 1.
const fromHsv = (h, s, v) => [5, 3, 1].map(n => { const k = (n + h / 60) % 6; return Math.round(255 * (v - v * s * Math.max(0, Math.min(1, k, 4 - k)))); });
const toHsv = ([r, g, b]) => {
  [r, g, b] = [r / 255, g / 255, b / 255];
  const top = Math.max(r, g, b), d = top - Math.min(r, g, b);
  const h = !d ? 0 : top === r ? (g - b) / d : top === g ? 2 + (b - r) / d : 4 + (r - g) / d;
  return [(h * 60 + 360) % 360, top ? d / top : 0, top];
};
const rgbOf = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
const hexOf = rgb => '#' + rgb.map(n => n.toString(16).padStart(2, '0')).join('');

let pickerOpen;
const PIPETTE = '<svg viewBox="0 0 20 20"><path d="M14 4a2.3 2.3 0 0 1 3.2 3.2L14.8 9.6 11.6 6.4ZM10.3 5.2 16 10.9M12.3 7.3 4.5 15.1V17.5H6.9L14.7 9.7"/></svg>';

/// `set` is told each color, `done` that the card has closed after a change.
function pickColor(from, hex, set, done) {
  const again = pickerOpen?.from === from;
  pickerOpen?.close();
  if (again) return;
  let hsv = toHsv(rgbOf(hex)), touched = false, later = 0;
  const part = n => Math.max(0, Math.min(1, n));
  const field = h('div', { className: 'pk-field', tabIndex: 0, role: 'slider', ariaLabel: t('pk.field') }, h('i'));
  const bar = h('div', { className: 'pk-hue', tabIndex: 0, role: 'slider', ariaLabel: t('pk.hue') }, h('i'));
  const boxes = ['HEX', 'R', 'G', 'B'].map((name, i) => h('input', { ariaLabel: name, maxLength: i ? 3 : 7, spellcheck: false, inputMode: i ? 'numeric' : 'text' }));
  const drop = h('button', { className: 'pk-drop', title: t('pk.drop'), ariaLabel: t('pk.drop'), html: PIPETTE, hidden: !window.EyeDropper });
  const card = h('div', { className: 'picker', role: 'dialog', ariaLabel: t('pk'), dir: 'ltr' }, field, h('div', { className: 'pk-middle' }, drop, h('b'), bar),
    h('div', { className: 'pk-boxes' }, ...boxes.map((b, i) => h('label', {}, b, h('span', { textContent: ['HEX', 'R', 'G', 'B'][i] })))));

  const draw = typing => {
    const rgb = fromHsv(...hsv), now = hexOf(rgb), [hue, s, v] = hsv;
    card.style.cssText += `;--hue:${hexOf(fromHsv(hue, 1, 1))};--now:${now};--s:${s};--v:${v};--h:${hue / 360}`;
    field.ariaValueText = bar.ariaValueText = now;
    boxes.forEach((b, i) => { if (b !== typing) b.value = i ? rgb[i - 1] : now.toUpperCase(); });
  };
  // Once for each picture that the screen shows, so dragging stays smooth.
  const tell = () => { cancelAnimationFrame(later); later = 0; set(hexOf(fromHsv(...hsv))); };
  const change = typing => { touched = true; draw(typing); later ||= requestAnimationFrame(tell); };
  const drag = (el, moved) => {
    const at = e => { const r = el.getBoundingClientRect(); moved(part((e.clientX - r.left) / r.width), part((e.clientY - r.top) / r.height), e.clientX - r.left, r.width); change(); };
    el.onpointerdown = e => { if (e.button) return; el.setPointerCapture(e.pointerId); at(e); };
    el.onpointermove = e => { if (el.hasPointerCapture(e.pointerId)) at(e); };
  };
  drag(field, (x, y) => { hsv[1] = x; hsv[2] = 1 - y; });
  // Just under 360, which would be the red of 0 again and throw the knob back to the start.
  drag(bar, (_, __, x, wide) => hsv[0] = Math.min(359.9, part((x - 9) / (wide - 18)) * 360));
  const keys = (el, move) => el.onkeydown = e => {
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key];
    if (!by) return;
    e.preventDefault(); move(...by, e.shiftKey ? 10 : 1); change();
  };
  keys(field, (x, y, n) => { hsv[1] = part(hsv[1] + x * n / 100); hsv[2] = part(hsv[2] + y * n / 100); });
  keys(bar, (x, y, n) => hsv[0] = Math.max(0, Math.min(359.9, hsv[0] + (x + y) * n)));
  const typed = rgb => { const next = toHsv(rgb); if (!next[1]) next[0] = hsv[0]; hsv = next; };
  boxes.forEach((b, i) => {
    b.oninput = () => {
      const text = b.value.trim().replace(/^#/, ''), rgb = boxes.slice(1).map(x => x.value);
      if (i ? !rgb.every(n => /^\d{1,3}$/.test(n) && +n < 256) : !/^[\da-f]{6}$/i.test(text)) return;
      // Gray has no hue of its own, so the knob stays where it was.
      typed(i ? rgb.map(Number) : rgbOf('#' + text)); change(b);
    };
    b.onfocus = () => b.select();
    b.onblur = () => draw();
  });

  const place = () => {
    const all = document.body.getBoundingClientRect(), r = from.getBoundingClientRect(), w = card.offsetWidth, tall = card.offsetHeight, gap = 8;
    const below = r.bottom + gap + tall <= innerHeight - 8 || r.top - gap - tall < 8;
    card.style.left = Math.max(8, Math.min(all.width - w - 8, r.left - all.left + r.width / 2 - w / 2)) + 'px';
    card.style.top = Math.max(8, Math.min(innerHeight - tall - 8, below ? r.bottom + gap : r.top - gap - tall)) + 'px';
  };
  const off = new AbortController(), listen = (on, what, f) => on.addEventListener(what, f, { signal: off.signal, capture: true });
  const close = () => {
    if (pickerOpen?.card !== card) return;
    pickerOpen = null; off.abort();
    if (later) tell();
    const inside = card.contains(document.activeElement);
    card.remove();
    if (inside && from.isConnected) from.focus({ preventScroll: true });
    if (touched) done?.();
  };
  drop.onclick = async () => {
    // It is out of the way while a color is taken from the screen.
    card.style.visibility = 'hidden';
    try { typed(rgbOf((await new EyeDropper().open()).sRGBHex)); touched = true; tell(); } catch { /* Esc */ }
    close();
  };
  document.body.append(card);
  pickerOpen = { from, card, close };
  draw(); place();
  listen(document, 'pointerdown', e => { if (!card.contains(e.target) && !from.contains(e.target)) close(); });
  listen(document, 'keydown', e => { if (e.key === 'Escape' || e.key === 'Enter' && card.contains(e.target) && e.target !== drop) { e.preventDefault(); e.stopPropagation(); close(); } });
  listen(document, 'wheel', e => { if (!card.contains(e.target)) close(); });
  const room = new ResizeObserver(() => { if (first) first = false; else close(); }); let first = true;
  room.observe(document.body); off.signal.onabort = () => room.disconnect();
}
