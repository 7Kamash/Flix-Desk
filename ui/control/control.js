// The control center. The program tells what is on ("pc") and when to come up
// ("control-open"); this page draws the tiles and says where they are.
const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const $ = (s, el = document) => el.querySelector(s), root = document.documentElement, panel = $('#panel');

const TEXT = {
  ar: { wifi: 'Wi-Fi', bluetooth: 'بلوتوث', hotspot: 'نقطة اتصال', quiet: 'عدم الإزعاج', lock: 'قفل', airplane: 'وضع الطيران', light: 'السطوع', sound: 'الصوت', capture: 'لقطة شاشة', power: 'الطاقة', settings: 'الإعدادات', media: 'الموسيقى',
    on: 'شغال', off: 'مطفي', idle: 'ما في شي شغال', edit: 'عدّل الأزرار…', done: 'تم', reset: 'رجّع الترتيب', sleep: 'سكون', restart: 'إعادة تشغيل', shutdown: 'إيقاف التشغيل', back: 'رجوع', sure: 'اضغط مرة ثانية' },
  en: { wifi: 'Wi-Fi', bluetooth: 'Bluetooth', hotspot: 'Hotspot', quiet: 'Quiet', lock: 'Lock', airplane: 'Airplane mode', light: 'Display', sound: 'Sound', capture: 'Capture', power: 'Power', settings: 'Settings', media: 'Music',
    on: 'On', off: 'Off', idle: 'Nothing is playing', edit: 'Edit controls…', done: 'Done', reset: 'Reset', sleep: 'Sleep', restart: 'Restart', shutdown: 'Shut down', back: 'Back', sure: 'Press again' },
};
/// In the order they stand, and the page of Windows' settings for each.
const TILES = { wifi: 'network-wifi', media: '', bluetooth: 'bluetooth', hotspot: 'network-mobilehotspot', quiet: 'notifications', lock: '', airplane: 'network-airplanemode', light: 'display', sound: 'sound', capture: '', power: 'powersleep', settings: '' };
const SHADES = ['#223044', '#0c0d11', '#2b2140', '#12382f', '#4a1f2b', '#e6eaf2'];

let C, lang = 'ar', PC = {}, view = '', hold = {}, open = false;
const t = k => (TEXT[lang] ?? TEXT.en)[k] ?? k;
const send = (what, value = null) => invoke('pc_do', { what, value });

function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) if (k === 'html') el.innerHTML = v; else if (k.startsWith('on')) el.addEventListener(k.slice(2), v); else if (k in el) el[k] = v; else el.setAttribute(k, v);
  el.append(...kids.filter(Boolean));
  return el;
}

/// What the person just did counts until Windows has followed.
function mine(name, change, ms = 1600) {
  hold[name] = Date.now() + ms;
  shown[name] = { ...now(name), ...change };
  clearTimeout(mine[name]);
  mine[name] = setTimeout(() => { delete hold[name]; delete shown[name]; redraw(); }, ms);
}
const shown = {};
const now = name => (hold[name] > Date.now() ? shown[name] : PC[name]) ?? null;

function flip(name) {
  const on = !now(name)?.on;
  mine(name, { on, name: null }, 3000);
  send(name, on);
  draw();
}

/// Without the part in the computer there is no tile for it.
const there = name => !['wifi', 'bluetooth', 'hotspot', 'airplane', 'quiet', 'light', 'sound'].includes(name) || !(name in PC) || PC[name] !== null;

