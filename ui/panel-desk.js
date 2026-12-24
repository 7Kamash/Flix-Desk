// The page of what is on the desktop: which screen, and for each thing its
// look, its size, how clear it is and its blur. Used by app.js.
const DESK_TEXT = {
  ar: {
    'w.morning': 'صباح الخير', 'w.afternoon': 'طاب يومك', 'w.evening': 'مساء الخير', 'w.am': 'صباحًا', 'w.pm': 'مساءً',
    desk: 'سطح المكتب', 'desk.lead': 'الساعة والتاريخ والصلاة والأذكار والآية فوق خلفيتك وتحت نوافذك. النقر المزدوج على أي قطعة يفتح هذه الصفحة.',
    'k.on': 'على أي شاشة', 'k.all': 'الكل', 'k.arrange': 'الترتيب', 'k.arrange.note': 'يظهر سطح المكتب: اسحب كل قطعة، وكبّرها بالعجلة، وغيّر شكلها ولونها من مكانها', 'k.arrange.do': 'رتّب سطح المكتب', 'k.tint': 'لون الخلفيات', 'k.tint.note': 'خلف كل القطع معًا', 'k.tint.auto': 'تلقائي', 'k.arrange.reset': 'أعدها إلى الوسط',
    'k.color': 'لون النص', 'k.accent': 'اللون الثاني', 'k.accent.note': 'اسم السورة ورقم الآية وتفاصيل الساعة',
    'i.clock': 'الساعة', 'i.date': 'التاريخ', 'i.prayers': 'مواقيت الصلاة', 'i.reminders': 'الأذكار والمناسبات', 'i.verse': 'الآية', 'i.hadith': 'الحديث', 'hm.random': 'عشوائي', 'hm.daily': 'حديث اليوم', 'k.hmode': 'أي حديث', 'k.hevery': 'حديث جديد كل', 'k.hbuttons': 'الأزرار', 'k.hbuttons.note': 'للآية والحديث معًا', 'k.htranslation': 'الترجمة الإنجليزية', 'k.htranslation.note': 'للآية والحديث معًا', 'k.hsource': '362 حديثًا من صحيحي البخاري ومسلم مع شرحها، من HadeethEnc.com',
    'k.vmorning': 'قرّاء أذكار الصباح', 'k.vevening': 'قرّاء أذكار المساء', 'k.voices.note': 'اختر قارئًا أو أكثر. إذا اخترت أكثر من واحد يتناوبون يومًا بعد يوم',
    'k.size': 'الحجم والشفافية والضبابية', 'k.style': 'الشكل', 'k.scale': 'الحجم', 'k.scale.note': 'نسبة مئوية من الحجم العادي', 'k.opacity': 'شفافية النص', 'k.opacity.note': 'صفر واضح تمامًا', 'k.box': 'شفافية الصندوق', 'k.box.note': '100 يعني بدون لون خلف النص', 'k.blur': 'قوة الضبابية', 'k.blur.note': 'تضبيب الخلفية وراء الصندوق. صفر يعني بدون',
    'c.wave': 'زجاج متعرّج', 'c.land': 'خلف الجبال', 'c.horizon': 'نيون الأفق', 'c.fog': 'ضباب', 'c.stars': 'نجوم', 'c.beams': 'أشعة', 'c.water': 'قطرة ماء', 'c.carved': 'محفورة', 'c.mirror': 'انعكاس', 'c.drip': 'سائل', 'c.paper': 'ورق مقصوص', 'c.minimal': 'بسيط', 'c.glow': 'مع تحية', 'c.ring': 'حلقة اليوم', 'c.card': 'بطاقة', 'c.line': 'سطر صغير', 'c.analog': 'عقارب', 'c.flip': 'لوحتان', 'c.stack': 'فوق بعضهما', 'c.glass': 'زجاج مع الخلفية', 'c.neon': 'نيون', 'c.dots': 'نقاط', 'c.arabic': 'أرقام عربية',
    'c.plain': 'سطر', 'c.pill': 'كبسولة', 'c.stack2': 'سطران', 'c.hero': 'هجري كبير', 'c.tile': 'تقويم',
    'k.hours': 'نظام الساعة', 'h.12': '12 ساعة', 'h.24': '24 ساعة', 'k.kind': 'التقويم', 'kind.both': 'كلاهما', 'kind.hijri': 'هجري', 'kind.greg': 'ميلادي',
    'k.view': 'العرض', 'v.all': 'كل الصلوات', 'v.tall': 'قائمة', 'v.next': 'الصلاة التالية', 'k.city': 'المدينة', 'k.city.guess': 'تخمين من توقيت جهازك. اكتب مدينتك واخترها', 'k.city.note': 'اكتب اسمها واخترها من القائمة', 'k.city.type': 'اكتب اسم المدينة', 'k.city.wait': 'جارٍ البحث…', 'k.city.none': 'لم توجد مدينة بهذا الاسم', 'k.city.offline': 'لا يوجد إنترنت، هذه المدن المحفوظة فقط',
    'k.reckon': 'حساب المواقيت', 'k.reckon.note': 'لسطح المكتب ونوتشي والإشعارات معًا', 'k.tune': 'تعديل الأوقات', 'k.tune.note': 'بالدقائق، ليطابق مسجدك', 'k.method': 'طريقة الحساب', 'k.method.note': 'إذا اختلف الوقت عن مسجدك، فجرّب طريقة أخرى', 'k.method.auto': 'تلقائي، المعتمد في مدينتك', 'k.source': 'مصدر المواقيت', 'k.source.note': 'الرسمية من AlAdhan، وبدون إنترنت تُحسب محليًا', 's.online': 'رسمية', 's.offline': 'حساب محلي', 'k.notify': 'نبّهني وقت كل صلاة', 'k.notify.note': 'إشعار من ويندوز عندما يحين الوقت',
    'k.adhkar': 'أذكار الصباح والمساء', 'k.adhkar.note': 'اضغط عليها لتقرأها مع عدّاد. تختفي عندما تُتمّها', 'k.virtue': 'الأيام الفاضلة', 'k.virtue.note': 'صيام الاثنين والخميس، الأيام البيض، رمضان والأعياد',
    'k.mode': 'أي آية', 'm.random': 'عشوائية', 'm.daily': 'آية اليوم', 'm.khatma': 'ختمة', 'k.every': 'آية جديدة كل', 'k.hour': n => n === 1 ? 'ساعة' : n === 2 ? 'ساعتان' : n + (n < 11 ? ' ساعات' : ' ساعة'), 'k.short': 'آيات قصيرة ومتوسطة فقط', 'k.font': 'خط الآية', 'f.amiri': 'أميري', 'f.scheherazade': 'شهرزاد', 'f.naskh': 'نسخ',
    'k.info': 'اسم السورة فوق الآية', 'k.buttons': 'الأزرار', 'b.soft': 'خفيفة', 'b.always': 'واضحة', 'b.none': 'مخفية', 'k.translation': 'الترجمة الإنجليزية', 'k.reciter': 'القارئ', 'k.continuous': 'الانتقال إلى الآية التالية', 'k.continuous.note': 'يستمر في القراءة حتى توقفه',
    'k.favorites': 'آياتي المفضلة', 'k.favorites.none': 'اضغط القلب على أي آية لتُحفظ هنا', 'k.favorites.note': n => n + ' محفوظة. اضغط على آية لتظهر على سطح المكتب', 'k.khatma': 'الختمة', 'k.khatma.note': (p, n) => `وصلت ${p}٪` + (n ? ` · أتممت ${n} سابقًا` : ''), 'k.khatma.reset': 'ابدأ من البداية',
  },
  en: {
    'w.morning': 'Good morning', 'w.afternoon': 'Good afternoon', 'w.evening': 'Good evening', 'w.am': 'AM', 'w.pm': 'PM',
    desk: 'Desktop', 'desk.lead': 'The clock, date, prayer times, adhkar and verse, above your wallpaper and below your windows. Double-click any of them to open this page.',
    'k.on': 'On which screen', 'k.all': 'All', 'k.arrange': 'Arrange', 'k.arrange.note': 'Shows the desktop: drag each piece, size it with the wheel, and change its shape and color right there', 'k.arrange.do': 'Arrange the desktop', 'k.tint': 'Color of the boxes', 'k.tint.note': 'Behind all pieces together', 'k.tint.auto': 'Automatic', 'k.arrange.reset': 'Back to the middle',
    'k.color': 'Text color', 'k.accent': 'Second color', 'k.accent.note': 'The surah name, the verse number and details of the clock',
    'i.clock': 'Clock', 'i.date': 'Date', 'i.prayers': 'Prayer times', 'i.reminders': 'Adhkar, days', 'i.verse': 'Verse', 'i.hadith': 'Hadith', 'hm.random': 'Random', 'hm.daily': 'Hadith of the day', 'k.hmode': 'Which hadith', 'k.hevery': 'A new one every', 'k.hbuttons': 'Buttons', 'k.hbuttons.note': 'Of the verse and the hadith', 'k.htranslation': 'English translation', 'k.htranslation.note': 'Of the verse and the hadith', 'k.hsource': '362 hadiths of Bukhari and Muslim and what they mean, from HadeethEnc.com',
    'k.vmorning': 'Reciters of the morning adhkar', 'k.vevening': 'Reciters of the evening adhkar', 'k.voices.note': 'Choose one or more. More than one take turns, day by day',
    'k.size': 'Size, transparency and blur', 'k.style': 'Look', 'k.scale': 'Size', 'k.scale.note': 'Percent of the normal size', 'k.opacity': 'Text transparency', 'k.opacity.note': 'Zero is fully solid', 'k.box': 'Box transparency', 'k.box.note': '100 means no color behind the text', 'k.blur': 'Blur strength', 'k.blur.note': 'Blurs the wallpaper behind the box. Zero means none',
    'c.wave': 'Wavy glass', 'c.land': 'Behind the hills', 'c.horizon': 'Neon horizon', 'c.fog': 'Fog', 'c.stars': 'Stars', 'c.beams': 'Rays of light', 'c.water': 'Water', 'c.carved': 'Carved', 'c.mirror': 'Reflection', 'c.drip': 'Dripping', 'c.paper': 'Paper layers', 'c.minimal': 'Minimal', 'c.glow': 'With a greeting', 'c.ring': 'Ring of the day', 'c.card': 'Card', 'c.line': 'Small line', 'c.analog': 'Hands', 'c.flip': 'Two panels', 'c.stack': 'Stacked', 'c.glass': 'Glass in the wallpaper', 'c.neon': 'Neon', 'c.dots': 'Dots', 'c.arabic': 'Arabic digits',
    'c.plain': 'Line', 'c.pill': 'Pill', 'c.stack2': 'Two lines', 'c.hero': 'Large Hijri', 'c.tile': 'Calendar',
    'k.hours': 'Hours', 'h.12': '12-hour', 'h.24': '24-hour', 'k.kind': 'Calendar', 'kind.both': 'Both', 'kind.hijri': 'Hijri', 'kind.greg': 'Gregorian',
    'k.view': 'Show', 'v.all': 'All prayers', 'v.tall': 'List', 'v.next': 'Next prayer', 'k.city': 'City', 'k.city.guess': "A guess from your computer's time zone. Type your city and choose it", 'k.city.note': 'Type its name and choose it from the list', 'k.city.type': 'Type a city', 'k.city.wait': 'Searching…', 'k.city.none': 'No city with this name', 'k.city.offline': 'No internet: only the built-in cities',
    'k.reckon': 'Working out the times', 'k.reckon.note': 'For the desktop, Notchi and the notices alike', 'k.tune': 'Adjust the times', 'k.tune.note': 'In minutes, to match your mosque', 'k.method': 'Calculation method', 'k.method.note': "If the times differ from your mosque's, try another one", 'k.method.auto': "Auto, your city's usual", 'k.source': 'Where the times come from', 'k.source.note': 'Official times from AlAdhan. Worked out here without internet', 's.online': 'Official', 's.offline': 'Worked out here', 'k.notify': 'Tell me at each prayer', 'k.notify.note': 'A Windows notification when the time comes',
    'k.adhkar': 'Morning and evening adhkar', 'k.adhkar.note': 'Press it to read them with a counter. It goes away when you finish', 'k.virtue': 'Days of merit', 'k.virtue.note': 'Monday and Thursday fasts, the white days, Ramadan and Eid',
    'k.mode': 'Which verse', 'm.random': 'Random', 'm.daily': 'Verse of the day', 'm.khatma': 'Khatma', 'k.every': 'A new verse every', 'k.hour': n => n === 1 ? 'hour' : n + ' hours', 'k.short': 'Short and medium verses only', 'k.font': 'Verse font', 'f.amiri': 'Amiri', 'f.scheherazade': 'Scheherazade', 'f.naskh': 'Naskh',
    'k.info': 'Surah name above the verse', 'k.buttons': 'Buttons', 'b.soft': 'Faint', 'b.always': 'Clear', 'b.none': 'Hidden', 'k.translation': 'English translation', 'k.reciter': 'Reciter', 'k.continuous': 'Go on to the next verse', 'k.continuous.note': 'Keeps reciting until you stop it',
    'k.favorites': 'My favorite verses', 'k.favorites.none': 'Press the heart on a verse to keep it here', 'k.favorites.note': n => n + ' kept. Press one to show it on the desktop', 'k.khatma': 'Khatma', 'k.khatma.note': (p, n) => `${p}% done` + (n ? ` · ${n} completed before` : ''), 'k.khatma.reset': 'Start again',
  },
};
const DESK_ICON = {
  desk: '<rect x="3" y="4" width="18" height="13" rx="2.500"/><path d="M9 21h6M12 17v4M12 8v2.800l1.900 1.100"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.300 2"/>',
  date: '<rect x="4" y="5" width="16" height="15" rx="2.500"/><path d="M4 10h16M8.500 3v4M15.500 3v4"/>',
  prayers: '<path d="M12 3c2.500 2 4 3.800 4 5.600a4 4 0 0 1-8 0C8 6.800 9.500 5 12 3z"/><path d="M5 21v-6.500a7 7 0 0 1 14 0V21M3 21h18M10 21v-3a2 2 0 0 1 4 0v3"/>',
  reminders: '<path d="M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10z"/>',
  verse: '<path d="M12 6.500C10 5 7 4.500 4 5v13c3-.5 6 0 8 1.500 2-1.500 5-2 8-1.500V5c-3-.5-6 0-8 1.500z"/><path d="M12 6.500v13"/>',
  hadith: '<path d="M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3z"/><path d="M9 9h6M9 13h6M5 17a3 3 0 0 1 3-3h11"/>',
};
const DESK_ITEMS = ['clock', 'date', 'prayers', 'reminders', 'verse', 'hadith'];
/// How small each look is drawn in the gallery.
const FIT = { minimal: .47, glow: .36, ring: .43, card: .62, line: .95, analog: .43, flip: .42, stack: .42, glass: 1, wave: 1, land: 1, horizon: 1, fog: 1, stars: 1, beams: 1, water: 1, carved: 1, mirror: 1, drip: 1, paper: 1, neon: .4, dots: .5, arabic: .5, plain: .56, pill: .5, hero: .4, tile: .62 };
const PRAYER = MonQuranPrayer;
let deskItem = 'clock', kept = {};

