// The clock, the date, the prayer times, the adhkar and the verse on the
// desktop. What it is made of is told in the README.
// One page for each screen; what they share is kept by Flix Desk (src/desk.rs).
const { invoke } = window.__TAURI__.core;
const { listen, emit } = window.__TAURI__.event;
const $ = id => document.getElementById(id);
const PR = MonQuranPrayer, { CLOCKS, DATES, RECITERS, VOICES, paint } = DeskLooks;

const TEXT = {
  ar: {
    prev: 'الآية السابقة', next: 'الآية التالية', play: 'تشغيل التلاوة', pause: 'إيقاف التلاوة', copy: 'نسخ الآية', fav: 'إضافة إلى المفضلة', unfav: 'إزالة من المفضلة',
    hprev: 'الحديث السابق', hnext: 'الحديث التالي', hcopy: 'نسخ الحديث', hshuffle: 'حديث آخر', hopen: 'فتح الحديث في HadeethEnc.com', hmeaning: 'شرح الحديث', hcopied: 'نُسخ الحديث', hprevShort: 'السابق', hnextShort: 'التالي', meaningSrc: 'المصدر: موسوعة الأحاديث النبوية، HadeethEnc.com',
    shuffle: 'آية أخرى', open: 'فتح الآية في Quran.com', tafsir: 'التفسير', read: 'قراءة السورة كاملة', mute: 'كتم الصوت', unmute: 'إلغاء الكتم',
    surah: 'سورة {name}', ayahOf: 'الآية {a} من {n}', meccan: 'مكية', medinan: 'مدنية', ayahN: 'الآية {a}', ayatCount: '{n} آية',
    tafsirTitle: 'التفسير الميسّر', tafsirSrc: 'المصدر: التفسير الميسّر، مجمع الملك فهد لطباعة المصحف الشريف.', prevAyah: 'السابقة', nextAyah: 'التالية', prevSurah: 'السورة السابقة', nextSurah: 'السورة التالية', loadFail: 'تعذّر تحميل النص',
    adhkarMorning: 'أذكار الصباح', adhkarEvening: 'أذكار المساء', morningShort: 'الصباح', eveningShort: 'المساء', onlyMorning: 'يُقال في الصباح', onlyEvening: 'يُقال في المساء',
    adhkarProgress: 'أتممت {n} من {m}', adhkarSrc: 'المصدر: حصن المسلم. اضغط على العدّاد بعد كل مرة.', virtueNote: 'حسب تقويم أم القرى، وقد يختلف يومًا عن رؤية الهلال في بلدك.',
    vEidFitr: 'عيد الفطر مبارك، تقبّل الله منا ومنكم', vEidAdha: 'عيد الأضحى مبارك، تقبّل الله منا ومنكم', vTashreeq: 'أيام التشريق: أيام أكل وشرب وذكر لله',
    vArafah: 'يوم عرفة: يُستحب صيامه لغير الحاج', vArafahTomorrow: 'غدًا يوم عرفة، يُستحب صيامه لغير الحاج', vDhulHijjah: 'العشر الأوائل من ذي الحجة: أفضل أيام الدنيا',
    vLastTen: 'العشر الأواخر من رمضان: تحرَّوا ليلة القدر', vRamadan: 'رمضان مبارك، اليوم {d} من رمضان', vRamadanSoon: 'رمضان على الأبواب، اللهم بلّغنا رمضان', vAshura: 'يوم عاشوراء: يُستحب صيامه',
    vTasua: 'تاسوعاء: يُستحب صيامه مع عاشوراء', vNewYear: 'بداية العام الهجري {y}', vShawwal: 'يُستحب صيام ستة أيام من شوال', vWhiteDays: 'من الأيام البيض: يُستحب صيامها', vWhiteDaysTomorrow: 'غدًا أول الأيام البيض',
    vFriday: 'يوم الجمعة: سورة الكهف، والإكثار من الصلاة على النبي ﷺ', vMonday: 'يُسنّ صيام يوم الاثنين', vThursday: 'يُسنّ صيام يوم الخميس', vMondayTomorrow: 'غدًا الاثنين، يُسنّ صيامه', vThursdayTomorrow: 'غدًا الخميس، يُسنّ صيامه',
    inTime: 'بعد {t}', hm: '{h} س {m} د', mOnly: '{m} د', pickCity: 'اختر مدينتك لعرض مواقيت الصلاة', prayerNow: 'حان الآن وقت صلاة {p}', prayerPlace: 'حسب توقيت {c}',
    am: 'صباحًا', pm: 'مساءً', morning: 'صباح الخير', afternoon: 'طاب يومك', evening: 'مساء الخير',
    copied: 'نُسخت الآية', copyFail: 'تعذّر النسخ', added: 'أُضيفت إلى المفضلة', removed: 'أُزيلت من المفضلة', audioFail: 'تعذّر تشغيل الصوت، تحقّق من اتصالك بالإنترنت', adhkarPlay: 'استمع بصوت مشاري العفاسي', adhkarPause: 'إيقاف', reader: 'مشاري راشد العفاسي',
    khatmaBar: 'الختمة {p}٪', khatmaEnd: 'أتممت ختم القرآن، تقبّل الله منك. تبدأ الآن ختمة جديدة.', close: 'إغلاق',
  },
  en: {
    prev: 'Previous verse', next: 'Next verse', play: 'Play the recitation', pause: 'Stop the recitation', copy: 'Copy the verse', fav: 'Add to favorites', unfav: 'Remove from favorites',
    hprev: 'Previous hadith', hnext: 'Next hadith', hcopy: 'Copy the hadith', hshuffle: 'Another hadith', hopen: 'Open the hadith on HadeethEnc.com', hmeaning: 'What it means', hcopied: 'Hadith copied', hprevShort: 'Previous', hnextShort: 'Next', meaningSrc: 'Source: the encyclopedia of hadiths, HadeethEnc.com',
    shuffle: 'Another verse', open: 'Open the verse on Quran.com', tafsir: 'Tafsir', read: 'Read the whole surah', mute: 'Mute', unmute: 'Unmute',
    surah: '{name}', ayahOf: 'Verse {a} of {n}', meccan: 'Meccan', medinan: 'Medinan', ayahN: 'Verse {a}', ayatCount: '{n} verses',
    tafsirTitle: 'Tafsir al-Muyassar', tafsirSrc: 'Source: al-Tafsir al-Muyassar (Arabic), King Fahd Complex for the Printing of the Quran.', prevAyah: 'Previous', nextAyah: 'Next', prevSurah: 'Previous surah', nextSurah: 'Next surah', loadFail: "Couldn't load the text",
    adhkarMorning: 'Morning adhkar', adhkarEvening: 'Evening adhkar', morningShort: 'Morning', eveningShort: 'Evening', onlyMorning: 'Said in the morning', onlyEvening: 'Said in the evening',
    adhkarProgress: '{n} of {m} done', adhkarSrc: 'Source: Hisn al-Muslim (Arabic). Press the counter after each time.', virtueNote: 'By the Umm al-Qura calendar; it may differ by a day from the moon sighting where you are.',
    vEidFitr: 'Eid al-Fitr Mubarak', vEidAdha: 'Eid al-Adha Mubarak', vTashreeq: 'The days of Tashreeq: days of eating, drinking and remembering Allah',
    vArafah: 'The day of Arafah: fasting it is recommended for those not on Hajj', vArafahTomorrow: 'Tomorrow is the day of Arafah: fasting it is recommended for those not on Hajj', vDhulHijjah: 'The first ten days of Dhul-Hijjah: the best days of the world',
    vLastTen: 'The last ten nights of Ramadan: seek Laylat al-Qadr', vRamadan: 'Ramadan Mubarak, day {d} of Ramadan', vRamadanSoon: 'Ramadan is near', vAshura: 'Ashura: fasting it is recommended',
    vTasua: "Tasu'a: fasting it with Ashura is recommended", vNewYear: 'The Hijri year {y} begins', vShawwal: 'Fasting six days of Shawwal is recommended', vWhiteDays: 'One of the white days: fasting them is recommended', vWhiteDaysTomorrow: 'The white days begin tomorrow',
    vFriday: 'Friday: Surat al-Kahf, and many prayers upon the Prophet ﷺ', vMonday: 'Fasting on Monday is a Sunnah', vThursday: 'Fasting on Thursday is a Sunnah', vMondayTomorrow: 'Tomorrow is Monday: fasting it is a Sunnah', vThursdayTomorrow: 'Tomorrow is Thursday: fasting it is a Sunnah',
    inTime: 'in {t}', hm: '{h}h {m}m', mOnly: '{m}m', pickCity: 'Choose your city to see the prayer times', prayerNow: 'Time for {p} prayer', prayerPlace: 'Prayer times for {c}',
    am: 'AM', pm: 'PM', morning: 'Good morning', afternoon: 'Good afternoon', evening: 'Good evening',
    copied: 'Verse copied', copyFail: "Couldn't copy", added: 'Added to favorites', removed: 'Removed from favorites', audioFail: "Couldn't play the sound. Check your internet connection", adhkarPlay: 'Listen, recited by Mishary Alafasy', adhkarPause: 'Pause', reader: 'Mishary Rashid Alafasy',
    khatmaBar: 'Khatma {p}%', khatmaEnd: 'You have completed the Quran, may Allah accept it from you. A new khatma begins now.', close: 'Close',
  },
};
const ITEMS = ['clock', 'date', 'prayers', 'reminders', 'verse', 'hadith'];
const itemOf = k => document.querySelector(`[data-item=${k}]`), bodyOf = k => itemOf(k).firstElementChild;
const SUN = '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.900 4.900l1.400 1.400M17.700 17.700l1.400 1.400M2 12h2M20 12h2M4.900 19.100l1.400-1.400M17.700 6.300l1.400-1.400"/></svg>';
const MOON = '<svg viewBox="0 0 24 24"><path d="M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10z"/></svg>';
const STAR = '<svg class="star" viewBox="0 0 24 24"><path d="M12 3l2.200 3.600 4.100-1-1 4.100L21 12l-3.700 2.300 1 4.100-4.100-1L12 21l-2.200-3.600-4.100 1 1-4.100L3 12l3.700-2.300-1-4.100 4.100 1z"/></svg>';
const MOSQUE = '<svg viewBox="0 0 24 24"><path d="M12 3c2.500 2 4 3.800 4 5.600A4 4 0 0 1 12 12.500 4 4 0 0 1 8 8.600C8 6.800 9.500 5 12 3z"/><path d="M5 21v-6.500a7 7 0 0 1 14 0V21M3 21h18M10 21v-3a2 2 0 0 1 4 0v3"/></svg>';

