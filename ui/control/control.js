// The control center. The program tells what is on ("pc") and when to come up
// ("control-open"); this page draws the tiles and says where they are.
const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const $ = (s, el = document) => el.querySelector(s), root = document.documentElement, panel = $('#panel');

const TEXT = {
  ar: { wifi: 'Wi-Fi', bluetooth: 'بلوتوث', hotspot: 'نقطة اتصال', quiet: 'عدم الإزعاج', lock: 'قفل', airplane: 'وضع الطيران', light: 'السطوع', sound: 'الصوت', capture: 'لقطة شاشة', power: 'الطاقة', settings: 'الإعدادات', media: 'الموسيقى',
    on: 'شغال', off: 'مطفي', idle: 'ما في شي شغال', edit: 'عدّل الأزرار…', done: 'تم', sleep: 'سكون', restart: 'إعادة تشغيل', shutdown: 'إيقاف التشغيل', back: 'رجوع', sure: 'اضغط مرة ثانية' },
  en: { wifi: 'Wi-Fi', bluetooth: 'Bluetooth', hotspot: 'Hotspot', quiet: 'Quiet', lock: 'Lock', airplane: 'Airplane mode', light: 'Display', sound: 'Sound', capture: 'Capture', power: 'Power', settings: 'Settings', media: 'Music',
    on: 'On', off: 'Off', idle: 'Nothing is playing', edit: 'Edit controls…', done: 'Done', sleep: 'Sleep', restart: 'Restart', shutdown: 'Shut down', back: 'Back', sure: 'Press again' },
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
  mine[name] = setTimeout(() => { delete hold[name]; delete shown[name]; draw(); }, ms);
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

function slider(name, value) {
  const el = h('div', { className: 'slide', role: 'slider', ariaLabel: t(name), 'data-key': name });
  const paint = v => { el.style.setProperty('--n', v / 100); el.style.setProperty('--at', `calc(2.1rem + (100% - 4.2rem) * ${v / 100})`); el.ariaValueNow = v; };
  let last = -1, timer;
  const set = v => {
    v = Math.max(0, Math.min(100, Math.round(v)));
    if (v === last) return;
    last = v;
    paint(v);
    mine(name, { level: v, ...(name === 'sound' && v ? { muted: false } : {}) });
    timer ??= setTimeout(() => { timer = undefined; send(name, last); }, 40);
  };
  const at = e => { const r = el.getBoundingClientRect(), knob = parseFloat(getComputedStyle(root).fontSize) * 4.2; set((e.clientX - r.left - knob / 2) / (r.width - knob) * 100); };
  el.addEventListener('pointerdown', e => { if (e.button) return; el.setPointerCapture(e.pointerId); at(e); });
  el.addEventListener('pointermove', e => el.hasPointerCapture(e.pointerId) && at(e));
  el.addEventListener('wheel', e => set((now(name)?.level ?? 0) - Math.sign(e.deltaY) * 4));
  el.step = d => set((now(name)?.level ?? 0) + d * 5);
  paint(value);
  return el;
}

const build = {
  switch2(name) {
    const s = now(name);
    return h('button', { className: 'tile w2' + (s?.on ? ' on' : ''), onclick: () => flip(name) },
      h('div', { className: 'wide' }, h('i', { html: pcIcon(name) }), h('div', { className: 'text' }, h('b', { textContent: t(name) }), h('span', { dir: 'auto', textContent: s?.name || t(s?.on ? 'on' : 'off') }))));
  },
  switch1: name => h('button', { className: 'tile round' + (now(name)?.on ? ' on' : ''), ariaLabel: t(name), ariaPressed: !!now(name)?.on, html: pcIcon(name), onclick: () => flip(name) }),
  press: (name, what = () => send(name)) => h('button', { className: 'tile round', ariaLabel: t(name), html: pcIcon(name), onclick: what }),
  media() {
    const m = now('media');
    const key = (name, on, what = name) => h('button', { disabled: !m || !on, ariaLabel: what, html: pcIcon(name), onclick: () => { if (what === 'play') mine('media', { playing: !m.playing }, 700); send(what); draw(); } });
    const cover = h('div', { className: 'cover' + (m?.cover ? ' full' : ''), html: pcIcon('note') });
    if (m?.cover) cover.style.backgroundImage = `url(http://pc.localhost/cover?${m.cover})`;
    return h('div', { className: 'tile w2 h2 media' }, cover, h('b', { dir: 'auto', textContent: m?.title || t('media') }), h('span', { dir: 'auto', textContent: m ? m.artist || m.app : t('idle') }),
      h('div', { className: 'keys' }, key('prev', m?.prev), key(m?.playing ? 'pause' : 'play', true, 'play'), key('next', m?.next)));
  },
  bar(name, small, big, ...more) {
    const head = h('button', { onclick: () => send('open', TILES[name]), html: `<span>${t(name)}</span>${pcIcon('back')}` });
    const picture = (icon, cls) => { const el = h('span', { html: pcIcon(icon) }).firstChild; el.classList.add(cls); return el; };
    return h('div', { className: 'tile w4 bar' }, head, h('div', { className: 'line' }, small && picture(small, 'small'), slider(name, now(name)?.level ?? 0), big && picture(big, 'big'), ...more));
  },
};
const MAKE = {
  wifi: () => build.switch2('wifi'), quiet: () => build.switch2('quiet'), media: build.media,
  bluetooth: () => build.switch1('bluetooth'), hotspot: () => build.switch1('hotspot'), airplane: () => build.switch1('airplane'),
  lock: () => build.press('lock'), capture: () => build.press('capture'), settings: () => build.press('settings'),
  power: () => build.press('power', () => go('power')),
  light: () => build.bar('light', 'dim', 'sun'),
  sound: () => {
    const s = now('sound');
    // Its button is the only picture of a loudspeaker.
    return build.bar('sound', '', '', h('button', { className: 'spot' + (s?.muted ? ' on' : ''), ariaLabel: 'mute', ariaPressed: !!s?.muted, html: pcIcon(s?.muted ? 'mute' : 'loud'), onclick: () => { mine('sound', { muted: !s?.muted }); send('mute', !s?.muted); draw(); } }));
  },
};

function go(to) { view = to; draw(); }

function power() {
  const act = (name, icon) => {
    const b = h('button', { className: 'tile w2', onclick: () => {
      if (b.classList.contains('sure')) return send(name);
      document.querySelectorAll('.sure').forEach(x => x.reset());
      b.classList.add('sure'); $('span', b).textContent = t('sure');
      b.wait = setTimeout(b.reset, 4000);
    } }, h('div', { className: 'wide' }, h('i', { html: pcIcon(icon) }), h('div', { className: 'text' }, h('b', { textContent: t(name) }), h('span', { textContent: '' }))));
    b.reset = () => { clearTimeout(b.wait); b.classList.remove('sure'); $('span', b).textContent = ''; };
    return b;
  };
  const wide = (name, icon, f) => h('button', { className: 'tile w2', onclick: f }, h('div', { className: 'wide' }, h('i', { html: pcIcon(icon) }), h('div', { className: 'text' }, h('b', { textContent: t(name) }))));
  return [wide('back', 'back', () => go('')), act('sleep', 'sleep'), act('restart', 'restart'), act('shutdown', 'power')];
}

/// Takes one off, or puts it back.
function change(patch) {
  Object.assign(C, patch);
  look();
  draw();
  invoke('control_set', { patch });
}

function draw() {
  // A slider in the hand is not taken away.
  if (panel.querySelector('.slide:active')) return;
  const editing = view === 'edit', focus = panel.querySelector('.focus')?.dataset.n;
  document.body.classList.toggle('editing', editing);
  let tiles;
  if (view === 'power') tiles = power();
  else {
    tiles = Object.keys(TILES).filter(k => there(k) && (editing || !C.hidden.includes(k))).map(name => {
      const el = MAKE[name](), gone = C.hidden.includes(name);
      if (editing) {
        const cover = h('div', { className: el.className + ' tile' + (gone ? ' gone' : ''), onclick: () => change({ hidden: gone ? C.hidden.filter(k => k !== name) : [...C.hidden, name] }) }, ...el.childNodes, h('span', { className: 'badge' }));
        return cover;
      }
      if (TILES[name]) el.addEventListener('contextmenu', () => send('open', TILES[name]));
      return el;
    });
    if (editing) tiles.push(h('div', { className: 'tile w4 shades' }, ...SHADES.map(c => h('button', { className: c === C.color ? 'on' : '', style: `--c:${c}`, ariaLabel: c, onclick: () => change({ color: c }) }))));
    tiles.push(h('div', { className: 'foot' }, h('button', { className: 'tile edit', dir: 'auto', textContent: t(editing ? 'done' : 'edit'), onclick: () => go(editing ? '' : 'edit') })));
  }
  panel.replaceChildren(...tiles);
  keys().forEach((el, n) => { el.dataset.n = n; el.classList.toggle('focus', String(n) === focus); });
  where();
}

/// Tells the program where the tiles are: only they take the mouse, and lie
/// on glass.
let told = '';
function where() {
  // With a box behind them, the box is what lies on glass.
  const all = (C.panel ? [panel] : [...panel.querySelectorAll('.tile')]).map(el => {
    let x = el.offsetLeft, y = el.offsetTop;
    if (el !== panel && el.offsetParent !== document.body) { x += panel.offsetLeft; y += panel.offsetTop; }
    return [x, y, el.offsetWidth, el.offsetHeight, parseFloat(getComputedStyle(el).borderTopLeftRadius)];
  });
  const text = JSON.stringify(all);
  if (text !== told && all.length) { told = text; invoke('control_lay', { tiles: all }); }
}

function look() {
  const c = [1, 3, 5].map(i => parseInt(C.color.slice(i, i + 2), 16));
  // All of it has room on a small screen, also while it is changed.
  root.style.fontSize = Math.min(C.scale / 10, innerHeight / 76) + 'px';
  root.style.setProperty('--cover', C.cover / 100);
  document.body.classList.toggle('boxed', C.panel);
  root.style.setProperty('--tile', c.join(' '));
  root.style.setProperty('--fill', C.fill / 100);
  document.body.classList.toggle('pale', c[0] * .3 + c[1] * .59 + c[2] * .11 > 150);
}

// ---- the keyboard, which the program hands over ----
const keys = () => [...panel.querySelectorAll('button:not(:disabled), .slide, .editing .tile')];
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
listen('pc', e => { Object.assign(PC, e.payload); if (open) draw(); });
listen('control', e => { C = e.payload.control; lang = e.payload.lang; look(); draw(); });
listen('control-key', e => key(e.payload));
listen('control-open', e => {
  open = e.payload.open;
  if (open) { document.body.classList.toggle('left', e.payload.side === 'left'); view = ''; draw(); }
  document.body.classList.toggle('open', open);
  if (!open) panel.querySelector('.focus')?.classList.remove('focus');
});
invoke('control_load').then(s => { C = s.control; lang = s.lang; PC = s.pc; open = s.open; look(); document.body.classList.toggle('open', open); draw(); });
