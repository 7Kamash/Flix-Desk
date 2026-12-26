// The page of Notchi: a picture of it as it will be, and below it a tab for
// each thing that can be set. Used by app.js.
const NOTCH_TEXT = {
  ar: {
    notch: 'نوتشي', 'notch.lead': 'شكل صغير في أعلى وسط الشاشة، عيناه تتبعان الماوس. قرّب الماوس ليفتح صفحاته.',
    'o.show': 'افتحها في نوتشي', 'o.back': 'أعد هذا القسم إلى الأصل',
    'o.place': 'المكان والفتح', 'o.look': 'الشكل', 'o.small': 'عندما يكون مغلقًا', 'o.pages': 'الصفحات', 'o.notice': 'التنبيهات', 'o.keys': 'الاختصارات',
    'o.dhikr': 'أذكار واستغفار', 'dhikr.on': 'أظهر الأذكار في نوتشي', 'dhikr.on.': 'نص قصير يظهر فيه من وقت لآخر، بدون صوت', 'dhikr.gap': 'يظهر كل', 'dhikr.seconds': 'مدة بقائه بالثواني', 'dhikr.forgive': 'استغفار', 'dhikr.forgive.': 'أستغفر الله وأتوب إليه…', 'dhikr.praise': 'تسبيح وذكر', 'dhikr.praise.': 'سبحان الله وبحمده…', 'dhikr.salat': 'الصلاة على النبي ﷺ', 'dhikr.own': 'أذكار تكتبها أنت', 'dhikr.own.': 'واحد في كل سطر',
    'o.home': 'الرئيسية', 'o.music': 'الموسيقى', 'o.timer': 'المؤقت', 'o.water': 'الماء', 'o.shelf': 'الرف', 'o.tasks': 'المهام', 'o.calendar': 'التقويم', 'o.prayers': 'الصلاة', 'o.control': 'التحكم', 'o.remind': 'التذكير', 'o.weather': 'الطقس', 'o.notes': 'الإشعارات',
    'v.none': 'فارغ', 'v.auto': 'تلقائي', 'v.min': '{0} د', 'v.sec10': '{0} ثوانٍ', 'v.sec': '{0} ثانية', 'v.min1': 'دقيقة', 'v.min10': '{0} دقائق', 'v.min15': '{0} دقيقة', 'v.off': 'مطفأ',
    monitor_: 'على أي شاشة', open_: 'طريقة الفتح', 'open_.': 'عند اقتراب الماوس، أو بضغطة', 'open.hover': 'بالماوس', 'open.click': 'بضغطة',
    'place.x': 'مكانه', 'place.x.': 'اضغط مطوّلًا على مكان فارغ فيه واسحبه يمينًا أو يسارًا', 'place.x.do': 'أعده إلى الوسط', 'place.locked': 'اقفل مكانه', 'place.locked.': 'لا يتحرك بالخطأ',
    'place.last': 'يفتح على آخر صفحة', 'place.last.': 'بدل العودة إلى أول صفحة بعد دقيقة', 'place.stay': 'يبقى مفتوحًا', 'place.stay.': 'لا يُغلق عندما يبتعد الماوس. ويوجد زر دبوس بجانب اسم الصفحة',
    'place.icons': 'الأيقونات دائمًا', 'place.icons.': 'بدون هذا الخيار تظهر عندما تقف على النقاط في الأسفل', 'place.full': 'في الألعاب والأفلام', 'place.full.': 'إذا بقي صار خطًا رفيعًا، ويفتح للإشعارات والأذكار والصلاة ثم يعود خطًا', 'full.hide': 'يختفي', 'full.stay': 'يبقى خطًا',
    'place.thin': 'خط رفيع فوق النوافذ', 'place.thin.': 'عند تكبير نافذة يصبح خطًا صغيرًا، ويعود عند الاقتراب منه', 'place.hello': 'يلقي التحية', 'place.hello.': 'تحية صغيرة عند تشغيل البرنامج',
    'look.shape': 'الشكل', 'shape.edge': 'ملتصق', 'shape.edge.': 'خارج من حافة الشاشة', 'shape.float': 'عائم', 'shape.float.': 'أسفل الحافة بقليل',
    'look.color': 'اللون', 'look.color.': 'مع لون فاتح يصبح النص غامقًا تلقائيًا', 'look.fill': 'قوة اللون', 'look.fill.': '100 يعني لا يظهر شيء من خلفه', scale_: 'الحجم', 'scale_.': 'نسبة مئوية من الحجم العادي',
    'look.thick': 'سماكته وهو مغلق', 'look.more': 'اللون والحجم', 'look.gloss': 'لمعة زجاج', 'look.gloss.': 'ضوء خفيف بلون البرنامج من الزاوية، وحافة لامعة',
    'weather.effect': 'الطقس على نوتشي', 'weather.effect.': 'تسقط منه قطرات عندما تمطر، وندف عندما تثلج، وتمر تحته غيوم صغيرة حين يغيم، ويتوهج في اليوم المشمس', 'weather.snow': 'ثلج يتكدس على الشاشة', 'weather.snow.': 'حين يكون الطقس ثلجًا يتساقط من نوتشي ويتكدس على شريط المهام وفوق النوافذ وعلى ساعة سطح المكتب. دحرج منه كرة بالماوس فتكبر، وارمها، أو ضع كرة فوق كرة ليصير رجل ثلج', 'weather.every': 'يتغير العشوائي كل', 'every.0': 'وقت عشوائي', 'sky.clouds': 'غيوم', 'sky.random': 'عشوائي', 'weather.sky': 'التأثير', 'weather.sky.': 'تلقائي حسب مدينتك، أو ثابت كما تختار. درجة الحرارة والطقس المعروض يبقيان الحقيقيين', 'sky.auto': 'تلقائي', 'sky.rain': 'مطر', 'sky.snow': 'ثلج', 'sky.sun': 'شمس',
    'eyes.shape': 'شكل العيون', 'eyes.color': 'لون العيون', 'eyes.color.': 'الأول كما هي، والثاني لون البرنامج', 'eyes.auto': 'كما هي', 'e.pill': 'نوتشي', 'e.dots': 'نقاط', 'e.round': 'مدوّرة', 'e.shiny': 'لامعة', 'e.smile': 'سعيدة', 'e.cat': 'قطة', 'e.robot': 'روبوت', 'e.one': 'عين واحدة',
    border: 'الإطار المتحرك', border_: 'يعمل', 'border_.': 'ضوء يتحرك على حافة نوتشي. أي تغيير هنا تراه عليه فورًا', 'b.spin': 'يدور', 'b.twin': 'ضوءان يدوران', 'b.pulse': 'ينبض', 'b.flash': 'يومض',
    'border.notice': 'عند وصول إشعار', 'border.notice.': 'ومع كل رسالة تظهر من نوتشي', 'border.music': 'مع الموسيقى', 'bm.play': 'طوال الأغنية', 'bm.start': 'عند بدايتها', 'bm.off': 'لا', 'border.color': 'لونه', 'border.color.': 'الأول هو لون البرنامج، ويتغيّر معه', 'border.speed': 'سرعته', 'bs.1': 'هادئ', 'bs.2': 'عادي', 'bs.3': 'سريع',
    eyes_: 'العيون', 'eyes_.': 'تتبع الماوس، وتفرح مع الموسيقى، وتنعس في الليل', 'look.quick': 'حركة سريعة', 'look.quick.': 'يُفتح ويُغلق أسرع',
    'small.sets': 'أشكال جاهزة', 'small.left': 'على اليسار', 'small.middle': 'في الوسط', 'small.right': 'على اليمين',
    's.none': 'فارغ', 's.eyes': 'العيون', 's.clock': 'الساعة', 's.date': 'التاريخ', 's.weather': 'الطقس', 's.prayer': 'الصلاة التالية', 's.battery': 'البطارية', 's.cpu': 'المعالج', 's.ram': 'الذاكرة', 's.tasks': 'المهام', 's.water': 'الماء',
    'small.when': 'ويتغيّر تلقائيًا', 'small.music': 'عند تشغيل الموسيقى', 'small.music.': 'صورة الأغنية وموجات الصوت', 'small.timer': 'عند تشغيل مؤقت', 'small.timer.': 'الوقت المتبقي', 'small.peek': 'إطلالة كل فترة', 'small.peek.': 'يعرض لثوانٍ التاريخ أو الطقس أو الصلاة أو المهام، كل مرة شيئًا',
    'small.foot': 'البطارية: بطارية اللابتوب، وإن لم توجد فالأقل بين الماوس ولوحة المفاتيح والسماعة.',
    'pages.foot': 'الترتيب هنا هو نفسه ترتيب الأيقونات داخل نوتشي، ويمكنك سحبها هناك أيضًا.', 'pages.up': 'إلى أعلى', 'pages.down': 'إلى أسفل',
    tell_: 'يخبرك', 'tell_.': 'رسائل صغيرة تظهر منه لثوانٍ', 'notice.seconds': 'مدة بقائها بالثواني', 'notice.calm': 'الوضع الهادئ', 'notice.calm.': 'بدون أي صوت أو رسالة منه',
    'notice.what': 'ماذا يعرض', 'notice.songs': 'أغنية جديدة', 'notice.sound': 'تغيير الصوت', 'notice.light': 'تغيير السطوع', 'notice.light.': 'في اللابتوب فقط', 'notice.headset': 'اتصال سماعة أو انفصالها', 'notice.net': 'انقطاع الإنترنت أو عودته', 'notice.power': 'الشاحن والبطارية المنخفضة', 'notice.caps': 'Caps Lock',
    'notice.news': 'إشعارات البرامج', 'notice.news.': 'أي إشعار جديد من ويندوز يظهر فيه أيضًا', 'notice.newsText': 'نص الإشعار', 'notice.newsText.': 'بدونه يظهر العنوان واسم البرنامج فقط', 'news.denied': 'لم يسمح ويندوز. يمكنك تغيير ذلك من إعدادات ويندوز، الخصوصية، الإشعارات',
    'notice.sounds': 'الصوت', 'notice.ring': 'النغمة', 'notice.ring.': 'للمؤقت والتذكير والماء', 'notice.volume': 'قوتها', try_: 'استمع إليها',
    'r.bells': 'أجراس', 'r.drop': 'نقطة', 'r.wood': 'خشب', 'r.soft': 'ناعمة', 'r.alarm': 'منبّه', 'r.none': 'بدون', 'r.falah': 'حي على الفلاح (الشيخ عز العوامي)', 'r.file': 'ملف من اختيارك',
    'music.lyrics': 'كلمات الأغنية', 'music.lyrics.': 'يُرسل اسم الأغنية والمغني إلى موقع lrclib.net لإيجاد الكلمات', 'music.line': 'عندما يكون مغلقًا أيضًا', 'music.line.': 'يظهر السطر الذي يُغنّى الآن في نوتشي الصغير', 'music.shift': 'توقيت الكلمات', 'music.shift.': 'زد إذا كانت الكلمات تتأخر، وأنقص إذا كانت تسبق. بأعشار الثانية',
    'music.pause': 'أوقفها عند انفصال السماعة', 'music.pause.': 'حتى لا يخرج الصوت فجأة من مكبر الصوت',
    'timer.focus': 'وقت التركيز', 'timer.short': 'راحة قصيرة', 'timer.long': 'راحة طويلة', 'timer.rounds': 'عدد المرات قبل الراحة الطويلة', 'timer.chain': 'المتابعة تلقائيًا', 'timer.chain.': 'عند انتهاء وقت يبدأ التالي بدون ضغطة', u_min: 'بالدقائق',
    'water.goal': 'هدفك اليومي', 'water.goal.': 'بالمليلتر. 2000 يعني لترين', 'water.glass': 'الكأس', 'water.glass.': 'كم مليلترًا يضيف الزر كل مرة', 'water.every': 'ذكّرني كل', 'water.from': 'من الساعة', 'water.to': 'إلى الساعة', 'water.from.': 'خارج هذا الوقت لا يذكّرك',
    'shelf.texts': 'احفظ النصوص التي أنسخها', 'shelf.texts.': 'تبقى في الذاكرة فقط وتُمحى عند إغلاق البرنامج. ولا يأخذ كلمات السر', 'shelf.files': 'احفظ الملفات التي أنسخها', 'shelf.most': 'أقصى عدد', 'shelf.keep': 'تبقى الملفات للمرة القادمة', 'shelf.keep.': 'يحفظ مكانها فقط، لا الملفات نفسها',
    'tasks.top': 'المهمة الجديدة', 'top.true': 'في البداية', 'top.false': 'في النهاية', 'tasks.done': 'المهام المنجزة', 'done.stay': 'تبقى', 'done.day': 'تختفي في اليوم التالي', 'done.now': 'تختفي فورًا',
    'calendar.week': 'أول أيام الأسبوع', 'week.auto': 'تلقائي', 'week.sat': 'السبت', 'week.sun': 'الأحد', 'week.mon': 'الاثنين', 'calendar.hijri': 'التاريخ الهجري', 'calendar.shift': 'تعديل الهجري', 'calendar.shift.': 'إذا كان بلدك متقدمًا أو متأخرًا يومًا',
    'prayer.view': 'شكل الصفحة', 'view.sky': 'قوس الشمس', 'view.cells': 'مربعات', 'prayer.before': 'نبّهني قبل الصلاة', 'prayer.count': 'عدّاد في آخر الدقائق', 'prayer.count.': 'يعرض في نوتشي الصغير كم بقي للصلاة', 'prayer.sound': 'صوت وقت الصلاة', 'prayer.sound.': 'تسجيل أو نغمة، أو ملف من اختيارك', 'prayer.stop': 'أوقفه', 'prayer.pick': 'اختر الملف', 'prayer.file': 'ملف صوت من جهازك', 'prayer.file.': 'أذان أو أي صوت تريده: mp3 أو m4a أو wav أو ogg أو flac', 'prayer.none': 'أزل الملف', 'prayer.try': 'جرّب التنبيه', 'prayer.try.': 'يعرض في نوتشي وإشعارات ويندوز ما سيحدث وقت الصلاة، مع الصوت', 'prayer.try.do': 'جرّب الآن', 'prayer.volume': 'قوة الصوت', 'prayer.pause': 'أوقف الموسيقى وقت الصلاة',
    'prayer.times': 'مواقيت الصلاة', 'prayer.times.': 'المدينة وطريقة الحساب وتعديل الدقائق في صفحة سطح المكتب، ونوتشي يتبعها', 'prayer.city': 'المدينة وطريقة الحساب', 'prayer.city.': 'في صفحة سطح المكتب', 'prayer.go': 'افتحها',
    'control.hidden': 'ماذا يظهر فيها', 'control.foot': 'النقر بالزر الأيمن على أي زر يفتح إعداداته في ويندوز. ما لا يوجد في جهازك لا يظهر.',
    'c.light': 'السطوع', 'c.sound': 'الصوت', 'c.airplane': 'وضع الطيران', 'c.wifi': 'Wi-Fi', 'c.bluetooth': 'بلوتوث', 'c.hotspot': 'نقطة اتصال', 'c.quiet': 'عدم الإزعاج', 'c.media': 'الموسيقى', 'c.lock': 'قفل الشاشة', 'c.capture': 'لقطة شاشة', 'c.power': 'سكون وإعادة تشغيل وإيقاف', 'c.settings': 'إعدادات ويندوز',
    'remind.how': 'متى يأتي التذكير الجديد', 'remind.how.': 'العشوائي يأتي في لحظة لا تتوقعها بين حدّين تختارهما، ثم في لحظة أخرى إن كان يتكرر', 'rh.false': 'بعد وقت ثابت', 'rh.true': 'في وقت عشوائي', 'remind.least': 'أقل مدة', 'remind.most': 'أطول مدة', 'remind.every': 'الوقت الأساسي للتذكير الجديد', 'remind.again': 'يتكرر', 'remind.again.': 'بدونه يذكّرك مرة واحدة ثم يختفي',
    'weather.fahrenheit': 'الحرارة', 'deg.false': 'مئوية', 'deg.true': 'فهرنهايت', 'weather.wind': 'الرياح', 'wind.km': 'كم/س', 'wind.ms': 'م/ث', 'wind.mph': 'ميل/س', 'weather.foot': 'الطقس من Open-Meteo، حسب المدينة في صفحة سطح المكتب.',
    'keys.open': 'افتح نوتشي أو أغلقه', 'keys.stay': 'ثبّته مفتوحًا', 'keys.shelf': 'الرف', 'keys.control': 'التحكم', 'keys.capture': 'لقطة شاشة', 'keys.set': 'حدد', 'keys.wait': 'اضغط الأزرار…', 'keys.taken': 'مستخدم في برنامج آخر، جرّب غيره', 'keys.foot': 'اضغط على الخانة ثم على الأزرار معًا، مثل Ctrl + Alt + N. زر Esc يلغي، و Backspace يمسح. وإذا ضغطت ولم يحدث شيء، فهذه الأزرار محجوزة لبرنامج آخر.',
  },
  en: {
    notch: 'Notchi', 'notch.lead': 'A small shape at the top of the screen whose eyes follow the pointer. Move the pointer to it and it opens on its pages.',
    'o.show': 'Open it in Notchi', 'o.back': 'Reset this part',
    'o.place': 'Place', 'o.look': 'Look', 'o.small': 'While closed', 'o.pages': 'Pages', 'o.notice': 'Notices', 'o.keys': 'Shortcuts',
    'o.dhikr': 'Dhikr', 'dhikr.on': 'Show dhikr in Notchi', 'dhikr.on.': 'A short text now and then, without a sound', 'dhikr.gap': 'Shows up every', 'dhikr.seconds': 'How many seconds it stays', 'dhikr.forgive': 'Asking for forgiveness', 'dhikr.forgive.': 'أستغفر الله وأتوب إليه…', 'dhikr.praise': 'Praise', 'dhikr.praise.': 'سبحان الله وبحمده…', 'dhikr.salat': 'Blessings on the Prophet ﷺ', 'dhikr.own': 'Your own', 'dhikr.own.': 'One in each line',
    'o.home': 'Home', 'o.music': 'Music', 'o.timer': 'Timer', 'o.water': 'Water', 'o.shelf': 'Shelf', 'o.tasks': 'Tasks', 'o.calendar': 'Calendar', 'o.prayers': 'Prayers', 'o.control': 'Controls', 'o.remind': 'Reminders', 'o.weather': 'Weather', 'o.notes': 'Notifications',
    'v.none': 'Empty', 'v.auto': 'Auto', 'v.min': '{0} min', 'v.sec10': '{0} seconds', 'v.sec': '{0} seconds', 'v.min1': 'A minute', 'v.min10': '{0} minutes', 'v.min15': '{0} minutes', 'v.off': 'Off',
    monitor_: 'On which screen', open_: 'How it opens', 'open_.': 'As soon as the pointer is there, or with a click', 'open.hover': 'Pointer', 'open.click': 'Click',
    'place.x': 'Where it is', 'place.x.': 'Press and hold a free part of it, then drag it left or right', 'place.x.do': 'Back to the middle', 'place.locked': 'Lock its place', 'place.locked.': "It can't be moved by accident",
    'place.last': 'Opens on the last page', 'place.last.': 'Instead of the first one after a minute', 'place.stay': 'Stays open', 'place.stay.': 'Also when the pointer leaves. There is a pin beside the name of the page',
    'place.icons': 'Always show the icons', 'place.icons.': 'Without this they come when you rest on the dots below', 'place.full': 'In games and films', 'place.full.': 'If it stays it is a thin line that opens for notices, dhikr and prayers, and closes again', 'full.hide': 'Hides', 'full.stay': 'Stays as a line',
    'place.thin': 'A thin line over windows', 'place.thin.': 'When a window is maximised it becomes a small line, until the pointer comes', 'place.hello': 'Says hello', 'place.hello.': 'A small greeting when the program starts',
    'look.shape': 'Shape', 'shape.edge': 'Attached', 'shape.edge.': 'Grows out of the edge', 'shape.float': 'Floating', 'shape.float.': 'A little below the edge',
    'look.color': 'Color', 'look.color.': 'On a light color the words become dark by themselves', 'look.fill': 'Color strength', 'look.fill.': 'At 100 nothing shows through', scale_: 'Size', 'scale_.': 'Percent of the normal size',
    'look.thick': 'Height while closed', 'look.more': 'Color and size', 'look.gloss': 'Glass shine', 'look.gloss.': 'A soft light in the color of the program from the corner, and an edge that catches it',
    'weather.effect': 'The weather on Notchi', 'weather.effect.': 'Drops fall from it when it rains, flakes when it snows, small clouds drift below it when it is cloudy, and on a sunny day it glows', 'weather.snow': 'Snow that piles up', 'weather.snow.': 'While the weather is snow, it falls from Notchi and piles up on the taskbar, the windows and the clock of the desktop. Roll a ball with the mouse and it grows; throw it, or put one on another for a snowman', 'weather.every': 'Random changes every', 'every.0': 'Now and then', 'sky.clouds': 'Clouds', 'sky.random': 'Random', 'weather.sky': 'Effect', 'weather.sky.': 'As in your city, or always the one you choose. The temperature and the weather that are shown stay the real ones', 'sky.auto': 'Automatic', 'sky.rain': 'Rain', 'sky.snow': 'Snow', 'sky.sun': 'Sun',
    'eyes.shape': 'Shape of the eyes', 'eyes.color': 'Color of the eyes', 'eyes.color.': 'The first one leaves them as they are, the second is the color of the program', 'eyes.auto': 'As they are', 'e.pill': 'Notchi', 'e.dots': 'Dots', 'e.round': 'Round', 'e.shiny': 'Shiny', 'e.smile': 'Smiling', 'e.cat': 'Cat', 'e.robot': 'Robot', 'e.one': 'One eye',
    border: 'Moving edge', border_: 'On', 'border_.': 'A light that moves along the edge of Notchi. Whatever you change here shows on it at once', 'b.spin': 'Runs around', 'b.twin': 'Two lights', 'b.pulse': 'Breathes', 'b.flash': 'Flashes',
    'border.notice': 'When a notification comes', 'border.notice.': 'And with each message that comes out of Notchi', 'border.music': 'With music', 'bm.play': 'The whole song', 'bm.start': 'When it starts', 'bm.off': 'No', 'border.color': 'Its color', 'border.color.': 'The first one is the color of the program and changes with it', 'border.speed': 'Its speed', 'bs.1': 'Calm', 'bs.2': 'Normal', 'bs.3': 'Fast',
    eyes_: 'Eyes', 'eyes_.': 'They follow the pointer, are glad with music and get tired at night', 'look.quick': 'Quick motion', 'look.quick.': 'Opens and closes faster',
    'small.sets': 'Ready-made', 'small.left': 'On the left', 'small.middle': 'In the middle', 'small.right': 'On the right',
    's.none': 'Empty', 's.eyes': 'Eyes', 's.clock': 'Clock', 's.date': 'Date', 's.weather': 'Weather', 's.prayer': 'Next prayer', 's.battery': 'Battery', 's.cpu': 'Processor', 's.ram': 'Memory', 's.tasks': 'Tasks', 's.water': 'Water',
    'small.when': 'Changes by itself', 'small.music': 'While music plays', 'small.music.': 'The cover and sound waves', 'small.timer': 'While a timer runs', 'small.timer.': 'The time that is left', 'small.peek': 'A glance now and then', 'small.peek.': 'Shows the date, the weather, a prayer or your tasks for some seconds, one at a time',
    'small.foot': "Battery: that of a laptop; without one, the emptiest of mouse, keyboard and headset.",
    'pages.foot': 'The icons in Notchi have the same order, and you can drag them there too.', 'pages.up': 'Up', 'pages.down': 'Down',
    tell_: 'Tells you', 'tell_.': 'Small messages that come out of it for some seconds', 'notice.seconds': 'How many seconds they stay', 'notice.calm': 'Quiet mode', 'notice.calm.': 'No sound and no message from it',
    'notice.what': 'What it shows', 'notice.songs': 'A new song', 'notice.sound': 'Volume changes', 'notice.light': 'Brightness changes', 'notice.light.': 'Only on a laptop', 'notice.headset': 'Headphones connected or gone', 'notice.net': 'Internet lost or back', 'notice.power': 'Charger and low battery', 'notice.caps': 'Caps Lock',
    'notice.news': 'Notifications of programs', 'notice.news.': "Each new Windows notification comes out of it too", 'notice.newsText': 'Their text', 'notice.newsText.': 'Without it only the title and the program', 'news.denied': "Windows didn't allow it. Change it in Windows' settings, Privacy, Notifications",
    'notice.sounds': 'Sound', 'notice.ring': 'Melody', 'notice.ring.': 'For timers, reminders and water', 'notice.volume': 'Its volume', try_: 'Listen',
    'r.bells': 'Bells', 'r.drop': 'Drop', 'r.wood': 'Wood', 'r.soft': 'Soft', 'r.alarm': 'Alarm', 'r.none': 'None', 'r.falah': 'Hayya ala al-falah (Sheikh Ezz Al-Awami)', 'r.file': 'Your own file',
    'music.lyrics': 'Lyrics', 'music.lyrics.': 'The song and its artist are sent to lrclib.net to find the words', 'music.line': 'While closed too', 'music.line.': 'The line that is sung now shows on the small shape', 'music.shift': 'Timing of the lyrics', 'music.shift.': 'More if they come late, less if they are early. In tenths of a second',
    'music.pause': 'Pause when headphones are gone', 'music.pause.': "So that the speakers don't start all of a sudden",
    'timer.focus': 'Time to focus', 'timer.short': 'Short break', 'timer.long': 'Long break', 'timer.rounds': 'Rounds before the long break', 'timer.chain': 'Goes on by itself', 'timer.chain.': 'When one time is over the next one starts without a press', u_min: 'In minutes',
    'water.goal': 'Your goal for a day', 'water.goal.': 'In ml. 2000 are two litres', 'water.glass': 'Your glass', 'water.glass.': 'How many ml the button adds', 'water.every': 'Remind me every', 'water.from': 'From', 'water.to': 'Until', 'water.from.': 'Outside of this it stays silent',
    'shelf.texts': 'Keep texts I copy', 'shelf.texts.': 'Only in memory; gone when the program ends. It leaves out passwords', 'shelf.files': 'Keep files I copy', 'shelf.most': 'At most', 'shelf.keep': 'Files stay for the next time', 'shelf.keep.': 'It only remembers where they are',
    'tasks.top': 'A new task goes', 'top.true': 'First', 'top.false': 'Last', 'tasks.done': 'Those that are done', 'done.stay': 'Stay', 'done.day': 'Go the next day', 'done.now': 'Go at once',
    'calendar.week': 'The week starts on', 'week.auto': 'Auto', 'week.sat': 'Saturday', 'week.sun': 'Sunday', 'week.mon': 'Monday', 'calendar.hijri': 'Hijri date', 'calendar.shift': 'Hijri correction', 'calendar.shift.': 'If your country is a day ahead or behind',
    'prayer.view': 'Look of the page', 'view.sky': 'Path of the sun', 'view.cells': 'Boxes', 'prayer.before': 'Tell me before a prayer', 'prayer.count': 'Countdown in the last minutes', 'prayer.count.': 'The small shape shows how long it is until the prayer', 'prayer.sound': 'Sound at a prayer', 'prayer.sound.': 'A recording, a melody, or a file of your own', 'prayer.stop': 'Stop', 'prayer.pick': 'Choose the file', 'prayer.file': 'A sound file of your own', 'prayer.file.': 'An adhan or any sound you like: mp3, m4a, wav, ogg or flac', 'prayer.none': 'Remove the file', 'prayer.try': 'Try the notice', 'prayer.try.': 'Shows in Notchi and in Windows notifications what happens at a prayer, with its sound', 'prayer.try.do': 'Try it now', 'prayer.volume': 'Its volume', 'prayer.pause': 'Pause the music at a prayer',
    'prayer.times': 'Prayer times', 'prayer.times.': 'The city, the calculation and your own minutes are on the Desktop page. Notchi follows them', 'prayer.city': 'City and calculation', 'prayer.city.': 'On the Desktop page', 'prayer.go': 'Open it',
    'control.hidden': 'What is on it', 'control.foot': "Right-click a tile to open its page in Windows' settings. What your computer doesn't have isn't shown.",
    'c.light': 'Brightness', 'c.sound': 'Sound', 'c.airplane': 'Airplane mode', 'c.wifi': 'Wi-Fi', 'c.bluetooth': 'Bluetooth', 'c.hotspot': 'Hotspot', 'c.quiet': 'Do not disturb', 'c.media': 'Music', 'c.lock': 'Lock the screen', 'c.capture': 'Screenshot', 'c.power': 'Sleep, restart and shut down', 'c.settings': "Windows' settings",
    'remind.how': 'When a new reminder comes', 'remind.how.': 'A random one comes at a moment you do not expect, between two times you choose, and then at another one if it repeats', 'rh.false': 'After a fixed time', 'rh.true': 'At a random time', 'remind.least': 'Shortest time', 'remind.most': 'Longest time', 'remind.every': 'Usual time of a new reminder', 'remind.again': 'Again and again', 'remind.again.': 'Without this it reminds you once and is gone',
    'weather.fahrenheit': 'Temperature', 'deg.false': 'Celsius', 'deg.true': 'Fahrenheit', 'weather.wind': 'Wind', 'wind.km': 'km/h', 'wind.ms': 'm/s', 'wind.mph': 'mph', 'weather.foot': 'The weather is from Open-Meteo, for the city on the Desktop page.',
    'keys.open': 'Open or close Notchi', 'keys.stay': 'Keep it open', 'keys.shelf': 'Shelf', 'keys.control': 'Controls', 'keys.capture': 'Screenshot', 'keys.set': 'Set', 'keys.wait': 'Press the keys…', 'keys.taken': 'Another program has it, try a different one', 'keys.foot': 'Click a box, then press the keys together, such as Ctrl + Alt + N. Esc cancels, Backspace clears. If nothing happens, another program has those keys.',
  },
};
// These names would clash with those of other pages.
for (const all of Object.values(NOTCH_TEXT)) for (const k of Object.keys(all)) if (!/^(notch|o\.)/.test(k)) { all['o.' + k] = all[k]; delete all[k]; }
const NOTCH_ICON = { notch: '<rect x="3" y="4.500" width="18" height="14.500" rx="2.500"/><path d="M8 4.500V6.300a2 2 0 0 0 2 2h4a2 2 0 0 0 2-2V4.500z" fill="currentColor"/>' };
const NOTCH_SHADES = ['#000000', '#16181d', '#16233a', '#2b2140', '#10302a', '#e9edf4'];
const NOTCH_EYES = ['pill', 'dots', 'round', 'shiny', 'smile', 'cat', 'robot', 'one'], NOTCH_EDGES = ['spin', 'twin', 'pulse', 'flash'];
const NOTCH_LIGHTS = ['', '#ff375f', '#ffd60a', '#30d158', '#64d2ff', '#bf5af2', '#ffffff'];
const NOTCH_TABS = { place: 'screen', look: 'look', small: 'strip', pages: 'pages', notice: 'remind', keys: 'keys', music: 'note', timer: 'timer', water: 'water', shelf: 'shelf', tasks: 'tasks', calendar: 'calendar', prayers: 'prayer', dhikr: 'moon', control: 'sliders', remind: 'alarm', weather: 'sky' };
const NOTCH_PAGES = { home: 'home', music: 'note', timer: 'timer', water: 'water', shelf: 'shelf', tasks: 'tasks', calendar: 'calendar', prayers: 'prayer', control: 'sliders', remind: 'alarm', weather: 'sky', notes: 'remind' };
const NOTCH_SLOTS = ['none', 'eyes', 'clock', 'date', 'weather', 'prayer', 'battery', 'cpu', 'ram', 'tasks', 'water'];
const NOTCH_SETS = [['none', 'eyes', 'none'], ['eyes', 'none', 'clock'], ['none', 'clock', 'none'], ['weather', 'eyes', 'clock'], ['date', 'eyes', 'clock'], ['battery', 'clock', 'prayer']];
let notchTab = 'place';

