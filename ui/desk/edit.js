// While things are arranged: every piece on the desktop can be dragged, turned
// larger with the wheel or at its corners, and has a small card of its own.
// What can be taken back is kept by the program (src/edit.rs); here is only
// what the hand does.

editing = (() => {
  const WORDS = {
    ar: {
      done: 'تم', back: 'تراجع', again: 'إعادة', before: 'قبل / بعد', look: 'المظهر', parts: 'القطع', reset: 'إعادة كل شيء إلى مكانه الأول', more: 'كل الإعدادات', cancel: 'إلغاء التعديل والخروج (Esc)', close: 'إغلاق', move: 'اسحب من هنا لتحريك الأدوات',
      clock: 'الساعة', date: 'التاريخ', prayers: 'الصلوات', reminders: 'الأذكار', verse: 'الآية', hadith: 'الحديث', dock: 'الشريط',
      note: 'اسحبها إلى مكانها، والعجلة فوقها أو زاويتها تغيّر حجمها', group: 'القطع المحددة', groupNote: 'اسحب إحداها لتتحرك كلها، وشدّ زاوية أو أدر العجلة لتكبر كلها معًا. Ctrl مع الضغط يضيف قطعة أو يزيلها', dockNote: 'اسحبه إلى أي حافة، والعجلة فوقه تغيّر حجمه', lookNote: 'شكل كل القطع ولونها معًا', partsNote: 'ما يظهر على سطح المكتب', oldNote: 'هكذا كان قبل التعديل',
      size: 'الحجم', words: 'شفافية الكلام', box: 'شفافية الخلفية', blur: 'الضباب خلفها', moreOf: 'خيارات أكثر', home: 'إلى مكانها الأول', hide: 'إخفاء',
      edge: 'الحافة', bottom: 'أسفل', top: 'أعلى', left: 'يسار', right: 'يمين', along: 'على الحافة', middle: 'وسط', icons: 'حجم الأيقونات', grow: 'تكبير عند المرور',
      shape: 'الشكل', glass: 'زجاج', solid: 'معتم', clear: 'شفاف', tinted: 'ملوّن', color: 'اللون', own: 'لون آخر', auto: 'تلقائي', see: 'الشفافية',
    },
    en: {
      done: 'Done', back: 'Undo', again: 'Redo', before: 'Before / after', look: 'Look', parts: 'Pieces', reset: 'Put everything back in its first place', more: 'All settings', cancel: 'Undo everything and leave (Esc)', close: 'Close', move: 'Drag here to move the tools',
      clock: 'Clock', date: 'Date', prayers: 'Prayers', reminders: 'Adhkar', verse: 'Verse', hadith: 'Hadith', dock: 'Dock',
      note: 'Drag it to its place. The wheel over it, or its corner, changes its size', group: 'Chosen pieces', groupNote: 'Drag one of them to move them all. Pull a corner, or turn the wheel, to size them together. Ctrl and a click adds or removes one', dockNote: 'Drag it to any edge. The wheel over it changes its size', lookNote: 'The shape and color of all pieces together', partsNote: 'What is on the desktop', oldNote: 'This is how it was before',
      size: 'Size', words: 'Transparency of the words', box: 'Transparency of the box', blur: 'Blur behind it', moreOf: 'More options', home: 'Back to its first place', hide: 'Hide',
      edge: 'Edge', bottom: 'Bottom', top: 'Top', left: 'Left', right: 'Right', along: 'On the edge', middle: 'Middle', icons: 'Size of the icons', grow: 'Grow under the pointer',
      shape: 'Shape', glass: 'Glass', solid: 'Solid', clear: 'Clear', tinted: 'Tinted', color: 'Color', own: 'Another color', auto: 'Automatic', see: 'Transparency',
    },
  };
  const w = k => WORDS[en() ? 'en' : 'ar'][k];
  const SIGNS = {
    done: 'M5 12.500l4.500 4.500L19 7.500', back: 'M9 7L4 12l5 5M4 12h10a6 6 0 0 1 6 6', again: 'M15 7l5 5-5 5M20 12H10a6 6 0 0 0-6 6',
    before: 'M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6', parts: 'M4 4h7v7H4zM4 15h7v5H4zM15 4h5v7h-5zM17.500 14.500v6M14.500 17.500h6',
    look: 'M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.700-2.200-.4-1.600.6-2.800 2.300-2.800h2a3 3 0 0 0 3-3C21 7 17 3 12 3zM7.500 12h.01M9.500 7.800h.01M14.500 7.800h.01', reset: 'M4 12a8 8 0 1 0 2.500-5.800M4 4v4.500h4.500',
    more: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.800v4.400M9 14.800v4.400', close: 'M6 6l12 12M18 6L6 18', move: 'M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01',
  };
  SIGNS.cancel = SIGNS.close;
  const sign = k => h('span', { className: 'ed-sign', innerHTML: `<svg viewBox="0 0 24 24"><path d="${SIGNS[k]}"/></svg>` });
  const COLORS = ['', '#0C0E14', '#1D3557', '#0E5A6B', '#1F6B45', '#5B3FA0', '#A03468', '#9C2F2F', '#A85A18', '#5A6270'];
  const GROW = 122;

  /// What the open card is about: a piece, "dock", "look", "parts" or "".
  let chosen = '', picked = new Set(), state = { back: false, again: false, before: false }, placed = null, grown = GROW, drawnFor = '';

  // ---- what is sent: the page changes at once, the program a little later
  let waiting = null, timer = 0, flying = 0, hand = false, missed = false;
  /// Asked when news come: they are read again when the hand is free.
  const busy = () => { const now = !!waiting || flying > 0 || hand; missed ||= now; return now; };
  async function renewed() {
    missed = false;
    const all = await invoke('desk_load');
    if (busy()) return;
    C = all.desk; DOCK = all.dock; apply(); draw();
  }
  const free = () => { hand = false; if (missed && !waiting && !flying) renewed(); };
  function deep(to, from) {
    for (const [k, v] of Object.entries(from)) {
      if (v === null) delete to[k];
      else if (v && typeof v === 'object' && !Array.isArray(v)) deep(to[k] && typeof to[k] === 'object' ? to[k] : to[k] = {}, v);
      else to[k] = v;
    }
    return to;
  }
  /// For what waits: null stays, because it takes something away.
  function gather(to, from) {
    for (const [k, v] of Object.entries(from)) {
      if (v && typeof v === 'object' && !Array.isArray(v) && to[k] && typeof to[k] === 'object') gather(to[k], v);
      else to[k] = structuredClone(v);
    }
  }
  function change(what, desk, dock = {}) {
    if (waiting && waiting.what !== what) send();
    waiting ??= { what, desk: {}, dock: {} };
    gather(waiting.desk, desk); gather(waiting.dock, dock);
    deep(C, desk); deep(DOCK, dock);
    apply();
    clearTimeout(timer); timer = setTimeout(send, 70);
  }
  function send() {
    clearTimeout(timer);
    const now = waiting;
    if (!now) return;
    waiting = null; flying++;
    // The program tells everyone what came of it before this is over: the last one asks once.
    invoke('desk_edit', now).catch(() => {}).finally(() => { if (!--flying && !waiting && !hand) renewed(); });
  }
  /// What wasn't sent yet is given up too.
  function drop() { clearTimeout(timer); waiting = null; }
  const cancel = () => { drop(); invoke('desk_cancel').catch(() => {}); };
  const ask = (what, args) => { send(); return invoke(what, args).catch(() => {}); };

  // ---- the parts of a card
  const fit = (n, a, b) => Math.min(b, Math.max(a, n));
  const line = (name, ...kids) => h('div', { className: 'ed-line' }, h('span', { textContent: name }), ...kids);
  function slider(name, least, most, get, set, unit = '%') {
    const now = h('output'), bar = h('input', { type: 'range', min: least, max: most, ariaLabel: name });
    const show = () => { now.textContent = Math.round(bar.value) + unit; bar.style.setProperty('--at', (bar.value - least) / (most - least)); };
    bar.value = get(); show();
    bar.oninput = () => { show(); set(+bar.value); };
    const el = h('div', { className: 'ed-slide' }, h('label', {}, h('span', { textContent: name }), now), bar);
    el.renew = () => { if (document.activeElement !== bar || !bar.matches(':active')) { bar.value = get(); show(); } };
    return el;
  }
  function seg(name, list, get, set) {
    const row = h('div', { className: 'ed-seg', role: 'group', ariaLabel: name }, ...list.map(([k, text]) => h('button', { textContent: text, onclick: () => { set(k); el.renew(); } })));
    const el = line(name, row);
    el.classList.add('tall');
    el.renew = () => { const now = get(); [...row.children].forEach((b, n) => { const on = list[n][0] === now; b.classList.toggle('on', on); b.ariaPressed = on; }); };
    el.renew();
    return el;
  }
  function flip(name, get, set) {
    const button = h('button', { className: 'ed-flip', ariaLabel: name, onclick: () => { set(!get()); el.renew(); } }, h('i'));
    button.setAttribute('role', 'switch');
    const el = line(name, button);
    el.renew = () => { button.classList.toggle('on', !!get()); button.ariaChecked = !!get(); };
    el.renew();
    return el;
  }
  const more = page => h('button', { className: 'ed-more', textContent: w('moreOf'), onclick: () => ask('desk_more', { page }) });

  // ---- the cards
  function piece(k) {
    const part = (key, v) => change(`${k}.${key}`, { [k]: { [key]: v } });
    return [
      slider(w('size'), 30, 400, () => C[k].scale, v => part('scale', v)),
      slider(w('words'), 0, 90, () => 100 - C[k].opacity, v => part('opacity', 100 - v)),
      ...k === 'clock' && numbers() ? [] : [
        slider(w('box'), 0, 100, () => 100 - C[k].box, v => part('box', 100 - v)),
        slider(w('blur'), 0, 100, () => C[k].blur, v => part('blur', v), '')],
      h('div', { className: 'ed-two' },
        h('button', { textContent: w('home'), onclick: () => change(k + '.home', { places: { [SCREEN.name]: { [k]: null } } }) }),
        h('button', { textContent: w('hide'), onclick: () => { change(k + '.on', { [k]: { on: false } }); choose(''); } })),
      more('desk:' + k)];
  }
  /// Along the edge that the dock is at: x, or y at the sides.
  const upright = () => ['left', 'right'].includes(dockSide());
  function dock() {
    const at = () => (DOCK.places?.[SCREEN.name] ?? [.5, .5])[upright() ? 1 : 0];
    const to = (side, share) => change('dock.place', {}, { sides: { [SCREEN.name]: side }, places: { [SCREEN.name]: ['left', 'right'].includes(side) ? [.5, share] : [share, .5] } });
    const ends = upright() ? [[0, w('top')], [.5, w('middle')], [1, w('bottom')]] : [[1, w('right')], [.5, w('middle')], [0, w('left')]];
    const places = seg(w('along'), ends, at, v => to(dockSide() || 'bottom', v));
    return [
      seg(w('edge'), ['bottom', 'top', 'right', 'left'].map(e => [e, w(e)]), dockSide, e => { to(e, .5); draw(true); }),
      places,
      slider(w('icons'), 16, 96, () => DOCK.size, v => change('dock.size', {}, { size: v }), ''),
      flip(w('grow'), () => DOCK.grow > 100, on => { if (!on) grown = DOCK.grow; change('dock.grow', {}, { grow: on ? grown : 100 }); }),
      more('dock')];
  }
  /// The large numbers are glass themselves and stand without a box.
  const numbers = () => (DeskLooks.CLOCKS[C.clockStyle] ?? DeskLooks.CLOCKS.glass).includes('ck-glass');
  const boxed = () => ITEMS.filter(k => k !== 'clock' || !numbers());
  const SHAPES = {
    glass: { box: 35, blur: 30, dock: { fill: 35, blur: 30, radius: 18, pad: 5, border: 16 } },
    solid: { box: 88, blur: 0, dock: { fill: 88, blur: 0, radius: 16, pad: 5, border: 10 } },
    clear: { box: 0, blur: 0, dock: { fill: 4, blur: 0, radius: 5, pad: 0, border: 0 } },
    tinted: { box: 55, blur: 30, dock: { fill: 55, blur: 30, radius: 18, pad: 5, border: 20 } },
  };
  function shape() {
    const { box, blur } = C.verse;
    return !box && !blur ? 'clear' : !blur ? 'solid' : C.tint ? 'tinted' : 'glass';
  }
  const all = (what, tint, of, dock) => change(what, { ...tint, ...Object.fromEntries(boxed().map(k => [k, of])) }, dock);
  const tintTo = v => ({ tint: v });
  function look() {
    const hue = h('input', { type: 'range', className: 'ed-hue', min: 0, max: 359, ariaLabel: w('own'), title: w('own') });
    const colors = h('div', { className: 'ed-colors' }, ...COLORS.map(c => {
      const b = h('button', { title: c || w('auto'), ariaLabel: c || w('auto'), textContent: c ? '' : 'A', onclick: () => paint(c) });
      b.style.background = c || '';
      return b;
    }));
    const mark = () => [...colors.children].forEach((b, n) => b.classList.toggle('on', COLORS[n] === (C.tint ?? '').toUpperCase() || !COLORS[n] && !C.tint));
    const paint = c => { change('look.color', tintTo(c), { back: c || '#0C0E14' }); shapes.renew(); mark(); };
    hue.oninput = () => paint(hex(+hue.value));
    const shapes = seg(w('shape'), ['glass', 'solid', 'clear', 'tinted'].map(k => [k, w(k)]), shape, k => {
      const { dock, ...of } = SHAPES[k];
      // Glass has no color of its own, and what is tinted needs one.
      const tint = k === 'glass' ? '' : k === 'tinted' && !C.tint ? '#1D3557' : C.tint;
      all('look.shape', tintTo(tint), of, { ...dock, back: tint || '#0C0E14' });
      renew(); mark();
    });
    const el = line(w('color'), colors);
    el.classList.add('tall'); el.renew = mark; mark();
    return [shapes, el, hue, slider(w('see'), 0, 100, () => 100 - C.verse.box, v => { all('look.see', {}, { box: 100 - v }, { fill: 100 - v }); shapes.renew(); })];
  }
  /// A deep color of this hue: white words are read well on it.
  const hex = hue => '#' + [0, 8, 4].map(n => { const k = (n + hue / 30) % 12, l = .32, a = .55 * l; return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1)))).toString(16).padStart(2, '0'); }).join('').toUpperCase();
  function parts() {
    const own = k => flip(w(k), () => C.on && C[k].on, on => change(k + '.on', C.on ? { [k]: { on } } : { on: true, ...Object.fromEntries(ITEMS.map(o => [o, { on: o === k }])) }));
    return [...ITEMS.map(own), flip(w('dock'), () => DOCK.on, on => change('dock.on', {}, { on }))];
  }
  function group() {
    const each = what => Object.fromEntries([...picked].map(k => [k, what]));
    return [h('div', { className: 'ed-two' },
      h('button', { textContent: w('home'), onclick: () => change('group.home', { places: { [SCREEN.name]: each(null) } }) }),
      h('button', { textContent: w('hide'), onclick: () => { change('group.on', Object.fromEntries([...picked].map(k => [k, { on: false }]))); choose(''); } }))];
  }
  const CARDS = { dock, look, parts, group };

  /// The card of what is chosen; whole again only if that is something else.
  function draw(anew) {
    if (!arranging) return;
    const el = $('card-of'), key = [chosen, LANG, chosen === 'dock' && upright(), chosen === 'clock' && numbers(), picked.size].join();
    tools();
    for (const k of ITEMS) { itemOf(k).classList.toggle('chosen', picked.has(k)); itemOf(k).dataset.name = w(k); }
    if (!anew && key === drawnFor) return renew();
    drawnFor = key;
    el.hidden = !chosen || state.before;
    if (!chosen) return;
    const note = { dock: 'dockNote', look: 'lookNote', parts: 'partsNote', group: 'groupNote' }[chosen] ?? 'note';
    el.replaceChildren(h('header', {}, h('b', { textContent: w(chosen) }), h('button', { className: 'ed-x', title: w('close'), ariaLabel: w('close'), onclick: () => choose('') }, sign('close'))),
      h('p', { textContent: w(note) }), ...(CARDS[chosen] ?? (() => piece(chosen)))());
    follow();
  }
  function renew() { for (const el of $('card-of').children) el.renew?.(); $('card-of').hidden = !chosen || state.before; follow(); }
  function choose(k) {
    const was = chosen;
    picked = new Set(ITEMS.includes(k) ? [k] : []);
    chosen = k;
    if ((was === 'dock') !== (k === 'dock')) invoke('desk_pick', { on: k === 'dock' });
    draw(true);
  }
  /// Several pieces at once: with one of them it is that piece's card again.
  function pick(list) {
    const set = new Set(list);
    if (set.size < 2) return choose([...set][0] ?? '');
    choose('group');
    picked = set;
    draw(true);
  }

  // ---- the tools
  function tools() {
    const el = $('tools');
    if (el.dataset.lang !== LANG) {
      el.dataset.lang = LANG;
      const button = (k, act, words) => { const b = h('button', { title: w(k), ariaLabel: w(k), onclick: act }, sign(k), words ? h('span', { textContent: w(k) }) : null); b.dataset.do = k; return b; };
      const toggle = k => () => choose(chosen === k ? '' : k), gap = () => h('i', { className: 'ed-gap' });
      el.replaceChildren(h('div', { className: 'ed-grab', title: w('move') }, sign('move')),
        button('done', () => ask('desk_arrange', { on: false }), true), gap(),
        button('back', () => ask('desk_undo', { back: true })), button('again', () => ask('desk_undo', { back: false })),
        button('before', () => ask('desk_before', { on: !state.before }), true), gap(),
        button('look', toggle('look'), true), button('parts', toggle('parts'), true), gap(),
        button('reset', () => ask('desk_reset')), button('more', () => ask('desk_more', { page: 'desk' })), gap(), button('cancel', cancel));
    }
    const tone = DOCK?.tone ?? '#ff7a00', [r, g, b] = rgb(tone).split(' ').map(Number);
    document.body.style.setProperty('--tone', tone);
    document.body.style.setProperty('--on-tone', r * .299 + g * .587 + b * .114 > 165 ? '#1c1206' : '#fff');
    const of = k => el.querySelector(`[data-do=${k}]`);
    of('back').disabled = !state.back; of('again').disabled = !state.again;
    of('before').classList.toggle('on', state.before); of('look').classList.toggle('on', chosen === 'look'); of('parts').classList.toggle('on', chosen === 'parts');
    document.body.classList.toggle('before', state.before);
  }
  /// The tools stand over the dock, and the card over the tools, beside what it is about.
  function follow() {
    if (!arranging) return;
    const bar = $('tools'), card = $('card-of');
    const low = dockSide() === 'bottom' ? DOCK.thick + Math.max(0, DOCK.offset) + 34 : 56;
    if (placed) Object.assign(bar.style, { left: fit(placed[0], 8, innerWidth - bar.offsetWidth - 8) + 'px', top: fit(placed[1], 8, innerHeight - bar.offsetHeight - 8) + 'px' });
    else Object.assign(bar.style, { left: (innerWidth - bar.offsetWidth) / 2 + 'px', top: innerHeight - low - bar.offsetHeight + 'px' });
    if (card.hidden) return;
    const b = bar.getBoundingClientRect(), W = card.offsetWidth, H = card.offsetHeight, GAP = 12;
    const top = fit(b.top - GAP - H >= 8 ? b.top - GAP - H : b.bottom + GAP + H <= innerHeight ? b.bottom + GAP : 8, 8, Math.max(8, innerHeight - H - 8));
    let left = b.left + (b.width - W) / 2;
    // How all of them look is seen best on the largest one.
    const about = ITEMS.includes(chosen) ? chosen : chosen === 'look' ? 'verse' : '';
    const shown = (chosen === 'group' ? [...picked] : about ? [about] : []).filter(k => visible(itemOf(k)));
    // Nor does it cover the chosen ones: they are to be taken hold of.
    if (shown.length) {
      const r = frame(shown.map(k => itemOf(k).getBoundingClientRect()));
      if (r.bottom + 16 > top && r.top - 16 < top + H && r.right + 16 > left && r.left - 16 < left + W) left = r.left - W - 24 >= 8 ? r.left - W - 24 : r.right + W + 24 <= innerWidth ? r.right + 24 : 8;
    }
    Object.assign(card.style, { left: fit(left, 8, innerWidth - W - 8) + 'px', top: top + 'px' });
  }

  // ---- the hand
  const NEAR = 9;
  /// The nearest line for one of these points: how far it is, and where.
  function snap(points, lines) {
    let best = null;
    for (const p of points) for (const l of lines) { const d = l - p; if (Math.abs(d) < NEAR && (!best || Math.abs(d) < Math.abs(best[0]))) best = [d, l]; }
    return best;
  }
  function guide(id, at) { const el = $(id); el.classList.toggle('on', at != null); if (at != null) el.style[id === 'gx' ? 'left' : 'top'] = Math.round(at) + 'px'; }
  const largest = k => k === 'clock' && numbers() ? 300 : 400;

  /// The frame around all of these.
  function frame(rects) {
    const left = Math.min(...rects.map(r => r.left)), top = Math.min(...rects.map(r => r.top));
    const width = Math.max(...rects.map(r => r.right)) - left, height = Math.max(...rects.map(r => r.bottom)) - top;
    return { left, top, width, height, right: left + width, bottom: top + height };
  }
  /// `add`: with Ctrl or Shift. Without moving, that adds the piece or takes it out.
  function drag(e, el, add) {
    const k = el.dataset.item, was = new Set(picked), many = add || was.size > 1 && was.has(k);
    const list = (many ? [...new Set([...was, k])] : [k]).filter(o => visible(itemOf(o)));
    const rects = list.map(o => itemOf(o).getBoundingClientRect()), r = frame(rects), from = [e.clientX, e.clientY];
    const others = ITEMS.filter(o => !list.includes(o) && visible(itemOf(o))).map(o => itemOf(o).getBoundingClientRect());
    const xs = [innerWidth / 2, ...others.flatMap(o => [o.left, o.left + o.width / 2, o.right])], ys = [innerHeight / 2, ...others.flatMap(o => [o.top, o.bottom])];
    let to = null;
    el.setPointerCapture(e.pointerId); hand = true;
    const move = e => {
      if (!to && Math.hypot(e.clientX - from[0], e.clientY - from[1]) < 4) return;
      if (!to && list.length > 1) pick(list);
      let x = r.left + e.clientX - from[0], y = r.top + e.clientY - from[1];
      const sx = e.altKey ? null : snap([x + r.width / 2, x, x + r.width], xs), sy = e.altKey ? null : snap([y + r.height / 2, y, y + r.height], ys);
      if (sx) x += sx[0];
      if (sy) y += sy[0];
      guide('gx', sx?.[1]); guide('gy', sy?.[1]);
      y = Math.max(0, y);
      to = {};
      list.forEach((o, n) => {
        const own = rects[n];
        to[o] = [(own.left + x - r.left + own.width / 2) / innerWidth, Math.max(0, (own.top + y - r.top) / innerHeight)];
        (C.places[SCREEN.name] ??= {})[o] = to[o];
        itemOf(o).classList.add('held', 'free');
      });
      settle();
    };
    const up = () => {
      el.removeEventListener('pointermove', move); el.removeEventListener('pointerup', up); el.removeEventListener('pointercancel', up);
      list.forEach(o => itemOf(o).classList.remove('held')); guide('gx'); guide('gy');
      if (to) change(list.length > 1 ? 'group.place' : k + '.place', { places: { [SCREEN.name]: to } });
      else if (add) pick(was.has(k) ? [...was].filter(o => o !== k) : [...was, k]);
      else choose(was.size === 1 && was.has(k) ? '' : k);
      free();
    };
    el.addEventListener('pointermove', move); el.addEventListener('pointerup', up); el.addEventListener('pointercancel', up);
  }
  /// The chosen pieces as one shape: `by` times as large as they were when it
  /// was taken, around the middle of its upper edge.
  function shapeOf(list) {
    const rects = list.map(k => itemOf(k).getBoundingClientRect()), all = frame(rects);
    const x = all.left + all.width / 2, scales = list.map(k => C[k].scale);
    // No piece may leave its own range, or the shape would change.
    const least = Math.max(...scales.map(v => 30 / v)), most = Math.min(...list.map((k, n) => largest(k) / scales[n]));
    return { x, size(by) {
      by = fit(by, Math.min(1, least), Math.max(1, most));
      const places = {}, desk = {};
      list.forEach((k, n) => {
        const r = rects[n];
        desk[k] = { scale: Math.round(scales[n] * by) };
        places[k] = [(x + (r.left + r.width / 2 - x) * by) / innerWidth, Math.max(0, (all.top + (r.top - all.top) * by) / innerHeight)];
      });
      change('group.scale', { ...desk, places: { [SCREEN.name]: places } });
      draw();
    } };
  }
  const together = k => picked.size > 1 && picked.has(k) ? [...picked].filter(o => visible(itemOf(o))) : null;
  /// At a corner: as far from the middle as the hand is.
  function pull(e, el) {
    const k = el.dataset.item, list = together(k), grip = e.target;
    if (!list && !(picked.size === 1 && picked.has(k))) choose(k);
    const shape = list && shapeOf(list), r = el.getBoundingClientRect(), middle = shape ? shape.x : r.left + r.width / 2;
    const start = Math.abs(e.clientX - middle) || 1, was = C[k].scale;
    grip.setPointerCapture(e.pointerId); hand = true; el.classList.add('held');
    const move = e => { const by = Math.abs(e.clientX - middle) / start; shape ? shape.size(by) : scale(k, was * by); };
    const up = () => { grip.removeEventListener('pointermove', move); el.classList.remove('held'); free(); };
    grip.addEventListener('pointermove', move); grip.addEventListener('pointerup', up, { once: true }); grip.addEventListener('pointercancel', up, { once: true });
  }
  function scale(k, to) {
    to = Math.round(fit(to, 30, largest(k)));
    if (to === C[k].scale) return;
    change(k + '.scale', { [k]: { scale: to } });
    draw();
  }
  /// A frame drawn on the empty desktop chooses what it touches.
  function band(e) {
    const el = $('band'), from = [e.clientX, e.clientY], keep = e.ctrlKey || e.shiftKey ? [...picked] : [], root = document.body;
    let drawn = false;
    root.setPointerCapture(e.pointerId);
    const move = e => {
      if (!drawn && Math.hypot(e.clientX - from[0], e.clientY - from[1]) < 4) return;
      drawn = true;
      const left = Math.min(from[0], e.clientX), top = Math.min(from[1], e.clientY), right = Math.max(from[0], e.clientX), bottom = Math.max(from[1], e.clientY);
      Object.assign(el.style, { display: 'block', left: left + 'px', top: top + 'px', width: right - left + 'px', height: bottom - top + 'px' });
      const inside = ITEMS.filter(k => { if (!visible(itemOf(k))) return false; const r = itemOf(k).getBoundingClientRect(); return r.right > left && r.left < right && r.bottom > top && r.top < bottom; });
      pick([...keep, ...inside]);
    };
    const up = () => {
      root.removeEventListener('pointermove', move); root.removeEventListener('pointerup', up); root.removeEventListener('pointercancel', up);
      el.style.display = '';
      if (!drawn && !keep.length) choose('');
    };
    root.addEventListener('pointermove', move); root.addEventListener('pointerup', up); root.addEventListener('pointercancel', up);
  }
  document.addEventListener('pointerdown', e => {
    if (!arranging || e.button || e.target.closest?.('#tools, #card-of')) return;
    // How it was is only to be seen.
    if (state.before) return void ask('desk_before', { on: false });
    const el = e.target.closest?.('.item');
    if (!el) return band(e);
    e.target.matches('.ed-grip') ? pull(e, el) : drag(e, el, e.ctrlKey || e.shiftKey || e.metaKey);
  });
  // Turns of the wheel in a row size the shape as it was before the first one.
  let turning = null;
  document.addEventListener('wheel', e => {
    const el = arranging && !state.before && e.target.closest?.('.item');
    if (!el || !e.deltaY) return;
    const k = el.dataset.item, was = C[k].scale, list = together(k);
    if (!list) return scale(k, e.deltaY < 0 ? Math.max(was + 1, was * 1.05) : Math.min(was - 1, was / 1.05));
    const key = list.join();
    if (!turning || turning.key !== key || e.timeStamp - turning.at > 500) turning = { key, by: 1, shape: shapeOf(list) };
    turning.at = e.timeStamp;
    turning.by = fit(turning.by * (e.deltaY < 0 ? 1.05 : 1 / 1.05), .2, 5);
    turning.shape.size(turning.by);
  }, { passive: true });
  document.addEventListener('keydown', e => {
    if (!arranging) return;
    if (e.key === 'Escape') return void cancel();
    if (!e.ctrlKey || e.altKey) return;
    if (e.code === 'KeyA') { e.preventDefault(); return pick(ITEMS.filter(k => visible(itemOf(k)))); }
    const back = e.code === 'KeyZ' && !e.shiftKey, again = e.code === 'KeyY' || e.code === 'KeyZ' && e.shiftKey;
    if (back || again) { e.preventDefault(); ask('desk_undo', { back }); }
  });
  $('tools').addEventListener('pointerdown', e => {
    const bar = $('tools'), r = bar.getBoundingClientRect(), dx = e.clientX - r.left, dy = e.clientY - r.top;
    if (e.button || e.target.closest('button')) return;
    bar.setPointerCapture(e.pointerId); bar.classList.add('held');
    const move = e => { placed = [e.clientX - dx, e.clientY - dy]; follow(); };
    bar.addEventListener('pointermove', move);
    const up = () => { bar.removeEventListener('pointermove', move); bar.classList.remove('held'); };
    bar.addEventListener('pointerup', up, { once: true }); bar.addEventListener('pointercancel', up, { once: true });
  });

  function turn(on) {
    arranging = on;
    document.body.classList.toggle('arranging', on);
    $('arrange').hidden = $('tools').hidden = !on;
    for (const k of ITEMS) {
      itemOf(k).querySelectorAll(':scope > .ed-grip').forEach(g => g.remove());
      if (on) itemOf(k).append(...['start', 'end'].map(side => h('i', { className: 'ed-grip ' + side })));
      else itemOf(k).classList.remove('chosen', 'held');
    }
    if (on) { $('sheet').hidden = true; placed = null; drawnFor = ''; chosen = ''; picked = new Set(); state = { back: false, again: false, before: false }; draw(true); }
    else { drop(); chosen = ''; picked = new Set(); $('band').style.display = ''; $('card-of').hidden = true; document.body.classList.remove('before'); $('near').className = ''; }
    settle();
  }
  listen('desk-edit', e => { state = e.payload; draw(); });
  // The dock was pressed: its card is on the screen that it is on.
  listen('desk-pick', e => { if (arranging) e.payload === SCREEN.name ? choose('dock') : choose(''); });
  listen('desk-near', e => { if (e.payload.screen === SCREEN.name) $('near').className = e.payload.side; });
  return { busy, draw, follow, turn };
})();
