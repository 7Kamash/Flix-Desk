// The control center. The program tells what is on ("pc") and when to come up
// ("control-open"); this page draws the tiles and says where they are.
const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const $ = (s, el = document) => el.querySelector(s), root = document.documentElement, panel = $('#panel');

const TEXT = {
  ar: { wifi: 'Wi-Fi', bluetooth: 'بلوتوث', hotspot: 'نقطة اتصال', quiet: 'عدم الإزعاج', lock: 'قفل', airplane: 'وضع الطيران', light: 'السطوع', sound: 'الصوت', capture: 'لقطة شاشة', power: 'الطاقة', settings: 'الإعدادات', media: 'الموسيقى',
    on: 'يعمل', off: 'مطفأ', idle: 'لا شيء يعمل', edit: 'تعديل الأزرار…', done: 'تم', reset: 'الترتيب الأصلي', sleep: 'سكون', restart: 'إعادة تشغيل', shutdown: 'إيقاف التشغيل', back: 'رجوع', sure: 'اضغط مرة أخرى',
    next: 'التالي', prev: 'السابق', play: 'تشغيل', pause: 'إيقاف مؤقت', mute: 'كتم الصوت', unmute: 'إعادة الصوت',
    'tip.wifi': 'اضغط مطوّلًا لاختيار شبكة', 'tip.bluetooth': 'اضغط مطوّلًا لاختيار جهاز', 'tip.sound': 'انقر بالزر الأيمن لاختيار مخرج الصوت', 'tip.mute': 'اضغط مطوّلًا لاختيار مخرج الصوت', 'tip.unmute': 'اضغط مطوّلًا لاختيار مخرج الصوت',
    'tip.hotspot': 'يشارك إنترنت الكمبيوتر مع هاتفك', 'tip.quiet': 'يوقف الإشعارات', 'tip.lock': 'يقفل الشاشة', 'tip.airplane': 'يطفئ الوايفاي والبلوتوث معًا', 'tip.capture': 'يلتقط صورة للشاشة', 'tip.power': 'سكون أو إعادة تشغيل أو إيقاف', 'tip.settings': 'إعدادات ويندوز',
    from: 'الصوت يخرج من', to: 'التحويل إلى', here: 'قيد الاستخدام', connected: 'متصل', apart: 'غير متصل', yours: 'أجهزتك', around: 'شبكات قريبة', known: 'محفوظة', locked: 'تحتاج كلمة سر', free: 'مفتوحة',
    joining: 'جارٍ الاتصال…', leaving: 'جارٍ قطع الاتصال…', itself: 'شغّله وسيتصل تلقائيًا', 'off.wifi': 'الوايفاي مطفأ', 'off.bluetooth': 'البلوتوث مطفأ', looking: 'جارٍ البحث…', 'none.sound': 'لا يوجد مخرج للصوت', 'none.bluetooth': 'لا توجد أجهزة مقترنة', 'none.wifi': 'لا توجد شبكات أخرى قريبة',
    blind: 'لا يسمح ويندوز للبرامج برؤية الشبكات. اسمح بالموقع من إعداداته', allow: 'افتح إعدادات الموقع', 'more.sound': 'إعدادات الصوت', 'more.bluetooth': 'أضف جهازًا جديدًا', 'more.wifi': 'إعدادات الشبكة' },
  en: { wifi: 'Wi-Fi', bluetooth: 'Bluetooth', hotspot: 'Hotspot', quiet: 'Quiet', lock: 'Lock', airplane: 'Airplane mode', light: 'Display', sound: 'Sound', capture: 'Capture', power: 'Power', settings: 'Settings', media: 'Music',
    on: 'On', off: 'Off', idle: 'Nothing is playing', edit: 'Edit controls…', done: 'Done', reset: 'Reset', sleep: 'Sleep', restart: 'Restart', shutdown: 'Shut down', back: 'Back', sure: 'Press again',
    next: 'Next', prev: 'Previous', play: 'Play', pause: 'Pause', mute: 'Mute', unmute: 'Sound on',
    'tip.wifi': 'Press and hold to choose a network', 'tip.bluetooth': 'Press and hold to choose a device', 'tip.sound': 'Right-click to choose where the sound comes out', 'tip.mute': 'Press and hold to choose where the sound comes out', 'tip.unmute': 'Press and hold to choose where the sound comes out',
    'tip.hotspot': "Shares this computer's internet", 'tip.quiet': 'Holds back notifications', 'tip.lock': 'Locks the screen', 'tip.airplane': 'Wi-Fi and Bluetooth off, both at once', 'tip.light': 'Brightness of the screen', 'tip.capture': 'Takes a picture of the screen', 'tip.power': 'Sleep, restart or shut down', 'tip.settings': "Windows' settings",
    from: 'The sound comes out of', to: 'Change to', here: 'In use', connected: 'Connected', apart: 'Not connected', yours: 'Your devices', around: 'Networks nearby', known: 'Saved', locked: 'Needs a password', free: 'Open',
    joining: 'Connecting…', leaving: 'Disconnecting…', itself: 'Switch it on, it connects by itself', 'off.wifi': 'Wi-Fi is off', 'off.bluetooth': 'Bluetooth is off', looking: 'Looking…', 'none.sound': 'Nothing here plays sound', 'none.bluetooth': 'No paired devices', 'none.wifi': 'No other networks nearby',
    blind: "Windows doesn't let programs see the networks. Allow location in its settings", allow: 'Open the location settings', 'more.sound': 'Sound settings', 'more.bluetooth': 'Add a device', 'more.wifi': 'Network settings' },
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

/// Of the three waves of the loudspeaker.
const parts = v => v > 66 ? 3 : v > 33 ? 2 : v > 0 ? 1 : 0;
/// It lies with a knob, stands ("up"), or lies and fills its whole place ("side").
function slider(name, value, way) {
  const up = way === 'up', el = h('div', { className: 'slide ' + (way ?? ''), role: 'slider', ariaLabel: t(name), 'data-key': name });
  const paint = v => { el.style.setProperty('--n', v / 100); if (name === 'sound') el.parentElement?.setAttribute('data-parts', parts(v)); el.style.setProperty('--at', `calc(2.1rem + (100% - 4.2rem) * ${v / 100})`); el.ariaValueNow = v; el.classList.toggle('low', v < 24); };
  let last = -1, timer;
  const set = v => {
    v = Math.max(0, Math.min(100, Math.round(v)));
    if (v === last) return;
    last = v;
    paint(v);
    mine(name, { level: v, ...(name === 'sound' && v ? { muted: false } : {}) });
    timer ??= setTimeout(() => { timer = undefined; send(name, last); }, 40);
  };
  const at = e => { const r = el.getBoundingClientRect(); if (up) return set((r.bottom - e.clientY) / r.height * 100); if (way) return set((e.clientX - r.left) / r.width * 100); const knob = parseFloat(getComputedStyle(root).fontSize) * 4.2; set((e.clientX - r.left - knob / 2) / (r.width - knob) * 100); };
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
    const key = (name, on, what = name) => h('button', { disabled: !m || !on, ariaLabel: t(name), 'data-tip': name, html: pcIcon(name), onclick: () => what === 'play' ? play() : send(what) });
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
    if (w === 1) return h('div', { className: 'bar' }, slider(name, now(name)?.level ?? 0, 'up'), spot ?? h('span', { className: 'spot', html: pcIcon(big) }));
    const head = h('button', { className: 'head', onclick: () => LISTS[name] ? go(name) : send('open', TILES[name]), html: `<span>${t(name)}</span>${pcIcon('back')}` });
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
    const bar = build.bar('sound', '', '', w, tall, held('sound', h('button', { className: 'spot' + (s?.muted ? ' on' : ''), 'data-tip': s?.muted ? 'unmute' : 'mute', ariaLabel: t('mute'), ariaPressed: !!s?.muted, html: pcIcon(s?.muted ? 'mute' : 'loud'), onclick: () => { mine('sound', { muted: !s?.muted }); send('mute', !s?.muted); draw(); } })));
    ($('.line', bar) ?? bar).dataset.parts = parts(s?.level ?? 0);
    return bar;
  },
};
for (const name of ['hotspot', 'quiet', 'airplane']) MAKE[name] = () => build.flip(name);
for (const name of ['wifi', 'bluetooth']) MAKE[name] = () => held(name, build.flip(name));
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
  const inner = MAKE[name](w, tall), el = h('div', { className: 'tile' + (inner.classList.contains('on') ? ' on' : ''), 'data-name': name, ...(name === 'media' ? {} : { 'data-tip': name }) }, inner);
  dress(el, w, tall);
  return el;
}