const ot = (k, v = '') => t('o.' + k).replace('{0}', v), noted = k => T[S.lang]?.[`o.${k}.`] ?? '';
/// A setting by its name, such as "look.fill": how to read and to write it.
function setting(path) {
  const keys = path.split('.'), last = keys.pop(), of = () => keys.reduce((o, k) => o[k], S.notch);
  return [() => of()[last], v => { of()[last] = v; notchSmall(); }];
}
const nFlip = (path, name = path) => row(ot(name), noted(name), toggle(...setting(path), ot(name)));
const nNumber = (path, min, max, note) => row(ot(path), note ?? noted(path), number(min, max, ...setting(path), ot(path)));
/// Choices beside each other; a value that isn't a word goes there and back as text.
function nChoice(path, values, words, name = path) {
  const [get, set] = setting(path), was = v => values.find(x => String(x) === String(v));
  return row(ot(name), noted(name), seg(values.map(v => [String(v), words(v)]), () => String(get()), v => set(was(v))));
}
const minutes = v => v ? ot('v.min', v) : ot('v.off');
const nPick = (path, values, words, ...more) => row(ot(path), noted(path), ...more, select([...new Set([...values, setting(path)[0]()])].map(v => [String(v), words(v)]), () => String(setting(path)[0]()), v => setting(path)[1](values.find(x => String(x) === v) ?? v), ot(path)));
/// Cards that show what they stand for.
function nCards(path, values, draw, cls) {
  const [get, set] = setting(path), cards = values.map(v => h('button', { className: 'pick', value: v, onclick: () => { set(v); mark(); changed(true); } }, ...draw(v)));
  const mark = () => cards.forEach(c => { c.classList.toggle('on', c.value === get()); c.ariaPressed = c.value === get(); });
  mark();
  return h('div', { className: 'picks ' + cls, 'data-rows': 'notch' }, ...cards);
}
const melody = (path, more, volume) => nPick(path, ['none', ...Object.keys(RINGS), ...more], v => ot('r.' + v), h('button', { className: 'ghost', textContent: ot('try_'), onclick: () => ring(setting(path)[0](), setting(volume)[0]()) }));
const within = (...kids) => rows('notch', ...kids);
const said = k => h('p', { className: 'foot-note', textContent: ot(k) });

