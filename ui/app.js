// Flix Desk's window: shows the settings, and sends each change to the program.
const { invoke } = window.__TAURI__.core;
const win = window.__TAURI__.window.getCurrentWindow();
const $ = (s, el = document) => el.querySelector(s);

const T = {
  ar: {
    home: 'الرئيسية', taskbar: 'شريط المهام', start: 'قائمة ابدأ', notify: 'الإشعارات', settingsApp: 'إعدادات ويندوز', explorer: 'مستكشف الملفات', program: 'البرنامج',
    size: 'حجم شريط المهام', glass: 'شفافية شريط المهام',
    'home.eyebrow': 'شكل ويندوز من مكان واحد', 'home.real': 'شريط المهام بحجمه الحقيقي',
    'lead.ok': 'كل شيء يعمل. أي تغيير يُطبَّق فورًا.', 'lead.some': 'أحد الأقسام يحتاج انتباهك، انظر حالته في الأسفل.', 'lead.off': 'كل الأقسام مطفأة، وويندوز بشكله الأصلي.',
    'stat.size': 'ارتفاع شريط المهام', 'stat.glass': 'خلفية شريط المهام', 'stat.radius': 'تدوير الإشعارات',
    'st.on': 'يعمل', 'st.off': 'مطفأ', 'st.waiting': 'جاهز، يعمل عند أول فتح', 'st.starting': 'جارٍ التشغيل…', 'st.failed': 'لم يعمل، ستُعاد المحاولة بعد دقيقة',
    'st.conflict': 'برنامج آخر يعدّل القسم نفسه. أغلقه أولًا', 'st.symbols': 'جارٍ تنزيل ملف من مايكروسوفت يناسب نسخة ويندوز لديك',
    'st.symbolsError': 'تعذّر تنزيل ملف من مايكروسوفت. تحقق من الإنترنت', 'st.paused': 'أوقفته لأن ويندوز أُغلق أكثر من مرة وهو يعمل',
    'reset': 'استعادة الشكل الأصلي', 'reset.done': 'عاد كما كان', retry: 'حاول مرة أخرى',
    'taskbar.lead': 'الحجم والشفافية والألوان. يظهر التغيير على الشريط فورًا.',
    accent: 'لون البرنامج', 'accent.note': 'لون الأزرار والإضاءة في هذه النافذة وفي نوتشي', 'c.orange': 'برتقالي', 'c.blue': 'أزرق', 'c.yellow': 'أصفر', 'c.green': 'أخضر', 'c.purple': 'بنفسجي', 'c.red': 'أحمر', 'c.own': 'لون من اختيارك',
    place: 'ترتيب الشريط', middle: 'البرامج في الوسط', 'middle.note': 'يبقى زر ويندوز والبحث في الزاوية', tidy: 'الساعة والأيقونات في سطر واحد', 'tidy.note': 'التاريخ بجانب الساعة، والمسافة نفسها بين كل الأيقونات',
    corner: 'أيقونات وايفاي وصوت ممتلئة', 'corner.note': 'القوس أو الموجة الباهتة تعني أن الإشارة أو الصوت أضعف',
    logo: 'لون زر ابدأ والبحث', logoStart: 'شعار ويندوز', 'logoStart.note': 'زر ابدأ على شريط المهام', logoSearch: 'عدسة البحث', 'logoSearch.note': 'الأيقونة التي بجانب زر ابدأ', 'logo.same': 'مثل ويندوز',
    'size.note': 'ارتفاع الشريط وحجم الأيقونات', height: 'ارتفاع الشريط', icon: 'حجم الأيقونة', button: 'عرض الزر',
    small: 'الأيقونات الصغيرة', 'small.note': 'تُستخدم فقط إذا صغّر ويندوز الأيقونات', iconSmall: 'حجم الأيقونة الصغيرة', buttonSmall: 'عرض الزر الصغير',
    'glass.note': 'خلفية الشريط والخط الذي فوقه', mode: 'الخلفية', 'mode.note': 'شفاف كامل، أو زجاج مضبب، أو مثل ويندوز', 'm.clear': 'شفاف', 'm.acrylic': 'مضبب', 'm.normal': 'عادي',
    tint: 'لون الخلفية', 'tint.note': 'اللون وقوته. صفر يعني بدون لون', 'line': 'الخط فوق الشريط', 'line.note': 'الخط الرفيع الذي يرسمه ويندوز',
    taskView: 'خلفية عادية وقت عرض المهام', 'taskView.note': 'عند فتح Win + Tab يعود الشريط بخلفية ويندوز',
    'start.lead': 'شكل قائمة ابدأ والبحث.', 'notify.lead': 'مركز الإشعارات والتقويم والإعدادات السريعة.', 'settingsApp.lead': 'شكل تطبيق إعدادات ويندوز.',
    'explorer.lead': 'خلفية شفافة لنوافذ الملفات. يظهر التغيير في كل نافذة جديدة تفتحها.',
    theme: 'شكل جاهز', 'theme.note': 'من الأشكال المرفقة مع المودات', 'theme.none': 'بدون شكل جاهز',
    rulesOn: 'تعديلاتي الخاصة', 'rulesOn.note': n => `${n} عنصر معدّل بشكلك`,
    'theme.swap': 'أطفأت تعديلاتك حتى لا تفسد الشكل الجاهز. يمكنك تشغيلها', 'theme.back': 'عادت تعديلاتك',
    layout: 'ترتيب القائمة', 'layout.note': 'أحيانًا تُغلق القائمة وتُفتح وحدها لتطبيقه',
    'l.': 'حسب الشكل', 'l.default': 'مثل ويندوز', 'l.forceNewLayout': 'الترتيب الجديد', 'l.newLayoutSideBySide': 'الجديد، القسمان متجاوران',
    'l.disableNewLayoutKeepPhoneLink': 'الترتيب القديم', 'l.legacyClassicLayout': 'الأقدم',
    radius: 'تدوير الزوايا', 'radius.note': 'للإشعارات والتقويم والإعدادات السريعة',
    adv: 'متقدم', 'adv.note': 'عدّل كل عنصر بنفسك', 'adv.add': 'أضف عنصرًا', 'adv.del': 'احذف', 'adv.target': 'اسم العنصر', 'adv.styles': 'كل خاصية في سطر',
    constants: 'ثوابت الشكل الجاهز', variables: 'متغيرات الألوان', 'lines.note': 'كل واحد في سطر: Name=Value',
    effect: 'نوع الخلفية', 'e.1': 'Acrylic', 'e.2': 'Mica', 'e.3': 'ضباب شفاف', 'e.5': 'زجاجية',
    dark: 'لون الوضع الغامق', light: 'لون الوضع الفاتح', 'color.note': 'اللون ومقدار تغطيته لما خلف النافذة',
    clearAddress: 'شريط العنوان شفاف', clearBarBg: 'شريط التمرير شفاف', clearWinUIBg: 'شريط الأدوات العلوي شفاف', showLine: 'خط بين القوائم والملفات',
    'explorer.foot': 'إذا أطفأت هذا القسم، يعود الشكل الأصلي بعد إعادة تشغيل Explorer.',
    'explorer.offToast': 'مطفأ. يعود الشكل الأصلي بعد إعادة تشغيل Explorer',
    'program.lead': 'اللغة والتشغيل والنسخ الاحتياطي.', lang: 'اللغة', 'lang.note': 'لغة النافذة وقائمة الأيقونة', bright: 'المظهر', 'bright.note': 'لهذه النافذة فقط', 'bright.dark': 'داكن', 'bright.light': 'فاتح', win: 'حجم الكلام', 'win.note': 'أما النافذة نفسها فاسحبها من أي حافة، ويبقى الكلام بحجمه', 'win.s': 'عادي', 'win.m': 'أكبر', 'win.l': 'كبير جدًا',
    pk: 'اختيار اللون', 'pk.field': 'السطوع وقوة اللون', 'pk.hue': 'درجة اللون', 'pk.drop': 'خذ لونًا من الشاشة',
    autostart: 'التشغيل مع ويندوز', 'autostart.note': 'بدونه يعود شكل ويندوز الأصلي بعد كل إعادة تشغيل',
    restart: 'إعادة تشغيل Explorer', 'restart.note': 'يغلق نوافذ الملفات المفتوحة ويعود الشريط بعد ثوانٍ', 'restart.do': 'أعد التشغيل', 'restart.done': 'جارٍ إعادة التشغيل…',
    text: 'خط النصوص', 'text.note': 'على سطح المكتب ولوحة التحكم ونوتشي', 'text.own': 'لكلٍّ خطه', 'text.weight': 'السماكة', 'w.0': 'كما هي', 'w.300': 'رفيع', 'w.400': 'عادي', 'w.600': 'عريض قليلًا',
    'look.file': 'شكلي', 'look.file.note': 'ملف ترسله لغيرك: الشكل فقط، بدون أيقوناتك ومدينتك وأماكنك', 'look.save': 'احفظ شكلي', 'look.open': 'افتح شكلًا', 'look.saved': 'حُفظ الشكل', 'look.opened': 'طُبّق الشكل الجديد',
    backup: 'نسخة من إعداداتي', 'backup.note': 'ملف واحد فيه كل شيء', 'backup.save': 'احفظ نسخة', 'backup.load': 'افتح نسخة', 'backup.saved': 'حُفظت النسخة', 'backup.loaded': 'عادت إعداداتك من النسخة',
    all: 'أعد كل شيء إلى الشكل الأصلي', 'all.note': 'الإعدادات التي يأتي بها البرنامج',
    quit: 'إيقاف Flix Desk', 'quit.note': 'يغلق البرنامج ويعود شكل ويندوز العادي', 'quit.do': 'أوقفه',
    remove: 'إزالة Flix Desk', 'remove.note': 'يفتح برنامج الإزالة، وهناك تقرر', 'remove.do': 'افتحه',
    battery: 'البطاريات', 'battery.lead': 'بطاريات أجهزتك اللاسلكية على شريط المهام. يمكنك سحبها بالماوس يمينًا ويسارًا.',
    'st.noDevice': 'لم يُعثر على أي جهاز متصل', 'st.battery.conflict': 'برنامج بطاريات آخر يعمل. أغلقه لتظهر هنا',
    'd.laptop': 'اللابتوب', 'laptop.none': 'هذا الكمبيوتر بلا بطارية', hideWindows: 'إخفاء بطارية ويندوز', 'hideWindows.note': 'عندما تظهر بطارية اللابتوب هنا، لا تتكرر بجانب الساعة', 'd.mouse': 'الماوس', 'd.keyboard': 'لوحة المفاتيح', 'd.headset': 'السماعة', 'd.controller': 'يد اللعب', 'd.other': 'أجهزة أخرى', charging: 'يشحن', away: 'غير متصل',
    'icue.on': 'متصل. بطاريات أجهزة Corsair تأتي من iCUE', 'icue.refused': 'لم يسمح iCUE بالقراءة. افتح إعدادات iCUE وشغّل خيار SDK', 'icue.missing': 'لقراءة بطاريات Corsair من iCUE، يلزم ملف صغير من صفحة Corsair الرسمية (340 كيلوبايت). تنزيله يعني أنك توافق على رخصة Corsair',
    'icue.get': 'نزّله', 'icue.page': 'صفحته ورخصته', 'icue.wait': 'جارٍ التنزيل…', 'icue.done': 'نزل الملف. ستظهر أجهزة Corsair خلال ثوانٍ',
    'g.look': 'الشكل', 'g.place': 'المكان', 'g.alerts': 'التنبيه والتحديث',
    icons: 'الأيقونات', percent: 'النسبة', look: 'الشكل', 'look.note': 'كيف تُرسم كل بطارية', 'lk.pill': 'بطارية', 'lk.inside': 'الرقم في الداخل', 'lk.line': 'خط', bar: 'رسمة البطارية', glow: 'توهج الأيقونات', scale: 'الحجم', 'scale.note': 'نسبة مئوية من الحجم العادي', spacing: 'المسافة بين الأجهزة',
    color: 'اللون الأساسي', laptopColor: 'لون اللابتوب', mouseColor: 'لون الماوس', keyboardColor: 'لون لوحة المفاتيح', headsetColor: 'لون السماعة', controllerColor: 'لون يد اللعب', otherColor: 'لون الأجهزة الأخرى', same: 'مثل الأساسي', 'same.note': 'اللون الأساسي نفسه',
    low: 'عند انخفاض البطارية', 'low.note': 'تحت هذه النسبة يتغير اللون', textColor: 'لون النسبة', font: 'الخط',
    monitors: 'على أي شاشة', 'mo.primary': 'الشاشة الرئيسية', 'mo.all': 'كل الشاشات', 'mo.selected': 'أختار بنفسي', screen: 'شاشة',
    seat: 'رتّبها على أي شاشة', 'seat.note': 'لكل شاشة مكانها، والأخرى تبقى في مكانها', anchor: 'المكان على الشريط', 'a.tray': 'بجانب الساعة', 'a.center': 'في الوسط', 'a.left': 'على اليسار', offsetX: 'يمينًا أو يسارًا', offsetY: 'إلى أعلى أو أسفل',
    alerts: 'نبّهني عند انخفاضها', alertLevel: 'التنبيه عند', refresh: 'قراءة البطاريات كل', 'refresh.now': 'اقرأها الآن', sec: n => n + ' ثانية', min: n => n === 1 ? 'دقيقة' : n === 2 ? 'دقيقتان' : n + ' دقائق', sure: 'هل أنت متأكد؟ اضغط مرة أخرى', error: 'حدث خطأ: ',
  },
  en: {
    home: 'Home', taskbar: 'Taskbar', start: 'Start menu', notify: 'Notifications', settingsApp: 'Windows Settings', explorer: 'File Explorer', program: 'Program',
    size: 'Taskbar size', glass: 'Taskbar transparency',
    'home.eyebrow': "Your Windows' look, in one place", 'home.real': 'Your taskbar at its real size',
    'lead.ok': 'Everything is on. Changes apply right away.', 'lead.some': 'One part needs your attention. See its status below.', 'lead.off': 'Every part is off. Windows has its own look.',
    'stat.size': 'Taskbar height', 'stat.glass': 'Taskbar background', 'stat.radius': 'Notification corners',
    'st.on': 'On', 'st.off': 'Off', 'st.waiting': 'Ready. Starts when you open it', 'st.starting': 'Starting…', 'st.failed': "Didn't start. Tries again in a minute",
    'st.conflict': 'Another program is styling this part. Close it first', 'st.symbols': 'Downloading a file from Microsoft for your version of Windows',
    'st.symbolsError': "Couldn't download a file from Microsoft. Check your internet", 'st.paused': 'Turned off because Windows kept closing while it was on',
    'reset': 'Back to the original look', 'reset.done': 'Back to how it was', retry: 'Try again',
    'taskbar.lead': 'Size, transparency and colors. Changes show on the taskbar right away.',
    accent: 'Color of the program', 'accent.note': 'The color of the buttons and the light, in this window and in Notchi', 'c.orange': 'Orange', 'c.blue': 'Blue', 'c.yellow': 'Yellow', 'c.green': 'Green', 'c.purple': 'Purple', 'c.red': 'Red', 'c.own': 'A color of your own',
    place: 'Arrangement', middle: 'Programs in the middle', 'middle.note': 'The Start button and Search stay in the corner', tidy: 'Clock and icons in one line', 'tidy.note': 'The date next to the time, and the same space between all icons',
    corner: 'Solid Wi-Fi and sound icons', 'corner.note': 'A faint arc or wave means a weaker signal or a lower volume',
    logo: 'Color of the Start button and Search', logoStart: 'Windows logo', 'logoStart.note': 'The Start button on the taskbar', logoSearch: 'Magnifying glass', 'logoSearch.note': 'The search button next to Start', 'logo.same': 'As Windows has it',
    'size.note': 'The height of the bar and the size of its icons', height: 'Bar height', icon: 'Icon size', button: 'Button width',
    small: 'Small icons', 'small.note': 'Used only when Windows makes the icons smaller', iconSmall: 'Small icon size', buttonSmall: 'Small button width',
    'glass.note': 'The background of the bar and the line above it', mode: 'Background', 'mode.note': 'Fully clear, frosted glass, or as Windows has it', 'm.clear': 'Clear', 'm.acrylic': 'Frosted', 'm.normal': 'Windows',
    tint: 'Background color', 'tint.note': 'The color and how strong it is. Zero means no color', 'line': 'Line above the bar', 'line.note': 'The thin line that Windows draws',
    taskView: 'Normal background in Task View', 'taskView.note': "With Win + Tab open, the bar has Windows' own background",
    'start.lead': 'The look of Start and Search.', 'notify.lead': 'Notification center, calendar and quick settings.', 'settingsApp.lead': 'The look of the Windows Settings app.',
    'explorer.lead': 'A see-through background for file windows. Changes show in each new window you open.',
    theme: 'Ready-made look', 'theme.note': 'The looks that come with the mods', 'theme.none': 'No ready-made look',
    rulesOn: 'My own changes', 'rulesOn.note': n => `${n} elements in your style`,
    'theme.swap': 'Your changes are off so they don’t clash with this look. You can turn them on', 'theme.back': 'Your changes are back on',
    layout: 'Menu layout', 'layout.note': 'Start may close and reopen by itself to apply it',
    'l.': 'As the look needs', 'l.default': 'As Windows has it', 'l.forceNewLayout': 'New layout', 'l.newLayoutSideBySide': 'New, side by side',
    'l.disableNewLayoutKeepPhoneLink': 'Classic layout', 'l.legacyClassicLayout': 'Older classic layout',
    radius: 'Round corners', 'radius.note': 'For notifications, calendar and quick settings',
    adv: 'Advanced', 'adv.note': 'Edit each element yourself', 'adv.add': 'Add an element', 'adv.del': 'Delete', 'adv.target': 'Element name', 'adv.styles': 'One property per line',
    constants: 'Constants of the ready-made look', variables: 'Color variables', 'lines.note': 'One per line: Name=Value',
    effect: 'Background type', 'e.1': 'Acrylic', 'e.2': 'Mica', 'e.3': 'Clear blur', 'e.5': 'Glassy',
    dark: 'Color in dark mode', light: 'Color in light mode', 'color.note': 'The color and how much it covers what is behind the window',
    clearAddress: 'Clear address bar', clearBarBg: 'Clear scroll bar', clearWinUIBg: 'Clear toolbar', showLine: 'Line between the menus and the files',
    'explorer.foot': 'When you turn this part off, the normal look comes back after Explorer restarts.',
    'explorer.offToast': 'Off. The normal look comes back after Explorer restarts',
    'program.lead': 'Language, startup and backup.', lang: 'Language', 'lang.note': 'For this window and the tray menu', bright: 'Theme', 'bright.note': 'For this window only', 'bright.dark': 'Dark', 'bright.light': 'Light', win: 'Text size', 'win.note': 'The window itself can be dragged at any edge, and its words keep their size', 'win.s': 'Normal', 'win.m': 'Larger', 'win.l': 'Very large',
    pk: 'Choose a color', 'pk.field': 'Brightness and strength', 'pk.hue': 'Hue', 'pk.drop': 'Take a color from the screen',
    autostart: 'Start with Windows', 'autostart.note': "Without it, Windows' own look comes back after every restart",
    restart: 'Restart Explorer', 'restart.note': 'Closes open file windows. The taskbar comes back in a few seconds', 'restart.do': 'Restart', 'restart.done': 'Restarting…',
    text: 'Font of the text', 'text.note': 'On the desktop, in the control center and in Notchi', 'text.own': 'As each has it', 'text.weight': 'Weight', 'w.0': 'As it is', 'w.300': 'Light', 'w.400': 'Regular', 'w.600': 'Semibold',
    'look.file': 'My look', 'look.file.note': 'A file to give to others: only the look, without your icons, your city or your places', 'look.save': 'Save my look', 'look.open': 'Open a look', 'look.saved': 'Look saved', 'look.opened': 'The new look is on',
    backup: 'A copy of my settings', 'backup.note': 'One file with everything in it', 'backup.save': 'Save a copy', 'backup.load': 'Open a copy', 'backup.saved': 'Copy saved', 'backup.loaded': 'Your settings are back',
    all: 'Everything back to the original look', 'all.note': 'The settings Flix Desk comes with',
    quit: 'Stop Flix Desk', 'quit.note': "Closes the program and brings back Windows' normal look", 'quit.do': 'Stop it',
    remove: 'Remove Flix Desk', 'remove.note': 'Opens the uninstaller, where you decide', 'remove.do': 'Open it',
    battery: 'Batteries', 'battery.lead': 'The batteries of your wireless devices on the taskbar. Drag them left or right with the mouse.',
    'st.noDevice': 'No connected device found', 'st.battery.conflict': 'Another battery program is running. Close it to see them here',
    'd.laptop': 'Laptop', 'laptop.none': 'This computer has no battery', hideWindows: "Hide Windows' battery", 'hideWindows.note': "While the laptop's battery is on here, it isn't shown a second time next to the clock", 'd.mouse': 'Mouse', 'd.keyboard': 'Keyboard', 'd.headset': 'Headset', 'd.controller': 'Controller', 'd.other': 'Other devices', charging: 'Charging', away: 'Not connected',
    'icue.on': 'Connected. The batteries of Corsair devices come from iCUE', 'icue.refused': "iCUE doesn't let us read. Open iCUE's settings and turn on the SDK", 'icue.missing': "To read Corsair batteries from iCUE, a small file from Corsair's official page is needed (340 KB). Downloading it means you accept Corsair's licence",
    'icue.get': 'Download', 'icue.page': 'Page and licence', 'icue.wait': 'Downloading…', 'icue.done': 'Downloaded. Your Corsair devices show up in a few seconds',
    'g.look': 'Look', 'g.place': 'Place', 'g.alerts': 'Alerts and updates',
    icons: 'Icons', percent: 'Percentage', look: 'Look', 'look.note': 'How each battery is drawn', 'lk.pill': 'Battery', 'lk.inside': 'Number inside', 'lk.line': 'Line', bar: 'Drawing of the battery', glow: 'Icon glow', scale: 'Size', 'scale.note': 'Percent of the normal size', spacing: 'Space between devices',
    color: 'Main color', laptopColor: 'Laptop color', mouseColor: 'Mouse color', keyboardColor: 'Keyboard color', headsetColor: 'Headset color', controllerColor: 'Controller color', otherColor: 'Color of other devices', same: 'Use main color', 'same.note': 'Same as the main color',
    low: 'When a battery is low', 'low.note': 'The color changes below this percentage', textColor: 'Percentage color', font: 'Font',
    monitors: 'On which screen', 'mo.primary': 'Main screen', 'mo.all': 'All screens', 'mo.selected': 'I choose', screen: 'Screen',
    seat: 'Arrange them on which screen', 'seat.note': 'Each screen has its own place, and the others stay as they are', anchor: 'Where on the taskbar', 'a.tray': 'By the clock', 'a.center': 'Center', 'a.left': 'Left', offsetX: 'Move left or right', offsetY: 'Move up or down',
    alerts: 'Tell me when one is low', alertLevel: 'Tell me at', refresh: 'Read the batteries every', 'refresh.now': 'Read now', sec: n => n + ' seconds', min: n => n === 1 ? 'minute' : n + ' minutes', sure: 'Sure? Press again', error: "Didn't work: ",
  },
};