let C, LANG, K, DOCK, SCREEN, LEAD, HERE = true, WALL, wallSize = null, reciting = false, elsewhere = false, arranging = false;
/// The arranging, once edit.js is there.
let editing = { busy: () => false, draw() {}, follow() {}, turn() {} };
const en = () => LANG === 'en';
const t = (k, v = {}) => TEXT[en() ? 'en' : 'ar'][k].replace(/\{(\w+)\}/g, (_, n) => v[n]);
const arabic = n => Number(n).toLocaleString('ar-EG', { useGrouping: false });
/// What isn't a setting: the verse, the favorites, the adhkar that were said.
function keep(patch) { Object.assign(K, patch); return invoke('desk_keep', { patch }).catch(() => {}); }
// prayer.js keeps the month's official times in the extension's storage.
globalThis.chrome = { storage: { local: { get: async k => ({ [k]: K[k] }), set: async o => keep(o) } } };

function h(tag, props = {}, ...kids) {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...kids.filter(k => k != null));
  return el;
}

// ================= the glass, and which parts of the window are there =================
/// Where Windows puts the wallpaper, from the corner of the screen, in the page's pixels.
function wallpaper() {
  if (!WALL?.url || !wallSize) return null;
  const k = 1 / devicePixelRatio, W = SCREEN.width * k, H = SCREEN.height * k, [w, h] = wallSize.map(n => n * k);
  const at = s => ({ w: w * s, h: h * s, x: (W - w * s) / 2, y: (H - h * s) / 2 });
  switch (WALL.position) {
    case 0: return at(1);
    case 1: return { w, h, x: 0, y: 0, repeat: true };
    case 2: return { w: W, h: H, x: 0, y: 0 };
    case 3: return at(Math.min(W / w, H / h));
    default: return at(Math.max(W / w, H / h));
  }
}
const visible = el => el.offsetParent !== null || el.getClientRects().length > 0;
const blurOf = el => el.closest('.item') ? C[el.closest('.item').dataset.item].blur : 30;
/// The wallpaper as it is on this screen, blurred once for all the pieces that
/// want it so. A blurred picture loses nothing by being small.
const softs = new Map();
function soft(wall, blur) {
  const k = 1 / devicePixelRatio, x = wall ? wall.x - SCREEN.offset[0] * k : 0, y = wall ? wall.y - SCREEN.offset[1] * k : 0;
  const key = [WALL.url, WALL.position, WALL.color, x, y, innerWidth, innerHeight, !!wallImage].join();
  let made = softs.get(blur);
  if (made?.key === key) return made;
  const by = Math.min(8, Math.max(1, blur / 4)), m = blur * 3, sheet = h('canvas', { width: Math.ceil((innerWidth + 2 * m) / by), height: Math.ceil((innerHeight + 2 * m) / by) }), c = sheet.getContext('2d');
  c.filter = `blur(${blur / by}px) saturate(130%)`;
  // Both at once: each by itself would have an edge of its own.
  const plain = h('canvas', { width: sheet.width, height: sheet.height }), p = plain.getContext('2d');
  p.imageSmoothingQuality = 'high';
  p.fillStyle = WALL.color; p.fillRect(0, 0, plain.width, plain.height);
  if (wall && wallImage) {
    const w = wall.w, H = wall.h, right = wall.repeat ? innerWidth + m : x + 1, low = wall.repeat ? innerHeight + m : y + 1;
    for (let X = x; X < right; X += w) for (let Y = y; Y < low; Y += H) p.drawImage(wallImage, (X + m) / by, (Y + m) / by, w / by, H / by);
  }
  c.drawImage(plain, 0, 0);
  softs.set(blur, made = { key, sheet, by, m });
  return made;
}
/// Behind each piece of glass: its piece of the wallpaper, blurred. A page
/// can't blur what is behind its window.
const wallOf = new Map();
function walls(only) {
  const wall = wallpaper(), was = new Map(wallOf), used = new Set();
  if (!only) wallOf.clear();
  for (const el of only ? [only] : document.querySelectorAll('.glass')) {
    const blur = blurOf(el);
    if (!blur || !visible(el)) continue;
    const r = el.getBoundingClientRect(), zoom = +getComputedStyle(el.closest('.body') ?? el).zoom || 1;
    const box = was.get(el) ?? h('div', {}, h('canvas')), image = box.firstChild, from = soft(wall, blur), { by, m } = from;
    Object.assign(box.style, { left: r.left + 'px', top: r.top + 'px', width: r.width + 'px', height: r.height + 'px', borderRadius: el.matches('.disc') ? '50%' : `calc(${getComputedStyle(el).borderTopLeftRadius} * ${zoom})`, zIndex: el.matches('#sheet') ? 1 : 0 });
    used.add(blur);
    const there = box.there, holds = there && box.from === from && r.left >= there.left && r.right <= there.right && r.top >= there.top && r.bottom <= there.bottom;
    // What grows has its place painted at once, and then only opens over it.
    if (!holds || !growing && (r.width !== there.width || r.height !== there.height)) {
      const more = growing ? 200 * zoom : 0, x = r.left - more, width = r.width + 2 * more;
      // One more on each side, for the soft edge of its own scaling.
      const w = Math.ceil(width / by) + 2, H = Math.ceil(r.height / by) + 2;
      image.width = w; image.height = H;
      Object.assign(image.style, { width: w * by + 'px', height: H * by + 'px' });
      image.getContext('2d').drawImage(from.sheet, 1 - (x + m) / by, 1 - (r.top + m) / by);
      Object.assign(box, { from, there: { left: x, top: r.top, right: x + width, bottom: r.bottom, width, height: r.height } });
    }
    image.style.left = box.there.left - r.left - by + 'px'; image.style.top = box.there.top - r.top - by + 'px';
    showIcons(box, r);
    wallOf.set(el, box);
  }
  if (only) return;
  for (const blur of softs.keys()) if (!used.has(blur)) softs.delete(blur);
  const now = [...wallOf.values()], there = $('walls').children;
  if (now.length !== there.length || now.some((b, i) => b !== there[i])) $('walls').replaceChildren(...now);
}
// ---- the icons of the desktop below: they are seen through the glass, and
// the mouse is theirs, except on the buttons
let ICONS = [], asked = 0;
const BUTTONS = 'button:not(.pnext), input, .vol, #sheet, #toast';
const meet = r => ICONS.filter(([x, y, w, h]) => x < r.right && x + w > r.left && y < r.bottom && y + h > r.top);
/// Leaves the blurred wallpaper out where an icon is.
function showIcons(box, r) {
  const holes = meet(r).map(([x, y, w, h]) => `<rect x="${x - r.left + 3}" y="${y - r.top + 1}" width="${w - 6}" height="${h - 6}" rx="12"/>`).join('');
  box.style.maskImage = holes && `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${r.width}" height="${r.height}"><filter id="f" x="-.5" y="-.5" width="2" height="2"><feGaussianBlur stdDeviation="5"/></filter><mask id="m"><rect width="100%" height="100%" fill="#fff"/><g filter="url(#f)">${holes}</g></mask><rect width="100%" height="100%" mask="url(#m)"/></svg>`)}")`;
}
document.addEventListener('pointermove', e => {
  if (!ICONS.length || arranging || dragged || e.buttons || e.timeStamp - asked < 60 || e.target.closest?.(BUTTONS)) return;
  const x = e.clientX, y = e.clientY, over = ICONS.filter(i => x >= i[0] && x < i[0] + i[2] && y >= i[1] && y < i[1] + i[3]);
  if (!over.length) return;
  asked = e.timeStamp;
  const buttons = [...document.querySelectorAll(BUTTONS)].filter(visible).map(el => el.getBoundingClientRect()).filter(r => meet(r).length);
  invoke('desk_through', { buttons: buttons.map(r => [r.left, r.top, r.width, r.height]) });
}, { passive: true });
listen('desk-icons', e => { ICONS = e.payload ?? []; if (C) settle(); });