const notchTabs = {
  place() {
    const where = SCREENS(), [get, set] = setting('monitor');
    return [within(screens.length > 1 ? row(ot('monitor_'), '', seg(where, get, set)) : null,
      nChoice('open', ['hover', 'click'], v => ot('open.' + v), 'open_'), nFlip('place.last'), nFlip('place.stay'), nFlip('place.icons'),
      row(ot('place.x'), noted('place.x'), h('button', { className: 'ghost', textContent: ot('place.x.do'), onclick: () => { S.notch.place.x = .5; changed(true); } })), nFlip('place.locked'),
      nChoice('place.full', ['hide', 'stay'], v => ot('full.' + v)), nFlip('place.thin'), nFlip('place.hello'))];
  },
  look() {
    return [nCards('look.shape', ['edge', 'float'], v => [h('i', { className: v }), h('b', { textContent: ot('shape.' + v) }), h('span', { textContent: noted('shape.' + v) })], 'two'),
      group('o.eyes.shape'), nCards('look.eyes', NOTCH_EYES, v => [h('div', { className: 'face', 'data-eyes': v, html: '<span class="eyes"><i></i><i></i></span>' }), h('b', { textContent: ot('e.' + v) })], 'four'), within(row(ot('eyes.color'), noted('eyes.color'), shades(['', 'app', ...NOTCH_LIGHTS.slice(1, -1)], ...setting('look.eyesColor'), ot('eyes.color'), { '': ['auto', ot('eyes.auto')], app: ['mine', t('q.mine')] })), nFlip('eyes', 'eyes_')),
      group('o.border'), nCards('border.shape', NOTCH_EDGES, v => [h('div', { className: 'edge-show ' + v }), h('b', { textContent: ot('b.' + v) })], 'four'),
      within(nFlip('border.on', 'border_'), nFlip('border.notice'), nChoice('border.music', ['play', 'start', 'off'], v => ot('bm.' + v)),
        row(ot('border.color'), noted('border.color'), shades(NOTCH_LIGHTS, ...setting('border.color'), ot('border.color'))), nChoice('border.speed', [1, 2, 3], v => ot('bs.' + v))),
      group('o.look.more'),
      within(row(ot('look.color'), noted('look.color'), shades(NOTCH_SHADES, ...setting('look.color'), ot('look.color'))), nNumber('look.fill', 30, 100), nFlip('look.gloss'),
        row(ot('scale_'), noted('scale_'), number(70, 160, ...setting('scale'), ot('scale_'))), nNumber('look.thick', 26, 56), nFlip('look.quick'))];
  },
  small() {
    const c = S.notch.small, now = () => [c.left, c.middle, c.right] + '';
    const cards = NOTCH_SETS.map(set => h('button', { className: 'pick', value: set, onclick: () => { [c.left, c.middle, c.right] = set; changed(true); notchBody(); } }, notchShape(set)));
    cards.forEach(b => b.classList.toggle('on', b.value === now()));
    return [group('o.small.sets'), h('div', { className: 'picks three', 'data-rows': 'notch' }, ...cards),
      within(...['left', 'middle', 'right'].map(k => nPick('small.' + k, NOTCH_SLOTS, v => ot('s.' + v)))),
      group('o.small.when'), within(nFlip('small.music'), nFlip('small.timer'), nPick('small.peek', [0, 1, 5, 15, 30, 60], minutes)), said('small.foot')];
  },
  pages() {
    const c = S.notch, all = [...new Set([...c.order, ...Object.keys(NOTCH_PAGES)])].filter(k => NOTCH_PAGES[k]);
    const move = (k, by) => { const i = all.indexOf(k); [all[i], all[i + by]] = [all[i + by], all[i]]; c.order = [...all]; changed(true); notchBody(); };
    const step = (k, by, name) => h('button', { className: 'step', title: ot('pages.' + name), ariaLabel: `${ot(k)}: ${ot('pages.' + name)}`, disabled: !all[all.indexOf(k) + by], html: pcIcon(name), onclick: () => move(k, by) });
    return [h('div', { className: 'rows two pages', 'data-rows': 'notch' }, ...all.map(k => {
      const r = row(ot(k), '', step(k, -1, 'up'), step(k, 1, 'down'), toggle(() => !c.hidden.includes(k), v => c.hidden = v ? c.hidden.filter(x => x !== k) : [...c.hidden, k], ot(k)));
      r.prepend(h('div', { className: 'mod-badge', html: pcIcon(NOTCH_PAGES[k]) }));
      return r;
    })), said('pages.foot')];
  },
  notice() {
    const [get, set] = setting('notice.news'), news = toggle(get, async v => {
      set(v);
      // Windows asks the person the first time.
      if (v && (await invoke('notes_list', { ask: true }))?.access !== 'allowed') { set(false); $('input', news).checked = false; changed(true); toast(ot('news.denied'), true); }
    }, ot('notice.news'));
    return [within(nFlip('tell', 'tell_'), nNumber('notice.seconds', 2, 12), nFlip('notice.calm')),
      group('o.notice.what'), h('div', { className: 'rows two', 'data-rows': 'notch' }, ...['songs', 'sound', 'headset', 'net', 'power', 'light', 'caps'].map(k => nFlip('notice.' + k))),
      within(row(ot('notice.news'), noted('notice.news'), news), nFlip('notice.newsText')),
      group('o.notice.sounds'), within(melody('notice.ring', [], 'notice.volume'), nNumber('notice.volume', 0, 100))];
  },
  keys: () => [within(...['open', 'stay', 'shelf', 'control', 'capture'].map(notchKey)), said('keys.foot')],
  music: () => [within(nFlip('music.lyrics'), nFlip('music.line'), nNumber('music.shift', -50, 50), nFlip('music.pause'), nFlip('small.music'), nFlip('notice.songs'))],
  timer: () => [within(...['focus', 'short', 'long'].map((k, i) => nNumber('timer.' + k, 1, [90, 30, 60][i], ot('u_min'))), nNumber('timer.rounds', 2, 8), nFlip('timer.chain'), nFlip('small.timer'))],
  water() {
    const hours = Array.from({ length: 25 }, (_, i) => i), text = v => String(v).padStart(2, '0') + ':00';
    return [within(nNumber('water.goal', 500, 5000), nNumber('water.glass', 50, 750), nPick('water.every', [0, 30, 45, 60, 90, 120, 180], minutes), nPick('water.from', hours, text), nPick('water.to', hours, text))];
  },
  shelf: () => [within(nFlip('shelf.texts'), nFlip('shelf.files'), nFlip('shelf.keep'), nNumber('shelf.most', 5, 100))],
  tasks: () => [within(nChoice('tasks.top', [true, false], v => ot('top.' + v)), nChoice('tasks.done', ['stay', 'day', 'now'], v => ot('done.' + v)))],
  calendar: () => [within(nChoice('calendar.week', ['auto', 'sat', 'sun', 'mon'], v => ot('week.' + v)), nFlip('calendar.hijri'), nChoice('calendar.shift', [-2, -1, 0, 1, 2], v => '\u200e' + (v > 0 ? '+' : '') + v))],
  prayers() {
    const name = () => S.notch.prayer.file.split('\\').pop();
    const sound = melody('prayer.sound', [...RECORDED, ...S.notch.prayer.file ? ['file'] : []], 'prayer.volume'), pick = $('select', sound), hear = $('button', sound);
    const follow = () => { heard?.pause(); heard = null; hear.hidden = pick.value === 'none'; hear.textContent = ot('try_'); };
    hear.onclick = () => {
      const { sound: kind, volume } = S.notch.prayer;
      if (heard) return follow();
      if (RINGS[kind]) return ring(kind, volume);
      heard = new Audio('http://sound.localhost/' + (kind === 'file' ? 'own?' + Date.now() : kind));
      heard.volume = volume / 100; heard.onended = follow; hear.textContent = ot('prayer.stop');
      heard.play().catch(() => heard && follow());
    };
    pick.addEventListener('change', follow); follow();
    // A chosen file is the sound from then on.
    const use = (path, kind) => { Object.assign(S.notch.prayer, { file: path, sound: kind }); changed(true); again(notchBody); };
    const file = row(ot('prayer.file'), name() || noted('prayer.file'),
      name() ? h('button', { className: 'ghost', textContent: ot('prayer.none'), onclick: () => use('', S.notch.prayer.sound === 'file' ? D.notch.prayer.sound === 'file' ? 'bells' : D.notch.prayer.sound : S.notch.prayer.sound) }) : null,
      h('button', { className: 'ghost', textContent: ot('prayer.pick'), onclick: async () => { const got = await invoke('choose_sound'); if (got) use(got, 'file'); } }));
    const test = row(ot('prayer.try'), noted('prayer.try'), h('button', { className: 'ghost', textContent: ot('prayer.try.do'), onclick: () => invoke('prayer_try').catch(fail) }));
    return [within(nChoice('prayer.view', ['sky', 'cells'], v => ot('view.' + v)), nPick('prayer.before', [0, 5, 10, 15, 20, 30], minutes), nPick('prayer.count', [0, 5, 10, 15, 30], minutes), sound, file, nNumber('prayer.volume', 0, 100), nFlip('prayer.pause'), test),
      h('div', { className: 'rows' }, row(ot('prayer.times'), noted('prayer.times'), h('button', { className: 'ghost', textContent: ot('prayer.go'), onclick: () => { deskItem = 'prayers'; render(); show('desk'); $('#reckon')?.scrollIntoView({ block: 'center' }); } })))];
  },
  control() {
    const c = S.notch.control;
    return [group('o.control.hidden'), h('div', { className: 'rows two', 'data-rows': 'notch' }, ...['light', 'sound', 'airplane', 'wifi', 'bluetooth', 'hotspot', 'quiet', 'media', 'lock', 'capture', 'power', 'settings'].map(k => row(ot('c.' + k), '', toggle(() => !c.hidden.includes(k), v => c.hidden = v ? c.hidden.filter(x => x !== k) : [...c.hidden, k], ot('c.' + k))))), said('control.foot')];
  },
  dhikr() {
    const [get, set] = setting('dhikr.own');
    return [within(nFlip('dhikr.on'), nPick('dhikr.gap', [10, 15, 30, 45, 60, 300, 600, 900], v => ot(v < 60 ? v < 11 ? 'v.sec10' : 'v.sec' : v < 120 ? 'v.min1' : v < 660 ? 'v.min10' : 'v.min15', v < 60 ? v : Math.round(v / 60))), nNumber('dhikr.seconds', 3, 60)),
      h('div', { className: 'rows two', 'data-rows': 'notch' }, ...['forgive', 'praise', 'salat'].map(k => nFlip('dhikr.' + k))),
      within(row(ot('dhikr.own'), noted('dhikr.own')), h('textarea', { className: 'lines', rows: 2, dir: 'auto', spellcheck: false, ariaLabel: ot('dhikr.own'), value: get(), onchange: e => { set(e.target.value); changed(true); } }))];
  },
  remind() {
    const [get, set] = setting('remind.random'), c = S.notch.remind;
    // The two never cross: the one that is moved takes the other along.
    const end = (k, other, past) => row(ot('remind.' + k), ot('u_min'), number(1, 240, () => c[k], v => { c[k] = v; if (past(v, c[other])) { c[other] = v; clearTimeout(end.t); end.t = setTimeout(notchBody, 500); } }, ot('remind.' + k)));
    return [within(row(ot('remind.how'), noted('remind.how'), seg([false, true].map(v => [String(v), ot('rh.' + v)]), () => String(get()), v => { set(v === 'true'); notchBody(); })),
      ...get() ? [end('least', 'most', (a, b) => a > b), end('most', 'least', (a, b) => a < b)] : [nPick('remind.every', [5, 10, 15, 30, 60, 120, 240], minutes)], nFlip('remind.again'))];
  },
  weather: () => [within(nFlip('weather.effect'), nFlip('weather.snow'), nChoice('weather.sky', ['auto', 'sun', 'clouds', 'rain', 'snow', 'random'], v => ot('sky.' + v)),
    nPick('weather.every', [0, 5, 10, 15, 30, 60, 120], v => v ? minutes(v) : ot('every.0'))),
    within(nChoice('weather.fahrenheit', [false, true], v => ot('deg.' + v)), nChoice('weather.wind', ['km', 'ms', 'mph'], v => ot('wind.' + v)),
    row(ot('prayer.city'), noted('prayer.city'), h('button', { className: 'ghost', textContent: ot('prayer.go'), onclick: () => show('desk') }))), said('weather.foot')],
};