/// The clocks that the program draws on the wallpaper, all at once: the
/// addresses of their pictures. Asked again when the page is opened again.
let clockArts = { of: '', all: null, urls: [] };
function artsOf(d) {
  const of = d.color + d.accent;
  const arts = text => {
    if (clockArts.of === text + of) return clockArts.all;
    clockArts.urls.forEach(u => URL.revokeObjectURL(u));
    const mine = clockArts = { of: text + of, urls: [] };
    return mine.all = invoke('clock_samples', { ink: d.color, other: d.accent, text }).then(all => {
      const bytes = new Uint8Array(all), view = new DataView(bytes.buffer);
      for (let at = 0; at < bytes.length;) { const long = view.getUint32(at, true); at += 4; mine.urls.push(long ? URL.createObjectURL(new Blob([bytes.subarray(at, at += long)], { type: 'image/png' })) : ''); }
      return mine.urls;
    }).catch(() => null);
  };
  return Object.assign(arts, { of });
}

function deskPage() {
  const d = S.desk, en = S.lang === 'en';
  const on = (text, key, note) => row(t('k.' + text), note ? t(`k.${text}.note`) : '', toggle(() => d[key], v => d[key] = v, t('k.' + text)));
  const choice = (text, key, prefix, options, note) => row(t('k.' + text), note ? t(`k.${text}.note`) : '', seg(options.map(o => [o, t(prefix + o)]), () => d[key], v => d[key] = v));

  clockArts.of = '';
  let recolor;
  /// Those that the program draws, in a new color.
  const drawArts = () => { clearTimeout(recolor); recolor = setTimeout(() => document.querySelectorAll('.look .ck-glass[data-art]').forEach(el => DeskLooks.paint(el.parentElement, new Date(), { en, hour24: d.hour24, t: w => t('w.' + w), arts: artsOf(d) })), 300); };
  /// Every look as it really is, with the time and the colors of now.
  const gallery = (list, key) => h('div', { className: 'gallery' + (key === 'dateStyle' ? ' five' : '') }, ...Object.entries(list).map(([k, html]) => {
    const drawn = h('div', { className: 'looks', dir: en ? 'ltr' : 'rtl', html });
    drawn.style.zoom = key === 'dateStyle' && k === 'stack' ? .62 : FIT[k];
    drawn.style.setProperty('--ink', d.color); drawn.style.setProperty('--soft', d.accent);
    DeskLooks.paint(drawn, new Date(), { en, hour24: d.hour24, t: w => t('w.' + w), arts: artsOf(d) });
    const b = h('button', { className: 'look' + (d[key] === k ? ' on' : ''), ariaPressed: d[key] === k, onclick: () => {
      d[key] = k; changed(true);
      b.parentElement.querySelectorAll('.look').forEach(x => { x.classList.toggle('on', x === b); x.ariaPressed = x === b; });
    } }, h('div', { className: 'pic', ariaHidden: true }, drawn), h('span', { textContent: t('c.' + (key === 'dateStyle' && k === 'stack' ? 'stack2' : k)) }));
    return b;
  }));

  const often = (key, name) => select([...new Set([15, 30, 60, 120, 180, 360, 720, d[key]])].sort((a, b) => a - b).map(m => [String(m), m < 60 || m % 60 ? t('min', m) : t('k.hour', m / 60)]), () => String(d[key]), v => d[key] = +v, t(name));
  /// One or more voices for the morning or the evening; one always stays.
  const voices = key => {
    const evening = key === 'adhkarEvening', list = DeskLooks.sorted(DeskLooks.VOICES.filter(v => !evening || !v[3]), v => v[en ? 2 : 1], S.lang), name = t(evening ? 'k.vevening' : 'k.vmorning');
    const buttons = list.map(v => h('button', { className: 'voice', textContent: v[en ? 2 : 1], onclick: () => {
      const now = d[key];
      if (now.includes(v[0])) { if (now.length === 1) return; d[key] = now.filter(k => k !== v[0]); } else d[key] = [...now, v[0]];
      mark(); changed(true);
    } }));
    const mark = () => buttons.forEach((b, n) => { const chosen = d[key].includes(list[n][0]); b.classList.toggle('on', chosen); b.ariaPressed = chosen; });
    mark();
    const box = h('div', { className: 'voices', role: 'group', ariaLabel: name }, ...buttons);
    box.hidden = !d.adhkar;
    return [row(name, t('k.voices.note')), box];
  };

  const own = {
    // The small line is only there for who still has it.
    clock: () => [group('k.style'), gallery(Object.fromEntries(Object.entries(DeskLooks.CLOCKS).filter(([k]) => k !== 'line' || d.clockStyle === k)), 'clockStyle'),
      row(t('k.hours'), '', seg([['12', t('h.12')], ['24', t('h.24')]], () => d.hour24 ? 24 : 12, v => { d.hour24 = v === '24'; draw(); }))],
    date: () => [group('k.style'), gallery(DeskLooks.DATES, 'dateStyle'), choice('kind', 'dateKind', 'kind.', ['both', 'hijri', 'greg'])],
    prayers: () => [choice('view', 'prayerView', 'v.', ['all', 'tall', 'next'])],
    reminders: () => [on('adhkar', 'adhkar', true), ...['adhkarMorning', 'adhkarEvening'].flatMap(voices), on('virtue', 'virtue', true)],
    hadith: () => {
      const every = row(t('k.hevery'), '', often('hadithEvery', 'k.hevery'));
      every.hidden = d.hadithMode === 'daily';
      return [row(t('k.hmode'), t('k.hsource'), seg(['random', 'daily'].map(m => [m, t('hm.' + m)]), () => d.hadithMode, v => { d.hadithMode = v; draw(); })), every,
        choice('hbuttons', 'verseButtons', 'b.', ['soft', 'always', 'none'], true), on('htranslation', 'translation', true)];
    },
    verse: () => {
      const every = row(t('k.every'), '', often('verseEvery', 'k.every'));
      every.hidden = d.verseMode === 'daily';
      return [
        row(t('k.mode'), '', seg(['random', 'daily', 'khatma'].map(m => [m, t('m.' + m)]), () => d.verseMode, v => { d.verseMode = v; draw(); })), every,
        d.verseMode === 'khatma' ? row(t('k.khatma'), t('k.khatma.note', Math.floor((kept.khatma ?? 0) / 62.36), kept.khatmaCount ?? 0), h('button', { className: 'ghost', textContent: t('k.khatma.reset'), onclick: () => keepDesk({ khatma: 0, slot: '' }).then(draw) })) : on('short', 'verseShort'),
        choice('font', 'verseFont', 'f.', ['amiri', 'scheherazade', 'naskh']),
        row(t('k.reciter'), '', select(DeskLooks.sorted(DeskLooks.RECITERS, r => r[en ? 3 : 2], S.lang).map(r => [r[0], en ? r[3] : r[2]]), () => d.reciter, v => d.reciter = v, t('k.reciter'))),
        on('continuous', 'continuous', true), choice('buttons', 'verseButtons', 'b.', ['soft', 'always', 'none']), on('info', 'verseInfo'), on('translation', 'translation'), favorites(en)];
    },
  };

  /// The one place that says when the prayers are: for the desktop, for
  /// Notchi and for the notices, also while the piece itself is off.
  const reckon = () => [group('k.reckon'), h('p', { className: 'foot-note', textContent: t('k.reckon.note') }), city(d, en),
      row(t('k.method'), t('k.method.note'), select([['auto', t('k.method.auto')], ...Object.entries(PRAYER.METHODS).map(([k, m]) => [k, en ? m.en : m.ar])], () => d.prayerMethod, v => d.prayerMethod = v, t('k.method'))),
      choice('source', 'prayerSource', 's.', ['online', 'offline'], true), on('notify', 'prayerNotify', true),
      group('k.tune'), h('p', { className: 'foot-note', textContent: t('k.tune.note') }),
      ...PRAYER.PRAYERS.map(k => { const name = PRAYER.NAMES[en ? 'en' : 'ar'][k]; return row(name, '', number(-30, 30, () => d.prayerTune[k] ?? 0, v => d.prayerTune[k] = v, name)); })];

  const body = h('div', { className: 'rows', 'data-rows': 'desk' }), times = h('div', { className: 'rows', id: 'reckon' });
  const cards = h('div', { className: 'cells five six' }, ...DESK_ITEMS.map(k => h('div', { className: 'cell pick', 'data-item': k, onclick: e => { if (e.target.closest('.switch')) return; deskItem = k; draw(); } },
    h('div', { className: 'mod-badge', html: icon(k) }), toggle(() => d[k].on, v => { d[k].on = v; deskItem = k; draw(); }, t('i.' + k)), h('button', { className: 'name', textContent: t('i.' + k) }))));
  /// The settings of the chosen one.
  function draw() {
    const k = deskItem, i = d[k];
    cards.querySelectorAll('.cell').forEach(c => { c.classList.toggle('chosen', c.dataset.item === k); c.classList.toggle('enabled', d[c.dataset.item].on); });
    const part = h('div', { className: 'rows' + (i.on ? '' : ' off') }, ...own[k](), group('k.size'),
      row(t('k.scale'), t('k.scale.note'), number(30, 300, () => i.scale, v => i.scale = v, t('k.scale'))),
      row(t('k.opacity'), t('k.opacity.note'), number(0, 100, () => 100 - i.opacity, v => i.opacity = 100 - v, t('k.opacity'))),
      row(t('k.box'), t('k.box.note'), number(0, 100, () => 100 - i.box, v => i.box = 100 - v, t('k.box'))),
      row(t('k.blur'), t('k.blur.note'), number(0, 100, () => i.blur, v => i.blur = v, t('k.blur'))));
    part.inert = !i.on;
    body.replaceChildren(part);
    times.hidden = k !== 'prayers';
    times.replaceChildren(...k === 'prayers' ? reckon() : []);
  }
  draw();

  const size = s => `\u2066${s.width} × ${s.height}\u2069`;
  const where = [['all', t('k.all')], ...SCREENS()], is = () => screens.some(s => s.primary && s.name === d.monitor) ? 'primary' : d.monitor;
  return [
    head('desk', () => S.desk = { ...copy(D.desk), place: d.place }),
    master('desk', 'desk', 'desk', t('desk')),
    rows('desk',
      row(t('k.on'), screens.map(s => `${named(s)}: ${size(s)}`).join('، '), seg(where, is, v => d.monitor = v)),
      row(t('k.arrange'), t('k.arrange.note'), h('button', { className: 'ghost', textContent: t('k.arrange.reset'), onclick: () => { d.places = {}; changed(true); } }), h('button', { className: 'ghost', textContent: t('k.arrange.do'), onclick: () => invoke('desk_arrange', { on: true }) })),
      row(t('k.color'), '', color(() => d.color, v => { d.color = v; drawArts(); }, t('k.color'))),
      row(t('k.accent'), t('k.accent.note'), color(() => d.accent, v => { d.accent = v; drawArts(); }, t('k.accent'))),
      row(t('k.tint'), t('k.tint.note'), h('button', { className: 'ghost', textContent: t('k.tint.auto'), onclick: () => { d.tint = ''; changed(true); } }), color(() => d.tint || '#000000', v => d.tint = v, t('k.tint'))),
      cards),
    times, body,
  ];
}
const keepDesk = patch => { Object.assign(kept, patch); return invoke('desk_keep', { patch }).catch(fail); };