let sent = '', growing = false;
function region() {
  let pieces = null;
  // While something is dragged the window is all there: its pieces would run after it.
  if (!arranging && !dragged) {
    pieces = [];
    const add = (el, m) => { if (visible(el)) { const r = el.getBoundingClientRect(); if (r.width) pieces.push([r.left - m, r.top - m, r.width + 2 * m, r.height + 2 * m].map(Math.round)); } };
    for (const k of ITEMS) {
      const glass = [...itemOf(k).querySelectorAll('.glass')];
      glass.forEach(el => add(el, 2));
      // Words without a box have a soft shadow around them.
      if (!glass.length || itemOf(k).querySelector('.ck-ring, .ck-analog')) add(bodyOf(k), 26);
    }
    // Room for all that is still growing, at once: each new shape of a window this large costs.
    if (growing) add(bodyOf('reminders'), 230 * (+getComputedStyle(bodyOf('reminders')).zoom || 1));
    [$('sheet'), $('toast')].forEach(el => add(el, 2));
  }
  const now = JSON.stringify(pieces);
  if (now !== sent) { sent = now; invoke('desk_region', { pieces }); }
}
// ================= the glass clock =================
let wallImage = null, wallReady = false, land = null, landOf = '', drawnOf = '', artOf = {}, artAsk = 0;
const glassOf = () => { const el = bodyOf('clock').querySelector('.ck-glass'); return el?.dataset.time && visible(el) ? el : null; };
const zoomOf = el => +getComputedStyle(el.closest('.body')).zoom || 1;
function glassWidth(el, unit) { el.dataset.unit = unit; el.style.width = DeskGlass.row(el.dataset.time).width * unit / zoomOf(el) + 'px'; }
/// The edge that the dock is at on this screen; "" is in the open, null is on another one.
function dockSide() {
  const mine = DOCK?.on !== false && (DOCK?.monitor === 'all' || DOCK?.monitor === SCREEN.name || DOCK?.monitor === 'primary' && SCREEN.primary);
  return mine ? DOCK.sides?.[SCREEN.name] ?? (DOCK.places?.[SCREEN.name] ? '' : DOCK.edge ?? 'bottom') : null;
}
/// How far down things may go: the dock keeps its place free.
function floor() {
  const side = dockSide(), at = side === '' && DOCK.height ? DOCK.places[SCREEN.name] : null;
  // Dragged somewhere else it is only in the way in the lower part.
  if (at) return at[1] > .6 ? Math.min(innerHeight - 40, at[1] * innerHeight - DOCK.thick / 2 - 16) : innerHeight - 40;
  return innerHeight - Math.max(40, side === 'bottom' ? DOCK.height + 16 : 0);
}
/// The numbers go down to the land of the wallpaper. What was put below the
/// clock makes room for them, and is back in its own place with another clock.
function glassClock(el) {
  const GAP = 14, item = itemOf('clock'), held = document.querySelector('.item.held'), box = k => bodyOf(k).getBoundingClientRect(), free = k => itemOf(k).classList.contains('free');
  const others = ITEMS.filter(k => k !== 'clock' && visible(itemOf(k)) && !itemOf(k).classList.contains('held')), below = [];
  let r = el.getBoundingClientRect(), unit = +el.dataset.unit, room = floor();
  // What stands side by side stays so: a thing makes room only for what is in its own column.
  const column = (a, b) => a.left <= b.right && a.right >= b.left;
  for (const k of others) {
    const b = box(k), beside = b.right < r.left || b.left > r.right;
    if (!free(k)) {
      if (!free('clock')) { if (k !== 'date') room -= b.height + 16; }
      else if (!beside && b.top > r.top + 20) room = Math.min(room, b.top - 16);
    } else if (!beside && k === 'date' && b.bottom > r.top && b.top < r.top + unit * DeskGlass.LEAST + 90 && free('clock')) {
      // The date stands above the glass numbers.
      const top = r.top; itemOf(k).style.top = Math.round(top) + 'px'; item.style.top = Math.round(top + b.height + GAP) + 'px'; r = el.getBoundingClientRect();
    } else if (!beside && b.top >= r.top) below.push([k, b]);
  }
  // The highest column is what the numbers have to leave room for.
  below.sort((a, b) => a[1].top - b[1].top);
  const deep = [];
  below.forEach(([, b], n) => deep.push(b.height + GAP + Math.max(0, ...deep.filter((_, m) => column(below[m][1], b)))));
  room -= Math.max(0, ...deep) + r.top;
  // Without the room for numbers this wide they are smaller.
  if (room < unit * DeskGlass.LEAST) {
    const was = r.width; unit = Math.max(unit * .45, room / DeskGlass.LEAST); glassWidth(el, unit);
    if (free('clock')) item.style.left = parseFloat(item.style.left) + (was - el.getBoundingClientRect().width) / 2 + 'px';
    r = el.getBoundingClientRect();
  }
  const zoom = zoomOf(el), text = el.dataset.time, dpr = devicePixelRatio, place = wallpaper(), k = 1 / dpr, mid = Math.round(r.left + r.width / 2), top = Math.round(r.top), left = mid - DeskGlass.row(text).width * unit / 2;
  const wall = { image: place && wallImage, color: WALL?.color, ...place, x: (place?.x ?? 0) - SCREEN.offset[0] * k, y: (place?.y ?? 0) - SCREEN.offset[1] * k };
  const of = [WALL?.url, WALL?.position, unit, mid, top, innerWidth, innerHeight].join(); if (of !== landOf && !held) { landOf = of; land = DeskGlass.land({ wall, unit, mid, top, height: innerHeight }); }
  const size = DeskGlass[el.dataset.wavy ? 'drape' : 'fit'](text, unit, left, room, land), pad = Math.ceil(unit * .2), art = el.dataset.art, now = [of, text, art, art && [C.accent, Math.round(room)], size.each?.map(Math.round) ?? Math.round(size.h), C.color, dpr].join();
  // How tall one is that the program draws is known when it has been drawn.
  if (art === artOf.art && art) size.h = artOf.h;
  el.style.height = size.h / zoom + 'px';
  const ends = [];
  below.forEach(([k, b], n) => {
    const at = Math.max(b.top, r.top + size.h + GAP, ...ends.filter((_, m) => column(below[m][1], b)));
    itemOf(k).style.top = Math.round(at) + 'px'; ends.push(at + b.height + GAP);
  });
  if (now === drawnOf && el.firstChild || held) return;
  drawnOf = now;
  if (art) return drawArt(el, { style: art, text, unit: unit * dpr, mid: Math.round(mid * dpr), top: Math.round(top * dpr), room: room * dpr, height: innerHeight * dpr, ink: C.color, other: C.accent, scale: dpr }, r, zoom);
  const sheet = el.firstChild ?? el.appendChild(document.createElement('canvas')), ink = [1, 3, 5].map(i => parseInt(C.color.slice(i, i + 2), 16));
  DeskGlass.draw(sheet, { wall, text, unit, left, top, dpr, ink }, size, pad);
  Object.assign(sheet.style, { left: (left - r.left - pad) / zoom + 'px', top: (top - r.top - pad) / zoom + 'px', width: sheet.width * k / zoom + 'px', height: sheet.height * k / zoom + 'px' });
}
/// The program draws it, as it does for the real desktop. Only the last answer counts.
async function drawArt(el, ask, r, zoom) {
  const mine = ++artAsk, img = new Image(), k = 1 / devicePixelRatio;
  let at;
  try {
    const bytes = new Uint8Array(await invoke('clock_art', { asked: ask }));
    if (mine !== artAsk || bytes.length < 17) return;
    const view = new DataView(bytes.buffer); at = [0, 4, 8, 12].map(i => view.getFloat32(i, true) * k);
    const url = URL.createObjectURL(new Blob([bytes.subarray(16)], { type: 'image/png' }));
    img.src = url;
    try { await img.decode(); } finally { URL.revokeObjectURL(url); }
  } catch { return; }
  if (mine !== artAsk || !el.isConnected) return;
  img.alt = ''; img.draggable = false;
  Object.assign(img.style, { left: (at[0] - r.left) / zoom + 'px', top: (at[1] - r.top) / zoom + 'px', width: at[2] / zoom + 'px' });
  el.replaceChildren(img); artOf = { art: ask.style, h: at[3] };
  settle();
}

