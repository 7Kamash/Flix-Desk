// The dock's page: its icons, how they look and where they are.
const DOCK_TEXT = {
  ar: {
    dock: 'شريط الأيقونات', 'dock.lead': 'اسحب أي برنامج أو ملف أو مجلد إلى الشريط ليُضاف. واسحب الأيقونة إلى الخارج لتُزال.',
    'st.dock.conflict': 'Nexus يعمل. أغلقه ليظهر هذا الشريط',
    'n.items': 'الأيقونات', 'n.ground': 'الخلفية', 'n.look': 'الشكل', 'n.place': 'المكان والإخفاء',
    'n.add.file': 'برنامج أو ملف', 'n.add.folder': 'مجلد', 'n.add.link': 'رابط', 'n.add.line': 'خط فاصل', 'n.add.pc': 'هذا الكمبيوتر', 'n.add.bin': 'سلة المحذوفات',
    'n.new.link': 'رابط جديد', 'n.pick': 'اسحب الأيقونة لتغيير مكانها، واسحبها إلى الخارج لإزالتها، واضغط عليها لتعديلها', 'n.held': 'الأيقونات مقفلة. افتح القفل من الأسفل لتتمكن من سحبها', 'n.line': 'خط فاصل', 'n.off': 'اتركها لتُزال', 'n.undo': 'تراجع',
    'n.name': 'الاسم', 'n.path': 'ماذا يفتح', 'n.path.note': 'برنامج أو ملف أو مجلد أو رابط', 'n.args': 'إضافات التشغيل', 'n.args.note': 'مثل ‎-cl2 مع FiveM. اتركه فارغًا إن لم توجد',
    'n.icon': 'الصورة', 'n.icon.do': 'غيّرها', 'n.icon.own': 'الأصلية', 'n.remove': 'إزالتها', 'n.gone': 'إزالة من الشريط',
    'n.size': 'حجم الأيقونات', 'n.gap': 'المسافة بين الأيقونات', 'n.grow': 'التكبير تحت الماوس', 'n.grow.note': 'نسبة مئوية من حجمها', 'n.spread': 'تكبير ما بجانبها أيضًا', 'n.spread.note': 'عدد الأيقونات من كل جهة',
    'n.ready': 'خلفية جاهزة', 'n.ready.note': 'اختر واحدة وعدّلها كما تحب', 'g.none': 'بدون', 'g.glass': 'زجاج غامق', 'g.light': 'زجاج فاتح', 'g.solid': 'سادة',
    'n.back': 'لون الخلفية', 'n.fill': 'شفافية الخلفية', 'n.fill.note': '100 يعني بدون لون خلف الأيقونات', 'n.blur': 'قوة الضبابية', 'n.blur.note': 'تضبيب ما خلف الشريط. صفر يعني بدون', 'n.radius': 'تدوير الزوايا', 'n.pad': 'مسافة حول الأيقونات', 'n.border': 'خط حول الخلفية', 'n.border.note': 'لونه وقوته. صفر يعني بدون خط',
    'n.labels': 'اسم الأيقونة فوقها', 'n.labels.note': 'يظهر عندما يقف الماوس عليها', 'n.font': 'خط الاسم', 'n.fontSize': 'حجم الاسم',
    'n.dots': 'علامة البرنامج المفتوح', 'n.dots.note': 'نقطة تحت الأيقونة', 'n.bounce': 'تقفز الأيقونة عند الضغط عليها',
    'n.lines': 'الخط الفاصل', 'n.style': 'شكله', 'l.double': 'مثل Nexus', 'l.line': 'خط', 'l.fade': 'متدرج', 'l.dots': 'نقاط', 'l.dot': 'نقطة', 'l.space': 'مسافة',
    'n.lineColor': 'لون الخط', 'n.lineFill': 'شفافية الخط', 'n.lineFill.note': 'صفر واضح تمامًا', 'n.lineLength': 'طول الخط', 'n.lineLength.note': 'نسبة مئوية من حجم الأيقونة', 'n.lineWidth': 'سماكة الخط',
    'n.monitor': 'على أي شاشة', 'n.edge': 'على أي حافة', 'n.edge.note': 'على الحافتين اليمنى واليسرى تقف الأيقونات فوق بعضها', 'n.bottom': 'أسفل', 'n.top': 'أعلى', 'n.right': 'يمين', 'n.left': 'يسار', 'n.offset': 'البعد عن الحافة', 'n.offset.note': 'عندما يكون في الأسفل أو الأعلى', 'n.sideOffset': 'البعد عن الجانب', 'n.sideOffset.note': 'عندما يقف على اليمين أو اليسار',
    'n.hide': 'مع النوافذ', 'n.hide.note': 'حرّك الماوس إلى حافة الشاشة ليظهر في المقدمة. ومع الألعاب يختفي دائمًا', 'n.behind': 'خلف النوافذ', 'n.never': 'في المقدمة دائمًا', 'n.max': 'يختفي مع نافذة مكبّرة', 'n.cover': 'يختفي عندما تغطيه نافذة', 'n.always': 'مخفي دائمًا',
    'n.move': 'حرّك الشريط', 'n.move.note': 'يظهر سطح المكتب، وتسحب الشريط كله إلى أي حافة، والعجلة فوقه تغيّر حجمه', 'n.move.do': 'رتّب سطح المكتب', 'n.move.reset': 'أعده إلى مكانه',
    'n.out': 'عند سحب أيقونة إلى الخارج', 'n.out.note': 'من الشريط نفسه، على سطح المكتب أو على مجلد مفتوح', 'n.remove.it': 'تُحذف', 'n.shortcut': 'يظهر اختصارها مكانها',
    'n.locked': 'قفل الأيقونات', 'n.locked.note': 'لا تُسحب ولا تُزال بالخطأ',
  },
  en: {
    dock: 'Dock', 'dock.lead': 'Drag any program, file or folder onto the dock to add it. Drag an icon off to remove it.',
    'st.dock.conflict': 'Nexus is running. Close it to see this dock',
    'n.items': 'Icons', 'n.ground': 'Background', 'n.look': 'Look', 'n.place': 'Place and hiding',
    'n.add.file': 'Program or file', 'n.add.folder': 'Folder', 'n.add.link': 'Link', 'n.add.line': 'Line', 'n.add.pc': 'This PC', 'n.add.bin': 'Recycle Bin',
    'n.new.link': 'New link', 'n.pick': 'Drag an icon to move it, or out of the box to remove it. Click it to change it', 'n.held': 'The icons are locked. Unlock them below to drag them', 'n.line': 'Line', 'n.off': 'Let go to remove it', 'n.undo': 'Put back',
    'n.name': 'Name', 'n.path': 'What it opens', 'n.path.note': 'A program, file, folder or link', 'n.args': 'Start options', 'n.args.note': 'Like -cl2 for FiveM. Empty if there are none',
    'n.icon': 'Picture', 'n.icon.do': 'Change', 'n.icon.own': 'Its own', 'n.remove': 'Remove', 'n.gone': 'Take it off the dock',
    'n.size': 'Icon size', 'n.gap': 'Space between icons', 'n.grow': 'Growth under the pointer', 'n.grow.note': 'Percent of its size', 'n.spread': 'Neighbours grow too', 'n.spread.note': 'How many icons on each side',
    'n.ready': 'Ready-made', 'n.ready.note': 'Choose one, then change it as you like', 'g.none': 'None', 'g.glass': 'Dark glass', 'g.light': 'Light glass', 'g.solid': 'Solid',
    'n.back': 'Background color', 'n.fill': 'Background transparency', 'n.fill.note': '100 means no color behind the icons', 'n.blur': 'Blur', 'n.blur.note': 'How soft what is behind the dock gets. Zero means none', 'n.radius': 'Round corners', 'n.pad': 'Space around the icons', 'n.border': 'Line around the background', 'n.border.note': 'Its color and strength. Zero means none',
    'n.labels': 'Name above the icon', 'n.labels.note': 'Shows when the pointer is on it', 'n.font': 'Font of the name', 'n.fontSize': 'Size of the name',
    'n.dots': 'Mark running programs', 'n.dots.note': 'A light under the icon', 'n.bounce': 'Icons jump when clicked',
    'n.lines': 'Line between icons', 'n.style': 'Shape', 'l.double': 'As in Nexus', 'l.line': 'Line', 'l.fade': 'Fading', 'l.dots': 'Dots', 'l.dot': 'One dot', 'l.space': 'Space',
    'n.lineColor': 'Color of the line', 'n.lineFill': 'Transparency of the line', 'n.lineFill.note': 'Zero is fully solid', 'n.lineLength': 'Length of the line', 'n.lineLength.note': 'Percent of the icon size', 'n.lineWidth': 'Thickness of the line',
    'n.monitor': 'On which screen', 'n.edge': 'At which edge', 'n.edge.note': 'At the left and the right the icons stand above each other', 'n.bottom': 'Bottom', 'n.top': 'Top', 'n.right': 'Right', 'n.left': 'Left', 'n.offset': 'Distance from the edge', 'n.offset.note': 'At the bottom or the top', 'n.sideOffset': 'Distance from the side', 'n.sideOffset.note': 'Where it stands at the left or the right',
    'n.hide': 'With windows', 'n.hide.note': 'Comes to the front when the pointer touches the edge of the screen. Always hides for games', 'n.behind': 'Behind them', 'n.never': 'Always in front', 'n.max': 'Hides for a maximized window', 'n.cover': 'Hides when a window covers it', 'n.always': 'Always hidden',
    'n.move': 'Move the dock', 'n.move.note': 'Shows the desktop, so you can drag the whole dock to any edge. The wheel over it changes its size', 'n.move.do': 'Arrange the desktop', 'n.move.reset': 'Back to its place',
    'n.out': 'Dragging an icon off the dock', 'n.out.note': 'Onto the desktop, or into an open folder', 'n.remove.it': 'Removes it', 'n.shortcut': 'Leaves a shortcut there',
    'n.locked': 'Lock the icons', 'n.locked.note': "They can't be moved or removed by accident",
  },
};
const DOCK_ICON = {
  dock: '<rect x="2.500" y="13" width="19" height="7" rx="2.500"/><path d="M6.500 16.500h.01M10.200 16.500h.01M13.800 16.500h.01M17.500 16.500h.01M12 4v5M9.800 7L12 9.200 14.200 7"/>',
};
/// Ready-made backgrounds. The first is Nexus's own.
const DOCK_GROUNDS = {
  none: { back: '#000000', fill: 4, blur: 0, radius: 5, pad: 0, border: 0 },
  glass: { back: '#0C0E14', fill: 35, blur: 30, radius: 18, pad: 5, border: 16 },
  light: { back: '#FFFFFF', fill: 16, blur: 40, radius: 18, pad: 5, border: 34 },
  solid: { back: '#0C0E14', fill: 88, blur: 0, radius: 16, pad: 5, border: 10 },
};
const DOCK_BIN = 'shell:RecycleBinFolder', DOCK_PC = 'shell:MyComputerFolder';
/// Which icon's settings are open, by its place.
let dockItem = -1;
/// What was dragged off here last, and where it was.
let dockGone = null;
/// What to do with files that are dragged over the window, while the page is there.
let dockFiles = null;

