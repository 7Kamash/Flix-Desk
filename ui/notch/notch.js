// Notchi itself: small it shows what the person chose for its three places,
// the music or a timer; under the pointer it opens on its pages.
globalThis.chrome = { storage: { local: { get: async k => ({ [k]: K[k] }), set: async o => { Object.assign(K, o); invoke('desk_keep', { patch: o }).catch(() => {}); } } } };
Element.prototype.also = function (f) { f(this); return this; };

const el = $('#notch'), body = document.body, nav = $('#dots');
let page = 'home', open = false, said = null, hidden = false, gaming = false, filled = false, icons = false, inside = false, closedAt = 0;

// ================= its size =================
/// In steps of 10 pixels. While it floats it is a little below the edge.
const GAP = .8;
let wide = 19, mode = '', was = [0, 0], shaped;
const float = () => C.look.shape === 'float';
const size = { open: () => [52, icons ? 23.8 : 21], tell: () => [38, Math.max(4.6, C.look.thick / 10)], line: () => [34, C.look.thick / 10], thin: () => [12, .7], small: () => [wide, C.look.thick / 10] };
/// What of the window is there: it grows before the shape does, and shrinks
/// after it.
function lay(force) {
  const to = open ? 'open' : said ? 'tell' : filled && !inside ? 'thin' : singing() ? 'line' : 'small', now = size[to]();
  if (to === mode && now + '' === was + '' && !force) return;
  const tell = ([w, h]) => {
    const rem = parseFloat(getComputedStyle(root).fontSize), more = to === 'open' ? 1 : 0, down = float() ? GAP : 0;
    invoke('notch_shape', { shape: [innerWidth / 2 - (w / 2 + 1.2 + more / 2) * rem, 0, (w + 2.4 + more) * rem, (h + down + more * .6) * rem], open });
  };
  const both = [Math.max(was[0], now[0]), Math.max(was[1], now[1])];
  mode = to; was = now;
  el.className = to;
  el.style.width = now[0] + 'rem'; el.style.height = now[1] + 'rem';
  el.style.setProperty('--r', Math.min(now[1] / 2, to === 'open' ? 3 : 2.3) + 'rem');
  // The light that runs along the edge is as long as suits it.
  rim.style.setProperty('--long', Math.min(20, Math.max(7, (now[0] + now[1]) * .34)) + 'rem');
  clearTimeout(shaped);
  tell(force ? now : both);
  if (!force && both + '' !== now + '') shaped = setTimeout(() => tell(now), C.look.quick ? 240 : 500);
}