function go(to) {
  const list = to in LISTS, was = view in LISTS;
  view = to;
  hush();
  if (list || was) send('list', list ? to : null);
  draw();
  if (list || was) for (const el of panel.children) el.animate([{ opacity: 0, transform: `translateX(${list ? 2 : -2}rem)` }, { opacity: 1, transform: 'none' }], { duration: 200, easing: 'cubic-bezier(.2,.8,.2,1)' });
}

// ---- the choosers: where the sound comes out, Bluetooth devices, networks ----
/// What the program calls each list (src/near.rs).
const LISTS = { sound: 'outputs', bluetooth: 'devices', wifi: 'networks' };
/// A long press opens the list; a short one is what it always was.
function held(name, el) {
  let timer, from, long = false;
  const stop = () => clearTimeout(timer);
  el.addEventListener('pointerdown', e => { long = false; if (e.button || view) return; from = [e.clientX, e.clientY]; stop(); timer = setTimeout(() => { long = true; go(name); }, 450); });
  el.addEventListener('pointermove', e => from && Math.hypot(e.clientX - from[0], e.clientY - from[1]) > 8 && stop());
  for (const end of ['pointerup', 'pointercancel', 'pointerleave']) el.addEventListener(end, stop);
  el.addEventListener('click', e => { if (long) { long = false; e.stopImmediatePropagation(); } }, true);
  return el;
}
/// What was pressed, until Windows has followed or it took too long.
let busy = null, place = 0, tall = 0;
/// The least height of a list, in rem.
const LEAST = 46;
const waits = (name, x) => busy?.name === name && busy.id === x.id && busy.on === x.on && Date.now() < busy.until;
function pick(name, x) {
  busy = { name, id: x.id, on: x.on, until: Date.now() + (name === 'sound' ? 2500 : 14000) };
  clearTimeout(pick.timer);
  pick.timer = setTimeout(redraw, busy.until - Date.now() + 50);
  send('pick', [name, x.id]);
  draw();
}
function oneOf(name, x) {
  const wait = waits(name, x);
  let icon = x.kind === 'other' ? 'bluetooth' : x.kind === 'keyboard' ? 'keys' : x.kind, sub = '', end = '', press = () => pick(name, x), on = x.on;
  if (name === 'sound') {
    // It is where it was put at once.
    on = busy?.name === name && Date.now() < busy.until ? busy.id === x.id : x.on;
    sub = on ? t('here') : x.what; end = on && 'ok';
    if (on) press = null;
  } else if (name === 'bluetooth') {
    const alone = busy?.name === 'itself' && busy.id === x.id && Date.now() < busy.until;
    sub = wait ? t(x.on ? 'leaving' : 'joining') : alone ? t('itself') : t(x.on ? 'connected' : 'apart');
    if (!x.calls) press = x.on ? null : () => { busy = { name: 'itself', id: x.id, until: Date.now() + 4000 }; setTimeout(redraw, 4050); draw(); };
  } else {
    icon = 'wifi'; sub = wait ? t('joining') : t(x.on ? 'connected' : x.known ? 'known' : x.locked ? 'locked' : 'free');
    end = x.on ? 'ok' : x.known ? x.locked && 'lock' : 'out';
    // Only Windows itself asks for a password.
    if (x.on) press = null; else if (!x.known) press = () => send('open', TILES.wifi);
  }
  const el = h('button', { className: 'one-of' + (on ? ' on' : '') + (wait && name !== 'sound' ? ' busy' : ''), 'data-id': x.id, html: pcIcon(icon), onclick: () => press?.() },
    h('div', { className: 'text' }, h('b', { dir: 'auto', textContent: x.name }), h('span', { dir: 'auto', textContent: sub })),
    x.percent != null && h('small', { html: `${x.percent}%${pcIcon('battery')}` }));
  if (end) { const mark = h('span', { html: pcIcon(end) }).firstChild; mark.classList.add('end'); el.append(mark); }
  if (x.bars) el.dataset.parts = x.bars;
  return el;
}
function near(name) {
  const s = now(name), dir = lang === 'ar' ? 'rtl' : 'ltr', cap = k => h('div', { className: 'cap', dir, textContent: t(k) });
  const group = list => h('div', { className: 'group' }, ...list.map(x => oneOf(name, x))), note = k => h('div', { className: 'group' }, h('div', { className: 'note', dir, textContent: t(k) }));
  const all = name === 'wifi' ? PC.networks?.list : PC[LISTS[name]], lists = h('div', { className: 'lists', onscroll: e => { place = e.target.scrollTop; } });
  if (name !== 'sound' && !s?.on) lists.append(note('off.' + name));
  else if (!all) lists.append(note('looking'));
  else if (name === 'wifi' && !PC.networks.seen) lists.append(note('blind'), h('button', { className: 'more', dir, textContent: t('allow'), onclick: () => send('open', 'privacy-location') }));
  else {
    const chosen = busy?.name === 'sound' && Date.now() < busy.until ? x => x.id === busy.id : x => x.on, on = all.filter(name === 'sound' ? chosen : x => x.on), off = all.filter(x => !on.includes(x));
    if (on.length) lists.append(cap(name === 'sound' ? 'from' : 'connected'), group(on));
    if (off.length) lists.append(cap(name === 'sound' ? 'to' : name === 'wifi' ? 'around' : 'yours'), group(off));
    if (!all.length || name === 'wifi' && !off.length) lists.append(note('none.' + name));
  }
  const top = h('div', { className: 'top' }, h('button', { className: 'disc', ariaLabel: t('back'), 'data-tip': 'back', html: pcIcon('back'), onclick: () => go('') }), h('b', { dir: 'auto', textContent: t(name) }),
    name !== 'sound' && h('button', { className: 'switch', role: 'switch', ariaLabel: t(name), 'aria-checked': String(!!s?.on), onclick: () => flip(name) }));
  const level = name === 'sound' && s && h('div', { className: 'level', 'data-parts': parts(s.level ?? 0) }, slider('sound', s.level ?? 0, 'side'), h('span', { html: pcIcon(s.muted ? 'mute' : 'loud') }).firstChild);
  return [top, level, lists, h('button', { className: 'more', dir, textContent: t('more.' + name), onclick: () => send('open', TILES[name]) })].filter(Boolean);
}