const dockPictures = new Map();
/// An item's picture. It comes from the program a moment later.
function dockPicture(item) {
  const el = h('canvas', { width: 64, height: 64 });
  const key = JSON.stringify([item.icon ?? '', item.icon ? '' : item.path]);
  if (!dockPictures.has(key)) dockPictures.set(key, invoke('dock_picture', { item, size: 64 }).then(b => new Uint8ClampedArray(b)));
  dockPictures.get(key).then(p => p.length === 64 * 64 * 4 && el.getContext('2d').putImageData(new ImageData(p, 64, 64), 0, 0)).catch(() => dockPictures.delete(key));
  return el;
}

function dockPage() {
  const d = S.dock;
  /// The edge it was dragged to, or the chosen one; none of them in the open.
  const dockEdge = () => { const screen = Object.keys(d.places)[0]; return screen == null ? d.edge : d.sides[screen] ?? ''; };
  const num = (k, min, max, note) => row(t('n.' + k), note ? t(`n.${k}.note`) : '', number(min, max, () => d[k], v => d[k] = v, t('n.' + k)));
  const flip = (k, note) => row(t('n.' + k), note ? t(`n.${k}.note`) : '', toggle(() => d[k], v => d[k] = v, t('n.' + k)));
  const strip = h('div', { className: 'dock-strip', dir: 'ltr' }), form = h('div', { className: 'rows' });

  function draw() {
    if (dockItem >= d.items.length) dockItem = -1;
    strip.replaceChildren(...d.items.map((item, i) => {
      const line = item.path === '-', name = line ? t('n.line') : item.name;
      return h('button', { className: 'dock-icon' + (line ? ' line' : '') + (i === dockItem ? ' on' : ''), title: name, ariaLabel: name, ariaPressed: i === dockItem, onpointerdown: e => grab(e, i), onkeydown: e => nudge(e, i), onclick: () => { if (dragged) return; dockItem = i === dockItem ? -1 : i; draw(); } }, line ? h('i') : dockPicture(item));
    }));
    form.replaceChildren(...edit());
  }
  function put(item, at = dockItem < 0 ? d.items.length : dockItem + 1) {
    d.items.splice(at, 0, item);
    dockItem = at;
    changed(true);
    draw();
  }
  function remove(i) {
    dockGone = { at: i, item: d.items.splice(i, 1)[0] };
    dockItem = -1;
    changed(true);
    draw();
  }
  function move(from, to) {
    const chosen = d.items[dockItem];
    d.items.splice(to, 0, d.items.splice(from, 1)[0]);
    dockItem = d.items.indexOf(chosen);
    changed(true);
    draw();
  }
  /// The same with the keyboard.
  function nudge(e, i) {
    const to = i + { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (e.key === 'Delete' && !d.locked) remove(i);
    else if (e.ctrlKey && !d.locked && d.items[to]) { move(i, to); strip.children[to].focus(); e.preventDefault(); }
  }

  /// Puts `el` where the pointer is, and lets the others slide there.
  function settle(el, x, y) {
    const box = strip.getBoundingClientRect(), all = [...strip.children].filter(c => c !== el);
    x -= box.left; y -= box.top;
    const over = c => x >= c.offsetLeft && x < c.offsetLeft + c.offsetWidth && y >= c.offsetTop && y < c.offsetTop + c.offsetHeight;
    if (el.parentNode === strip && over(el)) return;
    const far = c => Math.abs(c.offsetTop + c.offsetHeight / 2 - y), near = Math.min(...all.map(far));
    const line = all.filter(c => far(c) <= near + 1), after = line.find(c => c.offsetLeft + c.offsetWidth / 2 > x);
    const next = after ?? line.at(-1)?.nextElementSibling ?? null;
    if (el.parentNode === strip && (next === el || el.nextElementSibling === next)) return;
    const was = new Map(all.map(c => [c, [c.offsetLeft, c.offsetTop]]));
    strip.insertBefore(el, next);
    for (const [c, [left, top]] of was) {
      const [a, b] = [left - c.offsetLeft, top - c.offsetTop];
      if (a || b) c.animate([{ transform: `translate(${a}px,${b}px)` }, { transform: 'none' }], { duration: 150, easing: 'ease-out' });
    }
  }
  const inside = (x, y, more = 26) => { const b = strip.getBoundingClientRect(); return x > b.left - more && x < b.right + more && y > b.top - more && y < b.bottom + more; };

  /// An icon is in the hand.
  let dragged = false;
  function grab(e, i) {
    dragged = false;
    if (e.button || d.locked) return;
    const el = e.currentTarget, item = d.items[i], [x0, y0] = [e.clientX, e.clientY];
    let hand = null, off = false;
    const follow = e => {
      if (!hand) {
        if (Math.hypot(e.clientX - x0, e.clientY - y0) < 5) return;
        dragged = true;
        hand = h('div', { className: 'dock-hand' }, item.path === '-' ? h('i') : dockPicture(item), h('span', { textContent: t('n.off') }));
        document.body.append(hand);
        document.body.classList.add('dragging');
        el.classList.add('held');
      }
      hand.style.transform = `translate(${e.clientX - document.body.getBoundingClientRect().left}px,${e.clientY}px)`;
      off = !inside(e.clientX, e.clientY);
      hand.classList.toggle('off', off);
      el.classList.toggle('gone', off);
      if (!off) settle(el, e.clientX, e.clientY);
    };
    const end = done => {
      for (const [k, f] of on) removeEventListener(k, f, true);
      if (!hand) return;
      hand.remove();
      document.body.classList.remove('dragging');
      // The click that comes with letting go isn't one.
      setTimeout(() => dragged = false);
      const to = [...strip.children].indexOf(el);
      if (done && off) remove(i);
      else if (done && to !== i) move(i, to);
      else draw();
    };
    const on = [['pointermove', follow], ['pointerup', () => end(true)], ['pointercancel', () => end(false)],
      // The window's own, not that of what had the focus before.
      ['blur', e => { if (e.target === window) end(false); }],
      ['keydown', e => { if (e.key === 'Escape') { e.stopPropagation(); end(false); } }]];
    for (const [k, f] of on) addEventListener(k, f, true);
  }

  /// Files from outside: they open a place where they are, or at the end when
  /// they aren't over the icons.
  const place = h('div', { className: 'dock-icon new' });
  dockFiles = {
    over(x, y) {
      if (!strip.isConnected || !strip.offsetParent || d.locked) return;
      strip.classList.add('open');
      if (inside(x, y)) settle(place, x, y); else if (strip.lastChild !== place) strip.append(place);
    },
    leave() { place.remove(); strip.classList.remove('open'); },
    async drop(paths, x, y) {
      this.over(x, y);
      const at = place.parentNode ? [...strip.children].indexOf(place) : -1;
      this.leave();
      if (at < 0) return;
      const items = (await Promise.all(paths.map(path => invoke('dock_item', { path }).catch(() => null)))).filter(i => i?.path);
      if (!items.length) return;
      d.items.splice(at, 0, ...items);
      dockItem = -1;
      changed(true);
      draw();
    },
  };

  function edit() {
    const item = d.items[dockItem];
    if (!item) {
      const back = dockGone && h('button', { className: 'ghost', textContent: `${t('n.undo')} «${dockGone.item.name || t('n.line')}»`, onclick: () => { const { at, item } = dockGone; dockGone = null; d.items.splice(Math.min(at, d.items.length), 0, item); changed(true); draw(); } });
      return [h('div', { className: 'dock-note' }, h('p', { className: 'foot-note', textContent: t(d.locked ? 'n.held' : 'n.pick') }), back || null)];
    }
    const text = (k, note) => row(t('n.' + k), note ? t(`n.${k}.note`) : '', h('input', { className: 'text wide', value: item[k] ?? '', dir: k === 'name' ? 'auto' : 'ltr', spellcheck: false, ariaLabel: t('n.' + k),
      onchange: e => { const v = e.target.value.trim(); if (k === 'path' && !v) { e.target.value = item.path; return; } item[k] = v; changed(true); draw(); } }));
    const line = item.path === '-';
    return [
      line ? null : text('name'),
      line || [DOCK_BIN, DOCK_PC].includes(item.path) ? null : text('path', true),
      line || /^(shell:|\w{2,}:\/\/)/.test(item.path) ? null : text('args', true),
      line ? null : row(t('n.icon'), '', item.icon ? h('button', { className: 'ghost', textContent: t('n.icon.own'), onclick: () => { delete item.icon; changed(true); draw(); } }) : null,
        h('button', { className: 'ghost', textContent: t('n.icon.do'), onclick: () => invoke('dock_icon').then(icon => { if (icon) { item.icon = icon; changed(true); draw(); } }).catch(fail) })),
      row(t('n.gone'), '', h('button', { className: 'ghost danger', textContent: t('n.remove'), onclick: () => remove(dockItem) })),
    ].filter(Boolean);
  }
  const add = (k, f) => h('button', { className: 'ghost', textContent: '+ ' + t('n.add.' + k), onclick: f });
  const choose = folder => () => invoke('dock_choose', { folder }).then(item => item?.path && put(item)).catch(fail);
  draw();

  const [first, ...others] = SCREENS(), where = [first, ['all', t('mo.all')], ...others];
  return [
    head('dock', () => S.dock = { ...copy(D.dock), items: d.items }),
    master('dock', 'dock', 'dock', t('dock')),
    group('n.items'),
    rows('dock', strip,
      h('div', { className: 'adds' }, add('file', choose(false)), add('folder', choose(true)), add('link', () => put({ name: t('n.new.link'), path: 'https://' })), add('line', () => put({ name: '', path: '-' })),
        d.items.some(i => i.path === DOCK_PC) ? null : add('pc', () => put({ name: t('n.add.pc'), path: DOCK_PC })), d.items.some(i => i.path === DOCK_BIN) ? null : add('bin', () => put({ name: t('n.add.bin'), path: DOCK_BIN }))),
      form),
    group('n.ground'),
    rows('dock',
      row(t('n.ready'), t('n.ready.note'), seg(Object.keys(DOCK_GROUNDS).map(k => [k, t('g.' + k)]), () => Object.keys(DOCK_GROUNDS).find(k => Object.entries(DOCK_GROUNDS[k]).every(([n, v]) => d[n] === v)) ?? '', k => { Object.assign(d, DOCK_GROUNDS[k]); changed(true); dockChanged(d); })),
      row(t('n.back'), '', color(() => d.back, v => d.back = v, t('n.back'))),
      row(t('n.fill'), t('n.fill.note'), number(0, 100, () => 100 - d.fill, v => d.fill = 100 - v, t('n.fill'))),
      num('blur', 0, 100, true), num('radius', 0, 60), num('pad', 0, 30),
      row(t('n.border'), t('n.border.note'), number(0, 100, () => d.border, v => d.border = v, t('n.border')), color(() => d.borderColor, v => d.borderColor = v, t('n.border')))),
    group('n.look'),
    rows('dock', num('size', 16, 96), num('gap', 0, 60), num('grow', 100, 250, true), num('spread', 0, 4, true),
      row(t('n.labels'), t('n.labels.note'), color(() => d.labelColor, v => d.labelColor = v, t('n.labels')), toggle(() => d.labels, v => d.labels = v, t('n.labels'))),
      row(t('n.font'), '', select([...new Set([d.font, ...FONTS])].map(f => [f, f]), () => d.font, v => d.font = v, t('n.font'))), num('fontSize', 9, 30),
      row(t('n.dots'), t('n.dots.note'), color(() => d.dotColor, v => d.dotColor = v, t('n.dots')), toggle(() => d.dots, v => d.dots = v, t('n.dots'))), flip('bounce')),
    group('n.lines'),
    rows('dock',
      row(t('n.style'), '', seg(['double', 'line', 'fade', 'dots', 'dot', 'space'].map(k => [k, t('l.' + k)]), () => d.lineStyle, v => d.lineStyle = v)),
      row(t('n.lineColor'), '', color(() => d.lineColor, v => d.lineColor = v, t('n.lineColor'))),
      row(t('n.lineFill'), t('n.lineFill.note'), number(0, 100, () => 100 - d.lineFill, v => d.lineFill = 100 - v, t('n.lineFill'))),
      num('lineLength', 10, 130, true), num('lineWidth', 1, 10)),
    group('n.place'),
    rows('dock',
      row(t('n.monitor'), '', seg(where, () => d.monitor, v => d.monitor = v)),
      row(t('n.move'), t('n.move.note'), h('div', { className: 'choices' }, Object.keys(d.places).length ? h('button', { className: 'ghost', textContent: t('n.move.reset'), onclick: () => invoke('dock_reset').catch(fail) }) : null, h('button', { className: 'ghost', textContent: t('n.move.do'), onclick: () => invoke('desk_arrange', { on: true }) }))),
      row(t('n.edge'), t('n.edge.note'), seg(['bottom', 'top', 'right', 'left'].map(e => [e, t('n.' + e)]), dockEdge, v => { d.edge = v; d.places = {}; d.sides = {}; })),
      ...['offset', 'sideOffset'].map(k => row(t('n.' + k), t('n.' + k + '.note'), number(0, 400, () => d[k], v => {
        d[k] = v;
        // Only from an edge: what is in the open goes back to one.
        for (const s of Object.keys(d.places)) if (!d.sides[s]) { delete d.places[s]; delete d.sides[s]; }
      }, t('n.' + k)))),
      row(t('n.hide'), t('n.hide.note'), select(['behind', 'never', 'max', 'cover', 'always'].map(k => [k, t('n.' + k)]), () => d.hide, v => d.hide = v, t('n.hide'))),
      row(t('n.out'), t('n.out.note'), seg([['remove', t('n.remove.it')], ['shortcut', t('n.shortcut')]], () => d.off, v => d.off = v)),
      row(t('n.locked'), t('n.locked.note'), toggle(() => d.locked, v => { d.locked = v; draw(); }, t('n.locked')))),
  ];
}
/// Something was dragged on the dock itself while this page is open.
function dockChanged(dock) {
  S.dock = dock;
  $('#dock').replaceChildren(...dockPage().filter(Boolean));
  live();
}
