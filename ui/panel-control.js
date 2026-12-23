// The page of the control center: its color, how clear it is, its size and
// which controls are on it. Used by app.js.
const CONTROL_TEXT = {
  ar: {
    control: 'لوحة التحكم', 'control.lead': 'أزرار بشكل زجاجي بدل الإعدادات السريعة تبع ويندوز. بتفتح من نفس المكان جنب الساعة، أو بـ Win + A.',
    'control.show': 'شوفها', 'q.look': 'الشكل', 'q.mine': 'لون البرنامج', 'q.color': 'لون الأزرار', 'q.color.note': 'ألوان جاهزة، أو لون من عندك', 'q.fill': 'تغطية اللون', 'q.fill.note': 'قديش بيغطي اللون اللي وراه. 100 يعني ما بيبين شي',
    'q.blur': 'قوة الـ blur', 'q.blur.note': 'تضبيب اللي ورا الأزرار. صفر يعني بدون', 'q.scale': 'الحجم', 'q.scale.note': 'بالمية من الحجم العادي',
    'q.panel': 'خلفية ورا الأزرار', 'q.panel.note': 'صندوق مضبب مع إطار ورا الكل، متل صندوق الآية', 'q.cover': 'لون الخلفية', 'q.cover.note': 'قوة اللون فوق الـ blur. صفر يعني بلور بس',
    'q.tiles': 'شو بيبين فيها', 'q.tiles.foot': 'كليك يمين على أي زر بيفتح إعداداته بويندوز. اللي مو موجود بجهازك ما بيبين.',
    'q.wifi': 'Wi-Fi', 'q.media': 'الموسيقى', 'q.bluetooth': 'بلوتوث', 'q.hotspot': 'نقطة اتصال', 'q.quiet': 'عدم الإزعاج', 'q.lock': 'قفل الشاشة', 'q.airplane': 'وضع الطيران', 'q.light': 'السطوع', 'q.sound': 'الصوت', 'q.capture': 'لقطة شاشة', 'q.power': 'سكون وإعادة تشغيل وإيقاف', 'q.settings': 'إعدادات ويندوز',
  },
  en: {
    control: 'Control center', 'control.lead': "Glass tiles in the place of Windows' quick settings. They open from the same place by the clock, or with Win + A.",
    'control.show': 'Show it', 'q.look': 'Look', 'q.mine': 'The color of the program', 'q.color': 'Color of the tiles', 'q.color.note': 'Ready-made colors, or one of your own', 'q.fill': 'Color strength', 'q.fill.note': 'How much the color covers what is behind it. At 100 nothing shows through',
    'q.blur': 'Blur strength', 'q.blur.note': 'Blurs what is behind the tiles. Zero means none', 'q.scale': 'Size', 'q.scale.note': 'Percent of the normal size',
    'q.panel': 'Box behind the tiles', 'q.panel.note': 'One blurred box with a rim behind all of them, like that of the verse', 'q.cover': 'Color of the box', 'q.cover.note': 'How strong its color is over the blur. Zero means only blur',
    'q.tiles': 'What is on it', 'q.tiles.foot': "Right-click a tile to open its page in Windows' settings. What your computer doesn't have isn't shown.",
    'q.wifi': 'Wi-Fi', 'q.media': 'Music', 'q.bluetooth': 'Bluetooth', 'q.hotspot': 'Hotspot', 'q.quiet': 'Do not disturb', 'q.lock': 'Lock the screen', 'q.airplane': 'Airplane mode', 'q.light': 'Brightness', 'q.sound': 'Sound', 'q.capture': 'Screenshot', 'q.power': 'Sleep, restart and shut down', 'q.settings': "Windows' settings",
  },
};
const CONTROL_ICON = {
  control: '<rect x="3.500" y="4" width="17" height="6.500" rx="3.250"/><circle cx="7" cy="7.250" r="1"/><rect x="3.500" y="13.500" width="17" height="6.500" rx="3.250"/><circle cx="17" cy="16.750" r="1"/>',
};
const CONTROL_SHADES = ['#223044', '#0c0d11', '#2b2140', '#12382f', '#4a1f2b', '#e6eaf2'];
const CONTROL_TILES = ['wifi', 'media', 'bluetooth', 'hotspot', 'quiet', 'lock', 'airplane', 'light', 'sound', 'capture', 'power', 'settings'];

/// Ready-made colors and one of the person's own.
/// `words` are those that aren't a color: how their dot looks and its name.
function shades(list, get, set, name, words = { '': ['mine', t('q.mine')] }) {
  const shown = c => /^#/.test(c) ? c : '#' + getComputedStyle(document.documentElement).getPropertyValue('--a').trim().split(/\s+/).map(n => (+n).toString(16).padStart(2, '0')).join('');
  const own = color(() => shown(get()), v => { set(v); mark(); }, name);
  const dots = list.map(c => h('button', { className: 'dot ' + (words[c]?.[0] ?? ''), style: words[c] ? '' : `--c:${c}`, title: words[c]?.[1] ?? '', ariaLabel: `${name}: ${words[c]?.[1] ?? c}`, onclick: () => { set(c); own.value = shown(c); mark(); changed(true); } }));
  const mark = () => dots.forEach((d, i) => d.classList.toggle('on', list[i] === get()));
  mark();
  return h('div', { className: 'dots' }, ...dots, own);
}

function controlPage() {
  const c = S.control;
  const num = (k, min, max) => row(t('q.' + k), t(`q.${k}.note`), number(min, max, () => c[k], v => c[k] = v, t('q.' + k)));
  const show = h('button', { className: 'ghost', textContent: t('control.show'), onclick: () => invoke('control_open') });
  const top = master('control', 'control', 'control', t('control'));
  $('.switch', top).before(show);
  return [
    head('control', () => S.control = { ...copy(D.control), on: c.on }),
    top,
    group('q.look'),
    rows('control', row(t('q.color'), t('q.color.note'), shades(CONTROL_SHADES, () => c.color, v => c.color = v, t('q.color'))), num('fill', 0, 100),
      row(t('q.panel'), t('q.panel.note'), toggle(() => c.panel, v => c.panel = v, t('q.panel'))), num('cover', 0, 100), num('blur', 0, 60), num('scale', 70, 150)),
    group('q.tiles'),
    h('div', { className: 'rows two', 'data-rows': 'control' }, ...CONTROL_TILES.map(k => row(t('q.' + k), '', toggle(() => !c.hidden.includes(k), v => c.hidden = v ? c.hidden.filter(x => x !== k) : [...c.hidden, k], t('q.' + k))))),
    h('p', { className: 'foot-note', textContent: t('q.tiles.foot') }),
  ];
}
