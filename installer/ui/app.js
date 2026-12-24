const T = {
  ar: {
    'step.setup': 'الإعداد', 'step.work': 'التثبيت', 'step.done': 'جاهز', title: 'تثبيت Flix Desk', update: 'تحديث Flix Desk', 'setup.lead': 'كل شكل ويندوز في برنامج واحد، بإعداداتك نفسها.',
    dir: 'مكان التثبيت', change: 'تغيير', autostart: 'التشغيل مع ويندوز', 'autostart.note': 'بدونه يعود شكل ويندوز الأصلي بعد كل إعادة تشغيل', desktop: 'اختصار على سطح المكتب', start: 'اختصار في قائمة ابدأ',
    size: n => `الحجم ${n} MB تقريبًا`, go: 'تثبيت', goUpdate: 'تحديث', installing: 'جارٍ التثبيت…', removing: 'جارٍ الإزالة…', done: 'تم التثبيت', updated: 'تم التحديث', doneLead: 'كل شيء جاهز. شغّل Flix Desk ليُطبَّق شكلك فورًا.', run: 'شغّل Flix Desk', close: 'إغلاق',
    'rm.title': 'إزالة Flix Desk', 'rm.lead': 'يعود شكل ويندوز الأصلي، وتُحذف ملفات البرنامج واختصاراته.', 'rm.settings': 'احذف إعداداتي أيضًا', 'rm.settings.note': 'إذا تركته مطفأً، تعود إعداداتك عند تثبيته مرة أخرى', 'rm.note': 'سيعيد Explorer تشغيل نفسه، ويختفي شريط المهام بضع ثوانٍ ثم يعود.', 'rm.go': 'أزل Flix Desk',
    removed: 'أُزيل Flix Desk', removedLead: 'عاد ويندوز إلى شكله الأصلي.', running: '‏Flix Desk ما زال يعمل. أغلقه وحاول مرة أخرى', folder: 'تعذّرت الكتابة في هذا المجلد، جرّب غيره', disk: 'المساحة غير كافية', failed: 'حدث خطأ: ', version: v => `الإصدار ${v}`,
  },
  en: {
    'step.setup': 'Setup', 'step.work': 'Install', 'step.done': 'Ready', title: 'Install Flix Desk', update: 'Update Flix Desk', 'setup.lead': "The whole look of your Windows in one program, with your own settings.",
    dir: 'Where it goes', change: 'Change', autostart: 'Start with Windows', 'autostart.note': "Without it, Windows' own look comes back after every restart", desktop: 'Desktop shortcut', start: 'Start menu shortcut',
    size: n => `About ${n} MB`, go: 'Install', goUpdate: 'Update', installing: 'Installing…', removing: 'Removing…', done: 'Installed', updated: 'Updated', doneLead: 'Everything is ready. Start Flix Desk and your look is on.', run: 'Start Flix Desk', close: 'Close',
    'rm.title': 'Remove Flix Desk', 'rm.lead': "Windows gets its own look back, and the program's files and shortcuts go.", 'rm.settings': 'Delete my settings too', 'rm.settings.note': 'Leave it off to find your settings again if you install it later', 'rm.note': 'Explorer restarts itself: the taskbar goes away for a few seconds and comes back.', 'rm.go': 'Remove Flix Desk',
    removed: 'Flix Desk is removed', removedLead: 'Windows has its own look again.', running: 'Flix Desk is still running. Close it and try again', folder: "Can't write in this folder. Try another one", disk: 'Not enough space', failed: "Didn't work: ", version: v => `Version ${v}`,
  },
};
const tauri = window.__TAURI__, invoke = tauri.core.invoke, win = tauri.window.getCurrentWindow();
const $ = id => document.getElementById(id);
let info, lang = 'ar', page = 'setup', ended = '';
const t = (k, ...a) => typeof T[lang][k] === 'function' ? T[lang][k](...a) : T[lang][k];