/// To its own place, if it has one.
function stand(k) {
  const el = itemOf(k), at = C.places[SCREEN.name]?.[k];
  if (!at || !visible(el)) return;
  const r = el.getBoundingClientRect();
  el.style.left = Math.round(Math.min(Math.max(at[0] * innerWidth - r.width / 2, 40 - r.width), innerWidth - 40)) + 'px';
  el.style.top = Math.round(Math.min(Math.max(at[1] * innerHeight, 0), innerHeight - 40)) + 'px';
}
/// Everything that depends on where things ended up. Once a frame is enough.
let settling = 0;
function settle() {
  cancelAnimationFrame(settling);
  settling = requestAnimationFrame(() => {
    const glass = glassOf();
    if (glass) glassWidth(glass, 84 * zoomOf(glass));
    ITEMS.forEach(stand);
    if (glass && wallReady && !dragged) glassClock(glass);
    placeSheet();
    walls();
    region();
    editing.follow();
  });
}
async function newWall(wall) {
  WALL = wall; SCREEN = wall.screen ?? SCREEN; wallSize = null;
  wallImage = null; wallReady = false; landOf = drawnOf = '';
  // The glass clock reads the picture, which needs the permission of its address.
  if (wall.url) await new Promise(done => { const i = new Image(); i.crossOrigin = 'anonymous'; i.onload = () => { wallSize = [i.naturalWidth, i.naturalHeight]; wallImage = i; done(); }; i.onerror = done; i.src = wall.url; });
  wallReady = true;
  settle();
}

// ================= the settings =================
const rgb = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)).join(' ');
/// A screen that only the dock is on has a page while things are arranged.
const here = () => C.on && HERE;
function apply() {
  const root = document.documentElement, body = document.body;
  root.lang = LANG; root.dir = en() ? 'ltr' : 'rtl';
  body.style.setProperty('--ink', C.color); body.style.setProperty('--soft', C.accent);
  body.dataset.font = C.verseFont; body.dataset.buttons = C.verseButtons;
  // The boxes in one color; without one each is as dark as it was made.
  body.classList.toggle('tinted', !!C.tint); body.style.setProperty('--tint', C.tint ? rgb(C.tint) : '0 0 0');
  body.classList.toggle('no-info', !C.verseInfo);
  const fit = Math.min(1, Math.max(.55, innerHeight / 940));
  for (const k of ITEMS) {
    const s = C[k], el = itemOf(k), bare = !s.box && !s.blur;
    el.hidden = !s.on || !here();
    el.classList.toggle('bare', bare);
    el.classList.toggle('free', !!C.places[SCREEN.name]?.[k]);
    if (!el.classList.contains('free')) el.style.left = el.style.top = '';
    el.style.setProperty('--z', s.scale / 100 * fit); el.style.setProperty('--op', s.opacity / 100); el.style.setProperty('--box', s.box / 100);
  }
  const look = (k, html, extra = '') => {
    const body = bodyOf(k);
    if (body.dataset.look !== html) { body.innerHTML = html; body.dataset.look = html; }
    // A look without a box of its own gets one when it's asked for.
    body.className = 'body' + extra + (!body.querySelector('.glass') && !itemOf(k).classList.contains('bare') ? ' glass' : '');
  };
  look('clock', CLOCKS[C.clockStyle] ?? CLOCKS.glass);
  look('date', DATES[C.dateStyle] ?? DATES.plain, C.dateKind === 'both' ? '' : ' only-' + C.dateKind);
  for (const [id, k] of Object.entries({ prev: 'prev', next: 'next', copy: 'copy', tafsir: 'tafsir', read: 'read', shuffle: 'shuffle', open: 'open', sheetClose: 'close' })) $(id).title = t(k);
  for (const id of ['hprev', 'hnext', 'hcopy', 'hmeaning', 'hshuffle', 'hopen']) $(id).title = t(id);
  $('play').title = t(reciting ? 'pause' : 'play');
  if (current >= 0) card(current);
  // Nothing plays without its button.
  if (!C.reminders.on || !C.adhkar) stopVoice();
  loudness();
  turn(); turnHadith(); hadith();
  tick();
  times();
}
function tick() {
  const now = new Date(), o = { en: en(), hour24: C.hour24, t };
  paint(bodyOf('clock'), now, { ...o, wall: true }); paint(bodyOf('date'), now, o);
  prayers(); reminders(); announce();
  settle();
}

// ================= the prayer times =================
const RECKON = PR.reckoning(() => ({ place: C.place, method: C.prayerMethod, source: C.prayerSource, tune: C.prayerTune }), () => K);
const place = RECKON.place, today = RECKON.day;
/// The official times from AlAdhan; until they are here, the ones worked out by prayer.js.
const times = () => { if (C.prayers.on || C.prayerNotify) RECKON.load(tick); };
const clockTime = (ms, p) => new Intl.DateTimeFormat(en() ? 'en-US' : 'ar-u-nu-latn', { timeZone: p.tz, hour: '2-digit', minute: '2-digit', hourCycle: C.hour24 ? 'h23' : 'h12' }).format(ms);
function left(ms) {
  const all = Math.max(1, Math.ceil((ms - Date.now()) / 60e3)), hours = Math.floor(all / 60), m = all % 60;
  return t('inTime', { t: hours ? t('hm', { h: hours, m }) : t('mOnly', { m }) });
}
const prayerName = (k, p, at) => PR.NAMES[en() ? 'en' : 'ar'][k === 'dhuhr' && PR.isFriday(p.tz, at) ? 'jumuah' : k];
function prayers() {
  if (!C.prayers.on) return;
  const p = place(), box = bodyOf('prayers');
  if (!p) {
    const b = h('button', { className: 'pnext glass', onclick: () => invoke('open_settings') }, h('div', { className: 'fade', innerHTML: MOSQUE }, h('span', { textContent: t('pickCity') })));
    return box.replaceChildren(b);
  }
  const r = today(p);
  if (C.prayerView === 'next') {
    return box.replaceChildren(h('div', { className: 'pnext glass' }, h('div', { className: 'fade', innerHTML: MOSQUE }, h('b', { textContent: prayerName(r.next, p, r.at) }), h('span', { textContent: clockTime(r.at, p) }), h('i'), h('span', { className: 'left', textContent: left(r.at) }))));
  }
  // After isha the next prayer is tomorrow's fajr: its cell shows tomorrow's time.
  const cells = PR.ORDER.map(k => {
    const next = k === r.next, at = next ? r.at : r.times[k];
    return h('div', { className: 'pcell' + (next ? ' on' : at < Date.now() ? ' past' : '') }, h('b', { textContent: prayerName(k, p, at) }), h('span', { textContent: clockTime(at, p) }), next ? h('small', { textContent: left(r.at) }) : null);
  });
  box.replaceChildren(h('div', { className: 'pall glass' + (C.prayerView === 'tall' ? ' tall' : '') }, h('div', { className: 'fade' }, ...cells)));
}
/// A Windows notification when a prayer's time comes. Only one page does it.
function announce() {
  const p = place();
  if (!LEAD || !C.prayerNotify || !p) return;
  const now = Date.now(), r = today(p, now), k = PR.PRAYERS.findLast(k => r.times[k] <= now && now < r.times[k] + 5 * 60e3);
  if (!k || K.announced === r.times[k]) return;
  keep({ announced: r.times[k] });
  invoke('desk_notify', { title: t('prayerNow', { p: prayerName(k, p, r.times[k]) }), text: t('prayerPlace', { c: en() ? p.en : p.ar }), stay: true });
}

