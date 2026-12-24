// The Start menu in plain words, the glass look of folder windows, and the
// volume of each program. Both looks are drawn small above their settings, so
// that a choice is seen before the real thing is opened. Used by app.js.
const START_TEXT = {
  ar: {
    's.hold': 'أبقِ القائمة مفتوحة', 's.hold.': 'ترى كل تغيير على القائمة الحقيقية. يغلقها Esc أو نقرة خارجها', 's.hold.failed': 'لم تُفتح القائمة. افتحها بزر ويندوز ثم حاول مجددًا',
    's.back': 'الخلفية', 's.ownBack': 'خلفية من اختيارك', 's.ownBack.': 'لون القائمة وشفافيتها وضبابيتها، ومعها نافذة البحث',
    's.color': 'اللون', 's.fill': 'تغطية اللون', 's.fill.': 'كلما قلّت صارت القائمة أشف', 's.blur': 'الضبابية', 's.blur.': 'تضبيب ما خلف القائمة. صفر يعني بدون',
    's.edge': 'الحواف', 's.ownEdge': 'حواف من اختيارك', 's.ownEdge.': 'تدوير الزوايا والإطار', 's.radius': 'تدوير الزوايا', 's.border': 'سماكة الإطار', 's.borderColor': 'لون الإطار', 's.borderColor.': 'اللون ومقدار ظهوره',
    's.size': 'القياس', 's.ownSize': 'قياس من اختيارك', 's.ownSize.': 'العرض والارتفاع بالبكسل', 's.width': 'العرض', 's.height': 'الارتفاع', 's.height.': 'اجعله أقصر من ارتفاع شاشتك',
    's.place': 'أماكن الأشياء', 's.middle': 'القائمة في وسط الشاشة', 's.middle.': 'بدل مكانها فوق شريط المهام',
    's.side': 'البرامج المثبتة', 's.side.': 'فوق كل البرامج، أو بجانبها', 's.side.as': 'كما هي', 's.side.left': 'إلى اليسار', 's.side.right': 'إلى اليمين',
    's.accountPlace': 'مكان الحساب', 's.powerPlace': 'مكان زر الطاقة', 's.at.': 'كما هو', 's.at.left': 'يسار', 's.at.middle': 'وسط', 's.at.right': 'يمين', 's.footEdge': 'بُعدهما عن الحافة',
    's.accountX': 'الحساب: يمين ويسار', 's.accountY': 'الحساب: فوق وتحت', 's.powerX': 'زر الطاقة: يمين ويسار', 's.powerY': 'زر الطاقة: فوق وتحت', 's.moved': 'حرّكهما كما تريد', 's.moved.': 'اسحبهما في المعاينة أعلى الصفحة، ثم اضبط المكان بالبكسل من هنا', 's.moved.do': 'أعدهما', 's.less': 'أقل ببكسل', 's.more': 'أكثر ببكسل',
    's.hide': 'ما الذي يظهر', 's.search': 'البحث', 's.pinned': 'البرامج المثبتة', 's.recommended': 'المقترحات', 's.names': 'أسماء البرامج المثبتة', 's.account': 'الحساب', 's.power': 'زر الطاقة', 's.phone': 'الهاتف بجانب القائمة',
    's.foot': 'ما تختاره هنا يغلب الشكل الجاهز. أبقِ القائمة مفتوحة من أعلى الصفحة لترى التغيير.', 's.ready': 'الأشكال الجاهزة',
    'f.look': 'شكل الزجاج', 'f.back': 'خلف النافذة', 'f.back.acrylic': 'زجاج', 'f.back.acrylicblur': 'زجاج أشف', 'f.back.mica': 'Mica', 'f.color': 'لون الأشرطة والألسنة', 'f.color.': 'اللون ومقدار تغطيته',
    'f.blur': 'الضبابية', 'f.radius': 'تدوير الزوايا', 'f.border': 'سماكة الإطار', 'f.borderColor': 'لون الإطار', 'f.show': 'ما الذي يظهر', 'f.commands': 'شريط الأدوات', 'f.commands.': 'جديد ونسخ وفرز. بدونه تكفي القائمة بالزر الأيمن', 'f.search': 'مربع البحث', 'f.labels': 'أسماء الأزرار في شريط الأدوات', 'f.icons': 'أيقونات الألسنة',
    'f.swap': 'أعد تشغيل المستكشف ليظهر الشكل الجديد',
    'st.explorer.restart': 'أعد تشغيل المستكشف من آخر الصفحة ليظهر الشكل', 'st.restart': 'يظهر بعد إعادة تشغيل Explorer',
    volume: 'صوت كل برنامج', 'volume.note': 'مرّر عجلة الفأرة فوق أيقونة البرنامج في شريط المهام', 'v.step': 'مقدار كل خطوة', 'v.ctrl': 'مع Ctrl فقط', 'v.ctrl.': 'العجلة وحدها لا تغيّر الصوت',
    'v.ctrlMute': 'كتم الصوت بـ Ctrl والنقر', 'v.middleMute': 'كتم الصوت بنقرة العجلة', 'v.middleMute.': 'بدل فتح نافذة جديدة من البرنامج',
  },
  en: {
    's.hold': 'Keep the menu open', 's.hold.': 'See each change on the real menu. Esc or a click elsewhere closes it', 's.hold.failed': 'The menu did not open. Open it with the Windows key, then try again',
    's.back': 'Background', 's.ownBack': 'Background of your choice', 's.ownBack.': 'Color, transparency and blur of the menu, and of search',
    's.color': 'Color', 's.fill': 'How much it covers', 's.fill.': 'Less makes the menu clearer', 's.blur': 'Blur', 's.blur.': 'Blurs what is behind the menu. Zero is none',
    's.edge': 'Edges', 's.ownEdge': 'Edges of your choice', 's.ownEdge.': 'Rounded corners and a border', 's.radius': 'Rounded corners', 's.border': 'Border width', 's.borderColor': 'Border color', 's.borderColor.': 'The color and how visible it is',
    's.size': 'Size', 's.ownSize': 'Size of your choice', 's.ownSize.': 'Width and height in pixels', 's.width': 'Width', 's.height': 'Height', 's.height.': 'Keep it lower than your screen',
    's.place': 'Where things are', 's.middle': 'Menu in the middle of the screen', 's.middle.': 'Instead of above the taskbar',
    's.side': 'Pinned programs', 's.side.': 'Above all programs, or beside them', 's.side.as': 'As they are', 's.side.left': 'On the left', 's.side.right': 'On the right',
    's.accountPlace': 'Place of the account', 's.powerPlace': 'Place of the power button', 's.at.': 'As it is', 's.at.left': 'Left', 's.at.middle': 'Middle', 's.at.right': 'Right', 's.footEdge': 'Their distance from the edge',
    's.accountX': 'Account: left and right', 's.accountY': 'Account: up and down', 's.powerX': 'Power button: left and right', 's.powerY': 'Power button: up and down', 's.moved': 'Move them anywhere', 's.moved.': 'Drag them in the preview at the top, then set the pixels here', 's.moved.do': 'Put them back', 's.less': 'One pixel less', 's.more': 'One pixel more',
    's.hide': 'What is shown', 's.search': 'Search', 's.pinned': 'Pinned programs', 's.recommended': 'Recommended', 's.names': 'Names of pinned programs', 's.account': 'Account', 's.power': 'Power button', 's.phone': 'Phone beside the menu',
    's.foot': 'What you choose here wins over the ready-made look. Keep the menu open, at the top of this page, to see a change.', 's.ready': 'Ready-made looks',
    'f.look': 'The glass', 'f.back': 'Behind the window', 'f.back.acrylic': 'Glass', 'f.back.acrylicblur': 'Clearer glass', 'f.back.mica': 'Mica', 'f.color': 'Color of bars and tabs', 'f.color.': 'The color and how much it covers',
    'f.blur': 'Blur', 'f.radius': 'Rounded corners', 'f.border': 'Border width', 'f.borderColor': 'Border color', 'f.show': 'What is shown', 'f.commands': 'Toolbar', 'f.commands.': 'New, Copy and Sort. Without it, the right-click menu does the same', 'f.search': 'Search box', 'f.labels': 'Names of the toolbar’s buttons', 'f.icons': 'Icons of the tabs',
    'f.swap': 'Restart Explorer to see the new look',
    'st.explorer.restart': 'Restart Explorer, at the end of this page, to see it', 'st.restart': 'Shows after Explorer restarts',
    volume: 'Volume of each program', 'volume.note': 'Turn the mouse wheel over a program on the taskbar', 'v.step': 'Each step', 'v.ctrl': 'Only with Ctrl', 'v.ctrl.': 'The wheel alone changes nothing',
    'v.ctrlMute': 'Mute with Ctrl and a click', 'v.middleMute': 'Mute with a wheel click', 'v.middleMute.': 'Instead of opening another window of the program',
  },
};
const clear = (color, fill) => color + hex2(fill * 2.55);
const more = k => T[S.lang === 'en' ? 'en' : 'ar'][k + '.'] ?? '';
/// Settings under a switch are quiet while it is off.
const under = (get, ...kids) => { const el = rows('', ...kids); el.mark = () => { el.inert = !get(); el.classList.toggle('off', !get()); }; el.mark(); return el; };

