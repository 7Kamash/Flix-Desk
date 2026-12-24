// The pages of Notchi. Each one gives what stands on it; `live` is called
// every second while it is open, and `uses` names the parts of the computer
// that draw it again.
const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event;
const $ = (s, el = document) => el.querySelector(s), root = document.documentElement, PR = globalThis.MonQuranPrayer;
const MIN = 60e3, clamp = (v, a, b) => Math.max(a, Math.min(b, v));

/// The settings, the computer, and what is kept: `N` is Notchi's part of it.
let A, C, PC = {}, K = {}, N = {}, live = null, uses = [];
const en = () => A?.lang === 'en';
const t = (k, v = {}) => ((TEXT[A?.lang] ?? TEXT.en)[k] ?? k).replace(/\{(\w)\}/g, (_, n) => v[n] ?? '');
const send = (what, value = null) => invoke('pc_do', { what, value });

function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) k === 'style' ? el.style.cssText = v : k === 'html' ? el.innerHTML = v : k === 'dir' || k.startsWith('data-') ? el.setAttribute(k, v) : el[k] = v;
  el.append(...kids.flat().filter(k => k || k === 0));
  return el;
}
const icon = name => h('span', { html: pcIcon(name) }).firstChild;
const col = (cls, ...kids) => h('div', { className: 'col ' + cls }, ...kids), row = (cls, ...kids) => h('div', { className: 'row ' + cls }, ...kids);
const soft = text => h('span', { className: 'soft cut', dir: 'auto', textContent: text });
const round = (name, title, onclick, cls = '') => h('button', { className: 'round ' + cls, title, ariaLabel: title, html: pcIcon(name), onclick });
const pill = (text, onclick, cls = '') => h('button', { className: 'pill ' + cls, textContent: text, onclick });
const choice = (list, get, set) => h('div', { className: 'seg' }, list.map(([v, text]) => pill(text, () => { set(v); draw(); }, 'tiny' + (get() === v ? ' on' : ''))));
/// A ring that says how much of something is done; `--p` is from 0 to 1.
const circle = (style, ...kids) => h('div', { className: 'ring', style, html: '<svg viewBox="0 0 120 120"><circle class="bed" cx="60" cy="60" r="54"/><circle class="way" cx="60" cy="60" r="54" pathLength="100"/></svg>' }).also(el => el.append(...kids));
const nothing = (pic, text) => h('div', { className: 'empty' }, h('i', { html: pcIcon(pic) }), soft(text));

const fmt = (at, o) => new Intl.DateTimeFormat(en() ? 'en-US' : 'ar-u-nu-latn', o).format(at);
/// Two digits, and 00 at midnight: "hour12: false" would make it 24.
const hours = () => ({ hour: '2-digit', hourCycle: A.hour24 ? 'h23' : 'h12' });
const clock = (at, tz) => fmt(at, { ...hours(), minute: '2-digit', timeZone: tz });
/// Without "AM" and "PM": beside the eyes there is no room for them.
const bare = at => new Intl.DateTimeFormat('en-US', { ...hours(), minute: '2-digit' }).formatToParts(at).filter(p => p.type !== 'dayPeriod').map(p => p.value).join('').trim();
const two = n => String(n).padStart(2, '0');
function span(ms) {
  const s = Math.max(0, Math.round(ms / 1000)), hours = Math.floor(s / 3600);
  return (hours ? hours + ':' + two(Math.floor(s / 60) % 60) : Math.floor(s / 60)) + ':' + two(s % 60);
}
function until(at) {
  const all = Math.max(1, Math.ceil((at - Date.now()) / MIN)), hours = Math.floor(all / 60);
  return t('in', { t: hours ? `${hours} ${t('h')} ${all % 60} ${t('m')}` : `${all} ${t('m')}` });
}
const today = (at = Date.now()) => new Date(at).toLocaleDateString('en-CA');
const save = () => invoke('desk_keep', { patch: { notch: N } }).catch(() => {});
/// Changes Notchi's settings from one of its own pages.
function set(patch) {
  for (const [k, v] of Object.entries(patch)) C[k] = v && typeof v === 'object' && !Array.isArray(v) ? { ...C[k], ...v } : v;
  invoke('notch_set', { patch }).catch(() => {});
  redraw(); tip();
}
/// What an older version kept with the rest is a setting now.
function older() {
  const w = N.water, how = N.how;
  if (w && 'goal' in w) { set({ water: { goal: w.goal, every: w.every } }); delete w.goal; delete w.every; save(); }
  if (how) { set({ remind: how }); delete N.how; save(); }
}

// ================= the computer =================
/// What the person just did counts until Windows has followed.
const held = {};
const now = name => (held[name]?.until > Date.now() ? held[name].value : PC[name]) ?? null;
function mine(name, change, ms = 1600) {
  clearTimeout(held[name]?.timer);
  held[name] = { until: Date.now() + ms, value: { ...now(name), ...change }, timer: setTimeout(() => { delete held[name]; changed(name); }, ms) };
}
function flip(name) {
  const on = !now(name)?.on;
  mine(name, { on }, 3000);
  send(name, on);
  draw();
}