// ================= the adhkar and the days of special merit =================
const dayStamp = () => new Date().toLocaleDateString('en-CA');
/// The evening from asr (or 3 pm without a place) until fajr; the morning from fajr.
function adhkarKind() {
  const p = place(), now = Date.now(), hour = new Date().getHours();
  if (!p) return hour >= 15 || hour < 4 ? 'evening' : 'morning';
  const r = today(p, now);
  return now >= r.times.asr || now < r.times.fajr ? 'evening' : 'morning';
}
const said = () => K.adhkar?.day === dayStamp() ? K.adhkar : { day: dayStamp(), morning: {}, evening: {} };
function virtue(now = new Date()) {
  const parts = (at, f) => Object.fromEntries(new Intl.DateTimeFormat('en-u-ca-islamic-umalqura', f).formatToParts(at).map(p => [p.type, +p.value || p.value]));
  const { month: m, day: d, year } = parts(now, { day: 'numeric', month: 'numeric', year: 'numeric' }), next = parts(new Date(now.getTime() + 864e5), { day: 'numeric', month: 'numeric' }), wd = now.getDay();
  const eid = (mm, dd) => mm === 10 && dd === 1 || mm === 12 && dd === 10;
  if (m === 10 && d === 1) return t('vEidFitr');
  if (m === 12 && d === 10) return t('vEidAdha');
  if (m === 12 && d >= 11 && d <= 13) return t('vTashreeq');
  if (m === 12 && d === 9) return t('vArafah');
  if (m === 12 && d === 8) return t('vArafahTomorrow');
  if (m === 12 && d <= 7) return t('vDhulHijjah');
  if (m === 9 && d >= 21) return t('vLastTen');
  if (m === 9) return t('vRamadan', { d });
  if (m === 8 && d >= 29) return t('vRamadanSoon');
  if (m === 1 && d === 10) return t('vAshura');
  if (m === 1 && d === 9) return t('vTasua');
  if (m === 1 && d === 1) return t('vNewYear', { y: String(year).replace(/\D/g, '') });
  if (m === 10 && d >= 2) return t('vShawwal');
  if (d >= 13 && d <= 15) return t('vWhiteDays');
  if (d === 12) return t('vWhiteDaysTomorrow');
  if (wd === 5) return t('vFriday');
  if (wd === 1 || wd === 4) return t(wd === 1 ? 'vMonday' : 'vThursday');
  if ((wd === 0 || wd === 3) && !eid(next.month, next.day)) return t(wd === 0 ? 'vMondayTomorrow' : 'vThursdayTomorrow');
  return '';
}
function reminders() {
  if (!C.reminders.on) return;
  // What is being listened to stays until it is stopped.
  const kind = listening ?? adhkarKind(), due = C.adhkar && (listening || !said()[kind + 'Done']), v = C.virtue ? virtue() : '';
  const of = JSON.stringify([LANG, due && kind, v]), box = bodyOf('reminders');
  if (box.dataset.of === of) return;
  box.dataset.of = of;
  box.replaceChildren(h('div', { className: 'rems' },
    due ? pill(kind) : null,
    v ? h('div', { className: 'rem glass', title: t('virtueNote') }, h('span', { className: 'fade', innerHTML: STAR }, v)) : null));
}

// ---- the adhkar, recited
/// Whose turn it is today, of the voices that were chosen for this time.
function voiceOf(kind) {
  const can = VOICES.filter(v => kind === 'morning' || !v[3]), mine = (C[kind === 'morning' ? 'adhkarMorning' : 'adhkarEvening'] ?? []).map(k => can.find(v => v[0] === k)).filter(Boolean);
  const now = new Date();
  return mine[Math.floor((now - now.getTimezoneOffset() * 6e4) / 864e5) % mine.length] ?? VOICES[0];
}
const SOUND = 'http://sound.localhost/';
let voice = null, listening = null;
/// Under the pointer, and while it plays, the pill has a button and the volume.
function pill(kind) {
  const name = h('button', { className: 'name', innerHTML: kind === 'morning' ? SUN : MOON, onclick: () => adhkar(kind) }, t(kind === 'morning' ? 'adhkarMorning' : 'adhkarEvening'));
  const button = h('button', { className: 'act listen', innerHTML: $('play').innerHTML, onclick: () => recite(kind) });
  const bar = volumeBar(), el = h('div', { className: 'rem glass adhkar' }, h('span', { className: 'fade' }, name, h('span', { className: 'more' }, button, bar)));
  el.addEventListener('pointerenter', () => grow(el, true));
  el.addEventListener('pointerleave', () => grow(el, false));
  // The slider keeps the pill open until it is let go.
  el.addEventListener('change', () => grow(el, el.matches(':hover')));
  requestAnimationFrame(voiceShown);
  return el;
}
let growth = null;
function grow(el, open) {
  const inHand = !!el.querySelector('input:active'), over = inHand || el.matches(':hover'), was = el.classList.contains('open'), row = el.parentElement, before = row.style.getPropertyValue('--shift') || '0px';
  open ||= !!listening || inHand;
  let shift = '0px';
  if (open && over) {
    // Under the pointer it opens to the right and nothing else moves, so the row
    // goes there by the half that being in the middle takes it back; not over the
    // edge of the screen. Without the pointer the row is in the middle, also
    // while it plays.
    const z = +getComputedStyle(bodyOf('reminders')).zoom || 1, half = 92 * z;
    shift = was ? before : Math.max(0, Math.min(half, innerWidth - row.getBoundingClientRect().right - half - 8)) / z + 'px';
  }
  if (was === open && shift === before) return;
  row.style.setProperty('--shift', shift);
  el.classList.toggle('open', open);
  growing = true;
  settle();
  // Only its own row goes with it, sixty times a second also on a faster screen.
  const until = performance.now() + 420, mine = growth = {};
  let drawn = 0;
  const follow = now => {
    if (growth !== mine) return;
    if (now >= until) { growing = false; return settle(); }
    if (now - drawn > 15) { drawn = now; stand('reminders'); itemOf('reminders').querySelectorAll('.glass').forEach(g => walls(g)); }
    requestAnimationFrame(follow);
  };
  requestAnimationFrame(follow);
}
function voiceShown() {
  const el = document.querySelector('.rem.adhkar'), on = !!listening && !voice.paused;
  if (!el) return;
  if (on) grow(el, true);
  const button = el.querySelector('.listen');
  button.classList.toggle('playing', on);
  button.classList.toggle('loading', on && voice.readyState < 3);
  button.title = t(on ? 'adhkarPause' : 'adhkarPlay');
  loudness();
}
function stopVoice() {
  if (!listening) return;
  voice.pause();
  listening = null;
  emit('desk-reciting', { on: false, label: SCREEN.name });
  const el = document.querySelector('.rem.adhkar');
  if (el) grow(el, el.matches(':hover'));
  voiceShown(); reminders();
}
/// Plays, or stops where it is: it goes on from there the next time.
async function recite(kind) {
  if (listening) return stopVoice();
  if (reciting) stopAudio();
  if (!voice) {
    voice = new Audio();
    voice.preload = 'none';
    for (const e of ['playing', 'waiting', 'canplay', 'pause', 'play']) voice.addEventListener(e, voiceShown);
    // The buttons for media on the keyboard stop it too.
    voice.addEventListener('pause', () => { if (voice.paused && !voice.ended) stopVoice(); });
    voice.addEventListener('ended', () => { voice.currentTime = 0; stopVoice(); });
    voice.addEventListener('error', () => { if (listening) { voice.dataset.kind = ''; stopVoice(); toast(t('audioFail'), 3500); } });
  }
  listening = kind;
  emit('desk-reciting', { on: true, label: SCREEN.name });
  loudness(); voiceShown();
  try {
    const who = voiceOf(kind), what = kind + '-' + who[0];
    if (voice.dataset.kind !== what) {
      // The program fetches it, plays it as it comes, and keeps it (src/recording.rs).
      voice.src = SOUND + what;
      voice.dataset.kind = what;
    }
    if (listening !== kind) return;
    if ('mediaSession' in navigator) navigator.mediaSession.metadata = new MediaMetadata({ title: t(kind === 'morning' ? 'adhkarMorning' : 'adhkarEvening'), artist: who[en() ? 2 : 1] });
    await voice.play();
  } catch (e) {
    if (e.name !== 'AbortError' && listening) { voice.dataset.kind = ''; stopVoice(); toast(t('audioFail'), 3500); }
  }
}

// ================= the verse =================
const Q = MonQuranData, AR = Q.ar.split('\n'), TOTAL = AR.length, starts = [];
Q.surahs.reduce((at, s) => (starts.push(at), at + s[3]), 0);
function where(i) { let s = 0; while (s < 113 && starts[s + 1] <= i) s++; return { s, a: i - starts[s] + 1 }; }
// Short and medium verses read well; the shortest pieces, letters alone, are left out.
const POOL = AR.flatMap((v, i) => v.length >= 40 && v.length <= 240 ? [i] : []);
let current = -1;
function randomVerse() {
  const n = C.verseShort ? POOL.length : TOTAL, one = () => { const k = Math.floor(Math.random() * n); return C.verseShort ? POOL[k] : k; };
  let i = one();
  while (i === current) i = one();
  return i;
}
function dailyVerse() {
  const now = new Date(), day = Math.floor((now - now.getTimezoneOffset() * 6e4) / 864e5), n = C.verseShort ? POOL.length : TOTAL, k = (Math.imul(day + 1, 2654435761) >>> 0) % n;
  return C.verseShort ? POOL[k] : k;
}
const loading = {};
/// The large texts are read when they are needed.
const need = src => loading[src] ??= new Promise((ok, no) => document.head.append(h('script', { src, onload: ok, onerror: () => { delete loading[src]; no(new Error(src)); } })));
const lines = {};
async function text(src, name, i) { await need(src); return (lines[name] ??= globalThis[name].split('\n'))[i]; }

