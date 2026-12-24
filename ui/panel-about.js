// The page that says who made Flix Desk, and what it is built on.
const ABOUT_ICON = {
  about: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>',
  code: '<path d="M8.500 7.500L4 12l4.500 4.500M15.500 7.500L20 12l-4.500 4.500M13.500 5l-3 14"/>',
  tag: '<path d="M4 5.500A1.500 1.500 0 0 1 5.500 4h6l8 8a1.500 1.500 0 0 1 0 2.100l-5.400 5.400a1.500 1.500 0 0 1-2.100 0l-8-8z"/><path d="M8.300 8.300h.01"/>',
  talk: '<path d="M4 6.500A2.500 2.500 0 0 1 6.500 4h11A2.500 2.500 0 0 1 20 6.500v7a2.500 2.500 0 0 1-2.500 2.500H11l-4.500 4v-4A2.500 2.500 0 0 1 4 13.500z"/>',
  paper: '<path d="M6 3.500h8l4.500 4.500v12.500H6zM14 3.500V8h4.500M9 12.500h6M9 16h6"/>',
};
const ABOUT_TEXT = {
  ar: {
    about: 'حول', 'about.lead': 'من صنع البرنامج، وأين مشروعه، وعلى ماذا بُني.', 'about.by': 'من صنع فليكس',
    'about.text': 'يجمع Flix Desk شكل ويندوز كله في برنامج واحد: الشريط والقوائم وسطح المكتب وشريط الأيقونات ولوحة التحكم ونوتشي.',
    'about.flix': 'فليكس على GitHub', 'about.project': 'المشروع على GitHub', 'about.project.note': 'الكود مفتوح للجميع، ومعه الشرح والصور',
    'about.version': 'الإصدار', 'about.news': 'ما الجديد', 'about.releases': 'كل الإصدارات', 'about.releases.note': 'كل نسخة وما تغيّر فيها',
    'about.issues': 'لديك مشكلة أو فكرة؟', 'about.issues.note': 'اكتبها على صفحة المشروع', 'about.license': 'الرخصة', 'about.license.note': 'GPL-3.0: مجاني، ويمكنك تعديله ومشاركته بالرخصة نفسها',
    'about.open': 'افتح', 'about.write': 'اكتبها', 'about.thanks': 'شكرًا لكل من اعتمدنا على عملهم', 'about.all': 'القائمة كاملة',
  },
  en: {
    about: 'About', 'about.lead': 'Who made the program, where its project is, and what it is built on.', 'about.by': 'Made by Flix',
    'about.text': 'Flix Desk brings the whole look of Windows into one program: the taskbar, the menus, the desktop, the dock, the control center and Notchi.',
    'about.flix': 'Flix on GitHub', 'about.project': 'The project on GitHub', 'about.project.note': 'The code is open to everyone, with a guide and pictures',
    'about.version': 'Version', 'about.news': "What's new", 'about.releases': 'All versions', 'about.releases.note': 'Each one, and what changed in it',
    'about.issues': 'A problem or an idea?', 'about.issues.note': "Write it on the project's page", 'about.license': 'License', 'about.license.note': 'GPL-3.0: free, and yours to change and share under the same license',
    'about.open': 'Open', 'about.write': 'Write it', 'about.thanks': 'Thanks to all that it builds on', 'about.all': 'The whole list',
  },
};
/// The rest, with links and licenses, is on the project's page.
const THANKS = [
  ['m417z · Windhawk', 'مودات شريط المهام وقائمة ابدأ والإشعارات والشكل الزجاجي وصوت كل برنامج', 'Mods for the taskbar, the Start menu, notifications, the glassy folders and the volume of each program'],
  ['TranslucentTB', 'شفافية شريط المهام', 'The clear taskbar'],
  ['Maplespe · ExplorerBlurMica', 'شكل مستكشف الملفات', 'The look of File Explorer'],
  ['Battery Hub', 'قراءة بطاريات الأجهزة', "Reading the devices' batteries"],
  ['Winstep Nexus', 'فكرة شريط الأيقونات', 'The idea of the dock'],
  ['Apple iOS · Aya Notch', 'فكرة لوحة التحكم ونوتشي', 'The ideas of the control center and Notchi'],
  ['Tanzil · Al Quran Cloud', 'نص القرآن الكريم', 'The text of the Quran'],
  ['AlAdhan · PrayTimes', 'أوقات الصلاة', 'Prayer times'],
  ['Ezz Al-Awami', 'تسجيل «حي على الفلاح» وقت الصلاة', 'The recording of "Hayya ala al-falah" at a prayer'],
  ['Mishary Alafasy, Fares Abbad…', 'أصوات الأذكار، من archive.org', 'The voices of the adhkar, from archive.org'],
  ['HadeethEnc.com', 'نصوص الأحاديث وشرحها', 'The hadiths and what they mean'],
  ['Hisn al-Muslim', 'نص الأذكار', 'The text of the adhkar'],
  ['Open-Meteo', 'الطقس والمدن', 'The weather and the cities'],
  ['LRCLIB', 'كلمات الأغاني', 'The lyrics'],
  ['Tauri · MinHook · QuickJS', 'الأدوات المستخدمة في بنائه', 'The tools it is built with'],
];
function aboutPage() {
  const link = (what, name, cls = 'ghost') => h('button', { className: cls, textContent: t(name), onclick: () => invoke('project_page', { what }) });
  const line = (ico, name, ...more) => h('div', { className: 'row' }, h('div', { className: 'mod-badge', html: icon(ico) }), label(t(name), name === 'about.version' ? '\u200e' + up.mine : t(name + '.note')), ...more);
  return [
    head('about'),
    h('div', { className: 'maker' },
      h('img', { src: 'flix.webp', alt: 'Flix', draggable: false }),
      h('div', { className: 'maker-text' }, h('small', { textContent: t('about.by') }), h('div', { className: 'maker-name', dir: 'ltr', textContent: 'FLIX' }), h('p', { textContent: t('about.text') })),
      link('flix', 'about.flix', 'go')),
    h('div', { className: 'rows' },
      line('tag', 'about.version', h('button', { className: 'ghost', textContent: t('about.news'), onclick: () => news(true) }), link('releases', 'about.releases')),
      line('code', 'about.project', link('project', 'about.open')),
      line('talk', 'about.issues', link('issues', 'about.write')),
      line('paper', 'about.license', link('license', 'about.open'))),
    group('about.thanks'),
    h('div', { className: 'thanks' }, ...THANKS.map(([who, ar, en]) => h('div', {}, h('b', { dir: 'ltr', textContent: who }), h('span', { textContent: S.lang === 'en' ? en : ar })))),
    h('div', {}, link('credits', 'about.all')),
  ];
}