function slider(name, value, up) {
  const el = h('div', { className: up ? 'slide up' : 'slide', role: 'slider', ariaLabel: t(name), 'data-key': name });
  const paint = v => { el.style.setProperty('--n', v / 100); el.style.setProperty('--at', `calc(2.1rem + (100% - 4.2rem) * ${v / 100})`); el.ariaValueNow = v; el.classList.toggle('low', v < 24); };
  let last = -1, timer;
  const set = v => {
    v = Math.max(0, Math.min(100, Math.round(v)));
    if (v === last) return;
    last = v;
    paint(v);
    mine(name, { level: v, ...(name === 'sound' && v ? { muted: false } : {}) });
    timer ??= setTimeout(() => { timer = undefined; send(name, last); }, 40);
  };
  const at = e => { const r = el.getBoundingClientRect(); if (up) return set((r.bottom - e.clientY) / r.height * 100); const knob = parseFloat(getComputedStyle(root).fontSize) * 4.2; set((e.clientX - r.left - knob / 2) / (r.width - knob) * 100); };
  el.addEventListener('pointerdown', e => { if (e.button) return; el.setPointerCapture(e.pointerId); at(e); });
  el.addEventListener('pointermove', e => el.hasPointerCapture(e.pointerId) && at(e));
  el.addEventListener('wheel', e => set((now(name)?.level ?? 0) - Math.sign(e.deltaY) * 4));
  el.step = d => set((now(name)?.level ?? 0) + d * 5);
  paint(value);
  return el;
}

// ---- the tiles, each in the size that the person gave it ----
const shape = (w, h) => w === 1 && h === 1 ? 'one' : h === 1 ? 'flat' : w === 1 ? 'tall' : 'big';
/// An icon, and beside or below it what it is and what it does now.
function face(name, icon, sub) {
  return [h('i', { html: pcIcon(icon) }), h('div', { className: 'text' }, h('b', { dir: 'auto', textContent: t(name) }), sub != null && h('span', { dir: 'auto', textContent: sub }))];
}
const build = {
  flip(name) {
    const s = now(name);
    return h('button', { className: 'face' + (s?.on ? ' on' : ''), ariaLabel: t(name), ariaPressed: !!s?.on, onclick: () => flip(name) }, ...face(name, name, s?.name || t(s?.on ? 'on' : 'off')));
  },
  press: (name, what = () => send(name)) => h('button', { className: 'face', ariaLabel: t(name), onclick: what }, ...face(name, name)),
  media(w, tall) {
    const m = now('media'), form = shape(w, tall);
    const play = () => { mine('media', { playing: !m.playing }, 700); send('play'); draw(); };
    const key = (name, on, what = name) => h('button', { disabled: !m || !on, ariaLabel: what, html: pcIcon(name), onclick: () => what === 'play' ? play() : send(what) });
    const cover = h('div', { className: 'cover' + (m?.cover ? ' full' : ''), html: pcIcon('note') });
    if (m?.cover) cover.style.backgroundImage = `url(http://pc.localhost/cover?${m.cover})`;
    const about = h('div', { className: 'text' }, h('b', { dir: 'auto', textContent: m?.title || t('media') }), h('span', { dir: 'auto', textContent: m ? m.artist || m.app : t('idle') }));
    const middle = key(m?.playing ? 'pause' : 'play', true, 'play');
    if (form === 'one') return h('div', { className: 'media' }, cover, middle);
    if (form === 'tall') return h('div', { className: 'media' }, cover, middle);
    if (form === 'flat' && w === 2) return h('div', { className: 'media' }, cover, about, middle);
    return h('div', { className: 'media' }, cover, about, h('div', { className: 'keys' }, key('prev', m?.prev), middle, key('next', m?.next)));
  },
  bar(name, small, big, w, tall, spot) {
    if (w === 1) return h('div', { className: 'bar' }, slider(name, now(name)?.level ?? 0, true), spot ?? h('span', { className: 'spot', html: pcIcon(big) }));
    const head = h('button', { className: 'head', onclick: () => send('open', TILES[name]), html: `<span>${t(name)}</span>${pcIcon('back')}` });
    const picture = (icon, cls) => { const el = h('span', { html: pcIcon(icon) }).firstChild; el.classList.add(cls); return el; };
    return h('div', { className: 'bar' }, head, h('div', { className: 'line' }, small && w > 2 && picture(small, 'small'), slider(name, now(name)?.level ?? 0), big && !spot && w > 2 && picture(big, 'big'), w > 2 && spot));
  },
};
const MAKE = {
  media: build.media, power: () => build.press('power', () => go('power')),
  light: (w, tall) => build.bar('light', 'dim', 'sun', w, tall),
  sound: (w, tall) => {
    const s = now('sound');
    // Its button is the only picture of a loudspeaker.
    return build.bar('sound', '', '', w, tall, h('button', { className: 'spot' + (s?.muted ? ' on' : ''), ariaLabel: 'mute', ariaPressed: !!s?.muted, html: pcIcon(s?.muted ? 'mute' : 'loud'), onclick: () => { mine('sound', { muted: !s?.muted }); send('mute', !s?.muted); draw(); } }));
  },
};
for (const name of ['wifi', 'bluetooth', 'hotspot', 'quiet', 'airplane']) MAKE[name] = () => build.flip(name);
for (const name of ['lock', 'capture', 'settings']) MAKE[name] = () => build.press(name);