function show(id) {
  page = id;
  document.querySelectorAll('.page').forEach(p => p.classList.toggle('on', p.id === id));
  const at = ['setup', 'work', 'done'].indexOf(id);
  document.querySelectorAll('#steps li').forEach((li, i) => { li.classList.toggle('on', i === at); li.classList.toggle('past', i < at); });
}
function words() {
  const removing = info.mode === 'uninstall';
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === 'en' ? 'ltr' : 'rtl';
  document.querySelectorAll('[data-t]').forEach(el => el.textContent = t(el.dataset.t));
  document.querySelectorAll('#lang button').forEach(b => { b.classList.toggle('on', b.value === lang); b.ariaPressed = b.value === lang; });
  $('title').textContent = $('setup-title').textContent = t(removing ? 'rm.title' : info.installed ? 'update' : 'title');
  $('go').textContent = t(info.installed ? 'goUpdate' : 'go');
  $('size').textContent = t('size', info.size_mb);
  $('version').textContent = t('version', info.version);
  $('work-title').textContent = t(removing ? 'removing' : 'installing');
  if (ended) { $('done-title').textContent = t(ended); $('done-lead').textContent = t(ended === 'removed' ? 'removedLead' : 'doneLead'); }
}
function toast(text) {
  $('toast').textContent = text;
  $('toast').classList.add('show');
  clearTimeout(toast.t);
  toast.t = setTimeout(() => $('toast').classList.remove('show'), 4500);
}
function progress(done, total, file) {
  const p = total ? Math.floor(done / total * 100) : 0;
  $('fill').style.width = p + '%'; $('percent').textContent = p + '%'; $('file').textContent = file;
}
function finished(how) { ended = how; $('run').hidden = how === 'removed'; words(); show('done'); }
const leave = () => page === 'work' ? null : invoke('leave', { removed: ended === 'removed' });

$('lang').onclick = e => { if (e.target.value) { lang = e.target.value; words(); } };
$('close').onclick = $('finish').onclick = leave;
$('min').onclick = () => win.minimize();
$('pick').onclick = async () => {
  const d = await tauri.dialog.open({ directory: true, defaultPath: info.dir });
  if (d) $('dir').textContent = /\\(flix desk|glassbar)$/i.test(d) ? d : d.replace(/\\$/, '') + '\\Flix Desk';
};
$('go').onclick = () => { progress(0, 1, ''); show('work'); invoke('install', { choice: { dir: $('dir').textContent, desktop: $('desktop').checked, start: $('start').checked, autostart: $('autostart').checked, lang } }); };
$('rm-go').onclick = () => { progress(0, 1, ''); $('percent').textContent = ''; show('work'); let p = 0; const id = setInterval(() => { p = ended || page !== 'work' ? clearInterval(id) : Math.min(92, p + (92 - p) * .06 + .2); if (p) $('fill').style.width = p + '%'; }, 120); invoke('uninstall', { settings: $('rm-settings').checked }); };
$('run').onclick = () => invoke('launch', { dir: $('dir').textContent }).catch(e => toast(t('failed') + e));
document.addEventListener('contextmenu', e => e.preventDefault());

tauri.event.listen('progress', e => progress(e.payload.done, e.payload.total, e.payload.file));
tauri.event.listen('finished', () => finished(info.installed ? 'updated' : 'done'));
tauri.event.listen('removed', () => finished('removed'));
tauri.event.listen('failed', e => { show(info.mode === 'uninstall' ? 'remove' : 'setup'); toast(T[lang][e.payload] ? t(e.payload) : t('failed') + e.payload); });

invoke('info').then(i => {
  info = i; lang = i.lang === 'en' ? 'en' : 'ar';
  $('dir').textContent = $('rm-dir').textContent = i.dir;
  for (const k of ['autostart', 'desktop', 'start']) $(k).checked = i[k];
  if (i.mode === 'uninstall') $('steps').hidden = true;
  words();
  show(i.mode === 'uninstall' ? 'remove' : 'setup');
});
