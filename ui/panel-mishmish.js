// The page of Mishmish, the creature on the desktop: how it is, what one can
// do with it, how it looks and what it may do. Used by app.js.
const FRIEND_TEXT = {
  ar: {
    'm.does.bring': 'يعلّق لك تذكيرات نوتشي على ورقة',
    mishmish: 'مشمش', 'mishmish.lead': 'كائن صغير من فرو يعيش على شاشتك: يمشي على شريط المهام، ويجلس فوق نوافذك، ويكبر معك.',
    'm.call': 'نادِه إليك', 'm.name': 'اسمه', 'm.feed': 'أطعمه', 'm.age': n => n === 1 ? 'يومه الأول معك' : n === 2 ? 'يومه الثاني معك' : `معك منذ ${n} ${n <= 10 ? 'أيام' : 'يومًا'}`, 'm.old': 'كبير في السن',
    'm.short': 'الشعر', 'm.cut': 'قصّ شعره', 'm.anew': 'ابدأ عمره من جديد', 'm.anew.note': 'يكبر خلال أسبوعين حتى يصير بطيئًا وسريع التعب، ويبقى كذلك. ومن هنا يعود إلى يومه الأول، وينسى ما تعلّمه من حركات. شكله وملابسه لا تتغير.', 'm.anew.done': 'عاد إلى يومه الأول', 'm.away': 'شغّله ليأتي إلى شاشتك',
    'm.food': 'الشبع', 'm.energy': 'الطاقة', 'm.clean': 'النظافة', 'm.joy': 'المزاج',
    'm.feed.apricot': 'مشمش', 'm.feed.cookie': 'بسكويت', 'm.feed.milk': 'حليب', 'm.feed.candy': 'حلوى', 'm.wash': 'حمّمه', 'm.play': 'العب معه', 'm.sleep': 'دعه ينام', 'm.wake': 'أيقظه',
    'm.do.stand': 'واقف ينظر حوله', 'm.do.sit': 'جالس', 'm.do.walk': 'يمشي', 'm.do.leap': 'يقفز', 'm.do.fall': 'يقع', 'm.do.climb': 'يتسلق', 'm.do.dazed': 'وقع قبل قليل', 'm.do.held': 'بين يديك', 'm.do.show': 'مشغول', 'm.do.dance': 'يرقص', 'm.do.sleep': 'نائم', 'm.do.leave': 'يغادر الشاشة', 'm.do.peek': 'يطل عليك', 'm.do.away': 'خارج الشاشة', 'm.do.glide': 'يهبط بسرواله مثل المظلة', 'm.do.hang': 'متعلق بنافذة', 'm.do.soar': 'يطير ببالون', 'm.do.bed': 'نائم في سريره في نوتشي', 'm.papers': 'دعه يصنع شيئًا من ورق', 'm.write': 'دعه يكتب لك شيئًا', 'm.own': 'ورقتك أنت', 'm.pen': 'اكتب ورقة وعلّقها', 'm.pen.note': 'تجدها أيضًا في قائمته بزر الفأرة الأيمن. اسحبها إلى أي مكان، وانقر عليها لتعدّلها أو تزيلها', 'm.pen.do': 'أعطني ورقة', 'm.own.stays': 'تزول وحدها بعد', 'm.own.stays.note': 'يبدأ العد من تعليقها، ويسري على ما تعلّقه بعد الآن', 'm.never': 'لا تزول وحدها', 'm.days': n => n === 1 ? 'يوم' : n === 2 ? 'يومان' : n + ' أيام', 'm.notes': 'ورقة المقولات', 'm.note': 'يكتب لك مقولة ويعلّقها', 'm.note.note': 'على ورقة صفراء، ومعها قائلها. انقر الورقة لتزول، أو اسحبها لمكان آخر', 'm.stays': 'مدة العرض', 'm.stays.note': 'كم تبقى الورقة معلّقة', 'm.every': 'مدة الظهور', 'm.every.note': 'كل كم يكتب لك ورقة جديدة تقريبًا', 'm.until': 'حتى أزيلها', 'm.kinds': 'ماذا يكتب', 'm.kinds.note': 'إذا اخترت أكثر من نوع، يختار بينها عشوائيًا', 'm.kind.verse': 'آيات', 'm.kind.hadith': 'أحاديث', 'm.kind.prayer': 'أدعية', 'm.kind.wisdom': 'حكم وأقوال', 'm.kind.proverb': 'أمثال', 'm.kind.one': 'اترك نوعًا واحدًا على الأقل', 'm.secs': n => n + ' ثانية', 'm.mins': n => n === 1 ? 'دقيقة' : n === 2 ? 'دقيقتان' : n + (n < 11 ? ' دقائق' : ' دقيقة'), 'm.hours': n => n === 1 ? 'ساعة' : n === 2 ? 'ساعتان' : n + (n < 11 ? ' ساعات' : ' ساعة'),
    'm.tab.look': 'الشكل', 'm.tab.clothes': 'الملابس', 'm.tab.does': 'السلوك', 'm.ready': 'أشكال جاهزة', 'm.fine': 'التفاصيل', 'm.auto': 'تلقائي', 'm.none': 'لا شيء', 'm.color': 'اللون', 'm.second': 'اللون الثاني', 'm.size': 'الحجم',
    'm.fur': 'الفرو', 'm.fur.second': 'اللون الثاني للفرو', 'm.fur.second.note': 'للبطن وداخل الأذنين وطرف الذيل', 'm.belly': 'بطن بلون آخر', 'm.length': 'طول الفرو', 'm.length.note': 'صفر ناعم كالمخمل، و100 كثيف وطويل',
    'm.skin': 'الوجه', 'm.hands': 'اليدان', 'm.feet': 'القدمان', 'm.hair': 'الشعر', 'm.hair.curl': 'لفة صغيرة', 'm.hair.wave': 'موجة', 'm.hair.fringe': 'غرّة', 'm.hair.tuft': 'خصلة واقفة', 'm.hair.leaf': 'ورقة شجر', 'm.hair.none': 'بدون', 'm.hair.color': 'لون الشعر', 'm.hair.size': 'حجم الشعر',
    'm.eyes': 'العينان', 'm.eyes.bead': 'مستديرة', 'm.eyes.oval': 'بيضوية', 'm.eyes.bright': 'ملوّنة', 'm.eyes.color': 'لون العينين', 'm.eyes.size': 'حجم العينين', 'm.nose': 'الأنف', 'm.cheeks': 'الخدّان', 'm.strength': 'قوة لون الخدّين',
    'm.ears': 'الأذنان', 'm.ears.none': 'مخفيتان', 'm.ears.round': 'مستديرتان', 'm.ears.pointed': 'مدببتان', 'm.ears.long': 'طويلتان', 'm.ears.floppy': 'متدليتان', 'm.ears.size': 'حجم الأذنين', 'm.tail': 'الذيل', 'm.tail.none': 'بدون', 'm.tail.puff': 'كرة صغيرة', 'm.tail.bushy': 'كثيف',
    'm.try': 'جرّبها الآن', 'm.chute': 'مظلة الهبوط، حين يقع من مكان عالٍ', 'm.colors': 'اللون',
    'm.outfits': 'أطقم جاهزة', 'm.pieces': 'قطعة قطعة', 'm.usual': 'اللون المعتاد',
    'm.where': 'أين يعيش', 'm.anywhere': 'كل الشاشات', 'm.high': 'حجمه', 'm.high.note': 'طوله بالبكسل', 'm.activity': 'نشاطه', 'm.activity.note': 'صفر هادئ جدًا، و100 لا يكاد يتوقف', 'm.sound': 'أصوات صغيرة', 'm.volume': 'مستوى صوته', 'm.does': 'ما يفعله وحده',
    'm.does.walk': 'يمشي', 'm.does.climb': 'يصعد على النوافذ', 'm.does.sleep': 'ينام حين يتعب', 'm.does.dream': 'يحلم وهو نائم', 'm.does.dance': 'يرقص مع الأغاني', 'm.does.watch': 'يتابع المؤشر بعينيه', 'm.does.knock': 'يدق الشاشة عند وصول إشعار', 'm.does.remind': 'ينبّهك للصلاة والبطارية', 'm.does.peek': 'يطل عليك أثناء الألعاب', 'm.does.paper': 'يلعب بالورق', 'm.does.tricks': 'شقلبات وحركات، ولا تنجح كلها', 'm.does.slip': 'ينزلق أو تنغلق مظلته أحيانًا', 'm.does.think': 'تظهر أفكاره فوقه',
    'm.foot': 'اسحبه بالفأرة لتحمله وترميه، وانقر عليه بالزر الأيمن لتطعمه. يغادر الشاشة عندما تفتح لعبة أو فيلمًا. ومن الإشعارات لا يعرف إلا أن واحدًا قد وصل.',
  },
  en: {
    'm.does.bring': 'Brings Notchi\'s reminders on a sheet',
    mishmish: 'Mishmish', 'mishmish.lead': 'A small furry creature that lives on your screen: it walks on the taskbar, sits on your windows, and grows up with you.',
    'm.call': 'Call it to you', 'm.name': 'Its name', 'm.feed': 'Feed it', 'm.age': n => n === 1 ? 'Its first day with you' : `With you for ${n} days`, 'm.old': 'Grown old',
    'm.short': 'Hair', 'm.cut': 'Cut its fur', 'm.anew': 'Start its age over', 'm.anew.note': 'Within two weeks it grows old, slow and quickly tired, and stays that way. From here it goes back to its first day, and forgets the tricks it has learnt. Its look and its clothes stay.', 'm.anew.done': 'It is back on its first day', 'm.away': 'Turn it on, and it comes to your screen',
    'm.food': 'Fed', 'm.energy': 'Energy', 'm.clean': 'Clean', 'm.joy': 'Mood',
    'm.feed.apricot': 'An apricot', 'm.feed.cookie': 'A cookie', 'm.feed.milk': 'Milk', 'm.feed.candy': 'Candy', 'm.wash': 'Wash it', 'm.play': 'Play', 'm.sleep': 'Let it sleep', 'm.wake': 'Wake it up',
    'm.do.stand': 'Looking around', 'm.do.sit': 'Sitting', 'm.do.walk': 'Walking', 'm.do.leap': 'Leaping', 'm.do.fall': 'Falling', 'm.do.climb': 'Climbing', 'm.do.dazed': 'It has just fallen', 'm.do.held': 'In your hands', 'm.do.show': 'Busy', 'm.do.dance': 'Dancing', 'm.do.sleep': 'Asleep', 'm.do.leave': 'Leaving the screen', 'm.do.peek': 'Peeking at you', 'm.do.away': 'Off the screen', 'm.do.glide': 'Floating down on its shorts', 'm.do.hang': 'Hanging from a window', 'm.do.soar': 'Flying with a balloon', 'm.do.bed': 'Asleep in its bed in Notchi', 'm.papers': 'Let it fold some paper', 'm.write': 'Let it write you something', 'm.own': 'Your own notes', 'm.pen': 'Write one and pin it up', 'm.pen.note': 'It is in its right-click menu too. Drag it anywhere, and click it to change it or take it down', 'm.pen.do': 'Give me a sheet', 'm.own.stays': 'Goes by itself after', 'm.own.stays.note': 'Counted from when it is pinned, for those you pin from now on', 'm.never': 'It stays', 'm.days': n => n + (n === 1 ? ' day' : ' days'), 'm.notes': 'Its notes', 'm.note': 'Writes you a saying and pins it up', 'm.note.note': 'On a yellow sheet, with who said it. Click the sheet to take it down, or drag it elsewhere', 'm.stays': 'How long it hangs', 'm.stays.note': 'Until the sheet goes by itself', 'm.every': 'How often', 'm.every.note': 'About how long until the next one', 'm.until': 'Until I take it down', 'm.kinds': 'What it writes', 'm.kinds.note': 'Of several kinds, it takes one by chance', 'm.kind.verse': 'Verses', 'm.kind.hadith': 'Hadiths', 'm.kind.prayer': 'Good wishes', 'm.kind.wisdom': 'Wise words', 'm.kind.proverb': 'Proverbs', 'm.kind.one': 'Leave at least one kind', 'm.secs': n => n + ' seconds', 'm.mins': n => n + (n === 1 ? ' minute' : ' minutes'), 'm.hours': n => n + (n === 1 ? ' hour' : ' hours'),
    'm.tab.look': 'Look', 'm.tab.clothes': 'Clothes', 'm.tab.does': 'Behavior', 'm.ready': 'Ready-made looks', 'm.fine': 'Details', 'm.auto': 'Automatic', 'm.none': 'None', 'm.color': 'Color', 'm.second': 'Second color', 'm.size': 'Size',
    'm.fur': 'Fur', 'm.fur.second': 'Second color of the fur', 'm.fur.second.note': 'For the belly, inside the ears and the tip of the tail', 'm.belly': 'Belly in another color', 'm.length': 'Length of the fur', 'm.length.note': '0 is like velvet, 100 long and thick',
    'm.skin': 'Face', 'm.hands': 'Hands', 'm.feet': 'Feet', 'm.hair': 'Hair', 'm.hair.curl': 'A curl', 'm.hair.wave': 'A wave', 'm.hair.fringe': 'A fringe', 'm.hair.tuft': 'A tuft', 'm.hair.leaf': 'A leaf', 'm.hair.none': 'None', 'm.hair.color': 'Color of the hair', 'm.hair.size': 'Size of the hair',
    'm.eyes': 'Eyes', 'm.eyes.bead': 'Round', 'm.eyes.oval': 'Oval', 'm.eyes.bright': 'Colored', 'm.eyes.color': 'Color of the eyes', 'm.eyes.size': 'Size of the eyes', 'm.nose': 'Nose', 'm.cheeks': 'Cheeks', 'm.strength': 'Blush',
    'm.ears': 'Ears', 'm.ears.none': 'Hidden', 'm.ears.round': 'Round', 'm.ears.pointed': 'Pointed', 'm.ears.long': 'Long', 'm.ears.floppy': 'Floppy', 'm.ears.size': 'Size of the ears', 'm.tail': 'Tail', 'm.tail.none': 'None', 'm.tail.puff': 'A puff', 'm.tail.bushy': 'Bushy',
    'm.try': 'Try it now', 'm.chute': 'Parachute, for when it falls from high up', 'm.colors': 'Colors',
    'm.outfits': 'Ready-made outfits', 'm.pieces': 'Piece by piece', 'm.usual': 'Usual color',
    'm.where': 'Where it lives', 'm.anywhere': 'All screens', 'm.high': 'Size', 'm.high.note': 'Its height in pixels', 'm.activity': 'How lively', 'm.activity.note': '0 is very calm, 100 is hardly ever still', 'm.sound': 'Small sounds', 'm.volume': 'Its volume', 'm.does': 'What it does by itself',
    'm.does.walk': 'Walks', 'm.does.climb': 'Climbs onto windows', 'm.does.sleep': 'Sleeps when it is tired', 'm.does.dream': 'Dreams while it sleeps', 'm.does.dance': 'Dances to songs', 'm.does.watch': 'Its eyes follow the pointer', 'm.does.knock': 'Knocks on the screen at a notification', 'm.does.remind': 'Tells you of prayers and the battery', 'm.does.peek': 'Peeks in during games', 'm.does.paper': 'Plays with paper', 'm.does.tricks': 'Somersaults and stunts, not all of them work', 'm.does.slip': 'Slips now and then, or its parachute closes', 'm.does.think': 'Shows its thoughts above it',
    'm.foot': 'Drag it with the mouse to carry and to throw it, and right-click it to feed it. It leaves the screen when a game or a film begins. Of notifications it knows only that one has come.',
  },
};
const FRIEND_ICON = {
  mishmish: '<path d="M12 5.200c4.800 0 8 3.300 8 7.900 0 4.400-3.200 7.200-8 7.200s-8-2.800-8-7.200c0-4.600 3.200-7.900 8-7.900zM12 5.200c-.3-1.700.9-2.900 2.300-2.500 1.200.4 1.100 1.900 0 1.900"/><path d="M9 12.300v1M15 12.300v1M10.500 15.800c.9.800 2.100.8 3 0"/>',
  'm.look': '<circle cx="12" cy="12" r="8.500"/><path d="M9 10v1M15 10v1M8.800 14.300c1.800 1.900 4.600 1.900 6.400 0"/>',
  'm.clothes': '<path d="M8.500 4.500 4 7.500l1.500 4L8 10.500V19.500h8v-9l2.500 1 1.500-4-4.500-3c-.8 1.500-2 2.200-3.500 2.200S9.300 6 8.500 4.500z"/>',
  'm.does': '<path d="M5 19.500c0-5 3-6 7-6s7-3 7-8M15.500 8.500 19 5l3 3.500"/><circle cx="5" cy="19.500" r="1"/>',
};
/// Ready-made ones: what each leaves out is as at first.
const FRIEND_LOOKS = [
  ['المعتاد', 'The usual one', {}],
  ['كراميل', 'Caramel', { fur: { color: '#E2CBAA', second: '#F6E8D2', length: 30, belly: false }, skin: '#F3D9B8', hair: { style: 'none' }, nose: { on: false }, eyes: { shape: 'bead', color: '#2E2522' } }],
  ['ورقة', 'Leaf', { fur: { color: '#EDAA7C', second: '#FBDDBD', length: 55, belly: false }, hair: { style: 'leaf', color: '#7DB35A' } }],
  ['دبدوب', 'Bear', { fur: { color: '#C99A66', second: '#F0DBB8', belly: true, length: 45 }, skin: '#F2D3AC', hair: { style: 'tuft' }, ears: { shape: 'round', size: 110 }, eyes: { shape: 'bead', color: '#3A2A20' } }],
  ['بسبوس', 'Kitty', { fur: { color: '#F0C98F', second: '#FFF1DA', belly: true, length: 50 }, skin: '#FBE3C4', hair: { style: 'wave' }, ears: { shape: 'pointed' }, tail: 'bushy', eyes: { shape: 'bright', color: '#6E9A4A' } }],
  ['أرنوب', 'Bunny', { fur: { color: '#F3E9DC', second: '#F7C9C2', length: 45, belly: false }, skin: '#FBE0CF', hair: { style: 'none' }, ears: { shape: 'long' }, tail: 'puff', eyes: { shape: 'oval', color: '#3B2B2B' } }],
  ['بندق', 'Hazel', { fur: { color: '#A97952', second: '#E9CDA8', length: 60, belly: false }, skin: '#EFCDA5', hair: { style: 'fringe' }, ears: { shape: 'floppy' }, tail: 'puff', eyes: { shape: 'bead', color: '#33231B' } }],
  ['غيمة', 'Cloud', { fur: { color: '#F5EFE6', second: '#FFFFFF', length: 100, belly: false }, skin: '#F6D8BE', hair: { style: 'curl' }, eyes: { shape: 'bead', color: '#3A3030' } }],
  ['ثعلوب', 'Foxy', { fur: { color: '#C4754A', second: '#F8E2C4', belly: true, length: 60 }, skin: '#F8DDBC', hair: { style: 'tuft' }, ears: { shape: 'pointed', size: 80 }, tail: 'bushy', eyes: { shape: 'oval', color: '#33221A' } }],
  ['ثلج', 'Snow', { fur: { color: '#B9CBD8', second: '#EEF5F9', belly: true, length: 80 }, skin: '#F1DCCB', hair: { style: 'wave' }, ears: { shape: 'round', size: 80 }, eyes: { shape: 'bright', color: '#4C86B8' } }],
  ['ليلك', 'Lilac', { fur: { color: '#CDB6DE', second: '#F3E6F8', length: 55, belly: false }, skin: '#F8DDD0', hair: { style: 'curl' }, ears: { shape: 'floppy', size: 80 }, eyes: { shape: 'bright', color: '#8A5FB0' } }],
];
const FUR_SHADES = ['#EDAA7C', '#E2CBAA', '#C99A66', '#A97952', '#F5EFE6', '#B9CBD8', '#CDB6DE'], SKIN_SHADES = ['#F4CFA8', '#FBE3C4', '#EFCDA5', '#D9A57C'], EYE_SHADES = ['#6B4030', '#2E2522', '#4C86B8', '#6E9A4A', '#8A5FB0'];
const FRIEND_TABS = ['look', 'clothes', 'does'];
let friendTab = 'look', friendPiece = 'hat', friendNow = null;
/// What there is to wear, each kind with its usual colors, and whole outfits:
/// both as the library has them.
let wardrobe = null;