// ---- where they stand: four in a row, each in the first place it fits ----
const COLUMNS = 4, USUAL = { wifi: [2, 1], media: [2, 2], quiet: [2, 1], light: [4, 1], sound: [4, 1] };
const usual = name => USUAL[name] ?? [1, 1];
const SLIM = [[2, 1], [3, 1], [4, 1], [1, 2], [1, 3]], ANY = [1, 2].flatMap(tall => [1, 2, 3, 4].map(w => [w, tall]));
const sizes = name => name === 'light' || name === 'sound' ? SLIM : ANY;
/// The nearest size that this tile can have.
const fit = (name, w, tall) => sizes(name).reduce((a, b) => Math.hypot(b[0] - w, b[1] - tall) < Math.hypot(a[0] - w, a[1] - tall) ? b : a);

/// All that this computer has, in the person's order.
function arranged() {
  const mineToo = (C.tiles ?? []).filter(x => x.name in TILES), names = mineToo.map(x => x.name);
  const all = [...mineToo.map(x => { const [w, tall] = fit(x.name, x.w, x.h); return { name: x.name, w, h: tall }; }), ...Object.keys(TILES).filter(k => !names.includes(k)).map(name => ({ name, w: usual(name)[0], h: usual(name)[1] }))];
  return all.filter(x => there(x.name));
}
function pack(list) {
  const taken = new Set(), free = (x, y, w, tall) => { for (let i = 0; i < w; i++) for (let j = 0; j < tall; j++) if (taken.has(`${x + i},${y + j}`)) return false; return true; };
  return list.map(({ w, h: tall }) => {
    for (let y = 0; ; y++) for (let x = 0; x + w <= COLUMNS; x++) if (free(x, y, w, tall)) {
      for (let i = 0; i < w; i++) for (let j = 0; j < tall; j++) taken.add(`${x + i},${y + j}`);
      return { x, y, w, h: tall };
    }
  });
}
const seat = (el, p) => { el.style.gridArea = `${p.y + 1} / ${p.x + 1} / span ${p.h} / span ${p.w}`; };
const dress = (el, w, tall) => { el.className = el.className.replace(/ ?(one|flat|tall|big|w\d|h\d)\b/g, '') + ` ${shape(w, tall)} w${w} h${tall}`; };
function tile(name, w, tall) {
  const inner = MAKE[name](w, tall), el = h('div', { className: 'tile' + (inner.classList.contains('on') ? ' on' : ''), 'data-name': name }, inner);
  dress(el, w, tall);
  return el;
}

function go(to) { view = to; draw(); }