/// The real menu stays open meanwhile (src/hold.rs). The window has no keyboard
/// then, so fields to type in rest; their sliders do the same.
let held = false;
function hold(on) {
  held = on;
  document.body.classList.toggle('menu-held', on);
  const input = $('#hold');
  if (input) input.checked = on;
}
function holdRow() {
  const input = h('input', { type: 'checkbox', id: 'hold', checked: held, ariaLabel: t('s.hold'), onchange: () => { const on = input.checked; hold(on); invoke('hold_start', { on }).catch(fail); } });
  return row(t('s.hold'), more('s.hold'), h('label', { className: 'switch' }, input, h('i')));
}

/// Draws the menu as it will be: sizes at a third, the rest as chosen.
function drawMenu(box) {
  const m = S.menu, bits = (n, cls) => Array.from({ length: n }, () => h('i', { className: cls }));
  const pinned = !m.hidePinned && h('div', { className: 'mini-pins' + (m.hideNames ? ' bare' : '') }, ...bits(12, ''));
  const all = h('div', { className: 'mini-all' }, ...bits(m.side ? 6 : 3, ''));
  const advised = !m.hideRecommended && h('div', { className: 'mini-more' }, ...bits(4, ''));
  const left = h('div', { className: 'mini-col' }, pinned || '', advised || '');
  // Side by side the power button is the outer one.
  const foot = { left: [], middle: [], right: [] }, who = m.accountPlace || 'left', off = m.powerPlace || 'right';
  if (!m.hideAccount) foot[who].push(h('i', { className: 'who' }));
  if (!m.hidePower) foot[off][off === 'left' ? 'unshift' : 'push'](h('i', { className: 'power' }));
  const menu = h('div', { className: 'mini-menu' },
    !m.hideSearch ? h('div', { className: 'mini-find' }) : '',
    m.side ? h('div', { className: 'mini-two' }, ...(m.side === 'left' ? [left, all] : [all, left])) : h('div', { className: 'mini-col' }, left, all),
    h('div', { className: 'mini-foot' }, ...['left', 'middle', 'right'].map(k => h('span', {}, ...foot[k]))));
  const [wide, tall] = m.ownSize ? [m.width, m.height] : [640, 720];
  const k = Math.min(.36, 250 / tall, 560 / wide);
  Object.assign(menu.style, { width: wide * k + 'px', height: tall * k + 'px' });
  if (m.ownBack) { menu.style.background = clear(m.color, m.fill); menu.style.backdropFilter = `blur(${m.blur * .6 * k}px)`; }
  if (m.ownEdge) Object.assign(menu.style, { borderRadius: m.radius * k * 1.6 + 'px', border: `${m.border && Math.max(1, m.border * k * 1.6)}px solid ${clear(m.borderColor, m.borderFill)}` });
  for (const [cls, name] of [['who', 'account'], ['power', 'power']]) {
    const el = menu.querySelector('.' + cls);
    if (el) el.style.transform = `translate(${m[name + 'X'] * k}px, ${-m[name + 'Y'] * k}px)`;
  }
  box.scale = k;
  box.classList.toggle('middle', m.middle);
  box.replaceChildren(menu, !m.hidePhone ? h('div', { className: 'mini-phone' }) : '', h('div', { className: 'mini-bar' }, ...bits(5, '')));
}
function menuParts() {
  const m = S.menu, box = h('div', { className: 'mini', ariaHidden: 'true' }), parts = [];
  const draw = () => { drawMenu(box); parts.forEach(p => p.mark()); };
  const set = (k, v) => { m[k] = v; draw(); };
  const flip = (k, name = k, turned) => row(t('s.' + name), more('s.' + name), toggle(() => turned ? !m[k] : m[k], v => set(k, turned ? !v : v), t('s.' + name)));
  const num = (k, min, max) => row(t('s.' + k), more('s.' + k), number(min, max, () => m[k], v => set(k, v), t('s.' + k)));
  const at = k => row(t('s.' + k), '', seg(['', 'left', 'middle', 'right'].map(v => [v, t('s.at.' + v)]), () => m[k], v => set(k, v)));
  // The account and the power button are dragged in the picture, or moved by
  // the pixel: with buttons too, as nothing can be typed while the menu is open.
  const places = h('div', { className: 'rows' }), near = { X: [-1600, 1600], Y: [-60, 1300] };
  const fine = k => {
    const el = number(...near[k.at(-1)], () => m[k], v => set(k, v), t('s.' + k)), range = el.firstChild;
    const step = by => h('button', { className: 'ghost step', textContent: by < 0 ? '−' : '+', ariaLabel: t(by < 0 ? 's.less' : 's.more'), onclick: () => { range.value = +range.value + by; range.dispatchEvent(new Event('input')); } });
    return row(t('s.' + k), '', h('div', { className: 'steps' }, step(-1), el, step(1)));
  };
  const showPlaces = () => places.replaceChildren(
    row(t('s.moved'), t('s.moved.'), h('button', { className: 'ghost', textContent: t('s.moved.do'), onclick: () => { m.accountX = m.accountY = m.powerX = m.powerY = 0; draw(); showPlaces(); changed(true); } })),
    ...['accountX', 'accountY', 'powerX', 'powerY'].map(fine));
  box.addEventListener('pointerdown', e => {
    const name = e.target.matches('.who') ? 'account' : e.target.matches('.power') ? 'power' : '';
    if (!name || e.button) return;
    e.preventDefault();
    box.setPointerCapture(e.pointerId);
    const from = [e.clientX, e.clientY, m[name + 'X'], m[name + 'Y']], keep = (v, [a, b]) => Math.min(b, Math.max(a, Math.round(v)));
    const move = e => {
      m[name + 'X'] = keep(from[2] + (e.clientX - from[0]) / box.scale, near.X);
      m[name + 'Y'] = keep(from[3] - (e.clientY - from[1]) / box.scale, near.Y);
      draw(); changed();
    };
    const end = () => { box.removeEventListener('pointermove', move); for (const over of ['pointerup', 'pointercancel']) window.removeEventListener(over, end); showPlaces(); };
    box.addEventListener('pointermove', move);
    for (const over of ['pointerup', 'pointercancel']) window.addEventListener(over, end, { once: true });
  });
  const part = (key, ...kids) => { const el = under(() => m[key], ...kids); parts.push(el); return el; };
  const out = [box, rows('', holdRow()),
    group('s.back'), rows('', flip('ownBack')),
    part('ownBack', row(t('s.color'), '', color(() => m.color, v => set('color', v), t('s.color'))), num('fill', 0, 100), num('blur', 0, 100)),
    group('s.edge'), rows('', flip('ownEdge')),
    part('ownEdge', num('radius', 0, 60), num('border', 0, 6), row(t('s.borderColor'), more('s.borderColor'), number(0, 100, () => m.borderFill, v => set('borderFill', v), t('s.borderColor')), color(() => m.borderColor, v => set('borderColor', v), t('s.borderColor')))),
    group('s.size'), rows('', flip('ownSize')), part('ownSize', num('width', 400, 1600), num('height', 360, 1300)),
    group('s.place'),
    rows('', flip('middle'), row(t('s.side'), t('s.side.'), seg([['', t('s.side.as')], ['left', t('s.side.left')], ['right', t('s.side.right')]], () => m.side, v => set('side', v))), at('accountPlace'), at('powerPlace'), num('footEdge', 0, 200)), places,
    group('s.hide'),
    h('div', { className: 'rows two' }, ...['Search', 'Pinned', 'Recommended', 'Names', 'Account', 'Power', 'Phone'].map(k => flip('hide' + k, k.toLowerCase(), true))),
    h('p', { className: 'foot-note', textContent: t('s.foot') })];
  draw();
  showPlaces();
  const all = h('div', { className: 'stack', 'data-rows': 'start' }, ...out);
  return all;
}