const over = (a, b) => { for (const k in b) a[k] && typeof a[k] === 'object' ? over(a[k], b[k]) : a[k] = b[k]; return a; };
/// A ready-made look, in the clothes it wears now.
const friendLook = (some, clothes) => Object.assign(over(copy(D.mishmish.look), some), { clothes: copy(clothes) });

/// Pictures of it, drawn by the program itself. What is asked for at once is
/// drawn together, a few dozen at a time: that is much faster.
const friendPictures = new Map();
let friendLine = Promise.resolve(), friendWaits = [];
function friendPicture(look, wide, high, falling = false) {
  const size = JSON.stringify([wide, high, falling]), key = size + JSON.stringify(look);
  if (!friendPictures.has(key)) {
    if (friendPictures.size > 500) { const [old, url] = friendPictures.entries().next().value; friendPictures.delete(old); url.then(URL.revokeObjectURL); }
    if (!friendWaits.length) setTimeout(friendAll);
    friendPictures.set(key, new Promise(done => friendWaits.push({ size, look: copy(look), done })));
  }
  return friendPictures.get(key);
}
function friendAll() {
  const waits = friendWaits; friendWaits = [];
  for (const size of new Set(waits.map(w => w.size))) {
    const same = waits.filter(w => w.size === size), [width, height, falling] = JSON.parse(size);
    for (let i = 0; i < same.length; i += 24) {
      const some = same.slice(i, i + 24);
      friendLine = friendLine.then(() => invoke('friend_pictures', { looks: some.map(w => w.look), width, height, falling })).then(all => {
        // Each has its length before it.
        const bytes = new Uint8Array(all), view = new DataView(bytes.buffer, bytes.byteOffset);
        let at = 0;
        for (const { done } of some) {
          const long = at + 4 <= bytes.length ? view.getUint32(at, true) : 0;
          done(long ? URL.createObjectURL(new Blob([bytes.subarray(at + 4, at + 4 + long)], { type: 'image/png' })) : '');
          at += 4 + long;
        }
      }).catch(() => some.forEach(w => w.done('')));
    }
  }
}
/// The large picture follows what is chosen, but only the last of many.
let friendAsked;
function friendDraw(now) {
  clearTimeout(friendAsked);
  friendAsked = setTimeout(async () => {
    const look = copy(S.mishmish.look), url = await friendPicture(look, 340, 380), img = $('#friend-now');
    if (img && url && JSON.stringify(look) === JSON.stringify(S.mishmish.look)) img.src = url;
  }, now ? 0 : 90);
}