function power() {
  const wide = (name, icon, f) => { const el = h('div', { className: 'tile' }, h('button', { className: 'face', onclick: f }, ...face(name, icon, name === 'back' ? null : ''))); dress(el, 2, 1); return el; };
  const act = (name, icon) => {
    const el = wide(name, icon, () => {
      if (el.classList.contains('sure')) return send(name);
      document.querySelectorAll('.sure').forEach(x => x.reset());
      el.classList.add('sure'); $('.text span', el).textContent = t('sure');
      el.wait = setTimeout(el.reset, 4000);
    });
    el.reset = () => { clearTimeout(el.wait); el.classList.remove('sure'); $('.text span', el).textContent = ''; };
    return el;
  };
  return [wide('back', 'back', () => go('')), act('sleep', 'sleep'), act('restart', 'restart'), act('shutdown', 'power')];
}

/// Takes one off, or puts it back.
function change(patch) {
  Object.assign(C, patch);
  look();
  draw();
  invoke('control_set', { patch });
}

/// A tile that is being pressed stays until it is let go: a new one in its
/// place would never hear of the click.
let pressed = false, late = false;
function redraw() { if (pressed) late = true; else draw(); }
addEventListener('pointerdown', () => { pressed = true; }, true);
for (const end of ['pointerup', 'pointercancel']) addEventListener(end, () => setTimeout(() => { pressed = false; if (late) { late = false; draw(); } }), true);

function draw() {
  // A slider in the hand is not taken away, nor a tile.
  if (panel.querySelector('.slide:active') || hand) return;
  const editing = view === 'edit', focus = panel.querySelector('.focus')?.dataset.n;
  document.body.classList.toggle('editing', editing);
  const grid = h('div', { className: 'grid' }), more = [];
  if (view === 'power') {
    const all = power(), at = pack(all.map(() => ({ w: 2, h: 1 })));
    all.forEach((el, i) => seat(el, at[i]));
    grid.append(...all);
  } else {
    // While they are changed the ones that are off wait at the end, small.
    const all = arranged(), on = all.filter(x => !C.hidden.includes(x.name)), off = editing ? all.filter(x => C.hidden.includes(x.name)) : [];
    const list = [...on, ...off.map(x => ({ ...x, w: 1, h: 1, off: true, tall: x.name === 'light' || x.name === 'sound' }))], at = pack(list);
    list.forEach((x, i) => {
      const el = x.tall ? h('div', { className: 'tile', 'data-name': x.name }, h('div', { className: 'face' }, ...face(x.name, x.name === 'light' ? 'sun' : 'loud'))) : tile(x.name, x.w, x.h);
      if (x.tall) dress(el, 1, 1);
      seat(el, at[i]);
      if (editing) {
        el.classList.toggle('gone', !!x.off);
        el.append(h('button', { className: 'badge', ariaLabel: t(x.name), onclick: () => change({ hidden: x.off ? C.hidden.filter(k => k !== x.name) : [...C.hidden, x.name], tiles: all }) }));
        if (!x.off) { el.append(h('span', { className: 'grip' })); movable(el, on); }
      } else if (TILES[x.name]) el.addEventListener('contextmenu', () => send('open', TILES[x.name]));
      grid.append(el);
    });
    if (editing) more.push(h('div', { className: 'tile shades' }, ...SHADES.map(c => h('button', { className: c === C.color ? 'on' : '', style: `--c:${c}`, ariaLabel: c, onclick: () => change({ color: c }) }))));
    more.push(h('div', { className: 'foot' }, editing && h('button', { className: 'tile edit', dir: 'auto', textContent: t('reset'), onclick: () => change({ tiles: [], hidden: [] }) }), h('button', { className: 'tile edit', dir: 'auto', textContent: t(editing ? 'done' : 'edit'), onclick: () => go(editing ? '' : 'edit') })));
  }
  panel.replaceChildren(grid, ...more);
  look();
  keys().forEach((el, n) => { el.dataset.n = n; el.classList.toggle('focus', String(n) === focus); });
  where();
}