// ---- what a button is, for a pointer that rests on it ----
const tip = h('div', { className: 'tip' });
let tipOf = '', tipTimer;
function hush() { clearTimeout(tipTimer); tipOf = ''; if (tip.classList.contains('on')) { tip.classList.remove('on'); where(); } }
function explain() {
  const el = tipOf && panel.querySelector(`[data-tip="${tipOf}"]`);
  if (!el) return hush();
  const s = ['wifi', 'bluetooth', 'hotspot', 'quiet', 'airplane'].includes(tipOf) ? now(tipOf) : null, more = TEXT[lang]?.['tip.' + tipOf] ?? '';
  tip.dir = lang === 'ar' ? 'rtl' : 'ltr';
  tip.replaceChildren(t(tipOf) + (s ? ` · ${t(s.on ? 'on' : 'off')}` : ''), h('small', { textContent: more }));
  if (!tip.isConnected) panel.append(tip);
  // Above it, or below where there is no room; always within the panel.
  const p = panel.getBoundingClientRect(), r = el.getBoundingClientRect(), gap = rem() * .8, w = tip.offsetWidth, tallness = tip.offsetHeight;
  const above = r.top - p.top - tallness - gap;
  tip.style.left = Math.max(gap, Math.min(p.width - w - gap, r.left - p.left + (r.width - w) / 2)) + 'px';
  tip.style.top = (above >= gap ? above : r.bottom - p.top + gap) + 'px';
  if (!tip.classList.contains('on')) { tip.classList.add('on'); where(); }
}
panel.addEventListener('pointerover', e => {
  const name = e.target.closest?.('[data-tip]')?.dataset.tip ?? '';
  if (name === tipOf || e.buttons || hand) return;
  hush();
  tipOf = name;
  if (name) tipTimer = setTimeout(explain, 500);
});
panel.addEventListener('pointerleave', hush);
addEventListener('pointerdown', () => { const name = tipOf; hush(); tipOf = name; }, true);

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
  const grid = h('div', { className: 'grid' }), more = [], list = view in LISTS;
  panel.classList.toggle('near', list);
  // The list has the panel's own size, and no less room than a few rows need.
  if (!list && !editing && panel.offsetHeight) tall = panel.offsetHeight / rem();
  panel.style.height = list ? `${Math.max(tall, LEAST)}rem` : '';
  if (list) {
    panel.replaceChildren(...near(view));
    look();
    $('.lists', panel).scrollTop = place;
    keys().forEach((el, n) => { el.dataset.n = n; el.classList.toggle('focus', String(n) === focus); });
    if (tip.classList.contains('on')) explain();
    return where();
  }
  place = 0;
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
      } else if (TILES[x.name]) el.addEventListener('contextmenu', () => x.name in LISTS ? go(x.name) : send('open', TILES[x.name]));
      grid.append(el);
    });
    if (editing) more.push(h('div', { className: 'tile shades' }, ...SHADES.map(c => h('button', { className: c === C.color ? 'on' : '', style: `--c:${c}`, ariaLabel: c, onclick: () => change({ color: c }) }))));
    more.push(h('div', { className: 'foot' }, editing && h('button', { className: 'tile edit', dir: 'auto', textContent: t('reset'), onclick: () => change({ tiles: [], hidden: [] }) }), h('button', { className: 'tile edit', dir: 'auto', textContent: t(editing ? 'done' : 'edit'), onclick: () => go(editing ? '' : 'edit') })));
  }
  panel.replaceChildren(grid, ...more);
  look();
  keys().forEach((el, n) => { el.dataset.n = n; el.classList.toggle('focus', String(n) === focus); });
  if (tip.classList.contains('on')) explain();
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
  const whole = C.panel || view === 'edit' || view in LISTS;
  const all = (whole ? [panel] : [...panel.querySelectorAll('.tile'), ...tip.classList.contains('on') ? [tip] : []]).map(el => {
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
  // A list keeps the size of the tiles that it was opened from.
  const needs = view in LISTS ? Math.max(tall, LEAST) + 4 : rows * STEP + (view === 'edit' ? STEP : 0) + 10;
  root.style.fontSize = Math.min(C.scale / 10, innerHeight / needs) + 'px';
  root.style.setProperty('--cover', C.cover / 100);
  document.body.classList.toggle('boxed', C.panel || view === 'edit' || view in LISTS);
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
listen('control', e => { C = e.payload.control; lang = e.payload.lang; wordsOn(document.documentElement, e.payload.text); look(); redraw(); });
listen('control-key', e => key(e.payload));
listen('control-open', e => {
  open = e.payload.open;
  hush();
  if (open) { document.body.classList.toggle('left', e.payload.side === 'left'); view = ''; busy = null; draw(); }
  document.body.classList.toggle('open', open);
  if (!open) panel.querySelector('.focus')?.classList.remove('focus');
});
invoke('control_load').then(s => { C = s.control; lang = s.lang; PC = s.pc; open = s.open; wordsOn(document.documentElement, s.text); look(); document.body.classList.toggle('open', open); draw(); });