/// A part of its settings by its name, such as "look.fur.color".
function friendSet(path) {
  const keys = path.split('.'), last = keys.pop(), of = () => keys.reduce((o, k) => o[k], S.mishmish);
  return [() => of()[last], v => { of()[last] = v; if (keys[0] === 'look') friendDraw(); }];
}
const fNote = k => T[S.lang]?.[k + '.note'] ?? '';
const fRow = (k, ...controls) => row(t('m.' + k), fNote('m.' + k), ...controls);
const fNumber = (k, path, min, max) => fRow(k, number(min, max, ...friendSet(path), t('m.' + k)));
const fFlip = (k, path) => fRow(k, toggle(...friendSet(path), t('m.' + k)));
/// With `auto`, the first is no color: it follows from that one.
const fColor = (k, path, list, auto) => shades(auto ? ['', ...list] : list, ...friendSet(path), t('m.' + k), { '': ['auto', t('m.auto'), auto] });
function fKind(k, path, values) {
  const [get, set] = friendSet(path), words = values.map(v => [v, t(v === 'none' && !T.en[`m.${k}.none`] ? 'm.none' : `m.${k}.${v}`)]);
  return values.length > 4 ? select(words, get, v => { set(v); again(friendBody); }, t('m.' + k)) : seg(words, get, v => { set(v); again(friendBody); });
}
/// A length of time, one of these: in seconds, or in so many of them.
const fTime = secs => !secs ? t('m.until') : secs < 60 ? t('m.secs', secs) : secs < 3600 ? t('m.mins', secs / 60) : secs % 86400 ? t('m.hours', secs / 3600) : t('m.days', secs / 86400);
function fLong(k, path, all, of = 1, never) {
  const [get, set] = friendSet(path), some = all.includes(get()) ? all : [get(), ...all];
  return fRow(k, select(some.map(n => [String(n), n || !never ? fTime(n * of) : t(never)]), () => String(get()), v => set(+v), t('m.' + k)));
}
/// The kinds of what it writes: any of them, but at least one.
function fKinds() {
  const of = () => S.mishmish.notes.kinds, box = h('div', { className: 'friend-kinds' });
  box.append(...['verse', 'hadith', 'prayer', 'wisdom', 'proverb'].map(k => {
    const el = h('button', { className: 'friend-piece' + (of()[k] ? ' on' : ''), ariaPressed: of()[k], textContent: t('m.kind.' + k), onclick: () => {
      if (of()[k] && Object.values(of()).filter(Boolean).length < 2) return toast(t('m.kind.one'));
      of()[k] = !of()[k];
      el.classList.toggle('on', of()[k]);
      el.ariaPressed = of()[k];
      changed(true);
    } });
    return el;
  }));
  return box;
}
const fRows = (...kids) => rows('mishmish', ...kids);