const ICON = {
  home: '<path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z"/>',
  taskbar: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 15.5h18M8 17.8h.01M12 17.8h.01M16 17.8h.01"/>',
  size: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 15.5h18M12 12V7M9.8 9.2L12 7l2.2 2.2"/>',
  glass: '<path d="M12 3.5c3.6 4 5.5 7 5.5 9.8a5.5 5.5 0 0 1-11 0c0-2.8 1.9-5.8 5.5-9.8z"/><path d="M9.300 13.500a2.700 2.700 0 0 0 2.700 2.700"/>',
  start: '<path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"/>',
  notify: '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.500 2h-15zM10 20.500h4"/>',
  settingsApp: '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
  explorer: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  program: '<circle cx="12" cy="12" r="3.200"/><path d="M12 3v2.600M12 18.400V21M3 12h2.600M18.400 12H21M5.600 5.600l1.900 1.900M16.500 16.500l1.900 1.900M18.400 5.600l-1.900 1.900M7.500 16.500l-1.900 1.900"/><circle cx="12" cy="12" r="6.400"/>',
  battery: '<rect x="2.500" y="7.500" width="16.500" height="9" rx="2.500"/><path d="M21.500 10.800v2.400M6 10.500v3M9.200 10.500v3M12.400 10.500v3"/>',
  laptop: '<rect x="4.500" y="5" width="15" height="10.500" rx="2"/><path d="M2.500 19h19"/>',
  mouse: '<rect x="6.500" y="3" width="11" height="18" rx="5.500"/><path d="M6.500 10h11M12 3v7"/>',
  keyboard: '<rect x="2.500" y="6.500" width="19" height="11" rx="2.500"/><path d="M6 10h.01M9 10h.01M12 10h.01M15 10h.01M18 10h.01M8 14h8"/>',
  headset: '<path d="M4 15v-3a8 8 0 0 1 16 0v3"/><rect x="3" y="13.500" width="4.500" height="6.500" rx="1.800"/><rect x="16.500" y="13.500" width="4.500" height="6.500" rx="1.800"/>',
  controller: '<rect x="2.500" y="6.500" width="19" height="11" rx="5.500"/><path d="M8 10v4M6 12h4M15 13.300h.01M17.500 10.700h.01"/>',
  other: '<rect x="3" y="8" width="16" height="8" rx="2.500"/><path d="M21.500 10.800v2.400M12 9.800l-2.200 2.700h3.400L11 15"/>',
  radius: '<path d="M4 20V12a8 8 0 0 1 8-8h8"/>',
};
Object.assign(T.ar, DESK_TEXT.ar); Object.assign(T.en, DESK_TEXT.en); Object.assign(ICON, DESK_ICON);
Object.assign(T.ar, UPDATE_TEXT.ar); Object.assign(T.en, UPDATE_TEXT.en); Object.assign(ICON, UPDATE_ICON);
Object.assign(T.ar, ABOUT_TEXT.ar); Object.assign(T.en, ABOUT_TEXT.en); Object.assign(ICON, ABOUT_ICON);
Object.assign(T.ar, CONTROL_TEXT.ar); Object.assign(T.en, CONTROL_TEXT.en); Object.assign(ICON, CONTROL_ICON);
Object.assign(T.ar, NOTCH_TEXT.ar); Object.assign(T.en, NOTCH_TEXT.en); Object.assign(ICON, NOTCH_ICON);
Object.assign(T.ar, FRIEND_TEXT.ar); Object.assign(T.en, FRIEND_TEXT.en); Object.assign(ICON, FRIEND_ICON);
Object.assign(T.ar, START_TEXT.ar); Object.assign(T.en, START_TEXT.en); Object.assign(ICON, START_ICON);
Object.assign(T.ar, DOCK_TEXT.ar); Object.assign(T.en, DOCK_TEXT.en); Object.assign(ICON, DOCK_ICON);
const icon = k => `<svg viewBox="0 0 24 24">${ICON[k]}</svg>`;