/// A box that takes the keys that are pressed together.
function notchKey(k) {
  const path = 'keys.' + k, [get, set] = setting(path);
  const paint = () => { box.classList.remove('wait'); box.replaceChildren(...(get() ? get().split('+').map(x => h('kbd', { textContent: x })) : [ot('keys.set')])); };
  const box = h('button', { className: 'keys', dir: 'ltr', ariaLabel: ot(path), onclick: () => { box.classList.add('wait'); box.textContent = ot('keys.wait'); box.focus(); }, onblur: () => paint(),
    onkeydown: e => {
      if (!box.classList.contains('wait')) return;
      e.preventDefault(); e.stopPropagation();
      if (e.key === 'Escape') return paint();
      if (e.key === 'Backspace' || e.key === 'Delete') { set(''); changed(true); return paint(); }
      const key = /^(?:Key([A-Z])|Digit(\d)|(F\d{1,2})|(Space))$/.exec(e.code)?.slice(1).find(Boolean);
      if (!key || !(e.ctrlKey || e.altKey || e.metaKey || /^F\d/.test(key))) return;
      set([e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Win', key].filter(Boolean).join('+'));
      changed(true); paint();
    } });
  paint();
  const el = row(ot(path), '', box);
  $('.label', el).append(h('span', { className: 'bad', 'data-taken': k, hidden: true, textContent: ot('keys.taken') }));
  return el;
}

/// The small shape, drawn with examples for what is in it.
function notchShape(places) {
  const eyes = `<span data-eyes="${S.notch.look.eyes}"><span class="eyes"><i></i><i></i></span></span>`, text = { clock: '10:08', date: S.lang === 'en' ? 'Wed 23' : 'الأربعاء 23', cpu: 'CPU 12%', ram: 'RAM 48%', tasks: '2/5', water: '0.75', battery: '82%', weather: '21°', prayer: S.lang === 'en' ? 'Asr 15:20' : 'العصر 15:20' };
  const dial = { battery: '#34c759', cpu: 'var(--accent)', ram: 'var(--accent)', tasks: 'var(--accent)', water: '#4aa8ff' }, pic = { weather: 'sky', prayer: 'prayer' };
  const one = k => h('span', { html: k === 'none' ? '' : k === 'eyes' ? eyes : (dial[k] ? `<em style="--c:${dial[k]}"></em>` : pic[k] ? pcIcon(pic[k]) : '') + `<b dir="auto">${text[k]}</b>` });
  return h('div', { className: 'n-shape', dir: 'ltr' }, ...places.map(one));
}
/// Notchi as it will look, above everything.
function notchSmall() {
  const box = $('#notch-small');
  if (!box) return;
  const c = S.notch, l = c.look, [r, g, b] = [1, 3, 5].map(i => parseInt(l.color.slice(i, i + 2), 16)), light = .299 * r + .587 * g + .114 * b > 150;
  const el = notchShape([c.small.left, c.small.middle, c.small.right]);
  el.classList.add(l.shape); el.classList.toggle('blind', !c.eyes); el.classList.toggle('glossy', l.gloss); el.classList.toggle('lit', c.border.on);
  el.style.cssText = `--back:${r} ${g} ${b};--ink:${light ? '18 20 26' : '255 255 255'};--fill:${l.fill / 100};--tall:${l.thick}px;zoom:${c.scale / 100};--x:${c.place.x}${c.border.color ? ';--edge:' + c.border.color : ''}`;
  box.replaceChildren(el);
  // The cards with the eyes have their color too.
  const own = l.eyesColor === 'app' ? ['var(--accent)', 'var(--accent-2)'] : l.eyesColor ? [l.eyesColor, `color-mix(in srgb, ${l.eyesColor}, #fff 38%)`] : [];
  ['--own', '--own2'].forEach((k, i) => own[i] ? box.parentNode.style.setProperty(k, own[i]) : box.parentNode.style.removeProperty(k));
}
/// The sound for the prayers that is being tried.
let heard = null;
function notchBody() {
  heard?.pause(); heard = null;
  const box = $('#notch-body');
  if (!box) return;
  const page = NOTCH_PAGES[notchTab] && notchTab !== 'home', part = { prayers: 'prayer' }[notchTab] ?? notchTab;
  document.querySelectorAll('#notch .tab').forEach(b => { b.classList.toggle('on', b.value === notchTab); b.ariaSelected = b.value === notchTab; });
  const back = h('button', { className: 'ghost', textContent: ot('back'), onclick: () => {
    const c = S.notch;
    if (notchTab === 'pages') Object.assign(c, { order: copy(D.notch.order), hidden: [] }); else c[part] = copy(D.notch[part]);
    if (notchTab === 'look') Object.assign(c, { scale: D.notch.scale, eyes: D.notch.eyes, border: copy(D.notch.border) });
    changed(true); notchBody(); toast(t('reset.done'));
  } });
  box.replaceChildren(h('div', { className: 'tab-head' }, h('h3', { textContent: ot(notchTab) }), page ? h('button', { className: 'ghost', textContent: ot('show'), 'data-rows': 'notch', onclick: () => invoke('notch_open', { page: notchTab }) }) : null, back),
    ...notchTabs[notchTab]().filter(Boolean));
  notchSmall(); live();
}
/// Beside a combination of keys that another program has.
function notchTaken() { document.querySelectorAll('[data-taken]').forEach(el => el.hidden = !(S.notch.keys[el.dataset.taken] && states.notchKeys?.includes(el.dataset.taken))); }

/// What is in it comes from `notchBody`, once this is on the page.
function notchPage() {
  const c = S.notch;
  return [
    head('notch', () => S.notch = { ...copy(D.notch), on: c.on }),
    h('div', { id: 'notch-small', className: 'n-screen' }),
    master('notch', 'notch', 'notch', t('notch')),
    h('div', { className: 'tabs', role: 'tablist' }, ...Object.entries(NOTCH_TABS).map(([k, pic]) => h('button', { className: 'tab', role: 'tab', value: k, html: pcIcon(pic) + `<span>${ot(k)}</span>`, onclick: () => { notchTab = k; notchBody(); } }))),
    h('div', { id: 'notch-body' }),
  ];
}