/// One to choose, with its picture.
function friendCard(look, on, name, use, falling) {
  const img = h('img', { alt: '', draggable: false });
  friendPicture(look, 150, 168, falling).then(url => { if (url) img.src = url; });
  return h('button', { className: 'pick friend-look' + (on ? ' on' : ''), ariaPressed: on, onclick: () => { use(); friendDraw(); changed(true); again(friendBody); } }, img, h('b', { textContent: name }));
}

const friendTabs = {
  look() {
    const l = S.mishmish.look, same = look => JSON.stringify({ ...look, clothes: 0 }) === JSON.stringify({ ...S.mishmish.look, clothes: 0 });
    const cards = FRIEND_LOOKS.map(([ar, en, some]) => friendCard(friendLook(some, D.mishmish.look.clothes), same(friendLook(some, l.clothes)), S.lang === 'en' ? en : ar, () => S.mishmish.look = friendLook(some, S.mishmish.look.clothes)));
    return [group('m.ready'), h('div', { className: 'picks friend-looks', 'data-rows': 'mishmish' }, ...cards), group('m.fine'),
      fRows(fRow('fur', fColor('fur', 'look.fur.color', FUR_SHADES)), fRow('fur.second', fColor('fur.second', 'look.fur.second', ['#FFF8EE', '#F6E8D2', '#E9CDA8', '#F7C9C2'])), fFlip('belly', 'look.fur.belly'), fNumber('length', 'look.fur.length', 0, 100),
        fRow('skin', fColor('skin', 'look.skin', SKIN_SHADES)), fRow('hands', fColor('hands', 'look.hands', SKIN_SHADES, l.skin)), fRow('feet', fColor('feet', 'look.feet', SKIN_SHADES, l.skin))),
      fRows(fRow('hair', fKind('hair', 'look.hair.style', ['curl', 'wave', 'fringe', 'tuft', 'leaf', 'none'])), l.hair.style !== 'none' ? fRow('hair.color', fColor('hair.color', 'look.hair.color', ['#7DB35A', '#A97952', '#FFF8EE'], l.fur.color)) : null, l.hair.style !== 'none' ? fNumber('hair.size', 'look.hair.size', 50, 160) : null),
      fRows(fRow('eyes', fKind('eyes', 'look.eyes.shape', ['bead', 'oval', 'bright'])), fRow('eyes.color', fColor('eyes.color', 'look.eyes.color', EYE_SHADES)), fNumber('eyes.size', 'look.eyes.size', 60, 150),
        fRow('nose', fColor('nose', 'look.nose.color', ['#C67F62', '#4A3A34']), toggle(...friendSet('look.nose.on'), t('m.nose'))), fRow('cheeks', fColor('cheeks', 'look.cheeks.color', ['#F58F7C', '#F2A7B8']), toggle(...friendSet('look.cheeks.on'), t('m.cheeks'))), fNumber('strength', 'look.cheeks.strength', 0, 100)),
      fRows(fRow('ears', fKind('ears', 'look.ears.shape', ['none', 'round', 'pointed', 'long', 'floppy'])), l.ears.shape !== 'none' ? fNumber('ears.size', 'look.ears.size', 50, 160) : null, fRow('tail', fKind('tail', 'look.tail', ['none', 'puff', 'bushy'])))];
  },
  clothes() {
    if (!wardrobe) { invoke('friend_wardrobe').then(all => { wardrobe = all; friendBody(); }).catch(fail); return []; }
    const l = S.mishmish.look, word = names => names[S.lang === 'en' ? 1 : 0], none = { kind: 'none', color: '', second: '' };
    const same = c => JSON.stringify(wardrobe.pieces.map(({ key }) => c[key].kind === 'none' ? key : [key, c[key].kind, c[key].color, c[key].second]));
    // What carries it down is no part of an outfit.
    const dressed = clothes => ({ ...copy(clothes), chute: copy(l.clothes.chute) });
    const outfits = wardrobe.outfits.map(o => friendCard({ ...copy(l), clothes: o.clothes }, same(dressed(o.clothes)) === same(l.clothes), word(o.names), () => S.mishmish.look.clothes = dressed(o.clothes)));
    // All there is of one piece, each kind alone on it, and its colors.
    const piece = ({ key, names, none: without, kinds }) => {
      const now = l.clothes[key], model = kinds.find(m => m.key === now.kind), put = more => { Object.assign(S.mishmish.look.clothes[key], more); friendDraw(); };
      const alone = kind => ({ ...copy(l), clothes: { ...copy(D.mishmish.look.clothes), [key]: { ...none, kind } } });
      const card = (kind, name) => friendCard(alone(kind), kind === now.kind, name, () => Object.assign(S.mishmish.look.clothes[key], none, { kind }), key === 'chute' && kind !== 'none');
      const swatch = (part, name) => {
        const el = color(() => now[part] || model[part], v => { put({ [part]: v }); back.hidden = false; }, `${word(names)}: ${t(name)}`);
        el.title = t(name);
        return el;
      };
      const back = h('button', { className: 'ghost', textContent: t('m.usual'), hidden: !now.color && !now.second, onclick: () => { put({ color: '', second: '' }); changed(true); again(friendBody); } });
      return [h('div', { className: 'picks friend-looks', 'data-rows': 'mishmish', 'data-piece': key }, card('none', word(without)), ...kinds.map(m => card(m.key, word(m.names)))),
        model ? fRows(row(t('m.colors') + ': ' + word(model.names), '', back, swatch('color', 'm.color'), model.second ? swatch('second', 'm.second') : '')) : null];
    };
    const chute = wardrobe.pieces.find(p => p.key === 'chute'), others = wardrobe.pieces.filter(p => p !== chute), open = others.find(p => p.key === friendPiece) ?? others[0];
    const chips = others.map(p => h('button', { className: 'friend-piece' + (p === open ? ' on' : '') + (l.clothes[p.key].kind === 'none' ? '' : ' worn'), value: p.key, ariaPressed: p === open, textContent: word(p.names), onclick: () => { friendPiece = p.key; again(friendBody); } }));
    return [group('m.outfits'), h('div', { className: 'picks friend-looks', 'data-rows': 'mishmish', 'data-piece': 'outfits' }, ...outfits),
      group('m.pieces'), h('div', { className: 'friend-pieces', 'data-rows': 'mishmish' }, ...chips), ...piece(open), ...(chute ? [group('m.chute'), ...piece(chute), h('button', { className: 'ghost friend-try', textContent: t('m.try'), disabled: !S.mishmish.on, onclick: () => invoke('friend_do', { event: { kind: 'dive' } }).catch(fail) })] : [])];
  },
  does() {
    const where = [['', t('m.anywhere')], ['main', t('mo.primary')], ...screens.filter(s => !s.primary).map(s => [s.name, named(s)])];
    const [get, set] = friendSet('sound'), [may, let_] = friendSet('does.note');
    return [fRows(screens.length > 1 ? fRow('where', seg(where, ...friendSet('screen'))) : null, fNumber('high', 'size', 60, 300), fNumber('activity', 'activity', 0, 100),
      fRow('sound', toggle(get, v => { set(v); again(friendBody); }, t('m.sound'))), get() ? fNumber('volume', 'volume', 0, 100) : null),
      group('m.own'), fRows(fRow('pen', h('button', { className: 'ghost', textContent: t('m.pen.do'), disabled: !S.mishmish.on, onclick: () => invoke('friend_do', { event: { kind: 'write' } }).catch(fail) })),
        fLong('own.stays', 'notes.own', [900, 1800, 3600, 10800, 21600, 43200, 86400, 259200, 604800, 0], 1, 'm.never')),
      group('m.notes'), fRows(fRow('note', toggle(may, v => { let_(v); again(friendBody); }, t('m.note'))), may() ? fLong('stays', 'notes.stays', [15, 30, 60, 120, 180, 300, 600, 1800, 3600, 0]) : null, may() ? fLong('every', 'notes.every', [10, 20, 30, 60, 120, 180, 360, 720, 1440], 60) : null,
        may() ? fRow('kinds', fKinds()) : null),
      group('m.does'), h('div', { className: 'rows two', 'data-rows': 'mishmish' }, ...['walk', 'climb', 'sleep', 'dream', 'dance', 'watch', 'knock', 'remind', 'bring', 'peek', 'think', 'paper', 'tricks', 'slip'].map(k => fFlip('does.' + k, 'does.' + k)))];
  },
};
function friendBody() {
  const box = $('#friend-body');
  if (!box) return;
  document.querySelectorAll('#mishmish .tab').forEach(b => { b.classList.toggle('on', b.value === friendTab); b.ariaSelected = b.value === friendTab; });
  box.replaceChildren(...friendTabs[friendTab]().filter(Boolean));
  live();
}