const THEMES = {
  start: ['TranslucentStartMenu', 'NoRecommendedSection', 'SideBySide', 'SideBySide2', 'SideBySideMinimal', 'Down Aero', 'Windows10', ['Windows10_variant_Minimal', 'Windows10 (Minimal)'],
    'Windows11_Metro10', 'Fluent2Inspired', 'RosePine', 'Windows11_Metro10Minimal', 'Everblush', 'SunValley', ['21996', 'SunValley (Legacy)'], 'UniMenu', 'LegacyFluent', 'OnlySearch',
    ['OnlySearch_variant_Minimal', 'OnlySearch (Minimal)'], 'WindowGlass', 'Fluid', 'Oversimplified&Accentuated', ['LiquidGlass2', 'LiquidGlass'], ['LiquidGlass', 'LiquidGlass (Legacy)'],
    'Windows10X', 'TintedGlass', 'LayerMicaUI', 'Borderless', 'Command Center', 'FullScreen', 'FrostyGlass'],
  notify: ['TranslucentShell', 'Matter', 'Unified', '10JumpLists', 'WindowGlass', ['WindowGlass_variant_alternative', 'WindowGlass (Alternative)'], 'Oversimplified&Accentuated', 'TintedGlass',
    'Fluid', 'LiquidGlass', 'BetterControl11', 'LayerMicaUI', 'Borderless', 'Densy', 'FrostyGlass', 'OS26 Tahoe Glass'],
  settingsApp: ['Densy', 'ClassicSearchBar', 'StoreFrame11', 'Blue', ['Translucent_Settings11', 'Translucent Settings11'], 'WindowGlass', ['OLED_variant_ModrinthGreen', 'OLED (Modrinth Green)'],
    ['OLED_variant_SystemAscent', 'OLED (System Ascent)']],
};
const LAYOUTS = ['', 'default', 'forceNewLayout', 'newLayoutSideBySide', 'disableNewLayoutKeepPhoneLink', 'legacyClassicLayout'];
/// The background of folder windows that is a look of its own (settings.rs).
const GLASSY = 5;
const PAGES = ['home', 'taskbar', 'start', 'notify', 'settingsApp', 'explorer', 'battery', 'desk', 'dock', 'control', 'notch', 'mishmish', 'program', 'about'];
const ACCENTS = ['orange', 'blue', 'yellow', 'green', 'purple', 'red'];
const DEVICES = ['mouse', 'keyboard', 'headset', 'controller', 'laptop', 'other'];
const FONTS = ['Segoe UI Semibold', 'Segoe UI', 'Tahoma', 'Segoe UI Variable Display', 'Arial', 'Bahnschrift', 'Consolas'];
/// The parts that switch on and off, the page of each, and whose state it shows.
const PARTS = [['size', 'taskbar', 'taskbar', 'taskbar'], ['glass', 'taskbar', 'glass', 'taskbar'], ['start', 'start', 'start', 'start'],
  ['notify', 'notify', 'notify', 'notify'], ['settingsApp', 'settingsApp', 'settingsApp', 'settingsApp'], ['explorer', 'explorer', 'explorer', 'explorer'],
  ['battery', 'battery', 'battery', 'battery'], ['desk', 'desk', 'desk', 'desk'], ['dock', 'dock', 'dock', 'dock'], ['control', 'control', 'control', 'control'], ['notch', 'notch', 'notch', 'notch'], ['mishmish', 'mishmish', 'mishmish', 'mishmish']];