// ---- moving a tile and changing its size, as on a phone ----
let hand = null;
const rem = () => parseFloat(getComputedStyle(root).fontSize), STEP = 9.5;
/// Puts the tiles where they belong now; each one glides there from where it was.
function settle(grid, list, held) {
  const els = [...grid.children], was = new Map(els.map(el => [el, el.getBoundingClientRect()]));
  const order = [...list, ...els.filter(el => el.classList.contains('gone')).map(el => ({ name: el.dataset.name, w: 1, h: 1 }))], at = pack(order);
  order.forEach((x, i) => { const el = els.find(el => el.dataset.name === x.name); el.getAnimations().forEach(a => a.id === 'glide' && a.cancel()); seat(el, at[i]); });
  for (const el of els) {
    if (el === held) continue;
    const a = was.get(el), b = el.getBoundingClientRect();
    if (Math.abs(a.left - b.left) + Math.abs(a.top - b.top) > 1) el.animate([{ transform: `translate(${a.left - b.left}px,${a.top - b.top}px)` }, { transform: 'none' }], { duration: 230, easing: 'cubic-bezier(.2,.8,.2,1)', id: 'glide' });
  }
  look();
  where();
}
function movable(el, list) {
  el.addEventListener('pointerdown', e => {
    if (e.button || e.target.closest('.badge') || hand) return;
    const grid = el.parentElement, x = list.find(x => x.name === el.dataset.name), size = !!e.target.closest('.grip'), from = [e.clientX, e.clientY], r0 = el.getBoundingClientRect(), first = [x.w, x.h];
    let begun = false;
    el.setPointerCapture(e.pointerId);
    const follow = p => { el.style.transform = ''; const r = el.getBoundingClientRect(); el.style.transform = `translate(${p.clientX - from[0] + r0.left - r.left}px,${p.clientY - from[1] + r0.top - r.top}px) scale(1.04)`; };
    const move = p => {
      if (!begun && Math.hypot(p.clientX - from[0], p.clientY - from[1]) < 5) return;
      begun = true; hand = el;
      el.classList.add(size ? 'sized' : 'held');
      const step = STEP * rem();
      if (size) {
        // From where the hand began: the tile itself may have to move to
        // another place. A third of the way is enough, as there is no more
        // room beside the last one of a row.
        const by = d => Math.sign(d) * Math.floor(Math.abs(d) / step + .7);
        const [w, tall] = fit(x.name, Math.max(1, Math.min(COLUMNS, first[0] + by(p.clientX - from[0]))), Math.max(1, first[1] + by(p.clientY - from[1])));
        if (w === x.w && tall === x.h) return;
        Object.assign(x, { w, h: tall });
        const inner = MAKE[x.name](w, tall);
        el.firstElementChild.replaceWith(inner);
        dress(el, w, tall);
        return settle(grid, list, el);
      }
      // Of all the places in the order, the one that brings it nearest.
      const g = grid.getBoundingClientRect(), to = [(p.clientX - from[0] + r0.left - g.left) / step, (p.clientY - from[1] + r0.top - g.top) / step];
      const rest = list.filter(y => y !== x), index = list.indexOf(x);
      let best = index, least = Infinity;
      for (let i = 0; i <= rest.length; i++) {
        const order = [...rest.slice(0, i), x, ...rest.slice(i)], at = pack(order)[i], far = Math.hypot(at.x - to[0], at.y - to[1]) - (i === index ? .2 : 0);
        if (far < least - 1e-6) { least = far; best = i; }
      }
      if (best !== index) { list.splice(index, 1); list.splice(best, 0, x); settle(grid, list, el); }
      follow(p);
    };
    const end = () => {
      for (const [k, f] of [['pointermove', move], ['pointerup', end], ['pointercancel', end]]) el.removeEventListener(k, f);
      if (!begun) return;
      hand = null;
      const was = el.getBoundingClientRect();
      el.style.transform = ''; el.classList.remove('held', 'sized');
      const is = el.getBoundingClientRect();
      const glide = el.animate([{ transform: `translate(${was.left - is.left}px,${was.top - is.top}px)` }, { transform: 'none' }], { duration: 200, easing: 'cubic-bezier(.2,.8,.2,1)' });
      // What is off keeps its place in the order.
      const off = arranged().filter(y => C.hidden.includes(y.name));
      glide.onfinish = () => change({ tiles: [...list, ...off] });
    };
    for (const [k, f] of [['pointermove', move], ['pointerup', end], ['pointercancel', end]]) el.addEventListener(k, f);
  });
}

