// The page of Notchi: where it is, how it opens and which pages it has. Used
// by app.js.
const NOTCH_TEXT = {
  ar: {
    notch: 'نوتشي', 'notch.lead': 'شكل أسود صغير بنص الشاشة من فوق، بيبيّن الساعة والموسيقى وعينين بيلحقوا الماوس. قرّب الماوس وبيفتح على صفحاته.',
    'o.look': 'الشكل', 'o.monitor': 'على أي شاشة', 'o.open': 'كيف بيفتح', 'o.open.note': 'بمجرد ما يقرب الماوس، أو بكبسة', 'o.hover': 'بالماوس', 'o.click': 'بكبسة', 'o.scale': 'الحجم', 'o.scale.note': 'بالمية من الحجم العادي',
    'o.eyes': 'العيون', 'o.eyes.note': 'بيلحقوا الماوس، وبيفرحوا مع الموسيقى، وبينعسوا بالليل', 'o.tell': 'يخبّرك', 'o.tell.note': 'بيبيّن الأغنية الجديدة ووقت الصلاة لثواني، حتى لو «عدم الإزعاج» شغال',
    'o.pages': 'صفحاته', 'o.foot': 'النصوص اللي بتنسخها بتضل بالذاكرة بس وبتروح لما يسكّر البرنامج، وكلمات السر اللي بتعلّم عليها برامجها ما بياخدها. الطقس من Open-Meteo حسب المدينة اللي بصفحة سطح المكتب.',
    'o.home': 'الرئيسية', 'o.music': 'الموسيقى', 'o.timer': 'المؤقت وبومودورو', 'o.water': 'الماء', 'o.shelf': 'الرف: نصوص وملفات', 'o.tasks': 'المهام', 'o.calendar': 'التقويم', 'o.prayers': 'الصلاة', 'o.control': 'التحكم', 'o.remind': 'التذكير', 'o.weather': 'الطقس', 'o.notes': 'الإشعارات',
  },
  en: {
    notch: 'Notchi', 'notch.lead': 'A small black shape at the top of the screen with the time, the music and two eyes that follow the pointer. Move the pointer to it and it opens on its pages.',
    'o.look': 'Look', 'o.monitor': 'On which screen', 'o.open': 'How it opens', 'o.open.note': 'As soon as the pointer is there, or with a click', 'o.hover': 'Pointer', 'o.click': 'Click', 'o.scale': 'Size', 'o.scale.note': 'Percent of the normal size',
    'o.eyes': 'Eyes', 'o.eyes.note': 'They follow the pointer, are glad with music and get tired at night', 'o.tell': 'Tells you', 'o.tell.note': 'Shows a new song and the time of a prayer for some seconds, also while do not disturb is on',
    'o.pages': 'Its pages', 'o.foot': 'Texts you copy stay only in memory and are gone when GlassBar ends, and it leaves out passwords that their programs mark. The weather is from Open-Meteo, for the city on the Desktop page.',
    'o.home': 'Home', 'o.music': 'Music', 'o.timer': 'Timer and Pomodoro', 'o.water': 'Water', 'o.shelf': 'Shelf: texts and files', 'o.tasks': 'Tasks', 'o.calendar': 'Calendar', 'o.prayers': 'Prayers', 'o.control': 'Controls', 'o.remind': 'Reminders', 'o.weather': 'Weather', 'o.notes': 'Notifications',
  },
};
const NOTCH_ICON = { notch: '<rect x="3" y="4.500" width="18" height="14.500" rx="2.500"/><path d="M8 4.500V6.300a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V4.500z" fill="currentColor"/>' };
const NOTCH_PAGES = ['home', 'music', 'timer', 'water', 'shelf', 'tasks', 'calendar', 'prayers', 'control', 'remind', 'weather', 'notes'];

function notchPage() {
  const c = S.notch, name = k => t('o.' + k);
  const where = [['primary', t('mo.primary')], ...screens.filter(s => !s.primary).map(s => [s.name, `${t('screen')} ${screens.indexOf(s) + 1}`])];
  return [
    head('notch', () => S.notch = { ...copy(D.notch), on: c.on }),
    master('notch', 'notch', 'notch', t('notch')),
    group('o.look'),
    rows('notch', screens.length > 1 ? row(name('monitor'), '', seg(where, () => c.monitor, v => c.monitor = v)) : null,
      row(name('open'), t('o.open.note'), seg([['hover', name('hover')], ['click', name('click')]], () => c.open, v => c.open = v)),
      row(name('scale'), t('o.scale.note'), number(70, 160, () => c.scale, v => c.scale = v, name('scale'))),
      ...['eyes', 'tell'].map(k => row(name(k), t(`o.${k}.note`), toggle(() => c[k], v => c[k] = v, name(k))))),
    group('o.pages'),
    h('div', { className: 'rows two', 'data-rows': 'notch' }, ...NOTCH_PAGES.map(k => row(name(k), '', toggle(() => !c.hidden.includes(k), v => c.hidden = v ? c.hidden.filter(x => x !== k) : [...c.hidden, k], name(k))))),
    h('p', { className: 'foot-note', textContent: t('o.foot') }),
  ];
}