/// The screen whose batteries are arranged.
let seatOf = '';
let S, D, autostart, installed, screens = [], states = {}, page = 'home', timer;
const t = (k, ...a) => { if (k === 'mishmish' && S?.mishmish?.name) return S.mishmish.name; const v = T[S?.lang === 'en' ? 'en' : 'ar'][k]; return typeof v === 'function' ? v(...a) : v ?? k; };

function toast(text, bad) {
  const el = $('#toast');
  el.textContent = text;
  el.className = 'toast show' + (bad ? ' bad' : '');
  clearTimeout(toast.t);
  toast.t = setTimeout(() => el.className = 'toast', bad ? 5000 : 2600);
}
const fail = e => toast(t('error') + e, true);

/// A slider sends many values a second: only where it rests is applied.
function changed(now) {
  clearTimeout(timer);
  timer = setTimeout(() => invoke('save', { settings: S }).catch(fail), now ? 0 : 220);
  live();
}

function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'html') el.innerHTML = v; else if (k.startsWith('on')) el.addEventListener(k.slice(2), v); else if (k in el && k !== 'list') el[k] = v; else el.setAttribute(k, v);
  }
  el.append(...kids.filter(k => k != null));
  return el;
}
const label = (title, note) => h('div', { className: 'label' }, h('b', { textContent: title }), note ? h('span', { textContent: note }) : null);
const row = (title, note, ...controls) => h('div', { className: 'row' }, label(title, note), ...controls);

function toggle(get, set, name) {
  const input = h('input', { type: 'checkbox', checked: get(), ariaLabel: name, onchange: () => { set(input.checked); changed(true); } });
  return h('label', { className: 'switch' }, input, h('i'));
}
function seg(options, get, set) {
  const el = h('div', { className: 'seg' });
  const mark = () => [...el.children].forEach(b => { b.classList.toggle('on', b.value === String(get())); b.ariaPressed = b.value === String(get()); });
  el.append(...options.map(([value, text]) => h('button', { value, textContent: text, onclick: () => { set(value); mark(); changed(true); } })));
  mark();
  el.mark = mark;
  return el;
}
function number(min, max, get, set, name) {
  const range = h('input', { type: 'range', min, max, value: get(), ariaLabel: name });
  const box = h('input', { type: 'number', min, max, value: get(), ariaLabel: name });
  const paint = () => range.style.setProperty('--p', (range.value - min) / (max - min) * 100 + '%');
  range.addEventListener('input', () => { box.value = range.value; paint(); set(+range.value); changed(); });
  box.addEventListener('change', () => { const n = Math.round(parseFloat(box.value)), v = Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : get(); box.value = range.value = v; paint(); set(v); changed(true); });
  paint();
  return h('div', { className: 'num' }, range, box);
}
function select(options, get, set, name) {
  const el = h('select', { ariaLabel: name, onchange: () => { set(el.value); changed(true); } }, ...options.map(([value, text]) => h('option', { value, textContent: text })));
  el.value = get();
  return el;
}
/// Shows a color, and opens the card to choose another (ui/picker.js).
function color(get, set, name) {
  let now;
  const el = h('button', { className: 'color', ariaLabel: name, ariaHasPopup: 'dialog', onclick: () => pickColor(el, now, v => { el.value = v; set(v); changed(); }, () => changed(true)) }, h('i'));
  Object.defineProperty(el, 'value', { get: () => now, set: v => { now = v; el.style.setProperty('--c', v); } });
  el.value = get();
  return el;
}
const hex2 = n => Math.round(n).toString(16).padStart(2, '0');

