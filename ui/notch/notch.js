// Notchi itself: small it shows the time, the music or a timer, and two eyes
// that watch the pointer; under the pointer it opens on its pages.
globalThis.chrome = { storage: { local: { get: async k => ({ [k]: K[k] }), set: async o => { Object.assign(K, o); invoke('desk_keep', { patch: o }).catch(() => {}); } } } };
Element.prototype.also = function (f) { f(this); return this; };

const el = $('#notch'), body = document.body;
let page = 'home', open = false, said = null, hidden = false, closedAt = 0;

// ================= its size =================
const SIZE = { small: [19, 3.4], busy: [24, 3.4], tell: [38, 4.6], open: [52, 21] };
let mode = 'small', shaped;
/// What of the window is there: it grows before the shape does, and shrinks
/// after it.
function lay(force) {
  const to = open ? 'open' : said ? 'tell' : now('media')?.playing || running() ? 'busy' : 'small';
  if (to === mode && !force) return;
  const grows = SIZE[to][0] >= SIZE[mode][0];
  mode = to;
  el.className = to;
  clearTimeout(shaped);
  const tell = () => {
    const rem = parseFloat(getComputedStyle(root).fontSize), more = to === 'open' ? 1 : 0, [w, h] = SIZE[to];
    invoke('notch_shape', { shape: [innerWidth / 2 - (w / 2 + 1.2 + more / 2) * rem, 0, (w + 2.4 + more) * rem, (h + more * .6) * rem], open });
  };
  if (grows || force) tell(); else shaped = setTimeout(tell, 420);
}

// ================= small =================
const eyes = () => h('span', { className: 'eyes', html: '<i></i><i></i>' });
let drawn = '';
function tip() {
  const m = now('media'), plays = m?.playing, run = running();
  const key = JSON.stringify([said, plays && m.cover, !!run, C.eyes]), [lead, mid, tail] = $('.tip').children;
  if (key !== drawn) {
    drawn = key;
    const waves = () => h('span', { className: 'waves', html: '<i></i><i></i><i></i><i></i>' });
    if (said) {
      lead.replaceChildren(said.art ? art('') : icon(said.icon));
      mid.replaceChildren(h('b', { dir: 'auto', textContent: said.title }), ...(said.text ? [h('small', { dir: 'auto', textContent: said.text })] : []));
      tail.replaceChildren(said.art ? waves() : eyes());
    } else if (plays || run) {
      lead.replaceChildren(plays ? art('') : icon('timer'));
      mid.replaceChildren(eyes());
      tail.replaceChildren(run ? h('b', { className: 'run' }) : waves());
    } else {
      lead.replaceChildren(eyes());
      mid.replaceChildren();
      tail.replaceChildren(h('b', { className: 'time' }));
    }
  }
  const time = $('.time', tail), left = $('.run', tail);
  if (time) time.textContent = bare(Date.now());
  if (left) left.textContent = run;
  body.classList.toggle('glad', !!plays);
  body.classList.toggle('tired', !plays && (h => h >= 23 || h < 5)(new Date().getHours()));
  body.classList.toggle('no-eyes', !C.eyes);
  lay();
}

/// Says something for a moment. What the person asked for (`own`) is said
/// always, and by Windows when a game or a film hides the notch.
let waiting = [], sayTimer;
function tell(what) {
  if (!what.own && !C.tell) return;
  if (what.ring) chime();
  if (hidden) return what.own && !what.quiet && invoke('desk_notify', { title: what.title, text: what.text ?? '' });
  if (what.art && (said || open)) return;
  waiting.push(what);
  if (!said) say();
}
function say() {
  clearTimeout(sayTimer);
  said = waiting.shift() ?? null;
  if (said) sayTimer = setTimeout(say, said.ms ?? (said.own ? 9000 : 3500));
  if (said && !said.art) { body.classList.add('wide'); setTimeout(() => body.classList.remove('wide'), 1200); }
  tip();
}
function chime() {
  try {
    const c = chime.on ??= new AudioContext(), at = c.currentTime + .05;
    [659, 880, 1175].forEach((f, i) => {
      const o = c.createOscillator(), g = c.createGain(), s = at + i * .16;
      o.frequency.value = f; g.gain.setValueAtTime(0, s); g.gain.linearRampToValueAtTime(.16, s + .02); g.gain.exponentialRampToValueAtTime(.001, s + .7);
      o.connect(g).connect(c.destination); o.start(s); o.stop(s + .75);
    });
  } catch {}
}