/// How it is, asked for while someone looks at its page.
async function friendAsk() {
  if (!S || page !== 'mishmish' || document.hidden) return;
  const now = S.mishmish.on ? await invoke('friend_state').catch(() => null) : null;
  friendNow = now?.needs ? now : null;
  friendFeels();
}
setInterval(friendAsk, 1500);
function friendFeels() {
  const n = friendNow;
  if (!$('#friend-doing')) return;
  $('#friend-doing').textContent = n ? `${t('m.do.' + n.doing)} · ${t('m.age', n.age)}${n.old >= .7 ? ' · ' + t('m.old') : ''}` : t(S.mishmish.on ? 'st.starting' : 'm.away');
  for (const k of ['food', 'energy', 'clean', 'short', 'joy']) {
    const now = Math.round((k === 'short' ? 1 - (n?.hair ?? 1) : n?.needs[k] ?? 0) * 100), el = $(`[data-need=${k}]`);
    $('.now', el).setAttribute('stroke-dasharray', now + ' 200'); $('b', el).textContent = n ? '\u200e' + now + '%' : ''; el.classList.toggle('low', !!n && now < 25);
  }
  const sleeps = n?.doing === 'sleep' || n?.doing === 'bed', bed = $('#friend-bed');
  bed.value = sleeps ? 'wake' : 'sleep'; bed.innerHTML = pcIcon(sleeps ? 'sunny' : 'sleep') + `<span>${t('m.' + bed.value)}</span>`;
}