/// A new verse when its time has come. Only one page chooses.
function turn() {
  if (!LEAD || reciting || elsewhere || !C.verse.on) return;
  const every = C.verseMode === 'daily' ? 1440 : C.verseEvery, now = Date.now() - new Date().getTimezoneOffset() * 6e4;
  const slot = `${C.verseMode} ${every} ${Math.floor(now / 6e4 / every)}`;
  if (K.slot === slot && K.verse != null) return;
  if (C.verseMode === 'khatma') { const i = K.khatma ?? 0; keep({ slot }); go(i); readTo(i); }
  else { keep({ slot }); go(C.verseMode === 'daily' ? dailyVerse() : randomVerse()); }
}
/// Shows a verse here and on the other screen.
function go(i) {
  i = Math.max(0, Math.min(TOTAL - 1, i));
  if (i !== current && !follow) stopAudio();
  keep({ verse: i });
  card(i);
}
function card(i) {
  current = i;
  const { s, a } = where(i), surah = Q.surahs[s], words = AR[i], verse = $('verse');
  verse.replaceChildren(words + ' ', h('span', { className: 'num', textContent: `﴿${arabic(a)}﴾` }));
  verse.className = words.length > 420 ? 'longer' : words.length > 200 ? 'long' : '';
  $('trans').textContent = '';
  if (C.translation) text('en.js', 'MonQuranEN', i).then(x => { if (current === i && C.translation) { $('trans').textContent = x; settle(); } }, () => {});
  $('surah').textContent = t('surah', { name: en() ? `${surah[1]} · ${surah[2]}` : surah[0] });
  $('where').textContent = `${t('ayahOf', { a, n: surah[3] })} · ${t(surah[4] ? 'medinan' : 'meccan')}`;
  $('prev').disabled = i === 0; $('next').disabled = i === TOTAL - 1;
  const liked = (K.favorites ?? []).includes(i);
  $('fav').classList.toggle('on', liked); $('fav').title = t(liked ? 'unfav' : 'fav');
  $('khatma').hidden = C.verseMode !== 'khatma';
  const p = Math.floor((K.khatma ?? 0) / TOTAL * 1000) / 10;
  $('khatmaFill').style.width = p + '%'; $('khatmaText').textContent = t('khatmaBar', { p });
  settle();
}
/// Reading on in a khatma moves it forward.
function readTo(i) {
  if (C.verseMode !== 'khatma' || i + 1 <= (K.khatma ?? 0)) return;
  if (i + 1 < TOTAL) keep({ khatma: i + 1 });
  else { keep({ khatma: 0, khatmaCount: (K.khatmaCount ?? 0) + 1 }); toast(t('khatmaEnd'), 5000); }
  card(current);
}
const step = d => { if (AR[current + d] == null) return; go(current + d); if (d > 0) readTo(current); };
$('prev').onclick = () => step(-1);
$('next').onclick = () => step(1);
$('shuffle').onclick = () => go(randomVerse());
$('open').onclick = () => { const { s, a } = where(current); invoke('open_verse', { surah: s + 1, ayah: a, english: en() }); };
$('copy').onclick = async () => {
  const { s, a } = where(current), surah = Q.surahs[s];
  let out = `${AR[current]} ﴿${arabic(a)}﴾\n— ${en() ? `${surah[1]} ${s + 1}:${a}` : `سورة ${surah[0]}، الآية ${a}`}`;
  if (C.translation) out += '\n\n' + await text('en.js', 'MonQuranEN', current);
  invoke('copy_text', { text: out }).then(() => toast(t('copied')), () => toast(t('copyFail')));
};
$('fav').onclick = () => {
  const list = K.favorites ?? [], on = list.includes(current);
  keep({ favorites: on ? list.filter(f => f !== current) : [current, ...list] });
  card(current);
  toast(t(on ? 'removed' : 'added'));
};
let toastTimer;
function toast(words, ms = 1800) {
  $('toast').textContent = words; $('toast').hidden = false; settle();
  clearTimeout(toastTimer); toastTimer = setTimeout(() => { $('toast').hidden = true; settle(); }, ms);
}

// ---- the recitation. Each verse is fetched while the one before it is recited, the silence at both its ends is cut,
// and it begins the moment the last one ends: "keep reciting" flows without a gap.
let ctx = null, gain = null, run = 0, sources = [], timers = [], follow = false;
const clips = new Map(), reciter = () => RECITERS.find(r => r[0] === C.reciter) ?? RECITERS[0];
function audioUrl(i) {
  const r = reciter(), { s, a } = where(i), three = n => String(n).padStart(3, '0');
  return typeof r[1] === 'string' ? `https://everyayah.com/data/${r[1]}/${three(s + 1)}${three(a)}.mp3` : `https://cdn.islamic.network/quran/audio/${r[1]}/${r[0]}/${i + 1}.mp3`;
}
/// Where the voice begins and ends: windows of 10 ms, against the loudest sample.
function trim(buffer) {
  const d = buffer.getChannelData(0), n = d.length, rate = buffer.sampleRate, win = Math.max(1, Math.round(rate / 100));
  let peak = 0;
  for (let k = 0; k < n; k += 3) peak = Math.max(peak, Math.abs(d[k]));
  const least = Math.max(peak * .04, .003);
  const loud = k => { let sum = 0; const e = Math.min(n, k + win); for (let j = k; j < e; j++) sum += d[j] * d[j]; return Math.sqrt(sum / (e - k || 1)) > least; };
  let a = 0, b = n - win;
  while (a < n && !loud(a)) a += win;
  if (a >= n) return { buffer, start: 0, length: buffer.duration };
  while (b > a && !loud(b)) b -= win;
  const start = Math.max(0, a / rate - .04), end = Math.min(buffer.duration, (b + win) / rate + .06);
  return { buffer, start, length: Math.max(.1, end - start) };
}
function clip(i) {
  const url = audioUrl(i);
  if (!clips.has(url)) {
    const p = invoke('recite', { url }).then(b => ctx.decodeAudioData(b)).then(trim);
    p.catch(() => clips.delete(url));
    clips.set(url, p);
    while (clips.size > 6) clips.delete(clips.keys().next().value);
  }
  return clips.get(url);
}
function playing(on) {
  if (on !== reciting) emit('desk-reciting', { on, label: SCREEN.name });
  reciting = on;
  $('play').classList.toggle('playing', on); $('play').classList.toggle('loading', on);
  $('play').title = t(on ? 'pause' : 'play');
}
function stopAudio() {
  run++;
  for (const s of sources) { s.onended = null; try { s.stop(); } catch {} }
  timers.forEach(clearTimeout);
  sources = []; timers = [];
  playing(false);
  // At rest the sound card is let go.
  ctx?.suspend();
}
/// Verse i goes on the sound's own clock; when it begins, the page shows it and the next one is made ready.
function put(i, c, at, my) {
  const s = ctx.createBufferSource(), ends = at + c.length;
  s.buffer = c.buffer; s.connect(gain); s.start(at, c.start, c.length);
  sources.push(s);
  s.onended = () => { if (my === run && sources.at(-1) === s) stopAudio(); };
  timers.push(setTimeout(() => {
    if (my !== run) return;
    sources = sources.slice(Math.max(0, sources.indexOf(s)));
    $('play').classList.remove('loading');
    if (i !== current) { follow = true; go(i); readTo(i); follow = false; }
    if (!C.continuous || i >= TOTAL - 1) return;
    clip(i + 1).then(next => { if (my === run) put(i + 1, next, Math.max(ends, ctx.currentTime + .03), my); }, () => {});
  }, Math.max(0, (at - ctx.currentTime) * 1000)));
}
async function startAudio() {
  stopAudio(); stopVoice();
  const my = run, from = current;
  if (!ctx) { ctx = new AudioContext({ latencyHint: 'playback' }); gain = ctx.createGain(); gain.connect(ctx.destination); loudness(true); }
  playing(true);
  try {
    await ctx.resume();
    const c = await clip(from);
    if (my !== run) return;
    put(from, c, ctx.currentTime + .05, my);
    if (C.continuous && from < TOTAL - 1) clip(from + 1).catch(() => {});
  } catch { if (my === run) { stopAudio(); toast(t('audioFail'), 3500); } }
}
$('play').onclick = () => reciting ? stopAudio() : startAudio();
function loudness(now) {
  const volume = K.volume ?? 80, shown = K.muted ? 0 : volume, v = (shown / 100) ** 2;
  if (gain) now ? gain.gain.value = v : gain.gain.setTargetAtTime(v, ctx.currentTime, .03);
  if (voice) voice.volume = v;
  for (const bar of document.querySelectorAll('.vol')) {
    const [mute, volume, number] = bar.children;
    volume.value = shown; volume.style.setProperty('--fill', shown + '%'); number.textContent = shown;
    mute.dataset.level = !shown ? 0 : shown < 50 ? 1 : 2; mute.title = t(shown ? 'mute' : 'unmute');
  }
}
let volumeTimer;
function setVolume(v, muted = false) {
  v = Math.max(0, Math.min(100, Math.round(v)));
  // Silence keeps the last level, so that the sound can come back.
  Object.assign(K, muted || !v ? { muted: true } : { muted: false, volume: v });
  loudness();
  clearTimeout(volumeTimer); volumeTimer = setTimeout(() => keep({ volume: K.volume ?? 80, muted: K.muted }), 250);
}
/// The verse and the adhkar have one volume, and a bar for it each.
function steer(bar) {
  const [mute, volume] = bar.children;
  volume.oninput = () => setVolume(+volume.value);
  mute.onclick = () => K.muted ? setVolume(K.volume || 60) : setVolume(K.volume ?? 80, true);
  bar.addEventListener('wheel', e => { e.preventDefault(); setVolume((K.muted ? 0 : K.volume ?? 80) + (e.deltaY < 0 ? 5 : -5)); }, { passive: false });
  return bar;
}
const volumeBar = () => steer(h('span', { className: 'vol', innerHTML: $('vol').innerHTML.replace(/ id="\w+"/g, '') }));
steer($('vol'));