/// From 0 to 1. `late`: only when it is let go. `up`: it stands.
function slide(name, get, set, late, up) {
  const el = h('div', { className: 'slide' + (up ? ' up' : ''), role: 'slider', ariaLabel: name, dir: 'ltr' }), paint = v => el.style.setProperty('--n', clamp(v, 0, 1));
  let last = 0, timer;
  const to = v => { last = clamp(v, 0, 1); paint(last); if (!late) timer ??= setTimeout(() => { timer = undefined; set(last); }, 40); };
  const at = e => { const r = el.getBoundingClientRect(); to(up ? (r.bottom - e.clientY) / r.height : (e.clientX - r.left) / r.width); };
  el.addEventListener('pointerdown', e => { if (e.button) return; el.setPointerCapture(e.pointerId); at(e); });
  el.addEventListener('pointermove', e => el.hasPointerCapture(e.pointerId) && at(e));
  if (late) el.addEventListener('pointerup', () => set(last)); else el.addEventListener('wheel', e => { e.stopPropagation(); to(get() - Math.sign(e.deltaY) * .04); });
  el.again = () => el.matches(':active') || paint(get());
  paint(get());
  return el;
}
const level = (name, up) => slide(t(name === 'light' ? 'brightness' : 'sound'), () => (now(name)?.level ?? 0) / 100, v => { const level = Math.round(v * 100); mine(name, { level, ...(name === 'sound' && level ? { muted: false } : {}) }); send(name, level); }, false, up);

function art(cls) {
  const m = now('media'), el = h('div', { className: 'art ' + cls + (m?.cover ? ' full' : ''), html: pcIcon('note') });
  if (m?.cover) el.style.backgroundImage = `url(http://pc.localhost/cover?${m.cover})`;
  return el;
}
/// What is about the song has its picture behind it.
function covered(el) {
  const m = now('media');
  el.classList.add('cover'); el.classList.toggle('full', !!m?.cover);
  if (m?.cover) el.style.setProperty('--art', `url(http://pc.localhost/cover?${m.cover})`);
  return el;
}
function keys(large) {
  const m = now('media');
  const key = (name, on, what = name) => { const b = round(name, t(what), () => { if (what === 'play') { mine('media', { playing: !m.playing }, 700); changed('media'); } send(what); }, 'key'); b.disabled = !m || !on; return b; };
  const play = key(m?.playing ? 'pause' : 'play', true, 'play');
  if (m) { play.classList.replace('key', 'play'); if (!large) play.classList.add('small-play'); }
  return h('div', { className: 'row', dir: 'ltr', style: 'justify-content:center' }, key('prev', m?.prev), play, key('next', m?.next));
}

/// The words of the song with their times, from LRCLIB: only if the person
/// wants them, because the name of the song goes there.
let sung = null, sungOf = '';
async function lyrics() {
  const m = now('media'), of = C.music.lyrics && m?.title ? m.title + '|' + m.artist : '';
  if (of === sungOf) return;
  sungOf = of; sung = null;
  if (!of) return;
  const ask = async (path, more = {}) => { const got = await fetch(`https://lrclib.net/api/${path}?` + new URLSearchParams({ track_name: m.title, artist_name: m.artist, ...more })); return got.ok ? got.json() : null; };
  try {
    const one = m.length ? await ask('get', { duration: Math.round(m.length / 1000) }) : null;
    const found = one?.syncedLyrics ? one : (await ask('search'))?.find(x => x.syncedLyrics && (!m.length || Math.abs(x.duration - m.length / 1000) < 4));
    if (sungOf !== of || !found) return;
    sung = found.syncedLyrics.split('\n').flatMap(l => { const at = /^\[(\d+):(\d+(?:\.\d+)?)\]\s*(.*)/.exec(l); return at ? [[(at[1] * 60 + +at[2]) * 1000, at[3]]] : []; });
  } catch {}
}
/// The line that is sung now, and those around it.
function verse(m = now('media')) {
  if (!sung?.length || !m) return null;
  const at = heard(m) + C.music.shift * 100, i = sung.findLastIndex(l => l[0] <= at);
  return [sung[i - 1]?.[1], sung[i]?.[1] ?? '', sung[i + 1]?.[1]];
}
const singing = () => C.music.line && now('media')?.playing && verse()?.[1] || '';

const heard = m => clamp(m.position + (m.playing && m.at ? Date.now() - m.at : 0), 0, m.length || 0);

// ================= the prayers =================
let table = null, tableOf = '';
const place = () => A.place ?? PR.guess(), method = p => A.method !== 'auto' && PR.METHODS[A.method] ? A.method : p.method;
const day = (p, at = Date.now()) => PR.today(p, method(p), 'std', at, table, A.tune);
const prayer = (k, p, at) => t(k === 'dhuhr' && PR.isFriday(p.tz, at) ? 'jumuah' : k);
/// The official times when they can be had, as on the desktop.
async function times() {
  const p = place(), of = JSON.stringify([p, A.method, A.source, today()]);
  if (tableOf === of) return;
  tableOf = of; table = null;
  if (A.source !== 'online' || !p) return;
  const got = await PR.loadTable(p, method(p)).catch(() => null);
  if (tableOf !== of) return;
  table = got;
  if (!got?.official) setTimeout(() => { if (tableOf === of) tableOf = ''; }, 10 * MIN);
}