function head(id, reset) {
  return h('div', { className: 'page-head' },
    h('div', {}, h('h2', { textContent: t(id) }), h('p', { className: 'muted', textContent: t(id + '.lead') })),
    reset ? h('button', { className: 'ghost', textContent: t('reset'), onclick: () => { reset(); changed(true); render(); toast(t('reset.done')); } }) : null);
}
function master(ico, key, state, title, note, onset) {
  return h('div', { className: 'master', 'data-on': key },
    h('div', { className: 'mod-badge', html: icon(ico) }),
    h('div', { className: 'label' }, h('b', { textContent: title }), h('span', {}, h('span', { className: 'state', 'data-state': state, 'data-key': key, 'data-note': note ?? '' }))),
    h('button', { className: 'ghost', hidden: true, 'data-retry': state, textContent: t('retry'), onclick: () => invoke('retry') }),
    toggle(() => S[key].on, v => { S[key].on = v; onset?.(v); }, title));
}
const group = k => h('h4', { className: 'group', textContent: t(k) });
const rows = (key, ...kids) => h('div', { className: 'rows', 'data-rows': key }, ...kids);
const copy = v => structuredClone(v);
/// Each page offers them so: the main screen, whichever that is, and the others.
const SCREENS = () => [['primary', t('mo.primary')], ...screens.filter(s => !s.primary).map(s => [s.name, named(s)])];
/// A screen's name on the pages: the main one, or its number.
const named = s => s.primary ? t('mo.primary') : `${t('screen')} ${screens.indexOf(s) + 1}`;