// ================= the hadith =================
const FAIR = { get all() { return globalThis.DeskHadith; } };
const hadithAt = () => Math.max(0, FAIR.all.findIndex(x => x.i === K.hadith));
/// A new one when its time has come. Only one page chooses.
async function turnHadith() {
  if (!LEAD || !C.hadith.on) return;
  const every = C.hadithMode === 'daily' ? 1440 : C.hadithEvery, now = Date.now() - new Date().getTimezoneOffset() * 6e4, turn = Math.floor(now / 6e4 / every), slot = `${C.hadithMode} ${every} ${turn}`;
  if (K.hadithSlot === slot && K.hadith) return;
  try { await need('hadith.js'); } catch { return; }
  const n = FAIR.all.length;
  let k = C.hadithMode === 'daily' ? (Math.imul(turn + 1, 2654435761) >>> 0) % n : Math.floor(Math.random() * n);
  if (FAIR.all[k].i === K.hadith) k = (k + 1) % n;
  keep({ hadith: FAIR.all[k].i, hadithSlot: slot });
  hadith();
}
const english = async i => { await need('hadith-en.js'); return DeskHadithEn.find(x => x.i === i); };
async function hadith() {
  if (!C.hadith.on) return;
  try { await need('hadith.js'); } catch { return; }
  const x = FAIR.all[hadithAt()], el = $('hadith'), n = x.t.length, liked = (K.hadiths ?? []).includes(x.i);
  el.textContent = x.t; el.className = n > 330 ? 'longer' : n > 200 ? 'long' : '';
  $('hsource').textContent = en() ? '' : x.a;
  $('hfav').classList.toggle('on', liked); $('hfav').title = t(liked ? 'unfav' : 'fav');
  if (!C.translation) $('htrans').textContent = '';
  settle();
  if (!C.translation && !en()) return;
  const e = await english(x.i).catch(() => null);
  if (!e || FAIR.all[hadithAt()].i !== x.i) return;
  if (en()) $('hsource').textContent = e.a;
  $('htrans').textContent = C.translation ? e.t : '';
  settle();
}
function goHadith(by) { const n = FAIR.all.length; keep({ hadith: FAIR.all[(hadithAt() + by + n) % n].i }); hadith(); }
$('hprev').onclick = () => goHadith(-1);
$('hnext').onclick = () => goHadith(1);
$('hshuffle').onclick = () => goHadith(1 + Math.floor(Math.random() * (FAIR.all.length - 1)));
$('hopen').onclick = () => invoke('open_hadith', { id: FAIR.all[hadithAt()].i, english: en() });
$('hcopy').onclick = async () => {
  const x = FAIR.all[hadithAt()], e = C.translation ? await english(x.i).catch(() => null) : null;
  invoke('copy_text', { text: `${x.t}\n— ${x.a}${e ? `\n\n${e.t}\n— ${e.a}` : ''}` }).then(() => toast(t('hcopied')), () => toast(t('copyFail')));
};
$('hfav').onclick = () => {
  const i = FAIR.all[hadithAt()].i, list = K.hadiths ?? [], on = list.includes(i);
  keep({ hadiths: on ? list.filter(f => f !== i) : [i, ...list] });
  hadith(); toast(t(on ? 'removed' : 'added'));
};
async function meaning() {
  const x = FAIR.all[hadithAt()], body = openSheet(t('hmeaning'));
  const e = en() ? await english(x.i).catch(() => null) : null, y = e ?? x, lang = e ? 'en' : 'ar';
  body.replaceChildren(h('p', { className: 's-hadith', lang, textContent: y.t }), h('div', { className: 's-ref', textContent: y.a }), h('p', { className: 's-tafsir', lang, textContent: y.x }), h('small', { className: 's-src', textContent: t('meaningSrc') }));
  $('sheetTools').replaceChildren();
  tool(t('hprevShort'), BACK, () => { goHadith(-1); meaning(); });
  tool(t('hnextShort'), ON, () => { goHadith(1); meaning(); });
  settle();
}
$('hmeaning').onclick = () => meaning();

// ================= the panel: the tafsir, the whole surah, the adhkar =================
function openSheet(title) {
  if ($('sheet').hidden) whole = true;
  $('sheetTitle').textContent = title;
  $('sheetTools').replaceChildren(); $('sheetBody').replaceChildren();
  $('sheet').hidden = false;
  $('sheetBody').scrollTop = 0;
  settle();
  return $('sheetBody');
}
/// It is what the page is there for.
$('sheetClose').onclick = () => { $('sheet').hidden = true; $('sheetBody').replaceChildren(); settle(); invoke('desk_closed'); };
const openFor = what => ({ tafsir: () => tafsir(current), read: () => readSurah(current), adhkar: () => adhkar(adhkarKind()), meaning: () => need('hadith.js').then(meaning) })[what]?.();
const tool = (label, svg, onclick, props = {}) => $('sheetTools').append(h('button', { className: 'stool', innerHTML: svg, onclick, ...props }, h('span', { textContent: label })));
const BACK = '<svg viewBox="0 0 24 24"><path d="M9 6l6 6-6 6"/></svg>', ON = '<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>';
const refName = i => { const { s, a } = where(i); return en() ? `${Q.surahs[s][1]} ${s + 1}:${a}` : `سورة ${Q.surahs[s][0]} · ${t('ayahN', { a })}`; };
async function tafsir(i) {
  const body = openSheet(t('tafsirTitle')), words = h('p', { className: 's-tafsir', textContent: '…' });
  body.append(h('div', { className: 's-ref', textContent: refName(i) }), h('p', { className: 's-verse', textContent: `${AR[i]} ﴿${arabic(where(i).a)}﴾` }), words, h('small', { className: 's-src', textContent: t('tafsirSrc') }));
  tool(t('prevAyah'), BACK, () => { go(i - 1); tafsir(i - 1); }, { disabled: i === 0 });
  tool(t('nextAyah'), ON, () => { go(i + 1); tafsir(i + 1); }, { disabled: i === TOTAL - 1 });
  words.textContent = await text('tafsir.js', 'MonQuranTafsir', i).catch(() => t('loadFail'));
  settle();
}
$('tafsir').onclick = () => tafsir(current);
/// A click on a verse brings it to the card.
function readSurah(i) {
  const { s } = where(i), surah = Q.surahs[s], body = openSheet(t('surah', { name: en() ? `${surah[1]} · ${surah[2]}` : surah[0] })), page = h('p', { className: 's-page' });
  body.append(h('div', { className: 's-ref', textContent: `${t(surah[4] ? 'medinan' : 'meccan')} · ${t('ayatCount', { n: surah[3] })}` }));
  if (s !== 0 && s !== 8) body.append(h('p', { className: 's-basmala', textContent: 'بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ' }));
  for (let k = starts[s]; k < starts[s] + surah[3]; k++) {
    const v = h('span', { className: 's-ayah' + (k === i ? ' on' : ''), onclick: () => { page.querySelector('.on')?.classList.remove('on'); v.classList.add('on'); go(k); } }, AR[k] + ' ', h('i', { textContent: `﴿${arabic(k - starts[s] + 1)}﴾` }), ' ');
    page.append(v);
  }
  body.append(page);
  tool(t('prevSurah'), BACK, () => readSurah(starts[s - 1]), { disabled: s === 0 });
  tool(t('nextSurah'), ON, () => readSurah(starts[s + 1]), { disabled: s === 113 });
  requestAnimationFrame(() => page.querySelector('.on')?.scrollIntoView({ block: 'center' }));
}
$('read').onclick = () => readSurah(current);
async function adhkar(kind) {
  const body = openSheet(t(kind === 'morning' ? 'adhkarMorning' : 'adhkarEvening'));
  tool(t('morningShort'), SUN, () => adhkar('morning'), { className: 'stool' + (kind === 'morning' ? ' on' : '') });
  tool(t('eveningShort'), MOON, () => adhkar('evening'), { className: 'stool' + (kind === 'evening' ? ' on' : '') });
  try { await need('adhkar.js'); } catch { body.textContent = t('loadFail'); return; }
  const all = MonQuranAdhkar, state = structuredClone(said()), done = state[kind];
  // Hisn al-Muslim gives the evening's words in brackets after the morning's, and marks some adhkar for one time only.
  const timeOf = x => { const tail = (x.t.match(/\(([^()]*)\)\s*\.?\s*$/) ?? [])[1] ?? ''; return /إذا أصبح/.test(tail) ? 'morning' : /إذا أمسى/.test(tail) ? 'evening' : ''; };
  const mine = x => !timeOf(x) || timeOf(x) === kind, total = all.filter(mine).length, count = h('span'), fill = h('b');
  const update = () => { const n = all.filter((x, k) => mine(x) && (done[k] ?? 0) >= x.n).length; count.textContent = t('adhkarProgress', { n, m: total }); fill.style.width = n / total * 100 + '%'; state[kind + 'Done'] = n === total; };
  body.append(h('div', { className: 's-progress' }, count, h('i', {}, fill)));
  all.forEach((x, k) => {
    const words = h('p'), button = h('button', { className: 'dcount', disabled: !mine(x) }), one = h('div', { className: 'dhikr' + (mine(x) ? '' : ' other') }, words, button);
    if (!mine(x)) words.append(h('small', { className: 'dtag', textContent: t(timeOf(x) === 'morning' ? 'onlyMorning' : 'onlyEvening') }));
    for (const part of x.t.split(/(\[[^\]]*أمسى[^\]]*\])/)) if (part.trim()) words.append(part[0] === '[' ? h('span', { className: 'eve' + (kind === 'evening' ? ' now' : ''), textContent: part.replace(/^\[\s*|\s*\]$/g, '') }) : part);
    const show = () => { const left = Math.max(0, x.n - (done[k] ?? 0)); button.textContent = left || '✓'; one.classList.toggle('done', !left); };
    button.onclick = () => { if ((done[k] ?? 0) >= x.n) return; done[k] = (done[k] ?? 0) + 1; show(); update(); keep({ adhkar: state }); reminders(); settle(); };
    show();
    body.append(one);
  });
  body.append(h('small', { className: 's-src', textContent: t('adhkarSrc') }));
  update();
  settle();
}