/// Its new name, wherever the window says it.
function friendNamed() {
  for (const el of [$('#nav [value=mishmish] span'), $('#mishmish .page-head h2'), $('#mishmish .master b'), $('#title'), $('#parts [data-on=mishmish] b')]) if (el) el.textContent = t('mishmish');
  document.querySelectorAll('.mod[data-on=mishmish] input, #mishmish .master input').forEach(el => { el.ariaLabel = t('mishmish'); });
}
/// Back to its first day: that has to be pressed twice.
function friendAnew() {
  const b = h('button', { id: 'friend-anew', className: 'ghost', textContent: t('m.anew'), title: t('m.anew.note'), 'data-rows': 'mishmish', onclick: () => {
    clearTimeout(friendAnew.t);
    const sure = b.classList.toggle('sure');
    b.textContent = t(sure ? 'sure' : 'm.anew');
    if (sure) friendAnew.t = setTimeout(() => { b.classList.remove('sure'); b.textContent = t('m.anew'); }, 4000);
    else invoke('friend_do', { event: { kind: 'anew' } }).then(() => { toast(t('m.anew.done')); setTimeout(friendAsk, 300); }).catch(fail);
  } });
  return b;
}

function friendPage() {
  const m = S.mishmish, tell = event => invoke('friend_do', { event }).then(() => setTimeout(friendAsk, 300)).catch(fail);
  const act = (text, event, more = {}, sign) => h('button', { className: 'ghost', ...sign ? { html: pcIcon(sign) + `<span>${text}</span>` } : { textContent: text }, onclick: () => tell(event), ...more });
  const top = master('mishmish', 'mishmish', 'mishmish', t('mishmish'), '', () => setTimeout(friendAsk, 900));
  $('.switch', top).before(act(t('m.call'), { kind: 'call' }, { 'data-rows': 'mishmish' }));
  const name = h('input', { className: 'friend-name', type: 'text', maxLength: 24, spellcheck: false, value: m.name, placeholder: FRIEND_TEXT[S.lang === 'en' ? 'en' : 'ar'].mishmish, ariaLabel: t('m.name'), title: t('m.name'), onchange: () => { S.mishmish.name = name.value.trim(); changed(true); friendNamed(); } });
  setTimeout(() => { friendBody(); friendDraw(true); friendFeels(); });
  return [
    head('mishmish', () => S.mishmish = { ...copy(D.mishmish), on: m.on, name: m.name }),
    top,
    h('div', { className: 'friend' },
      h('div', { className: 'friend-room' }, h('img', { id: 'friend-now', alt: '', draggable: false })),
      h('div', { className: 'friend-side' }, h('div', { className: 'friend-head' }, name, friendAnew()), h('p', { id: 'friend-doing', className: 'muted' }),
        h('div', { className: 'needs' }, ...['food', 'energy', 'clean', 'short', 'joy'].map(k => h('div', { 'data-need': k }, h('div', { className: 'ring', html: `<svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="28"/><circle class="now" cx="32" cy="32" r="28" pathLength="100" stroke-dasharray="0 200"/></svg>${pcIcon({ food: 'bowl', energy: 'charge', clean: 'drop', short: 'scissors', joy: 'heart' }[k])}` }), h('div', {}, h('b'), h('span', { textContent: t('m.' + k) }))))),
        h('div', { className: 'cares', 'data-rows': 'mishmish' }, h('span', { className: 'muted', textContent: t('m.feed') }), ...['apricot', 'cookie', 'milk', 'candy'].map(food => act(t('m.feed.' + food), { kind: 'feed', food }, {}, food))),
        h('div', { className: 'cares', 'data-rows': 'mishmish' }, act(t('m.wash'), { kind: 'wash' }, {}, 'bath'), act(t('m.cut'), { kind: 'cut' }, {}, 'scissors'), act(t('m.play'), { kind: 'play' }, {}, 'ball'), act(t('m.papers'), { kind: 'papers' }, {}, 'plane'), act(t('m.write'), { kind: 'note' }, {}, 'memo'), h('button', { id: 'friend-bed', className: 'ghost', value: 'sleep', textContent: t('m.sleep'), onclick: e => tell({ kind: e.target.value }) })))),
    h('div', { className: 'tabs', role: 'tablist' }, ...FRIEND_TABS.map(k => h('button', { className: 'tab', role: 'tab', value: k, html: icon('m.' + k) + `<span>${t('m.tab.' + k)}</span>`, onclick: () => { friendTab = k; friendBody(); } }))),
    h('div', { id: 'friend-body', className: 'stack' }),
    h('p', { className: 'foot-note', textContent: t('m.foot') }),
  ];
}