const build = {
  desk: deskPage,
  dock: dockPage,
  control: controlPage,
  notch: notchPage,
  mishmish: friendPage,
  taskbar() {
    const b = S.taskbar, g = S.glass;
    const num = (k, min, max) => row(t(k), '', number(min, max, () => b[k], v => b[k] = v, t(k)));
    const alpha = () => Math.round(parseInt(g.tint.slice(7) || '0', 16) / 2.55);
    /// A color, or none: then it is as Windows has it.
    const logo = (k, own) => {
      const name = t('logo' + k[0].toUpperCase() + k.slice(1)), state = h('span', { className: 'state', hidden: true, 'data-logo': k });
      const back = h('button', { className: 'ghost', textContent: t('logo.same'), hidden: !S.logo[k], onclick: () => { S.logo[k] = ''; swatch.value = own; back.hidden = true; changed(true); } });
      const swatch = color(() => S.logo[k] || own, v => { S.logo[k] = v; back.hidden = false; }, name);
      const el = row(name, t('logo' + k[0].toUpperCase() + k.slice(1) + '.note'), back, swatch);
      $('.label', el).append(state);
      return el;
    };
    const place = (k, name) => {
      const el = row(t(name), t(name + '.note'), toggle(() => S.logo[k], v => S.logo[k] = v, t(name)));
      $('.label', el).append(h('span', { className: 'state', hidden: true, 'data-logo': k }));
      return el;
    };
    return [
      head('taskbar', () => { S.taskbar = copy(D.taskbar); S.glass = copy(D.glass); S.logo = copy(D.logo); S.volume = copy(D.volume); }),
      master('size', 'taskbar', 'taskbar', t('size'), t('size.note')),
      rows('taskbar', num('height', 24, 96), num('icon', 12, 64), num('button', 24, 120)),
      master('glass', 'glass', 'taskbar', t('glass'), t('glass.note')),
      rows('glass',
        row(t('mode'), t('mode.note'), seg([['clear', t('m.clear')], ['acrylic', t('m.acrylic')], ['normal', t('m.normal')]], () => g.mode, v => g.mode = v)),
        row(t('tint'), t('tint.note'), number(0, 100, alpha, v => g.tint = g.tint.slice(0, 7) + hex2(v * 2.55), t('tint')), color(() => g.tint.slice(0, 7), v => g.tint = v + g.tint.slice(7), t('tint'))),
        row(t('line'), t('line.note'), toggle(() => g.line, v => g.line = v, t('line'))),
        row(t('taskView'), t('taskView.note'), toggle(() => g.taskViewNormal, v => g.taskViewNormal = v, t('taskView')))),
      group('place'),
      rows('', place('center', 'middle'), place('tidy', 'tidy'), place('icons', 'corner')),
      group('logo'),
      rows('', logo('start', '#4cc2ff'), logo('search', '#0078d4')),
      ...volumeParts(),
      group('small'), h('p', { className: 'foot-note', textContent: t('small.note') }),
      rows('taskbar', num('iconSmall', 12, 48), num('buttonSmall', 20, 96)),
    ];
  },
  start: () => style('start', 'start'),
  notify: () => style('notify', 'notify', () => row(t('radius'), t('radius.note'), number(0, 48, radius, setRadius, t('radius')))),
  settingsApp: () => style('settingsApp', 'settingsApp'),
  explorer() {
    const e = S.explorer;
    const paint = k => {
      const c = e[k];
      return row(t(k), t('color.note'), number(0, 100, () => Math.round(c.a / 2.55), v => c.a = Math.round(v * 2.55), t(k)),
        color(() => '#' + hex2(c.r) + hex2(c.g) + hex2(c.b), v => [c.r, c.g, c.b] = [1, 3, 5].map(i => parseInt(v.slice(i, i + 2), 16)), t(k)));
    };
    return [
      head('explorer', () => S.explorer = copy(D.explorer)),
      master('explorer', 'explorer', 'explorer', t('explorer'), '', on => on || toast(t('explorer.offToast'))),
      rows('explorer',
        row(t('effect'), '', seg([1, GLASSY, 3, 2].map(n => [String(n), t('e.' + n)]), () => e.effect, v => {
          const other = (e.effect === GLASSY) !== (+v === GLASSY);
          e.effect = +v;
          if (other) { render(); if (+v === GLASSY) toast(t('f.swap')); }
        })),
        ...(e.effect === GLASSY ? folderParts() : [paint('dark'), paint('light'),
        ...['clearAddress', 'clearBarBg', 'clearWinUIBg', 'showLine'].map(k => row(t(k), '', toggle(() => e[k], v => e[k] = v, t(k))))])),
      e.effect === GLASSY ? null : h('p', { className: 'foot-note', textContent: t('explorer.foot') }),
      // It works while this part is off too: that is when it is needed.
      rows('', row(t('restart'), t('restart.note'), h('button', { className: 'ghost', textContent: t('restart.do'), onclick: () => { invoke('restart_explorer'); toast(t('restart.done')); } }))),
    ];
  },
  battery() {
    const b = S.battery;
    const flip = k => row(t(k), '', toggle(() => b[k], v => b[k] = v, t(k)));
    const num = (k, min, max, note) => row(t(k), note, number(min, max, () => b[k], v => b[k] = v, t(k)));
    const tone = k => row(t(k), '', color(() => b[k], v => b[k] = v, t(k)));
    /// A device's own color, or none: then it follows the main one.
    const own = k => {
      const back = h('button', { className: 'ghost', textContent: t('same'), hidden: !b[k], onclick: () => { b[k] = ''; swatch.value = b.color; back.hidden = true; changed(true); } });
      const swatch = color(() => b[k] || b.color, v => { b[k] = v; back.hidden = false; }, t(k));
      return row(t(k), '', back, swatch);
    };
    const cell = k => {
      const key = 'show' + k[0].toUpperCase() + k.slice(1);
      return h('div', { className: 'cell', 'data-device': k }, h('div', { className: 'mod-badge', html: icon(k) }),
        h('div', { className: 'label' }, h('b', { textContent: t('d.' + k) }), h('span', { className: 'level' }), h('small', { className: 'model', dir: 'ltr' })),
        toggle(() => b[key], v => b[key] = v, t('d.' + k)), h('div', { className: 'charge' }, h('i')));
    };
    const picks = screens.map(s => row(named(s), `\u200e${s.width} × ${s.height}\u200e`,
      toggle(() => b.selected.includes(s.name), v => { b.selected = v ? [...b.selected, s.name] : b.selected.filter(n => n !== s.name); seats(); }, named(s))));
    const pick = h('div', { className: 'rows', hidden: b.monitors !== 'selected' }, ...picks);
    // Where they are, on one screen at a time.
    const place = h('div', { className: 'rows' });
    const seats = () => {
      const shown = screens.filter(s => b.monitors === 'all' || (b.monitors === 'selected' ? b.selected.includes(s.name) : s.primary));
      const on = shown.find(s => s.name === seatOf) ?? shown[0] ?? screens[0];
      const seat = () => b.seats?.[on?.name] ?? { anchor: b.anchor, offsetX: b.offsetX, offsetY: b.offsetY };
      const sit = patch => (b.seats ??= {})[on.name] = { ...seat(), ...patch };
      const move = (k, least, most) => row(t(k), '', number(least, most, () => seat()[k], v => sit({ [k]: v }), t(k)));
      place.replaceChildren(...[
        shown.length > 1 ? row(t('seat'), t('seat.note'), h('div', { className: 'seg' }, ...shown.map(s => h('button', { textContent: named(s), className: s === on ? 'on' : '', ariaPressed: s === on, onclick: () => { seatOf = s.name; seats(); } })))) : null,
        row(t('anchor'), '', h('div', { dir: 'ltr' }, seg(['left', 'center', 'tray'].map(a => [a, t('a.' + a)]), () => seat().anchor, v => sit({ anchor: v })))),
        move('offsetX', -2500, 2500), move('offsetY', -20, 20)].filter(Boolean));
    };
    seats();
    const times = [15, 30, 60, 120, 300, 600];
    /// Corsair's program: only while it runs.
    const get = h('button', { className: 'ghost', textContent: t('icue.get'), onclick: async () => {
      get.disabled = true; get.textContent = t('icue.wait');
      try { await invoke('get_icue'); toast(t('icue.done')); } catch (e) { fail(e); }
      get.disabled = false; get.textContent = t('icue.get');
    } });
    const icue = h('div', { className: 'row', id: 'icue', hidden: true }, h('div', { className: 'label' }, h('b', { textContent: 'iCUE' }), h('span')),
      h('div', { className: 'choices' }, h('button', { className: 'ghost', textContent: t('icue.page'), onclick: () => invoke('icue_page') }), get));
    return [
      head('battery', () => S.battery = copy(D.battery)),
      master('battery', 'battery', 'battery', t('battery')),
      h('div', { className: 'cells' }, ...DEVICES.map(cell)),
      rows('battery', row(t('hideWindows'), t('hideWindows.note'), toggle(() => b.hideWindows, v => b.hideWindows = v, t('hideWindows')))),
      rows('battery', icue),
      group('g.look'),
      rows('battery', row(t('look'), t('look.note'), seg(['pill', 'inside', 'line'].map(k => [k, t('lk.' + k)]), () => b.look, v => b.look = v)), ...['icons', 'percent', 'bar', 'glow'].map(flip), num('scale', 70, 170, t('scale.note')), num('spacing', 4, 40),
        tone('color'), own('laptopColor'), own('mouseColor'), own('keyboardColor'), own('headsetColor'), own('controllerColor'), own('otherColor'), tone('textColor'),
        row(t('low'), t('low.note'), number(0, 50, () => b.lowLevel, v => b.lowLevel = v, t('low')), color(() => b.lowColor, v => b.lowColor = v, t('low'))),
        row(t('font'), '', select([...new Set([b.font, ...FONTS])].map(f => [f, f]), () => b.font, v => b.font = v, t('font')))),
      group('g.place'),
      rows('battery',
        row(t('monitors'), '', seg(['primary', 'all', 'selected'].map(m => [m, t('mo.' + m)]), () => b.monitors, v => { b.monitors = v; pick.hidden = v !== 'selected'; seats(); })), pick, place),
      group('g.alerts'),
      rows('battery', flip('alerts'), num('alertLevel', 5, 50),
        row(t('refresh'), '', h('button', { className: 'ghost', textContent: t('refresh.now'), onclick: () => invoke('refresh_batteries') }),
          select([...new Set([...times, b.refreshSeconds])].map(s => [String(s), s < 60 ? t('sec', s) : t('min', s / 60)]), () => String(b.refreshSeconds), v => b.refreshSeconds = +v, t('refresh')))),
    ];
  },
  program() {
    const act = (k, ...buttons) => row(t(k), t(k + '.note'), ...buttons);
    const btn = (k, onclick, cls = '') => h('button', { className: 'ghost ' + cls, textContent: t(k), onclick });
    /// What can't be taken back needs a second press.
    const sure = (k, f) => { const b = btn(k, () => { if (b.classList.contains('sure')) return f(); b.classList.add('sure'); b.textContent = t('sure'); setTimeout(() => { b.classList.remove('sure'); b.textContent = t(k); }, 4000); }, 'danger'); return b; };
    const start = h('input', { type: 'checkbox', checked: autostart, ariaLabel: t('autostart'), onchange: () => invoke('set_autostart', { on: start.checked }).then(v => start.checked = autostart = v).catch(e => { start.checked = autostart; fail(e); }) });
    return [
      head('program'),
      rows('',
        ...updateRows(),
        act('lang', seg([['ar', 'عربي'], ['en', 'English']], () => S.lang, v => { S.lang = v; render(); })),
        act('accent', h('div', { className: 'tones' }, ...tones())),
        act('bright', seg([['dark', t('bright.dark')], ['light', t('bright.light')]], () => S.theme, v => S.theme = v)),
        act('text', select([['', t('text.own')], ...[...new Set([S.text.font, ...FONTS])].filter(Boolean).map(f => [f, f])], () => S.text.font, v => S.text.font = v, t('font')),
          select([...new Set([0, 300, 400, 600, S.text.weight])].map(w => [String(w), [0, 300, 400, 600].includes(w) ? t('w.' + w) : String(w)]), () => String(S.text.weight), v => S.text.weight = +v, t('text.weight'))),
        act('win', h('output', { id: 'win-size', textContent: S.windowSize + '%' }), seg([['100', t('win.s')], ['110', t('win.m')], ['125', t('win.l')]], () => S.windowSize, v => { S.windowSize = +v; winSized(); })),
        act('autostart', h('label', { className: 'switch' }, start, h('i'))),
        act('look.file', btn('look.save', () => invoke('look_save').then(ok => ok && toast(t('look.saved'))).catch(fail)),
          btn('look.open', () => invoke('look_open').then(async ok => { if (ok) { await load(); render(); toast(t('look.opened')); } }).catch(fail))),
        act('backup', btn('backup.save', () => invoke('export').then(ok => ok && toast(t('backup.saved'))).catch(fail)),
          btn('backup.load', () => invoke('import').then(async ok => { if (ok) { await load(); render(); toast(t('backup.loaded')); } }).catch(fail))),
        act('all', sure('reset', () => { S = { ...copy(D), lang: S.lang, updates: S.updates, seen: S.seen, desk: { ...copy(D.desk), place: S.desk.place } }; changed(true); render(); toast(t('reset.done')); })),
        act('quit', btn('quit.do', () => invoke('stop'))),
        installed ? act('remove', btn('remove.do', () => invoke('uninstall').catch(fail), 'danger')) : ''),
    ];
  },
  about: aboutPage,
};

const isRadius = s => /^\s*CornerRadius\s*=\s*\d+\s*$/.test(s);
const radius = () => +(S.notify.rules.flatMap(r => r.styles).find(isRadius)?.split('=')[1] ?? 8);
const setRadius = v => S.notify.rules.forEach(r => r.styles = r.styles.map(s => isRadius(s) ? 'CornerRadius=' + v : s));

function style(id, ico, extra) {
  const s = S[id];
  const own = D[id].rules.length > 0;
  const rulesSwitch = toggle(() => s.useRules, v => { s.useRules = v; }, t('rulesOn'));
  const themes = [['', t('theme.none')], ...THEMES[id].map(x => Array.isArray(x) ? x : [x, x])];
  return [
    head(id, () => { S[id] = copy(D[id]); if (id === 'start') S.menu = copy(D.menu); }),
    master(ico, id, id, t(id)),
    ...(id === 'start' ? [menuParts(), group('s.ready')] : []),
    rows(id,
      extra?.(),
      row(t('theme'), t('theme.note'), select(themes, () => s.theme, v => {
        const was = s.theme;
        s.theme = v;
        if (own && !!was !== !!v && s.useRules === !!v) {
          s.useRules = !v;
          $('input', rulesSwitch).checked = !v;
          toast(t(v ? 'theme.swap' : 'theme.back'));
        }
      }, t('theme'))),
      id === 'start' ? row(t('layout'), t('layout.note'), select(LAYOUTS.map(l => [l, t('l.' + l)]), () => s.layout ?? '', v => s.layout = v, t('layout'))) : null,
      row(t('rulesOn'), t('rulesOn.note', s.rules.length), rulesSwitch),
      advanced(s)),
  ];
}