// ================= dragging =================
let dragged = null, whole = true;
/// Where the panel was left on this screen: the middle of its top edge. It
/// opens with all of it on the screen; dragged, its lower part may go over the edge.
function placeSheet() {
  const el = $('sheet'), at = K.sheet?.[SCREEN.name], size = K.sheetSize?.[SCREEN.name];
  // As large as it was made; never larger than the screen.
  Object.assign(el.style, size ? { width: Math.min(size[0], innerWidth - 16) + 'px', height: Math.min(size[1], innerHeight - 16) + 'px', maxHeight: 'none' } : { width: '', height: '', maxHeight: '' });
  el.classList.toggle('free', !!at);
  if (!at || el.hidden) { el.style.left = el.style.top = ''; return; }
  const w = el.offsetWidth, low = whole ? innerHeight - el.offsetHeight - 8 : innerHeight - 60;
  el.style.left = Math.round(Math.max(Math.min(at[0] * innerWidth - w / 2, innerWidth - w - 8), 8)) + 'px';
  el.style.top = Math.round(Math.max(Math.min(at[1] * innerHeight, low), 8)) + 'px';
}
/// Drags `el` by its `head`. `to` hears where its left top corner should be.
function movable(el, head, to, done) {
  head.addEventListener('pointerdown', e => {
    if (e.button || e.target.closest('button')) return;
    const r = el.getBoundingClientRect(), [x, y] = [e.clientX, e.clientY];
    const move = e => {
      if (!dragged && Math.hypot(e.clientX - x, e.clientY - y) < 4) return;
      if (!dragged) { dragged = el; el.classList.add('held'); region(); }
      to(r.left + e.clientX - x, r.top + e.clientY - y);
      walls(el);
    };
    head.setPointerCapture(e.pointerId);
    head.addEventListener('pointermove', move);
    head.addEventListener('lostpointercapture', () => {
      head.removeEventListener('pointermove', move);
      if (!dragged) return;
      dragged = null; el.classList.remove('held');
      done?.(); settle();
    }, { once: true });
  });
}
const sheetHead = document.querySelector('.sheet-head');
movable($('sheet'), sheetHead, (left, top) => {
  whole = false;
  K.sheet = { ...K.sheet, [SCREEN.name]: [(left + $('sheet').offsetWidth / 2) / innerWidth, Math.max(0, top) / innerHeight] };
  placeSheet();
}, () => keep({ sheet: K.sheet }));
sheetHead.addEventListener('dblclick', e => {
  if (e.target.closest('button') || !K.sheet?.[SCREEN.name]) return;
  const { [SCREEN.name]: _, ...rest } = K.sheet, { [SCREEN.name]: __, ...sizes } = K.sheetSize ?? {};
  keep({ sheet: rest, sheetSize: sizes }); settle();
});
/// Its edges and corners make it larger and smaller, each on its own side.
for (const at of ['n', 's', 'e', 'w', 'ne', 'nw', 'se', 'sw']) {
  const edge = h('i', { className: 'edge' });
  edge.dataset.at = at;
  $('sheet').append(edge);
  edge.addEventListener('pointerdown', e => {
    if (e.button) return;
    const el = $('sheet'), r = el.getBoundingClientRect(), [x, y] = [e.clientX, e.clientY], LEAST = [380, 260];
    const move = e => {
      if (!dragged) { dragged = el; whole = false; region(); }
      let { left, top, right, bottom } = r;
      if (at.includes('w')) left = Math.max(8, Math.min(left + e.clientX - x, right - LEAST[0]));
      if (at.includes('e')) right = Math.min(innerWidth - 8, Math.max(right + e.clientX - x, left + LEAST[0]));
      if (at.includes('n')) top = Math.max(8, Math.min(top + e.clientY - y, bottom - LEAST[1]));
      if (at.includes('s')) bottom = Math.min(innerHeight - 8, Math.max(bottom + e.clientY - y, top + LEAST[1]));
      K.sheet = { ...K.sheet, [SCREEN.name]: [(left + right) / 2 / innerWidth, top / innerHeight] };
      K.sheetSize = { ...K.sheetSize, [SCREEN.name]: [Math.round(right - left), Math.round(bottom - top)] };
      placeSheet(); walls(el);
    };
    edge.setPointerCapture(e.pointerId);
    edge.addEventListener('pointermove', move);
    edge.addEventListener('lostpointercapture', () => {
      edge.removeEventListener('pointermove', move);
      if (!dragged) return;
      dragged = null;
      keep({ sheet: K.sheet, sheetSize: K.sheetSize }); settle();
    }, { once: true });
  });
}
// ================= the start =================
document.addEventListener('contextmenu', e => e.preventDefault());
document.addEventListener('dblclick', e => { if (!arranging && !e.target.closest('button, input, #sheet, .vol')) invoke('open_settings'); });
listen('desk', e => {
  // The hand is ahead of what comes back from the program.
  if (editing.busy()) return;
  ({ desk: C, lang: LANG, dock: DOCK } = e.payload); wordsOn(document.documentElement, e.payload.text); apply(); editing.draw();
});
listen('desk-kept', e => {
  const was = K.verse;
  Object.assign(K, e.payload);
  if (K.verse !== was || 'favorites' in e.payload || 'khatma' in e.payload) card(K.verse ?? current);
  if ('hadith' in e.payload || 'hadiths' in e.payload) hadith();
  if ('sheet' in e.payload || 'sheetSize' in e.payload) settle();
  if ('adhkar' in e.payload) { reminders(); settle(); }
  if ('prayerTable' in e.payload) tick();
  if ('volume' in e.payload || 'muted' in e.payload) loudness();
  if ('slot' in e.payload && !e.payload.slot) turn();
});
listen('desk-wall', e => { newWall(e.payload); apply(); });
listen('desk-arrange', e => editing.turn(e.payload));
listen('desk-sheet', e => openFor(e.payload));
/// One screen at a time has the sound.
listen('desk-reciting', e => { if (e.payload.label === SCREEN.name) return; elsewhere = e.payload.on; if (elsewhere) { if (reciting) stopAudio(); stopVoice(); } });
addEventListener('resize', () => C && apply());
document.addEventListener('visibilitychange', () => { if (C && !document.hidden) tick(); });
document.fonts.addEventListener('loadingdone', () => C && settle());
(async () => {
  if (document.readyState === 'loading') await new Promise(done => addEventListener('DOMContentLoaded', done));
  const all = await invoke('desk_load');
  wordsOn(document.documentElement, all.text); C = all.desk; LANG = all.lang; DOCK = all.dock; K = all.kept; SCREEN = all.screen; LEAD = all.lead; HERE = all.here ?? true; ICONS = all.icons ?? [];
  current = K.verse ?? -1;
  apply();
  if (all.arranging) editing.turn(true);
  await newWall(all.wall);
  if (all.sheet) await openFor(all.sheet);
  // Drawn: the widgets can leave their place to it.
  requestAnimationFrame(() => requestAnimationFrame(() => invoke('desk_ready')));
  // On the minute.
  const again = () => setTimeout(() => { turn(); turnHadith(); tick(); times(); again(); }, 60000 - Date.now() % 60000 + 20);
  again();
})();