/// The person's own sound, or one of ours.
/// The person's own sound can be a long one: it stops from the prayers' page.
function hush() { prayerSound.now?.pause(); prayerSound.now = null; if (open && page === 'prayers') draw(); }
function prayerSound(kind = C.prayer.sound) {
  const own = kind === 'file';
  if (!own && !RECORDED.includes(kind)) return kind !== 'none' && ring(kind, C.prayer.volume);
  hush();
  const a = prayerSound.now = new Audio(`http://sound.localhost/${own ? 'own?' + Date.now() : kind}`);
  a.volume = C.prayer.volume / 100;
  a.onended = hush;
  if (open && page === 'prayers') draw();
  a.play().catch(() => ring('bells', C.prayer.volume));
}

// ================= the timers =================
const TM = { kind: 'focus', focus: { phase: 'focus', all: 25 * MIN, left: 25 * MIN, end: 0, round: 0 }, count: { all: 10 * MIN, left: 10 * MIN, end: 0 }, watch: { sum: 0, from: 0 } };
const rest = x => x.end ? Math.max(0, x.end - Date.now()) : x.left;
const passed = () => TM.watch.sum + (TM.watch.from ? Date.now() - TM.watch.from : 0);
/// The one that runs, as a text for the small shape.
function running() {
  const x = [TM.focus, TM.count].filter(x => x.end).sort((a, b) => a.end - b.end)[0];
  return x ? span(rest(x)) : TM.watch.from ? span(passed()) : '';
}
function phase(name) { const all = C.timer[name] * MIN; Object.assign(TM.focus, { phase: name, all, left: all, end: 0 }); }
function timers() {
  const { focus: f, count: c } = TM;
  if (f.end && Date.now() >= f.end) {
    const was = f.phase;
    if (was === 'focus') f.round++;
    phase(was !== 'focus' ? 'focus' : f.round % C.timer.rounds ? 'short' : 'long');
    if (C.timer.chain) f.end = Date.now() + f.left;
    if (page === 'timer') redraw();
    tell({ icon: 'timer', title: t('done'), text: t(was === 'focus' ? 'rest' : 'back'), page: 'timer', ring: true, own: true });
  }
  if (c.end && Date.now() >= c.end) {
    Object.assign(c, { left: c.all, end: 0 });
    tell({ icon: 'timer', title: t('done'), text: `${Math.round(c.all / MIN)} ${t('min')}`, page: 'timer', ring: true, own: true });
  }
}

// ================= water and the reminders =================
const water = () => { const w = N.water ??= {}; if (w.day !== today()) Object.assign(w, { day: today(), ml: 0 }); return w; };
function drink(ml) { const w = water(); w.ml = clamp(w.ml + ml, 0, 20000); w.last = Date.now(); save(); draw(); }
const started = Date.now();
function reminders() {
  const w = water(), { goal, every, from, to } = C.water, hour = new Date().getHours();
  // From ten in the evening to six is fine too.
  const awake = from === to || (from < to ? hour >= from && hour < to : hour >= from || hour < to);
  if (every && awake && w.ml < goal && Date.now() - Math.max(w.last ?? 0, started) >= every * MIN) {
    w.last = Date.now(); save();
    tell({ icon: 'water', title: t('drink'), text: `${(w.ml / 1000).toFixed(2)} ${t('of', { n: goal / 1000 })}`, page: 'water', own: true, ring: true });
  }
  // What was done on another day goes with it.
  if (C.tasks.done === 'day' && N.tasks?.some(x => x.done && x.on && x.on !== today())) { N.tasks = N.tasks.filter(x => !(x.done && x.on && x.on !== today())); save(); if (page === 'tasks') redraw(); }
  for (const r of N.remind ?? []) {
    if (Date.now() < r.next) continue;
    if (r.again) r.next = Date.now() + r.every * MIN; else N.remind = N.remind.filter(x => x !== r);
    save();
    tell({ icon: 'remind', title: r.text, page: 'remind', ring: true, own: true });
  }
}