function advanced(s) {
  const body = h('div', { className: 'rules-body' });
  const lines = (k) => [h('b', { className: 'group', textContent: t(k) }), h('textarea', { className: 'lines', rows: 1, spellcheck: false, placeholder: t('lines.note'), ariaLabel: t(k), value: s[k].join('\n'),
    onchange: e => { s[k] = e.target.value.split('\n').filter(x => x.trim()); changed(true); } })];
  const card = rule => {
    const el = h('div', { className: 'rule' },
      h('input', { value: rule.target, spellcheck: false, placeholder: t('adv.target'), ariaLabel: t('adv.target'), onchange: e => { rule.target = e.target.value.trim(); changed(true); } }),
      h('button', { textContent: '✕', title: t('adv.del'), ariaLabel: t('adv.del'), onclick: () => { s.rules.splice(s.rules.indexOf(rule), 1); el.remove(); changed(true); } }),
      h('textarea', { rows: 1, spellcheck: false, placeholder: t('adv.styles'), ariaLabel: t('adv.styles'), value: rule.styles.join('\n'), onchange: e => { rule.styles = e.target.value.split('\n').filter(x => x.trim()); changed(true); } }));
    return el;
  };
  const add = h('button', { className: 'ghost', textContent: t('adv.add'), onclick: () => { const rule = { target: '', styles: [] }; s.rules.push(rule); const el = card(rule); add.before(el); $('input', el).focus(); } });
  // Built when it's opened: the Start menu has many.
  return h('details', { className: 'rules', ontoggle: e => { if (e.target.open && !body.firstChild) body.append(...s.rules.map(card), add, ...lines('constants'), ...lines('variables')); } },
    h('summary', {}, label(t('adv'), t('adv.note'))), body);
}

/// The colors of the program: on the first page's taskbar, and on the program's page.
const tone = (c, onclick) => h('button', { 'data-c': c, title: t('c.' + c), ariaLabel: t('accent') + ': ' + t('c.' + c), onclick });
function tones() {
  // It opens with the color that is on now.
  const now = () => S.accent[0] === '#' ? S.accent : '#' + getComputedStyle(document.documentElement).getPropertyValue('--a').trim().split(/\s+/).map(n => hex2(+n)).join('');
  const own = tone('own', () => pickColor(own, now(), v => { S.accent = v; changed(); }, () => changed(true)));
  return [...ACCENTS.map(c => tone(c, () => { S.accent = c; changed(true); })), own];
}

function home() {
  $('#tones').replaceChildren(...tones());
  $('#tones').ariaLabel = t('accent');
  $('#strip').replaceChildren(...[['size', 'taskbar'], ['glass', 'taskbar'], ['radius', 'notify']].map(([k, go]) =>
    h('button', { className: 'stat', onclick: () => show(go) }, h('span', { className: 'stat-icon', html: icon(k) }), h('div', {}, h('strong', { id: 'stat-' + k }), h('span', { textContent: t('stat.' + k) })))));
  $('#parts').replaceChildren(...PARTS.map(([name, go, key, state]) => h('div', { className: 'mod' + (['battery', 'desk', 'dock', 'mishmish'].includes(key) ? ' wide' : ''), 'data-on': key },
    h('div', { className: 'mod-badge', html: icon(name) }),
    h('div', { className: 'label', onclick: () => show(go) }, h('b', { textContent: t(name) }), h('span', {}, h('span', { className: 'state', 'data-state': state, 'data-key': key }))),
    key === 'battery' ? h('div', { className: 'chips' }) : key === 'desk' ? h('div', { className: 'marks' }, ...DESK_ITEMS.map(k => h('span', { 'data-mark': k, title: t('i.' + k), html: icon(k) })))
      : key === 'dock' ? h('div', { className: 'marks tiny', dir: 'ltr' }, ...S.dock.items.filter(i => i.path !== '-').slice(0, 12).map(dockPicture)) : null,
    toggle(() => S[key].on, v => { S[key].on = v; if (key === 'explorer' && !v) toast(t('explorer.offToast')); }, t(name)))));
}

/// What follows the settings without the page being built again.
function live() {
  document.documentElement.dataset.theme = S.theme; accentOn(document.documentElement, S.accent); wordsOn(document.documentElement, { font: S.text.font });
  const mine = S.accent[0] === '#' ? 'own' : S.accent;
  document.querySelectorAll('[data-c]').forEach(b => { b.classList.toggle('on', b.dataset.c === mine); b.ariaPressed = b.dataset.c === mine; });
  const b = S.taskbar.on ? S.taskbar : { height: 48, icon: 24, button: 44 };
  const g = S.glass.on ? S.glass : { mode: 'normal', line: true };
  const desk = $('.desk'), bar = $('.desk-bar');
  desk.style.setProperty('--h', b.height + 'px'); desk.style.setProperty('--i', b.icon + 'px'); desk.style.setProperty('--b', b.button + 'px');
  desk.style.setProperty('--rad', (S.notify.on && S.notify.useRules ? radius() : 8) + 'px');
  bar.style.background = g.mode === 'normal' ? 'rgba(28,30,38,.94)' : g.mode === 'acrylic' ? `linear-gradient(${g.tint}, ${g.tint}), rgba(40,42,54,.35)` : g.tint;
  bar.style.backdropFilter = g.mode === 'acrylic' ? 'blur(18px)' : 'none';
  bar.style.borderTopColor = g.line ? 'rgba(255,255,255,.16)' : 'transparent';
  $('#stat-size').textContent = '\u200e' + b.height + ' px'; $('#stat-glass').textContent = t('m.' + g.mode);
  $('#stat-radius').textContent = '\u200e' + (S.notify.on && S.notify.useRules ? radius() : 8) + ' px';
  document.querySelectorAll('[data-on]').forEach(el => { const on = S[el.dataset.on].on; el.classList.toggle('enabled', on); const i = $('input', el); if (i) i.checked = on; });
  document.querySelectorAll('[data-rows]').forEach(el => { const k = el.dataset.rows; const off = !!k && !S[k].on; el.classList.toggle('off', off); el.inert = off; });
  document.querySelectorAll('.state[data-key]').forEach(el => {
    let s = S[el.dataset.key].on ? states[el.dataset.state] ?? 'starting' : 'off';
    if (s === 'off' && S[el.dataset.key].on) s = 'starting';
    el.className = 'state ' + s;
    const text = T.ar[`st.${el.dataset.state}.${s}`] ? t(`st.${el.dataset.state}.${s}`) : s === 'symbols' && states.symbolsError ? t('st.symbolsError') : t('st.' + s);
    el.textContent = text + (el.dataset.note && s === 'on' ? ' · ' + el.dataset.note : '');
    el.title = el.textContent;
  });
  // These have no line of their own for how they do: only trouble is told.
  document.querySelectorAll('[data-logo]').forEach(el => {
    const bad = S.logo[el.dataset.logo] && ['failed', 'conflict', 'paused'].includes(states.logo);
    el.hidden = !bad;
    el.className = 'state ' + (states.logo ?? '');
    el.textContent = bad ? t('st.' + states.logo) : '';
  });
  document.querySelectorAll('[data-retry]').forEach(el => el.hidden = !['paused', 'failed'].includes(states[el.dataset.retry]));
  batteries();
  notchTaken();
  document.querySelectorAll('[data-mark]').forEach(el => el.classList.toggle('on', S.desk.on && S.desk[el.dataset.mark].on));
  const on = PARTS.filter(p => S[p[2]].on);
  $('#hero-lead').textContent = t(!on.length ? 'lead.off' : on.some(p => ['failed', 'conflict', 'paused'].includes(states[p[3]]) || states.symbolsError) ? 'lead.some' : 'lead.ok');
}