// ================= small =================
const eyes = () => { const e = h('span', { className: 'eyes', html: '<i></i><i></i>' }); look(e); return e; };
/// The eyes go after the pointer in steps of their own. As a transition of the
/// page each of them would be drawn with every picture of the screen, for as
/// long as the mouse moves.
/// What moves takes its steps at the same moments, so that one picture does for
/// all of it.
const beatIn = ms => ms - performance.now() % ms;
let gaze = [0, 0], goal = gaze, looking;
function look(e) { e.style.setProperty('--gx', gaze[0].toFixed(3)); e.style.setProperty('--gy', gaze[1].toFixed(3)); }
function follow() {
  const way = gaze.map((v, i) => goal[i] - v), there = Math.hypot(...way) < .06;
  gaze = there ? goal : gaze.map((v, i) => v + way[i] * .4);
  document.querySelectorAll('.eyes').forEach(look);
  looking = there ? undefined : setTimeout(follow, beatIn(30));
}
const rim = $('.rim', el), aura = $('.aura', el);
const waves = () => h('span', { className: 'waves', html: '<i></i><i></i><i></i><i></i>' });
/// What can stand in one of the three places: its text, a drawing or a ring
/// that says how full something is, and a word before it.
const SLOTS = {
  clock: () => ({ text: bare(Date.now()), cls: 'time' }),
  date: () => ({ text: fmt(Date.now(), { weekday: 'short', day: 'numeric', month: 'short' }) }),
  weather() { weather(); return W.now ? { pic: sky(W.now.weather_code, W.now.is_day), text: deg(W.now.temperature_2m) } : { pic: 'sky', text: '–' }; },
  prayer() { const p = place(); if (!p) return { pic: 'prayer', text: '–' }; const r = day(p); return { pic: 'prayer', text: `${prayer(r.next, p, r.at)} ${bare(r.at, p.tz)}` }; },
  battery() { const b = battery(); return b ? { ring: b.percent / 100, color: b.charging || b.percent > 40 ? '#34c759' : b.percent > 20 ? '#ffb340' : '#ff453a', text: b.percent + '%' } : { pic: 'battery', text: '–' }; },
  cpu: () => ({ word: 'CPU', ring: (now('load')?.cpu ?? 0) / 100, text: (now('load')?.cpu ?? 0) + '%' }),
  ram: () => ({ word: 'RAM', ring: (now('load')?.ram ?? 0) / 100, text: (now('load')?.ram ?? 0) + '%' }),
  tasks() { const all = N.tasks ?? [], n = all.filter(x => x.done).length; return { ring: all.length ? n / all.length : 0, text: `${n}/${all.length}` }; },
  water() { const w = water(); return { ring: Math.min(1, w.ml / C.water.goal), color: '#4aa8ff', text: (w.ml / 1000).toFixed(2) }; },
};
const sides = () => [C.small.left, C.small.middle, C.small.right];
/// The computer's own battery, or the emptiest of the mouse, the keyboard …
let devices = [], devicesAt = 0;
function battery() {
  if (Date.now() - devicesAt > 20e3 && !now('power')) { devicesAt = Date.now(); invoke('status').then(s => { devices = s?.devices ?? []; }).catch(() => {}); }
  return now('power') ?? devices.filter(d => d.percent >= 0).sort((a, b) => a.percent - b.percent)[0];
}
function slot(what) {
  if (!what) return null;
  if (what === 'eyes') return eyes();
  const x = typeof what === 'string' ? SLOTS[what]?.() : what;
  return x && h('span', { className: 'slot ' + (x.cls ?? ''), 'data-slot': typeof what === 'string' ? what : '' }, x.ring !== undefined && h('i', { className: 'dial', style: `--p:${x.ring};--c:${x.color ?? 'var(--a)'}` }), x.pic && icon(x.pic), x.word && h('small', { textContent: x.word }), h('b', { dir: 'auto', textContent: x.text }));
}
/// In the last minutes before a prayer, and in the first after it.
function countdown() {
  const p = C.prayer.count && place();
  if (!p) return null;
  const at = Date.now(), r = day(p, at), now_ = PR.PRAYERS.findLast(k => r.times[k] <= at && at < r.times[k] + 10 * MIN);
  if (now_) return { pic: 'prayer', cls: 'run', text: t('time', { p: prayer(now_, p, r.times[now_]) }) };
  const left = Math.ceil((r.at - Date.now()) / MIN);
  return left <= C.prayer.count ? { pic: 'prayer', cls: 'run', text: `${prayer(r.next, p, r.at)} ${left} ${t('m')}` } : null;
}
let drawn = '', least = [];
function tip() {
  const m = now('media'), plays = m?.playing && C.small.music, run = C.small.timer && running(), soon = countdown(), line = singing();
  const parts = $('.tip').children, all = sides();
  let key, make;
  if (said) {
    key = ['said', said.icon, said.title, said.text, said.logo, said.key];
    make = () => [said.art ? art('') : said.logo ? h('span', { className: 'logo', style: `background-image:url(${said.logo});background-color:transparent` }) : icon(said.icon),
      said.level === undefined ? [h('b', { className: said.dhikr && said.title.length > 40 ? 'two' : '', dir: 'auto', textContent: said.title }), said.text && h('small', { dir: 'auto', textContent: said.text })] : h('span', { className: 'gauge' }),
      said.level === undefined ? said.art ? waves() : eyes() : h('b', { className: 'run', dir: 'ltr' })];
  } else if (line) {
    key = ['line', m.cover, line];
    make = () => [art(''), h('b', { className: 'sung', dir: 'auto', textContent: line }), waves()];
  } else if (plays || run || soon) {
    key = ['busy', plays && m.cover, !!run, !run && !!soon, !!all[1]];
    make = () => [plays ? art('') : icon(run ? 'timer' : 'prayer'), slot(all[1] === 'none' ? 'eyes' : all[1]), run ? h('b', { className: 'run' }) : soon ? slot({ ...soon, pic: undefined }) : waves()];
  } else {
    key = ['calm', ...all];
    make = () => all.map(slot);
  }
  key = JSON.stringify([key, C.eyes, root.lang]);
  if (key !== drawn) {
    drawn = key; least = [];
    make().forEach((x, i) => parts[i].replaceChildren(...[x].flat().filter(Boolean)));
  }
  if (said) {
    if (said.level !== undefined) { $('.gauge', el).style.setProperty('--n', said.level / 100); parts[2].firstChild.textContent = said.level + '%'; }
  } else {
    for (const x of el.querySelectorAll('.tip [data-slot]')) {
      const now = SLOTS[x.dataset.slot]?.();
      if (!now) continue;
      const b = $('b', x), dial = $('.dial', x);
      if (b.textContent !== now.text) b.textContent = now.text;
      if (dial) { dial.style.setProperty('--p', now.ring); dial.style.setProperty('--c', now.color ?? 'var(--a)'); }
      if (now.pic && x.dataset.pic !== now.pic) { x.dataset.pic = now.pic; $('svg', x)?.replaceWith(icon(now.pic)); }
    }
    const left = $('.run', parts[2]);
    if (left) { const text = run || soon?.text; if (text && left.textContent !== text) (left.matches('b') ? left : $('b', left)).textContent = text; }
    if (!line && !open) measure(parts);
  }
  body.classList.toggle('glad', !!m?.playing);
  body.classList.toggle('tired', !m?.playing && (h => h >= 23 || h < 5)(new Date().getHours()));
  body.classList.toggle('no-eyes', !C.eyes);
  lay();
  dance();
  glow();
}