// ================= the weather =================
/// From Open-Meteo, which asks for no name and no key; the place goes there
/// only to about a kilometre.
let W = {};
const SKY = c => c === 0 ? 'sunny' : c <= 2 ? 'partly' : c === 3 ? 'cloud' : c <= 48 ? 'fog' : c >= 95 ? 'storm' : c >= 71 && c <= 77 || c === 85 || c === 86 ? 'snow' : 'rain';
const deg = c => '\u200e' + Math.round(C.weather.fahrenheit ? c * 1.8 + 32 : c) + '°', wind = v => C.weather.wind === 'ms' ? `${(v / 3.6).toFixed(1)} m/s` : C.weather.wind === 'mph' ? `${Math.round(v / 1.609)} mph` : `${Math.round(v)} km/h`;
const sky = (code, light) => { const s = SKY(code); return !light && (s === 'sunny' || s === 'partly') ? 'moon' : s; };
async function weather() {
  const p = place(), of = p && `${(+p.lat).toFixed(2)},${(+p.lng).toFixed(2)}`;
  if (!p || W.busy || W.of === of && Date.now() - W.at < (W.now ? 20 : 1) * MIN) return;
  W = { ...(W.of === of ? W : {}), of, at: Date.now(), busy: true };
  try {
    const [lat, lng] = of.split(',');
    const got = await fetch(`https://api.open-meteo.com/v1/forecast?latitude=${lat}&longitude=${lng}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day&hourly=temperature_2m,weather_code,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&timeformat=unixtime&forecast_days=6`, { cache: 'no-store' });
    if (!got.ok) throw 0;
    const { current, hourly, daily } = await got.json();
    Object.assign(W, { now: current, hourly, daily });
  } catch {}
  W.busy = false;
  if (page === 'weather') redraw();
}

// ================= the shelf =================
const SHELF = { side: 'texts', texts: [], files: [] };
function keep(kind, list) { SHELF[kind] = [...new Set([...list, ...SHELF[kind]])].slice(0, C.shelf.most); stay(); if (page === 'shelf') redraw(); }
/// Files can stay for the next time; texts never leave the memory.
function stay() { if (kept !== (kept = JSON.stringify(C.shelf.keep ? SHELF.files : []))) { N.shelf = C.shelf.keep ? SHELF.files : undefined; save(); } }
let kept = '[]';

// ================= typing =================
let typing = false;
function field(hint, enter) {
  const el = h('input', { className: 'type', placeholder: hint, dir: root.dir, maxLength: 200, spellcheck: false });
  const over = () => { if (typing) { typing = false; invoke('notch_typing', { on: false }); left(); } };
  // While the keyboard comes over, the window loses it once more for a moment.
  const soon = () => setTimeout(() => { if (document.activeElement !== el || !document.hasFocus()) over(); }, 300);
  el.addEventListener('pointerdown', () => { if (!typing) { typing = true; invoke('notch_typing', { on: true }).then(() => { el.focus(); soon(); }); } });
  el.addEventListener('blur', () => document.activeElement === el ? soon() : over());
  el.addEventListener('keydown', e => {
    if (e.key === 'Escape') { el.blur(); close(true); }
    if (e.key === 'Enter' && el.value.trim()) { enter(el.value.trim()); el.value = ''; }
  });
  return el;
}
const list = (items, empty, pic) => h('div', { className: 'list' + (items.length ? '' : ' mid2') }, items.length ? items : nothing(pic, empty));
const cross = f => h('button', { className: 'x', ariaLabel: t('clear'), html: pcIcon('cross'), onclick: e => { e.stopPropagation(); f(); } });

let looked = new Date(), asking = false;
let notes = null, notesAt = 0;
async function readNotes(ask = false) {
  notesAt = Date.now();
  const got = await invoke('notes_list', { ask }).catch(() => null);
  if (got && JSON.stringify(got) !== JSON.stringify(notes)) { notes = got; if (page === 'notes') redraw(); }
}