/// How full each device is, on its page and on the first one.
function batteries() {
  const all = S.battery.on ? states.devices ?? [] : [];
  document.querySelectorAll('[data-device]').forEach(el => {
    const mine = all.filter(d => d.kind === el.dataset.device), d = mine[0];
    el.classList.toggle('enabled', !!d);
    el.classList.toggle('low', mine.some(d => d.percent <= S.battery.lowLevel));
    $('.level', el).textContent = mine.map(d => '\u200e' + d.percent + '%\u200e' + (d.charging ? ' · ' + t('charging') : '')).join(S.lang === 'en' ? ', ' : '، ') || t(el.dataset.device === 'laptop' ? 'laptop.none' : 'away');
    $('.model', el).textContent = $('.model', el).title = mine.map(d => d.name).filter(Boolean).join(' · ');
    $('.charge i', el).style.width = (d?.percent ?? 0) + '%';
  });
  $('.chips')?.replaceChildren(...all.map(d => h('span', { className: 'chip' + (d.percent <= S.battery.lowLevel ? ' low' : ''), title: d.name || t('d.' + d.kind), html: icon(d.kind) + `<b>${d.percent}%</b>` })));
  const icue = $('#icue'), state = S.battery.on ? states.icue : '';
  if (!icue) return;
  icue.hidden = icue.parentNode.hidden = !state;
  $('.label span', icue).textContent = state ? t('icue.' + state) : '';
  $('.choices', icue).hidden = state !== 'missing';
}

function show(id) {
  pickerOpen?.close();
  if (held && id !== 'start') { hold(false); invoke('hold_start', { on: false }); }
  page = id;
  document.querySelectorAll('.page').forEach(p => p.classList.toggle('on', p.id === id));
  document.querySelectorAll('.nav').forEach(b => { b.classList.toggle('on', b.value === id); b.ariaCurrent = b.value === id ? 'page' : null; });
  $('#title').textContent = t(id);
  $('#' + id).scrollTop = 0;
  if (id === 'mishmish') friendAsk();
}
/// Drawn again, whoever reads it stays at the same place.
function again(draw) {
  const el = $('#' + page), at = el?.scrollTop ?? 0;
  draw();
  if (el) el.scrollTop = at;
}

/// "desk" is a page, "dock:5" is an icon of the dock, "notch:music" is a tab.
function go(to) {
  const [id, item] = to.split(':');
  if (!PAGES.includes(id)) return;
  if (id === 'notch') {
    if (notchTabs[item]) { notchTab = item; notchBody(); }
    return show(id);
  }
  if (item) {
    dockItem = +item;
    dockChanged(S.dock);
  }
  show(id);
  if (item) $('.dock-icon.on')?.scrollIntoView({ block: 'center' });
}

function render() { again(renderAll); }
function renderAll() {
  pickerOpen?.close();
  document.documentElement.lang = S.lang;
  document.documentElement.dir = S.lang === 'en' ? 'ltr' : 'rtl';
  document.querySelectorAll('[data-t]').forEach(el => el.textContent = t(el.dataset.t));
  $('#nav').replaceChildren(...PAGES.map(p => h('button', { className: 'nav', value: p, onclick: () => show(p), html: icon(p) + '<span></span>' })));
  document.querySelectorAll('#nav button').forEach(b => { b.lastElementChild.textContent = t(b.value); });
  home();
  $('#by').title = t('about.by');
  for (const [id, f] of Object.entries(build)) $('#' + id).replaceChildren(...f().filter(Boolean));
  notchBody();
  live();
  updateBar();
  show(page);
}

/// True if something is different from what the page shows. The page's
/// controls hold on to S, so it is only replaced when they are built again.
async function load() {
  const all = await invoke('load');
  updateFound(all);
  const now = JSON.stringify([all.settings, all.autostart, all.screens, all.kept?.favorites, all.kept?.khatma]);
  if (now === JSON.stringify([S, autostart, screens, kept.favorites, kept.khatma])) return false;
  S = all.settings; D = all.defaults; autostart = all.autostart; installed = all.installed; screens = all.screens; kept = all.kept ?? {};
  $('#ver').textContent = all.version;
  return true;
}
async function poll() {
  if (document.hidden) return;
  const now = await invoke('status');
  if (JSON.stringify(now) !== JSON.stringify(states)) { states = now; live(); }
}

$('#close').onclick = () => win.close();
$('#min').onclick = () => win.minimize();
$('#by').onclick = () => show('about');
/// In Arabic more of the page is there than is seen (src/panel.rs): this wide.
window.wide = n => document.documentElement.style.setProperty('--wide', n + 'px');
/// The words of this window, in percent.
const resize = size => { S.windowSize = Math.min(150, Math.max(80, size)); winSized(); changed(true); };
// As in a browser. By the key's place too, for keyboards that are set to Arabic.
document.addEventListener('keydown', e => {
  if (!S || !e.ctrlKey || e.altKey || e.metaKey) return;
  const by = e.key === '+' || e.key === '=' || e.code === 'Equal' || e.code === 'NumpadAdd' ? 10 : e.key === '-' || e.code === 'Minus' || e.code === 'NumpadSubtract' ? -10 : e.code === 'Digit0' || e.code === 'Numpad0' ? 0 : null;
  if (by == null) return;
  e.preventDefault();
  // From 93 % to 100 %, not to 103 %.
  resize(by ? (by > 0 ? Math.floor : Math.ceil)(S.windowSize / 10) * 10 + by : 100);
  sizing(S.windowSize);
});
/// The size is shown while it changes.
let sizingEnd;
const sizing = size => {
  const el = $('#win-now');
  el.textContent = size + '%'; el.classList.add('on');
  clearTimeout(sizingEnd); sizingEnd = setTimeout(() => el.classList.remove('on'), 700);
};
const winSized = () => { const now = $('#win-size'); if (now) { now.textContent = S.windowSize + '%'; now.parentNode.querySelector('.seg').mark(); } };
window.__TAURI__.event.listen('window-size', e => { if (S) [S.windowWide, S.windowTall] = e.payload; });
$('#hero').addEventListener('pointermove', e => { const r = e.currentTarget.getBoundingClientRect(); e.currentTarget.style.setProperty('--gx', e.clientX - r.left + 'px'); e.currentTarget.style.setProperty('--gy', e.clientY - r.top + 'px'); });
document.addEventListener('contextmenu', e => { if (!e.target.matches('input, textarea')) e.preventDefault(); });

// The tray menu and the taskbar change the same settings: they are read again on return.
window.addEventListener('focus', async () => { if (await load()) render(); });
// Dragged on the desktop while this window is open.
window.__TAURI__.event.listen('desk', e => { if (S) S.desk.places = e.payload.desk.places; });
// The Start menu that was kept open.
window.__TAURI__.event.listen('held', e => { hold(e.payload === 'open'); if (e.payload === 'failed') toast(t('s.hold.failed'), true); });
// Changed in the control center itself.
window.__TAURI__.event.listen('control', e => { if (!S || JSON.stringify(S.control) === JSON.stringify(e.payload.control)) return; S.control = e.payload.control; $('#control').replaceChildren(...build.control().filter(Boolean)); live(); });
// The same for Notchi.
window.__TAURI__.event.listen('notch-set', e => { if (!S || JSON.stringify(S.notch) === JSON.stringify(e.payload)) return; S.notch = e.payload; notchBody(); });
// Arranged on the desktop, with everything about it.
window.__TAURI__.event.listen('edited', e => { if (S && JSON.stringify([S.desk, S.dock]) !== JSON.stringify([e.payload.desk, e.payload.dock])) { Object.assign(S, e.payload); render(); } });
window.__TAURI__.event.listen('dock', e => S && dockChanged(e.payload));
// Files that are dragged over this window.
window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(({ payload: p }) => {
  const at = p.position ? [p.position.x / devicePixelRatio, p.position.y / devicePixelRatio] : [];
  if (p.type === 'drop') dockFiles?.drop(p.paths, ...at);
  else if (p.type === 'leave') dockFiles?.leave();
  else dockFiles?.over(...at);
});
window.__TAURI__.event.listen('page', e => go(e.payload));
updateListen();

// The light around the picture, while someone looks. Not as an endless
// animation: that is drawn as often as the screen shows a picture.
// It rests when nobody has touched the window for a while, and under a card.
let touchedAt = 0;
for (const e of ['pointermove', 'keydown', 'focus']) addEventListener(e, () => touchedAt = performance.now(), { passive: true });
setInterval(() => { if (page === 'home' && document.hasFocus() && performance.now() - touchedAt < 15e3 && !$('.news')) $('.beam span').style.offsetDistance = performance.now() / 140 % 100 + '%'; }, 1000 / 20);
Promise.all([load(), invoke('wide').then(window.wide)]).then(async () => { states = await invoke('status'); render(); go(location.hash.slice(1)); setInterval(poll, 1000); news(); }).catch(fail);