/// A folder window with the glass look, drawn small.
function drawFolder(box) {
  const g = S.explorer.glass, line = `${g.border}px solid ${clear(g.borderColor, g.borderFill)}`;
  const piece = (cls, r = g.radius, fill = g.fill) => { const el = h('div', { className: cls }); Object.assign(el.style, { background: clear(g.color, Math.max(0, Math.min(100, fill))), borderRadius: r + 'px', border: line }); return el; };
  const tab = (n) => { const el = piece('fold-tab', Math.min(14, Math.max(0, g.radius - 2)), g.fill + (n ? -6 : 0)); el.append(...(g.icons ? [h('i')] : []), h('b')); return el; };
  const icons = Array.from({ length: 10 }, () => h('span', {}, h('i'), g.labels ? h('b') : ''));
  box.replaceChildren(h('div', { className: 'fold-win ' + g.back },
    h('div', { className: 'fold-tabs' }, tab(0), tab(1)),
    h('div', { className: 'fold-top' }, piece('fold-way'), g.search ? piece('fold-find') : ''),
    g.commands ? h('div', { className: 'fold-tools' }, ...Array.from({ length: 6 }, () => h('i'))) : '',
    h('div', { className: 'fold-files' }, ...icons)));
}
function folderParts() {
  const g = S.explorer.glass, box = h('div', { className: 'mini fold', ariaHidden: 'true' });
  const set = (k, v) => { g[k] = v; drawFolder(box); };
  const flip = k => row(t('f.' + k), more('f.' + k), toggle(() => g[k], v => set(k, v), t('f.' + k)));
  const num = (k, min, max) => row(t('f.' + k), '', number(min, max, () => g[k], v => set(k, v), t('f.' + k)));
  const paint = (k, fill) => row(t('f.' + k), more('f.' + k), number(0, 100, () => g[fill], v => set(fill, v), t('f.' + k)), color(() => g[k], v => set(k, v), t('f.' + k)));
  drawFolder(box);
  return [box,
    row(t('f.back'), '', seg(['acrylic', 'acrylicblur', 'mica'].map(v => [v, t('f.back.' + v)]), () => g.back, v => set('back', v))),
    paint('color', 'fill'), num('blur', 0, 60), num('radius', 0, 24), num('border', 0, 4), paint('borderColor', 'borderFill'),
    group('f.show'), h('div', { className: 'rows two' }, flip('commands'), flip('search'), flip('labels'), flip('icons'))];
}

function volumeParts() {
  const v = S.volume;
  const flip = k => row(t('v.' + k), more('v.' + k), toggle(() => v[k], x => v[k] = x, t('v.' + k)));
  return [master('volume', 'volume', 'volume', t('volume'), t('volume.note')),
    rows('volume', row(t('v.step'), '', number(1, 25, () => v.step, x => v.step = x, t('v.step'))), flip('ctrl'), flip('ctrlMute'), flip('middleMute'))];
}
const START_ICON = { volume: '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500z"/><path d="M15.500 9a4.200 4.200 0 0 1 0 6"/><path d="M18 6.500a7.800 7.800 0 0 1 0 11"/>' };