const PAGES = {
  home() {
    uses = ['media', 'quiet'];
    const m = now('media'), p = place(), big = h('span', { className: 'huge', dir: 'ltr', style: 'font-size:4.4rem' }), next = h('span', { className: 'cut' }), line = h('div', { className: 'thin-line', hidden: !m?.length });
    live = () => { big.textContent = bare(Date.now()); if (p) { const r = day(p); next.textContent = `${prayer(r.next, p, r.at)} ${until(r.at)}`; } if (m?.length) line.style.setProperty('--n', heard(m) / m.length); };
    live();
    const open = (n, to) => C.hidden.includes(to) ? null : round(n, t(to), () => go(to));
    return [
      col('card grow', row('', art('mini'), col('grow', h('b', { className: 'cut', dir: 'auto', style: 'font-size:1.45rem', textContent: m?.title || t('music') }), soft(m ? m.artist || m.app : t('idle'))).also(el => el.style.gap = '.1rem')), line.also(el => el.style.marginTop = 'auto'), h('div', { style: m?.length ? '' : 'margin-top:auto' }, keys())).also(covered),
      col('grow', col('card grow mid2', big, p && h('span', { className: 'chip' }, icon('prayer'), next)).also(el => el.style.gap = '.9rem'),
        h('div', { className: 'card strip' }, round('settings', t('settings'), () => { settings(); }), round('quiet', t('quiet'), () => flip('quiet'), now('quiet')?.on ? 'on' : ''), round('lock', t('lock'), () => send('lock')), round('capture', t('capture'), () => { close(true); send('capture'); }), open('timer', 'timer') ?? open('tasks', 'tasks'))),
    ];
  },
  music() {
    uses = ['media', 'sound'];
    const m = now('media');
    if (!m) return col('grow mid2', nothing('note', t('idle')));
    const at = h('span', { className: 'soft', dir: 'ltr' }), all = h('span', { className: 'soft', dir: 'ltr', textContent: span(m.length) });
    const line = slide(t('music'), () => m.length ? heard(m) / m.length : 0, v => { const to = Math.round(v * m.length); m.position = to; m.at = Date.now(); send('seek', to); }, true);
    if (!m.seek) line.style.pointerEvents = 'none';
    const words = h('div', { className: 'words', dir: 'auto' });
    let words_ = '';
    live = () => {
      line.again(); at.textContent = span(heard(m));
      const v = C.music.lyrics && verse(m), key = JSON.stringify(v);
      if (v && key !== words_) { words_ = key; words.replaceChildren(h('b', { textContent: v[1] || '♪' }), h('small', { textContent: v[2] ?? '' })); }
      words.hidden = !v;
    };
    live();
    return [art('big'), col('grow', h('b', { className: 'cut', dir: 'auto', style: 'font-size:1.8rem;line-height:1.25', textContent: m.title }), soft(m.artist || m.app), words,
      m.length > 0 && h('div', { className: 'row', dir: 'ltr' }, at, line, all), keys(true),
      now('sound') && h('div', { className: 'row', dir: 'ltr' }, icon(now('sound').muted ? 'mute' : 'loud'), level('sound'))).also(el => { el.style.justifyContent = 'center'; el.style.gap = '.6rem'; })];
  },
  timer() {
    const kind = TM.kind, x = TM[kind], watch = kind === 'watch', going = watch ? x.from : x.end;
    const big = h('span', { className: 'huge', dir: 'ltr', style: 'font-size:2.9rem' }), ring = circle('', big);
    if (kind === 'focus' && x.phase !== 'focus') ring.style.setProperty('--c', '#34c759');
    live = () => { big.textContent = span(watch ? passed() : rest(x)); ring.style.setProperty('--p', watch ? passed() % MIN / MIN : rest(x) / x.all); };
    live();
    const more = d => { x.all = clamp(x.all + d * MIN, MIN, 600 * MIN); x.left = x.all; if (kind === 'focus') set({ timer: { [x.phase]: x.all / MIN } }); draw(); };
    const start = () => {
      if (watch) going ? Object.assign(x, { sum: passed(), from: 0 }) : x.from = Date.now();
      else going ? Object.assign(x, { left: rest(x), end: 0 }) : x.end = Date.now() + x.left;
      draw(); tip();
    };
    const again = () => { if (watch) Object.assign(x, { sum: 0, from: 0 }); else Object.assign(x, { left: x.all, end: 0 }); draw(); tip(); };
    return [ring, col('grow', row('', choice(['focus', 'count', 'watch'].map(k => [k, t(k)]), () => TM.kind, k => TM.kind = k)),
      kind === 'focus' && row('', choice(['focus', 'short', 'long'].map(k => [k, t('p.' + k)]), () => x.phase, phase)),
      !watch && row('', round('minus', '−', () => more(x.all <= 5 * MIN ? -1 : -5)), h('b', { textContent: `${Math.round(x.all / MIN)} ${t('min')}` }), round('plus', '+', () => more(x.all < 5 * MIN ? 1 : 5))).also(el => going && (el.style.visibility = 'hidden')),
      row('', pill(t(going ? 'pause' : 'start'), start, 'main'), pill(t('reset'), again))).also(el => el.style.cssText = 'justify-content:center;gap:.5rem')];
  },
  water() {
    const w = water(), { goal, glass, every } = C.water, round_ = circle(`--c:#4aa8ff;--p:${Math.min(1, w.ml / goal)}`, col('mid2', h('span', { className: 'huge', style: 'font-size:2.8rem', textContent: (w.ml / 1000).toFixed(2) }), soft(t('of', { n: goal / 1000 }))).also(el => el.style.gap = '.2rem'));
    const aim = d => set({ water: { goal: clamp(goal + d, 500, 6000) } }), much = n => `+${n} ${t('ml')}`;
    return [round_, col('grow', row('', pill(much(glass), () => drink(glass), 'main'), pill(much(glass * 2), () => drink(glass * 2)), w.ml > 0 && pill(t('undo'), () => drink(-glass))),
      row('', soft(t('goal')), round('minus', '−', () => aim(-250)), h('b', { dir: 'ltr', textContent: `${goal / 1000} L` }), round('plus', '+', () => aim(250))),
      row('', soft(t('every')), choice([[0, t('off')], [30, '30 ' + t('min')], [60, '60 ' + t('min')], [120, '120 ' + t('min')]], () => every, v => { w.last = Date.now(); save(); set({ water: { every: v } }); }))).also(el => el.style.justifyContent = 'center')];
  },
  shelf() {
    const side = SHELF.side, all = SHELF[side], out = x => { SHELF[side] = SHELF[side].filter(y => y !== x); stay(); draw(); };
    const text = x => { const el = h('button', { className: 'item', onclick: () => { invoke('copy_text', { text: x }); $('.cut', el).textContent = t('copied') + ' ✓'; } }, h('span', { className: 'cut', dir: 'auto', textContent: x.replace(/\s+/g, ' ').slice(0, 200) }), cross(() => out(x))); return el; };
    const file = x => h('button', { className: 'item', title: x, onclick: () => invoke('notch_file', { path: x, folder: false }) }, h('span', { className: 'logo', textContent: (/\.(\w{1,4})$/.exec(x)?.[1] ?? '·').slice(0, 3) }).also(el => el.style.fontSize = '.9rem'), h('span', { className: 'cut', dir: 'auto', textContent: x.split('\\').pop() }),
      h('span', { className: 'x', html: pcIcon('folder'), onclick: e => { e.stopPropagation(); invoke('notch_file', { path: x, folder: true }); } }), cross(() => out(x)).also(el => el.style.marginInlineStart = '0'));
    return col('grow', row('', choice([['texts', t('texts')], ['files', t('files')]], () => side, v => SHELF.side = v), all.length > 0 && pill(t('clear'), () => { SHELF[side] = []; stay(); draw(); }, 'tiny').also(el => el.style.marginInlineStart = 'auto')), list(all.map(side === 'texts' ? text : file), t(side === 'texts' ? 'noTexts' : 'noFiles'), 'shelf'));
  },
  tasks() {
    const box = h('div', { style: 'display:contents' });
    const again = () => { save(); fill(); }, fill = () => {
      const all = N.tasks ?? [], open = all.filter(x => !x.done).length;
      box.replaceChildren(list(all.map(x => h('button', { className: 'item' + (x.done ? ' done' : ''), onclick: () => { x.done = !x.done; x.on = today(); again(); if (x.done && C.tasks.done === 'now') setTimeout(() => { if (x.done) { N.tasks = N.tasks.filter(y => y !== x); again(); tip(); } }, 700); } }, h('span', { className: 'box', html: pcIcon('check') }), h('span', { className: 'cut', dir: 'auto', textContent: x.text }), cross(() => { N.tasks = N.tasks.filter(y => y !== x); again(); }))), t('noTasks'), 'tasks'));
      if (all.length) box.append(soft(open ? t('left', { n: open }) : t('all')));
    };
    fill();
    return col('grow', field(t('addTask'), text => { const one = { text, done: false }, all = N.tasks ?? []; N.tasks = (C.tasks.top ? [one, ...all] : [...all, one]).slice(0, 200); again(); }), box).also(el => el.style.gap = '.6rem');
  },
  calendar() {
    const n = new Date(), first = new Date(looked.getFullYear(), looked.getMonth(), 1), from = { sat: 6, sun: 0, mon: 1 }[C.calendar.week] ?? (en() ? 0 : 6), lead = (first.getDay() - from + 7) % 7;
    const cells = Array.from({ length: 7 }, (_, i) => h('span', { className: 'h', textContent: fmt(new Date(2023, 0, 1 + from + i), { weekday: en() ? 'short' : 'narrow' }) }));
    for (let i = 0; i < 42; i++) { const d = new Date(first.getFullYear(), first.getMonth(), 1 - lead + i); if (i >= 35 && d.getMonth() !== first.getMonth()) break; cells.push(h('span', { className: d.toDateString() === n.toDateString() ? 'on' : d.getMonth() !== first.getMonth() ? 'off' : '', textContent: d.getDate() })); }
    const turn = by => { looked = new Date(first.getFullYear(), first.getMonth() + by, 1); draw(); };
    const hijri = new Intl.DateTimeFormat((en() ? 'en' : 'ar') + '-u-ca-islamic-umalqura-nu-latn', { day: 'numeric', month: 'long', year: 'numeric' }).format(+n + C.calendar.shift * 1440 * MIN);
    return [h('div', { className: 'month' }, ...cells), col('card mid2', h('span', { className: 'huge', textContent: n.getDate() }), h('b', { textContent: fmt(n, { weekday: 'long' }) }), C.calendar.hijri && soft(hijri),
      row('', pill('‹', () => turn(en() ? -1 : 1), 'tiny turn'), h('b', { textContent: fmt(first, { month: 'short', year: 'numeric' }), style: 'font-size:1.1rem;white-space:nowrap' }), pill('›', () => turn(en() ? 1 : -1), 'tiny turn')).also(el => el.dir = 'ltr')).also(el => { el.style.cssText = 'width:17rem;gap:.4rem;padding-inline:.8rem'; })];
  },
  prayers() {
    const p = place();
    if (!p) return col('grow mid2', icon('prayer'), pill(t('cityDo'), () => { close(true); invoke('open_settings', { page: 'desk' }); }, 'main'));
    const box = col('grow').also(el => el.style.justifyContent = 'space-between');
    let was = '';
    live = () => {
      const r = day(p), at = Date.now(), u = clamp((at - r.times.sunrise) / (r.times.maghrib - r.times.sunrise), 0, 1), key = JSON.stringify([r.next, Math.floor(at / MIN)]);
      if (key === was) return;
      was = key;
      const mix = (a, b) => a + (b - a) * u, P = [[10, 50], [200, -26], [390, 50]], a = [0, 1].map(i => mix(P[0][i], P[1][i])), b = [0, 1].map(i => mix(P[1][i], P[2][i])), s = [0, 1].map(i => mix(a[i], b[i]));
      box.replaceChildren(...[row('', h('b', { style: 'font-size:1.6rem', textContent: prayer(r.next, p, r.at) }), h('b', { className: 'soft', textContent: until(r.at) }), prayerSound.now ? pill(t('hush'), hush, 'main').also(el => el.style.marginInlineStart = 'auto') : soft(en() ? p.en : p.ar).also(el => el.style.marginInlineStart = 'auto')),
        C.prayer.view === 'sky' && h('div', { style: 'direction:ltr', html: `<svg class="arc" viewBox="0 0 400 56" preserveAspectRatio="none"><defs><linearGradient id="day-light" x2="0" y2="1"><stop stop-color="var(--a)" stop-opacity=".34"/><stop offset="1" stop-color="var(--a)" stop-opacity="0"/></linearGradient></defs><path class="sky" d="M10 50Q200-26 390 50z"/><path d="M10 50Q200-26 390 50"/><path class="way" d="M10 50Q${a} ${s}"/>${u > 0 && u < 1 ? `<circle cx="${s[0]}" cy="${s[1]}" r="6" fill="#ffc53d" stroke="none"/>` : ''}</svg>` }),
        h('div', { className: 'times' + (C.prayer.view === 'sky' ? '' : ' cells') }, ...PR.ORDER.map(k => { const next = k === r.next, when = next ? r.at : r.times[k]; return h('div', { className: next ? 'on' : when < at ? 'past' : '' }, h('span', { textContent: prayer(k, p, when) }), h('b', { textContent: clock(when, p.tz) })); }))].filter(Boolean));
    };
    live();
    return box;
  },
  control() {
    uses = ['wifi', 'bluetooth', 'airplane', 'quiet', 'hotspot', 'light', 'sound', 'media'];
    const has = k => !C.control.hidden.includes(k) && PC[k] !== null, m = now('media');
    const bar = (name, pic) => has(name) && h('div', { className: 'stand', 'data-page': name === 'light' ? 'display' : 'sound' }, level(name, true), icon(pic));
    const tile = (k, where) => { const x = now(k); return h('button', { className: 'tile' + (x?.on ? ' on' : ''), 'data-page': where, title: t(k), onclick: () => flip(k) }, h('i', { html: pcIcon(k) }), h('b', { className: 'cut', textContent: t(k + '_') === k + '_' ? t(k) : t(k + '_') }), h('small', { className: 'cut', dir: 'auto', textContent: x?.on ? x.name || t('on') : t('off') })); };
    const flips = [['airplane', 'network-airplanemode'], ['wifi', 'network-wifi'], ['bluetooth', 'bluetooth'], ['hotspot', 'network-mobilehotspot'], ['quiet', 'notifications']].filter(([k]) => has(k)).map(x => tile(...x));
    // PC.power is the battery, not this button.
    const slim = (k, f) => !C.control.hidden.includes(k) && h('button', { className: 'slim', title: t(k === 'settings' ? 'windows' : k), ariaLabel: t(k === 'settings' ? 'windows' : k), html: pcIcon(k), onclick: f });
    const music = has('media') && h('div', { className: 'tile song' + (m?.cover ? ' full' : '') }, art('mini'), round(m?.playing ? 'pause' : 'play', t('play'), () => { mine('media', { playing: !m.playing }, 700); changed('media'); send('play'); }).also(el => el.disabled = !m), h('b', { className: 'cut', dir: 'auto', textContent: m?.title || t('music') }), h('small', { className: 'cut', dir: 'auto', textContent: m ? m.artist || m.app : t('idle') }));
    const small = [slim('lock', () => send('lock')), slim('capture', () => { close(true); send('capture'); }), slim('power', () => { asking = true; draw(); }), slim('settings', () => send('settings'))].filter(Boolean);
    const above = Math.max(3, flips.length - 1), sure = [['sleep', 'sleep'], ['restart', 'restart'], ['shutdown', 'power']].map(([k, pic]) => h('button', { className: 'tile ask', onclick: () => { asking = false; close(true); send(k); } }, h('i', { html: pcIcon(pic) }), h('b', { className: 'cut', textContent: t(k) })));
    return [bar('light', 'sun'), bar('sound', now('sound')?.muted ? 'mute' : 'loud'),
      col('grow deck', ...(asking ? [row('', ...sure), row('', pill(t('cancel'), () => { asking = false; draw(); }))] : [flips.length > 0 && row('', ...flips.slice(0, above)), row('', ...flips.slice(above), music, small.length > 0 && h('div', { className: 'slims' }, ...small))]).filter(x => x && x.children.length))];
  },
  remind() {
    const how = C.remind, box = h('div', { style: 'display:contents' });
    const fill = () => { const all = N.remind ?? []; box.replaceChildren(list(all.map(r => h('div', { className: 'item' }, icon('remind'), h('span', { className: 'cut', dir: 'auto', textContent: r.text }), soft(until(r.next)).also(el => el.style.flex = 'none'), cross(() => { N.remind = N.remind.filter(x => x !== r); save(); fill(); }))), t('noRemind'), 'alarm')); };
    let minute = 0;
    live = () => { const m = Math.floor(Date.now() / 10e3); if (m !== minute) { minute = m; fill(); } };
    live();
    return col('grow', field(t('addRemind'), text => { N.remind = [{ text, every: how.every, again: how.again, next: Date.now() + how.every * MIN }, ...(N.remind ?? [])].slice(0, 50); save(); fill(); }),
      row('', choice([10, 30, 60, 120].map(n => [n, `${n} ${t('min')}`]), () => how.every, v => set({ remind: { every: v } })), h('span', { style: 'flex:1' }), choice([[false, t('once')], [true, t('again')]], () => how.again, v => set({ remind: { again: v } }))), box).also(el => el.style.gap = '.6rem');
  },
  weather() {
    const p = place();
    if (!p) return col('grow mid2', soft(t('city')), pill(t('cityDo'), () => { close(true); invoke('open_settings', { page: 'desk' }); }, 'main'));
    live = weather;
    weather();
    if (!W.now) return col('grow mid2', soft(t(W.busy ? 'wait' : 'noNet')));
    const c = W.now, i = Math.max(0, W.hourly.time.findIndex(x => x * 1000 > Date.now()));
    const six = (n, f) => h('div', { className: 'six' }, ...Array.from({ length: 6 }, (_, k) => f(n + k)));
    return [col('card mid2', icon(sky(c.weather_code, c.is_day)).also(el => el.style.cssText = 'width:4rem;height:4rem'), h('span', { className: 'huge', dir: 'ltr', textContent: deg(c.temperature_2m) }), soft(en() ? p.en : p.ar)).also(el => { el.style.width = '12rem'; el.style.gap = '.5rem'; }),
      col('grow', row('', soft(t('feels', { t: deg(c.apparent_temperature) })), soft(`${t('humid')} ${c.relative_humidity_2m}%`), soft(`${t('wind')} ‎${wind(c.wind_speed_10m)}`)).also(el => el.style.gap = '1.4rem'),
        six(i, k => h('div', { className: k === i ? 'now' : '' }, h('span', { className: 'soft', textContent: fmt(W.hourly.time[k] * 1000, { ...hours(), timeZone: p.tz }) }), icon(sky(W.hourly.weather_code[k], W.hourly.is_day[k])), h('b', { dir: 'ltr', textContent: deg(W.hourly.temperature_2m[k]) }))),
        six(0, k => h('div', {}, h('span', { className: 'soft', textContent: k ? fmt(W.daily.time[k] * 1000 + 12 * 60 * MIN, { weekday: 'short' }) : t('today') }), h('span', { dir: 'ltr' }, h('b', { textContent: deg(W.daily.temperature_2m_max[k]) }), ' ', h('em', { textContent: deg(W.daily.temperature_2m_min[k]) }))))).also(el => el.style.justifyContent = 'space-between')];
  },
  notes() {
    uses = ['quiet'];
    live = () => { if (Date.now() - notesAt > 4000) readNotes(); };
    live();
    if (!notes) return col('grow mid2', soft(t('wait')));
    if (notes.access !== 'allowed') return col('grow mid2', soft(t(notes.access === 'denied' ? 'denied' : notes.access === 'none' ? 'none' : 'allow')), notes.access === 'denied' ? pill(t('openSet'), () => send('open', 'privacy-notifications'), 'main') : notes.access === 'ask' && pill(t('allowDo'), () => readNotes(true), 'main'));
    const gone = id => { notes.all = id === null ? [] : notes.all.filter(n => n.id !== id); invoke('notes_remove', { id }); draw(); };
    const ago = at => { const m = Math.floor((Date.now() - at) / MIN); return m < 1 ? t('now') : m < 60 ? `${m} ${t('m')}` : m < 1440 ? `${Math.floor(m / 60)} ${t('h')}` : fmt(at, { day: 'numeric', month: 'short' }); };
    return col('grow', row('', round('quiet', t('quiet'), () => flip('quiet'), now('quiet')?.on ? 'on' : '').also(el => el.style.cssText = 'width:2.4rem;height:2.4rem'), soft(String(notes.all.length || '')), notes.all.length > 0 && pill(t('clear'), () => gone(null), 'tiny').also(el => el.style.marginInlineStart = 'auto')),
      list(notes.all.map(n => h('div', { className: 'item' }, h('span', { className: 'logo', textContent: n.logo ? '' : (n.app || '·')[0], style: n.logo ? `background-image:url(${n.logo});background-color:transparent` : '' }), col('grow', h('b', { className: 'cut', dir: 'auto', textContent: n.title || n.app }), n.text && soft(n.text.replace(/\s+/g, ' '))).also(el => el.style.gap = '0'), soft(ago(n.at)).also(el => el.style.flex = 'none'), cross(() => gone(n.id)))), t('noNotes'), 'remind'));
  },
};
const PICTURE = { home: 'home', music: 'note', timer: 'timer', water: 'water', shelf: 'shelf', tasks: 'tasks', calendar: 'calendar', prayers: 'prayer', control: 'sliders', remind: 'alarm', weather: 'sky', notes: 'remind' };