/// The edge moves when something comes in, or with music, and for a moment
/// after it was changed in the settings. As with the waves it goes in steps
/// and rests for as long as there is nothing to say.
const ROUND = [0, 9000, 5600, 3200];
let lit, litAt = 0, songAt = 0, tryUntil = 0;
function glow() {
  const b = C.border, at = Date.now(), song = now('media')?.playing && (b.music === 'play' || b.music === 'start' && at - songAt < 8000);
  const on = b.on && !hidden && !gaming && mode !== 'thin' && (at < tryUntil || song || b.notice && !!said && said.level === undefined && !said.key);
  if (on === !!lit) return;
  body.classList.toggle('lit', on);
  if (on) { litAt = performance.now(); shine(); } else { lit = clearTimeout(lit); calm(); }
}
const calm = () => { for (const x of [rim, aura]) x.style.opacity = x.style.transition = ''; };
function shine() {
  const u = (performance.now() - litAt) / (ROUND[C.border.speed] ?? ROUND[2]), shape = rim.dataset.shape;
  if (shape === 'pulse' || shape === 'flash') {
    const v = u * 2 % 1, wave = shape === 'pulse' ? .18 + .41 * (1 - Math.cos(v * 2 * Math.PI)) : Math.max(.08, 1 - Math.abs(v - .12) / .1, 1 - Math.abs(v - .4) / .1);
    // Without this each step would start a fade, and that is drawn as often
    // as the screen shows a picture.
    rim.style.transition = aura.style.transition = 'none';
    rim.style.opacity = wave.toFixed(3); aura.style.opacity = (wave * .75).toFixed(3);
  } else [...rim.children].forEach((el, i) => el.style.offsetDistance = ((u * 100 + i * 50) % 100).toFixed(2) + '%');
  lit = setTimeout(() => { shine(); glow(); }, open ? 24 : beatIn(60));
}

/// The waves and the glad eyes, for as long as music plays: in steps, like the
/// lights of an amplifier. An endless animation of the page would be drawn
/// with every picture of the screen, on a fast one 240 times a second.
const BEATS = [.9, .62, .78, .55];
let beat;
const eyesOf = () => C.eyes ? $(open ? '.inside header .eyes' : '.tip .eyes') : null;
function dance() {
  const on = !hidden && !gaming && mode !== 'thin' && now('media')?.playing && (!open && $('.tip .waves') || eyesOf());
  if (!on === !beat) return;
  if (!on) { beat = clearTimeout(beat); for (const i of el.querySelectorAll('.eyes i')) i.style.transform = ''; return; }
  const step = () => {
    beat = setTimeout(step, beatIn(120));
    const at = performance.now() / 1000, swing = (every, late = 0) => (1 - Math.cos((at - late) / every * Math.PI)) / 2;
    if (!open) for (const w of el.querySelectorAll('.tip .waves')) [...w.children].forEach((i, n) => { i.style.transform = `scaleY(${(.25 + .75 * swing(BEATS[n])).toFixed(3)})`; });
    [...eyesOf()?.children ?? []].forEach((i, n) => { i.style.transform = `translateY(${(-.15 * swing(.5, n * .08)).toFixed(3)}rem)`; });
  };
  step();
}
let blinked = 0;
function blink() {
  if (hidden || gaming || beat || mode === 'thin' || Date.now() - blinked < (body.classList.contains('tired') ? 7500 : 4500)) return;
  blinked = Date.now();
  const all = [...eyesOf()?.children ?? []];
  [.5, .08, .5, 1].forEach((v, n) => setTimeout(() => { for (const i of all) i.style.transform = v < 1 ? `scaleY(${v})` : ''; }, n * 60));
}
/// As wide as what is in it, and the middle stays in the middle.
function measure(parts) {
  const rem = parseFloat(getComputedStyle(root).fontSize), [a, b, c] = [...parts].map((p, i) => {
    const w = [...p.children].reduce((n, x) => n + x.getBoundingClientRect().width, 0) / rem;
    return least[i] = Math.max(w, (least[i] ?? 0) > w + 1.5 ? 0 : least[i] ?? 0);
  });
  const all = b ? (a || c ? 2 * Math.max(a, c) + 2.4 : 0) + b : a + c + (a && c ? 2.4 : 0);
  wide = Math.min(46, Math.max(b && !a && !c || !b && !(a && c) ? 10 : 15, Math.ceil((all + 3) * 2) / 2));
}