// ================= open =================
const shown = () => { const all = Object.keys(PAGES).filter(p => !C.hidden.includes(p)); return all.length ? all : ['home']; };
function draw() {
  if (!open) return;
  const all = shown();
  if (!all.includes(page)) page = all[0];
  live = null; uses = [];
  $('#page').replaceChildren(...[PAGES[page]()].flat().filter(Boolean));
  $('#name').textContent = t(page);
  $('#day').textContent = fmt(Date.now(), { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
  $('#hour').textContent = clock(Date.now());
  $('#dots').replaceChildren(...all.map(p => h('button', { className: p === page ? 'on' : '', title: t(p), ariaLabel: t(p), onclick: () => go(p) })));
  for (const id of ['before', 'after']) $('#' + id).hidden = all.length < 2;
}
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
  page = to;
  draw();
  box.style.setProperty('--from', Math.sign(by) * (en() ? 1 : -1));
  box.style.animation = 'none'; box.offsetWidth; box.style.animation = '';
}
const turn = by => { const all = shown(); go(all[(all.indexOf(page) + by + all.length) % all.length]); };

let coming, going;
function show(to) {
  clearTimeout(coming); clearTimeout(going); coming = going = undefined;
  if (to) page = to; else if (!open && said?.page && shown().includes(said.page)) page = said.page; else if (!open && Date.now() - closedAt > 60e3) page = shown()[0];
  if (open) return to && draw();
  if (said) { waiting = []; clearTimeout(sayTimer); said = null; }
  open = true;
  $('#page').style.setProperty('--from', 0);
  draw();
  tip();
}
function close() {
  clearTimeout(coming); clearTimeout(going); coming = going = undefined;
  if (!open) return;
  open = false; closedAt = Date.now(); live = null;
  if (typing) document.activeElement?.blur();
  tip();
}
/// The pointer is gone: a moment later so is the page.
let inside = false;
function left() { if (open && !inside && !typing) { clearTimeout(going); going = setTimeout(close, 650); } }

el.addEventListener('pointerenter', () => { inside = true; clearTimeout(going); if (C?.open === 'hover' && !open) coming = setTimeout(show, 90); });
el.addEventListener('pointerleave', e => { if (e.buttons) return; inside = false; clearTimeout(coming); left(); });
addEventListener('pointerup', e => { inside = el.contains(document.elementFromPoint(e.clientX, e.clientY)); left(); });
el.addEventListener('click', () => C && !open && show());
let turned = 0;
el.addEventListener('wheel', e => { const list = e.target.closest('.list'); if (!open || e.target.closest('.slide') || list?.scrollHeight > list?.clientHeight + 1 || Date.now() - turned < 260) return; turned = Date.now(); turn(Math.sign(e.deltaY || e.deltaX)); });
$('#before').onclick = () => turn(-1); $('#after').onclick = () => turn(1);
$('#before').innerHTML = $('#after').innerHTML = pcIcon('back');
document.addEventListener('contextmenu', e => { e.preventDefault(); close(); invoke('open_settings', { page: 'notch' }); });

// ================= every second =================
let told = Date.now();
function announce() {
  const p = place();
  if (!p || !C.tell && !A.notify) return;
  const at = Date.now(), r = day(p, at), k = PR.PRAYERS.find(k => r.times[k] > told && r.times[k] <= at);
  told = at;
  // Windows' own notice comes from the desktop, if it is on.
  if (k && at - r.times[k] < 2 * MIN) tell({ icon: 'prayer', title: t('time', { p: prayer(k, p, r.times[k]) }), text: `${clock(r.times[k], p.tz)} · ${en() ? p.en : p.ar}`, page: 'prayers', own: true, quiet: true, ms: 30e3 });
}
function second() {
  if (!C) return;
  timers(); reminders(); times(); announce(); tip();
  if (open) { $('#hour').textContent = clock(Date.now()); if (!pressed) live?.(); }
}

function apply(all) {
  A = all; C = all.notch;
  root.lang = A.lang; root.dir = en() ? 'ltr' : 'rtl'; root.dataset.accent = A.accent;
  root.style.fontSize = C.scale / 10 + 'px';
  drawn = '';
  tip(); lay(true); draw();
}

let song = '';
listen('pc', e => {
  const had = PC.media;
  Object.assign(PC, e.payload);
  const m = e.payload.media, name = m && m.title + m.artist;
  if (m?.playing && name !== song) { if (song || had !== undefined) tell({ art: true, title: m.title, text: m.artist || m.app, page: 'music' }); song = name; drawn = ''; }
  if (C) Object.keys(e.payload).forEach(changed);
});
listen('notch', e => apply(e.payload));
listen('notch-gaze', e => { body.style.setProperty('--gx', e.payload[0]); body.style.setProperty('--gy', e.payload[1]); });
listen('notch-hidden', e => { hidden = e.payload; if (hidden) close(); });
listen('notch-copied', e => { if (e.payload.text) keep('texts', [e.payload.text]); if (e.payload.files) keep('files', e.payload.files); });
const drag = { target: 'notch' };
listen('tauri://drag-enter', () => { if (!C || C.hidden.includes('shelf')) return; SHELF.side = 'files'; body.classList.add('drop'); show('shelf'); }, drag);
listen('tauri://drag-leave', () => { body.classList.remove('drop'); inside = false; left(); }, drag);
listen('tauri://drag-drop', e => { body.classList.remove('drop'); inside = false; left(); if (C && !C.hidden.includes('shelf')) keep('files', e.payload.paths ?? []); }, drag);
addEventListener('resize', () => C && lay(true));
invoke('notch_load').then(all => { PC = all.pc; K = all.kept; N = K.notch ?? {}; song = PC.media ? PC.media.title + PC.media.artist : ''; apply(all); setInterval(second, 1000); second(); });