/// Tells the program where the tiles are: only they take the mouse, and lie
/// on glass.
let told = '';
function where() {
  // With a box behind them, the box is what lies on glass.
  const all = (C.panel || view === 'edit' ? [panel] : [...panel.querySelectorAll('.tile')]).map(el => {
    let x = el.offsetLeft, y = el.offsetTop;
    if (el !== panel && el.offsetParent !== document.body) { x += panel.offsetLeft; y += panel.offsetTop; }
    return [x, y, el.offsetWidth, el.offsetHeight, parseFloat(getComputedStyle(el).borderTopLeftRadius)];
  });
  const text = JSON.stringify(all);
  if (text !== told && all.length) { told = text; invoke('control_lay', { tiles: all }); }
}

function look() {
  const c = [1, 3, 5].map(i => parseInt(C.color.slice(i, i + 2), 16));
  // All of it has room, also when it got long or is being changed.
  const rows = Math.max(1, ...[...panel.querySelectorAll('.grid > .tile')].map(el => (parseInt(el.style.gridRowStart) || 1) + (+/ h(\d)/.exec(el.className)?.[1] || 1) - 1));
  root.style.fontSize = Math.min(C.scale / 10, innerHeight / (rows * STEP + (view === 'edit' ? STEP : 0) + 10)) + 'px';
  root.style.setProperty('--cover', C.cover / 100);
  document.body.classList.toggle('boxed', C.panel || view === 'edit');
  root.style.setProperty('--tile', c.join(' '));
  root.style.setProperty('--fill', C.fill / 100);
  document.body.classList.toggle('pale', c[0] * .3 + c[1] * .59 + c[2] * .11 > 150);
}

// ---- the keyboard, which the program hands over ----
const keys = () => [...panel.querySelectorAll(view === 'edit' ? '.badge, .shades button, .edit' : 'button:not(:disabled), .slide')];
function key(name) {
  const all = keys(), i = all.findIndex(el => el.classList.contains('focus')), el = all[i];
  if (name === 'press') return el?.click();
  if (el?.step && (name === 'left' || name === 'right')) return el.step(name === 'left' ? -1 : 1);
  const step = name === 'tab' || name === 'right' || name === 'down' ? 1 : -1;
  el?.classList.remove('focus');
  all[(i + step + all.length + (i < 0 && step < 0 ? 1 : 0)) % all.length]?.classList.add('focus');
}

document.addEventListener('contextmenu', e => e.preventDefault());
addEventListener('resize', () => { if (!C) return; look(); told = ''; where(); });
listen('pc', e => { Object.assign(PC, e.payload); if (open) redraw(); });
listen('control', e => { C = e.payload.control; lang = e.payload.lang; Look.text(document.documentElement, e.payload.text); look(); redraw(); });
listen('control-key', e => key(e.payload));
listen('control-open', e => {
  open = e.payload.open;
  if (open) { document.body.classList.toggle('left', e.payload.side === 'left'); view = ''; draw(); }
  document.body.classList.toggle('open', open);
  if (!open) panel.querySelector('.focus')?.classList.remove('focus');
});
invoke('control_load').then(s => { C = s.control; lang = s.lang; PC = s.pc; open = s.open; Look.text(document.documentElement, s.text); look(); document.body.classList.toggle('open', open); draw(); });