/// Says something for a moment. What the person asked for (`own`) is said
/// always, and by Windows when a game or a film hides the notch.
let waiting = [], sayTimer;
function tell(what) {
  if (C.notice.calm || !what.own && !C.tell) return;
  if (what.ring) ring(C.notice.ring, C.notice.volume);
  if (hidden) return what.own && !what.quiet && invoke('desk_notify', { title: what.title, text: what.text ?? '' });
  if (what.key) {
    // The newest of these is the only one that counts.
    if (open || said && !said.key) return;
    waiting = []; said = null;
  }
  if (what.art && (said || open)) return;
  waiting.push(what);
  if (!said) say();
}
function say() {
  clearTimeout(sayTimer);
  said = waiting.shift() ?? null;
  if (said) sayTimer = setTimeout(say, said.ms ?? (said.level !== undefined ? 1600 : C.notice.seconds * (said.own ? 2 : 1) * 1000));
  if (said && !said.art && said.level === undefined) { body.classList.add('wide'); setTimeout(() => body.classList.remove('wide'), 1200); }
  tip();
}

// ================= open =================
const shown = () => {
  const all = [...new Set([...C.order, ...Object.keys(PAGES)])].filter(p => PAGES[p] && !C.hidden.includes(p));
  return all.length ? all : ['home'];
};
let dots = '';
function draw(early) {
  if (!open && !early) return;
  const all = shown();
  if (!all.includes(page)) page = all[0];
  live = null; uses = [];
  $('#page').replaceChildren(...[PAGES[page]()].flat().filter(Boolean));
  $('#name').textContent = t(page);
  $('#day').textContent = fmt(Date.now(), { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
  $('#hour').textContent = clock(Date.now());
  Object.assign($('#pin'), { className: C.place.stay ? 'on' : '', title: t(C.place.stay ? 'unpin' : 'pin') });
  // The dots stay the same ones, so that they can grow into the icons.
  if (dots !== root.lang + all) {
    dots = root.lang + all;
    nav.replaceChildren(...all.map(p => h('button', { value: p, title: t(p), ariaLabel: t(p), html: pcIcon(PICTURE[p]), onclick: () => go(p) })), h('i'),
      h('button', { className: 'gear', title: t('settings'), ariaLabel: t('settings'), html: pcIcon('settings'), onclick: settings }));
  }
  for (const b of nav.querySelectorAll('button')) b.classList.toggle('on', b.value === page);
  for (const id of ['before', 'after']) $('#' + id).hidden = all.length < 2;
}
const settings = () => { close(true); invoke('open_settings', { page: 'notch:' + page }); };
/// The dots become icons under the pointer.
let naming;
function unfold(on) {
  clearTimeout(naming);
  naming = setTimeout(() => {
    icons = on || C.place.icons;
    nav.parentNode.classList.toggle('icons', icons);
    lay();
  }, on ? 70 : 260);
}
nav.addEventListener('pointerenter', () => unfold(true));
nav.addEventListener('pointerleave', () => unfold(false));

/// The icons are put in the order the person drags them to. Pages that were
/// taken off keep their place between the others.
let sorted = 0;
nav.addEventListener('pointerdown', e => {
  const b = e.target.closest('button[value]'), x0 = e.clientX;
  if (!b || !icons || e.button) return;
  const all = () => [...nav.querySelectorAll('button[value]')], was = all().map(x => x.value) + '';
  let held = false, x = x0;
  const middle = el => el.offsetLeft + el.offsetWidth / 2, at = () => x - nav.getBoundingClientRect().left;
  const follow = () => { b.style.transform = `translateX(${at() - middle(b)}px)`; };
  const move = e => {
    x = e.clientX;
    if (!held) { if (Math.abs(x - x0) < 5) return; held = true; nav.setPointerCapture(e.pointerId); b.classList.add('held'); nav.classList.add('sorting'); }
    const list = all(), others = list.filter(o => o !== b), to = at(), side = en() ? 1 : -1, i = list.indexOf(b);
    // A neighbour makes room when most of the way to it is done.
    const place = others.filter((o, k) => (to - middle(o)) * side > (k < i ? .3 : -.3) * o.offsetWidth).length;
    if (place !== i) {
      const from = new Map(others.map(o => [o, o.offsetLeft]));
      nav.insertBefore(b, others[place] ?? $('i', nav));
      for (const [o, left] of from) if (left !== o.offsetLeft) o.animate({ transform: [`translateX(${left - o.offsetLeft}px)`, 'none'] }, { duration: 170, easing: 'cubic-bezier(.2,.8,.2,1)' });
    }
    follow();
  };
  const end = e => {
    for (const [k, f] of on) removeEventListener(k, f);
    if (!held) return;
    sorted = Date.now(); b.classList.remove('held'); nav.classList.remove('sorting'); b.style.transform = '';
    const now = all().map(x => x.value);
    if (e.type === 'pointercancel' || now + '' === was) { dots = ''; return redraw(); }
    const left = [...now], order = [...new Set([...C.order, ...Object.keys(PAGES)])].filter(p => PAGES[p]).map(p => now.includes(p) ? left.shift() : p);
    dots = root.lang + now;
    set({ order });
    if (!nav.matches(':hover')) unfold(false);
  };
  const on = [['pointermove', move], ['pointerup', end], ['pointercancel', end]];
  // On everything: the first move may already be outside of the row.
  for (const [k, f] of on) addEventListener(k, f);
});
/// Letting go isn't a click.
nav.addEventListener('click', e => { if (Date.now() - sorted < 250) e.stopPropagation(); }, true);

/// Not while something is typed, and what is being pressed stays until it is
/// let go: a new button in its place would never hear of the click.
let pressed = false, late = false;
function redraw() { if (pressed) late = true; else if (!typing) draw(); }
addEventListener('pointerdown', () => { pressed = true; }, true);
for (const end of ['pointerup', 'pointercancel']) addEventListener(end, () => setTimeout(() => { pressed = false; if (late) { late = false; redraw(); } }), true);
function changed(name) {
  if (name === 'media') tip();
  if (open && uses.includes(name)) redraw();
}
function go(to) {
  const all = shown(), by = all.indexOf(to) - all.indexOf(page), box = $('#page');
  page = to; asking = false;
  draw();
  box.style.setProperty('--from', Math.sign(by) * (en() ? 1 : -1));
  box.style.animation = 'none'; box.offsetWidth; box.style.animation = '';
}
const turn = by => { const all = shown(); go(all[(all.indexOf(page) + by + all.length) % all.length]); };

let coming, going;
function show(to) {
  clearTimeout(coming); clearTimeout(going); coming = going = undefined;
  if (to) page = to; else if (!open && said?.page && shown().includes(said.page)) page = said.page; else if (!open && !C.place.last && Date.now() - closedAt > 60e3) page = shown()[0];
  if (open) return to && draw();
  if (said) { waiting = []; clearTimeout(sayTimer); said = null; }
  open = true; asking = false;
  icons = C.place.icons; nav.parentNode.classList.toggle('icons', icons);
  $('#page').style.setProperty('--from', 0);
  draw();
  tip();
}
function close(sure) {
  clearTimeout(coming); clearTimeout(going); clearTimeout(naming); coming = going = undefined;
  if (!open || C.place.stay && !sure) return;
  open = false; closedAt = Date.now(); live = null;
  if (typing) document.activeElement?.blur();
  tip();
}
/// The pointer is gone: a moment later so is the page.
function left() { if (open && !inside && !typing) { clearTimeout(going); going = setTimeout(close, 650); } }

el.addEventListener('pointerenter', () => { inside = true; clearTimeout(going); if (!C) return; if (C.open === 'hover' && !open) coming = setTimeout(show, 90); if (filled) tip(); });
el.addEventListener('pointerleave', e => { if (e.buttons) return; inside = false; clearTimeout(coming); left(); if (filled) tip(); });
addEventListener('pointerup', e => { inside = el.contains(document.elementFromPoint(e.clientX, e.clientY)); left(); });
el.addEventListener('click', () => C && !open && Date.now() - moved > 400 && show());
let turned = 0;
el.addEventListener('wheel', e => { const list = e.target.closest('.list'); if (!open || e.target.closest('.slide') || list?.scrollHeight > list?.clientHeight + 1 || Date.now() - turned < 260) return; turned = Date.now(); turn(Math.sign(e.deltaY || e.deltaX)); });
$('#before').onclick = () => turn(-1); $('#after').onclick = () => turn(1);
$('#before').innerHTML = $('#after').innerHTML = pcIcon('back'); $('#pin').innerHTML = pcIcon('pin');
$('#pin').onclick = () => set({ place: { stay: !C.place.stay } });
document.addEventListener('contextmenu', e => { e.preventDefault(); const at = e.target.closest('[data-page]'); if (at) { close(true); return send('open', at.dataset.page); } settings(); });

// ================= moving it =================
/// A long press on a free part of it: from there on the program moves the
/// window along the edge until the button is let go.
let holding, moved = 0;
el.addEventListener('pointerdown', e => {
  if (!C || e.button || C.place.locked || e.target.closest('button, input, .slide, .item, .list')) return;
  const from = [e.screenX, e.screenY];
  clearTimeout(holding);
  holding = setTimeout(() => { holding = undefined; clearTimeout(coming); body.classList.add('moving'); invoke('notch_drag'); }, 420);
  el.onpointermove = e => { if (Math.hypot(e.screenX - from[0], e.screenY - from[1]) > 8) clearTimeout(holding); };
});
for (const end of ['pointerup', 'pointercancel']) addEventListener(end, () => { clearTimeout(holding); el.onpointermove = null; if (body.classList.contains('moving')) placed(); });
function placed() { moved = Date.now(); body.classList.remove('moving'); }
listen('notch-placed', placed);

// ================= every second =================
let told = Date.now();
function announce() {
  const p = place();
  if (!p) return;
  const at = Date.now(), r = day(p, at), crossed = (k, before) => r.times[k] - before * MIN > told && r.times[k] - before * MIN <= at && at - r.times[k] + before * MIN < 2 * MIN;
  const now_ = PR.PRAYERS.find(k => crossed(k, 0)), soon = C.prayer.before && PR.PRAYERS.find(k => crossed(k, C.prayer.before));
  told = at;
  const said = k => ({ icon: 'prayer', text: `${clock(r.times[k], p.tz)} · ${en() ? p.en : p.ar}`, page: 'prayers', own: true });
  if (soon) tell({ ...said(soon), title: t('soon', { p: prayer(soon, p, r.times[soon]), n: C.prayer.before }), ms: 20e3 });
  if (!now_) return;
  if (C.prayer.pause && now('media')?.playing) send('pause');
  prayed({ ...said(now_), title: t('time', { p: prayer(now_, p, r.times[now_]) }) });
}
/// Said and heard. Windows' own notice comes from the desktop, if it is on.
function prayed(what) {
  if (!C.notice.calm) prayerSound();
  if (C.tell || A.notify) tell({ ...what, quiet: true, ms: 60e3 });
}
listen('notch-prayer', () => {
  const p = C && place();
  if (!p) return;
  const r = day(p), title = t('time', { p: prayer(r.next, p, r.at) }), text = clock(r.at, p.tz) + ' · ' + (en() ? p.en : p.ar);
  waiting = []; said = null;
  prayed({ icon: 'prayer', title, text, page: 'prayers', own: true });
  invoke('desk_notify', { title, text, stay: true });
});
let glanced = Date.now(), glance = 0;
/// Now and then one of the things that aren't on the small shape.
function peek() {
  if (!C.small.peek || Date.now() - glanced < C.small.peek * MIN || said || open) return;
  glanced = Date.now();
  const p = place(), left = (N.tasks ?? []).filter(x => !x.done).length, b = battery();
  const all = [
    { icon: 'calendar', title: fmt(Date.now(), { weekday: 'long', day: 'numeric', month: 'long' }), page: 'calendar' },
    p && (r => ({ icon: 'prayer', title: `${prayer(r.next, p, r.at)} ${clock(r.at, p.tz)}`, text: until(r.at), page: 'prayers' }))(day(p)),
    W.now && { icon: sky(W.now.weather_code, W.now.is_day), title: deg(W.now.temperature_2m), text: en() ? p?.en : p?.ar, page: 'weather' },
    left && { icon: 'tasks', title: t('left', { n: left }), page: 'tasks' },
    water().ml > 0 && { icon: 'water', title: `${(water().ml / 1000).toFixed(2)} ${t('of', { n: C.water.goal / 1000 })}`, page: 'water' },
    b && { icon: 'battery', title: b.percent + '%', text: b.name ?? '' },
  ].filter(Boolean);
  weather();
  tell(all[glance++ % all.length]);
}
/// A few words of remembrance now and then, for as long as was chosen. They
/// wait for what is being said, and never come over a game or an open Notchi.
const DHIKR = {
  forgive: ['أستغفر الله', 'أستغفر الله وأتوب إليه', 'رب اغفر لي وتب عليّ إنك أنت التواب الرحيم', 'أستغفر الله الذي لا إله إلا هو الحي القيوم وأتوب إليه'],
  praise: ['سبحان الله وبحمده', 'سبحان الله العظيم', 'سبحان الله وبحمده، سبحان الله العظيم', 'الحمد لله', 'لا إله إلا الله', 'الله أكبر', 'سبحان الله والحمد لله ولا إله إلا الله والله أكبر', 'لا حول ولا قوة إلا بالله', 'حسبنا الله ونعم الوكيل'],
  salat: ['اللهم صلّ وسلّم على نبينا محمد', 'اللهم صلّ على محمد وعلى آل محمد'],
};
/// When the next one comes: the first soon after it was switched on or its
/// time was changed, so that one sees how it is.
let dhikrAt = 0, dhikrGap = 0, lastDhikr = '';
function dhikr() {
  const d = C.dhikr;
  if (!d?.on) { dhikrGap = 0; return; }
  if (d.gap !== dhikrGap) { dhikrGap = d.gap; dhikrAt = Date.now() + 5000; }
  if (Date.now() < dhikrAt || said || open || hidden) return;
  // The time between two counts from when the last one has gone.
  dhikrAt = Date.now() + (d.seconds + d.gap) * 1000;
  const all = [...Object.keys(DHIKR).flatMap(k => d[k] ? DHIKR[k] : []), ...d.own.split('\n').map(x => x.trim()).filter(Boolean)], other = all.filter(x => x !== lastDhikr);
  const title = other[Math.floor(Math.random() * other.length)] ?? all[0];
  if (!title) return;
  lastDhikr = title;
  tell({ icon: 'moon', title, dhikr: true, own: true, quiet: true, ms: d.seconds * 1000 });
}
let newsAt = 0;
function second() {
  if (!C) return;
  timers(); reminders(); times(); announce(); peek(); dhikr(); tip(); blink();
  if (C.notice.news && Date.now() - newsAt > 5000) { newsAt = Date.now(); news(); }
  if (open) { $('#hour').textContent = clock(Date.now()); if (!pressed) live?.(); }
}
/// The notices of other programs, as they come in.
let newest = null;
async function news() {
  await readNotes();
  if (notes?.access !== 'allowed') return;
  const last = newest;
  newest = Math.max(last ?? 0, ...notes.all.map(n => n.at));
  if (last === null || page === 'notes' && open) return;
  for (const n of notes.all.filter(n => n.at > last).slice(0, 3).reverse()) tell({ icon: 'remind', logo: n.logo, title: n.title || n.app, text: C.notice.newsText ? n.text?.replace(/\s+/g, ' ') : n.app, page: 'notes' });
}

const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
const EYES = ['pill', 'dots', 'round', 'shiny', 'smile', 'cat', 'robot', 'one'], EDGES = ['spin', 'twin', 'pulse', 'flash'];
function apply(all) {
  if (C && JSON.stringify(C.border) !== JSON.stringify(all.notch.border)) tryUntil = Date.now() + 6000;
  A = all; C = all.notch;
  root.lang = A.lang; root.dir = en() ? 'ltr' : 'rtl'; accentOn(root, A.accent, true); wordsOn(root, A.text);
  root.style.fontSize = C.scale / 10 + 'px';
  const [r, g, b] = rgb(/^#[\da-f]{6}$/i.test(C.look.color) ? C.look.color : '#000000'), light = .299 * r + .587 * g + .114 * b > 150;
  for (const [k, v] of Object.entries({ '--back': `${r} ${g} ${b}`, '--ink': light ? '18 20 26' : '255 255 255', '--fill': C.look.fill / 100 })) root.style.setProperty(k, v);
  body.classList.toggle('float', float()); body.classList.toggle('quick', C.look.quick); body.classList.toggle('light', light);
  body.classList.toggle('glossy', C.look.gloss); body.dataset.eyes = EYES.includes(C.look.eyes) ? C.look.eyes : EYES[0];
  rim.dataset.shape = EDGES.includes(C.border.shape) ? C.border.shape : EDGES[0]; calm();
  const eye = C.look.eyesColor, lids = eye === 'app' ? ['var(--a)', 'var(--a2)'] : /^#[\da-f]{6}$/i.test(eye) ? [eye, `color-mix(in srgb, ${eye}, #fff 38%)`] : [];
  ['--own', '--own2'].forEach((k, i) => lids[i] ? body.style.setProperty(k, lids[i]) : body.style.removeProperty(k));
  const own = /^#[\da-f]{6}$/i.test(C.border.color) ? C.border.color : '';
  for (const x of [rim, aura]) { x.style.setProperty('--c', own || 'var(--a)'); x.style.setProperty('--c2', own ? `color-mix(in srgb, ${own}, #fff 38%)` : 'var(--a2)'); }
  if (!C.place.stay && open) left();
  icons = open && (icons || C.place.icons); nav.parentNode.classList.toggle('icons', icons);
  if (!TM.focus.end && TM.focus.left === TM.focus.all) phase(TM.focus.phase);
  drawn = '';
  tip(); lay(true); redraw();
}

let song = '';
listen('pc', e => {
  const p = e.payload, had = { ...PC };
  Object.assign(PC, p);
  if (!C) return;
  const m = p.media, name = m && m.title + m.artist;
  if (m?.playing && name !== song) { if (C.notice.songs && (song || had.media !== undefined)) tell({ art: true, title: m.title, text: m.artist || m.app, page: 'music' }); song = name; songAt = Date.now(); drawn = ''; lyrics(); }
  if (p.sound && had.sound && C.notice.sound && Date.now() - switched > 1500 && !held.sound) tell({ key: 'sound', icon: p.sound.muted || !p.sound.level ? 'mute' : p.sound.level < 50 ? 'soft' : 'loud', title: '', level: p.sound.muted ? 0 : p.sound.level });
  if (p.light && had.light && C.notice.light && !held.light) tell({ key: 'light', icon: 'sun', title: '', level: p.light.level });
  if (p.output && had.output) {
    switched = Date.now();
    if (had.output.head && !p.output.head && C.music.pause && now('media')?.playing) send('pause');
    if (C.notice.headset && (p.output.head || had.output.head)) tell({ icon: 'headset', title: p.output.head ? p.output.name : had.output.name, text: t(p.output.head ? 'joined' : 'gone') });
  } else if ('output' in p) switched = Date.now();
  if (p.net && had.net && p.net.on !== had.net.on && C.notice.net) tell({ icon: p.net.on ? 'wifi' : 'offline', title: t(p.net.on ? 'online' : 'offline'), text: p.net.name ?? '' });
  if (p.power && had.power && C.notice.power) {
    const now = p.power, before = had.power;
    if (now.charging !== before.charging) tell({ icon: now.charging ? 'charge' : 'battery', title: t(now.charging ? 'charging' : 'unplugged'), text: now.percent + '%' });
    else if (!now.charging && [20, 10, 5].some(n => now.percent <= n && before.percent > n)) tell({ icon: 'battery', title: t('low'), text: now.percent + '%', own: true, ring: true });
  }
  Object.keys(p).forEach(changed);
});
let switched = 0;
listen('notch', e => apply(e.payload));
listen('notch-gaze', e => { goal = e.payload; looking ??= setTimeout(follow, beatIn(30)); });
listen('notch-rest', e => { gaming = e.payload; if (C) { dance(); glow(); } });
listen('notch-hidden', e => { hidden = e.payload; if (hidden) close(true); if (C) { dance(); glow(); } });
listen('notch-filled', e => { filled = e.payload; if (C) tip(); });
listen('notch-caps', e => C && tell({ key: 'caps', icon: 'caps', title: 'Caps Lock', text: t(e.payload ? 'on' : 'off'), ms: 1600 }));
/// By a combination of keys, or from the settings: nobody is there with the
/// pointer, so it stays for a while.
listen('notch-key', ({ payload: to }) => {
  if (!C || hidden) return;
  if (to === 'stay') { set({ place: { stay: !C.place.stay } }); if (C.place.stay) show(); return; }
  if (open && (to === 'open' || to === page)) return close(true);
  show(to === 'open' ? undefined : to);
  if (!inside) { clearTimeout(going); going = setTimeout(close, 8000); }
});
listen('desk-kept', e => { if ('prayerTable' in e.payload) K.prayerTable = e.payload.prayerTable; });
listen('notch-copied', e => { if (!C) return; if (e.payload.text && C.shelf.texts) keep('texts', [e.payload.text]); if (e.payload.files && C.shelf.files) keep('files', e.payload.files); });
const drag = { target: 'notch' };
listen('tauri://drag-enter', () => { if (!C || C.hidden.includes('shelf')) return; SHELF.side = 'files'; body.classList.add('drop'); show('shelf'); }, drag);
listen('tauri://drag-leave', () => { body.classList.remove('drop'); inside = false; left(); }, drag);
listen('tauri://drag-drop', e => { body.classList.remove('drop'); inside = false; left(); if (C && !C.hidden.includes('shelf')) keep('files', e.payload.paths ?? []); }, drag);
addEventListener('resize', () => C && lay(true));
invoke('notch_load').then(all => {
  PC = all.pc; K = all.kept; N = K.notch ?? {}; song = PC.media ? PC.media.title + PC.media.artist : '';
  if (all.notch.shelf.keep) SHELF.files = N.shelf ?? [];
  apply(all); older(); lyrics();
  setInterval(second, 1000); second();
  // The first drawing of a page takes the longest, so it is done before anyone
  // waits for it: that would be a stutter just as it opens.
  setTimeout(() => { if (!open) { page = shown()[0]; draw(true); live = null; uses = []; } }, 1500);
  if (C.place.hello) setTimeout(() => tell({ icon: 'home', title: t('hello.' + (h => h < 5 || h >= 21 ? 'night' : h < 12 ? 'morning' : h < 17 ? 'day' : 'evening')(new Date().getHours())), text: t('hello'), own: true, ms: 3200 }), 1500);
});