/// The city is typed, then chosen: from the ones in prayer.js, and from
/// Open-Meteo for any other town in the world.
function city(d, en) {
  const fold = x => String(x).toLowerCase().replace(/[\u064B-\u065F\u0670\u0640]/g, '').replace(/[أإآٱ]/g, 'ا').replace(/ى/g, 'ي').replace(/ة/g, 'ه').trim();
  const name = () => { const p = d.place ?? PRAYER.guess(); return p ? en ? p.en : p.ar : ''; };
  let items = [], at = 0, timer, asked;
  const list = h('div', { className: 'options', hidden: true });
  const input = h('input', { className: 'text', value: name(), placeholder: t('k.city.type'), ariaLabel: t('k.city'), spellcheck: false, autocomplete: 'off' });
  const take = place => { d.place = place; changed(true); note.textContent = t('k.city.note'); input.blur(); };
  const fill = (now, text) => {
    items = now; at = 0;
    list.replaceChildren(...items.map((i, k) => h('button', { className: k ? '' : 'on', onmousedown: e => e.preventDefault(), onclick: () => take(i.place) }, h('b', { textContent: i.name }), h('span', { textContent: i.sub }))), ...text ? [h('small', { textContent: text })] : []);
    list.hidden = !list.children.length;
  };
  function search() {
    const q = input.value.trim(), f = fold(q);
    clearTimeout(timer); asked?.abort();
    if (f.length < 2) return fill([]);
    const near = PRAYER.CITIES.map(c => [Math.min(...[c[1], c[2]].map(n => { const i = fold(n).indexOf(f); return i < 0 ? 99 : i; })), c]).filter(x => x[0] < 99).sort((a, b) => a[0] - b[0]).slice(0, 5)
      .map(([, c]) => ({ name: en ? c[2] : c[1], sub: en ? c[1] : c[2], place: PRAYER.city(c[0]) }));
    fill(near, t('k.city.wait'));
    timer = setTimeout(async () => {
      asked = new AbortController();
      try {
        const { results = [] } = await (await fetch(`https://geocoding-api.open-meteo.com/v1/search?name=${encodeURIComponent(q)}&count=12&language=${en ? 'en' : 'ar'}&format=json`, { signal: asked.signal })).json();
        const spot = (a, b) => a.toFixed(1) + ',' + b.toFixed(1), known = new Set(near.map(n => spot(n.place.lat, n.place.lng)));
        const more = results.filter(r => r.timezone && !known.has(spot(r.latitude, r.longitude))).map(r => {
          const sub = [r.admin1, r.country].filter(x => x && x !== r.name).join(en ? ', ' : '، '), label = sub ? r.name + (en ? ', ' : '، ') + sub : r.name;
          return { name: r.name, sub, place: { key: 'geo-' + r.id, ar: label, en: label, lat: +r.latitude.toFixed(4), lng: +r.longitude.toFixed(4), tz: r.timezone, method: PRAYER.methodFor(r.country_code) } };
        });
        if (input.value.trim() === q) fill([...near, ...more], near.length + more.length ? '' : t('k.city.none'));
      } catch (e) { if (e.name !== 'AbortError') fill(near, t('k.city.offline')); }
    }, 280);
  }
  input.addEventListener('focus', () => input.select());
  input.addEventListener('input', search);
  input.addEventListener('blur', () => { clearTimeout(timer); asked?.abort(); list.hidden = true; input.value = name(); });
  input.addEventListener('keydown', e => {
    if (e.key === 'Escape') input.blur();
    if (e.key === 'Enter' && items[at]) take(items[at].place);
    if (!['ArrowDown', 'ArrowUp'].includes(e.key) || !items.length) return;
    e.preventDefault();
    at = (at + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length;
    [...list.querySelectorAll('button')].forEach((b, k) => { b.classList.toggle('on', k === at); if (k === at) b.scrollIntoView({ block: 'nearest' }); });
  });
  const line = row(t('k.city'), t(d.place ? 'k.city.note' : 'k.city.guess'), h('div', { className: 'city' }, input, list)), note = line.querySelector('.label span');
  line.classList.add('over');
  return line;
}

/// The verses with a heart. Their words are read when the list is opened.
function favorites(en) {
  const list = kept.favorites ?? [], body = h('div', { className: 'rules-body' });
  const fill = async () => {
    if (!globalThis.MonQuranData) await new Promise((ok, no) => document.head.append(h('script', { src: 'desk/quran.js', onload: ok, onerror: no })));
    const words = MonQuranData.ar.split('\n');
    body.replaceChildren(...(kept.favorites ?? []).map(i => {
      let s = 0, first = 0;
      while (first + MonQuranData.surahs[s][3] <= i) first += MonQuranData.surahs[s++][3];
      return h('div', { className: 'fav' }, h('button', { onclick: () => keepDesk({ verse: i }) }, h('b', { textContent: `${MonQuranData.surahs[s][en ? 1 : 0]} ${i - first + 1}` }), h('span', { lang: 'ar', dir: 'rtl', textContent: words[i] })),
        h('button', { textContent: '✕', title: t('adv.del'), ariaLabel: t('adv.del'), onclick: e => { keepDesk({ favorites: kept.favorites.filter(f => f !== i) }); e.target.closest('.fav').remove(); } }));
    }));
  };
  const box = h('details', { className: 'rules', ontoggle: () => box.open && fill().catch(fail) }, h('summary', {}, label(t('k.favorites'), list.length ? t('k.favorites.note', list.length) : t('k.favorites.none'))), body);
  return box;
}
