// New versions: the bar under the title, the rows of the program's page, and
// what is new, told once after an update. The work is done in src/update.rs.
const UPDATE_TEXT = {
  ar: {
    'up.new': v => `يوجد تحديث جديد: \u200e${v}\u200e`, 'up.do': 'حدّث الآن', 'up.load': 'جارٍ تنزيل التحديث…', 'up.end': 'جارٍ تركيب التحديث. يُغلق البرنامج ويعود تلقائيًا',
    'up.again': 'حاول مرة أخرى', 'up.disk': 'فشل التحديث: تعذّرت الكتابة على القرص. تأكد من وجود مساحة فارغة', 'up.file': 'فشل التحديث: لم يصل الملف كاملًا',
    'up.net': 'فشل التحديث: تحقق من الإنترنت', 'up.folder': 'هذه النسخة غير مثبّتة على الجهاز. نزّل ملف التثبيت من صفحة المشروع', 'up.stuck': 'لم يكتمل التحديث. نسختك الحالية كما هي',
    updates: 'التحديث التلقائي', 'updates.note': 'يتحقق تلقائيًا من وجود نسخة جديدة. لا ينزل شيء قبل أن تضغط',
    check: 'نسخة البرنامج', 'check.do': 'ابحث عن تحديث', 'check.wait': 'جارٍ التحقق…', 'check.none': 'لديك آخر نسخة', 'check.fail': 'تعذّر الوصول إلى صفحة التحديث. تحقق من الإنترنت',
    'check.back': v => `لم تعمل النسخة \u200e${v}\u200e على جهازك، فعادت نسختك القديمة مع إعداداتها`,
    'news.title': 'ما الجديد', 'news.version': v => `النسخة \u200e${v}\u200e`, 'news.ok': 'حسنًا، لنبدأ',
  },
  en: {
    'up.new': v => `Update available: ${v}`, 'up.do': 'Update now', 'up.load': 'Downloading the update…', 'up.end': 'Installing the update. Flix Desk closes and comes back by itself',
    'up.again': 'Try again', 'up.disk': "The update didn't work: it couldn't be saved. Check that there is free space", 'up.file': "The update didn't work: the file didn't arrive whole",
    'up.net': "The update didn't work: check your internet", 'up.folder': "This copy isn't installed. Get the installer from the project's page", 'up.stuck': "The update didn't finish. Your version is as it was",
    updates: 'Look for updates', 'updates.note': 'Tells you about new versions. Nothing is downloaded before you press the button',
    check: 'Version', 'check.do': 'Look for a new one', 'check.wait': 'Looking…', 'check.none': 'You have the latest version', 'check.fail': "Couldn't reach the update page. Check your internet",
    'check.back': v => `Version ${v} didn't start on this computer, so your old one came back with its settings`,
    'news.title': "What's new", 'news.version': v => `Version ${v}`, 'news.ok': 'Got it',
  },
};
const UPDATE_ICON = {
  // For the list of what is new.
  edge: '<rect x="3" y="7" width="18" height="10" rx="5"/><path d="M8 3.500h5M11 20.500h5"/>',
  order: '<rect x="3" y="8" width="5" height="5" rx="1.500"/><rect x="16" y="8" width="5" height="5" rx="1.500"/><path d="M12 5v11M9.800 7.200L12 5l2.200 2.200M9.800 13.800L12 16l2.200-2.200M4 20h16"/>',
  eyes: '<ellipse cx="7.500" cy="12" rx="4" ry="5.500"/><ellipse cx="16.500" cy="12" rx="4" ry="5.500"/><path d="M8.500 11v2M17.500 11v2"/>',
  palette: '<path d="M12 3.500a8.500 8.500 0 1 0 0 17c1.500 0 2-1 1.600-2.100-.5-1.400.3-2.400 1.700-2.400h2.200a3 3 0 0 0 3-3c0-5.200-3.800-9.500-8.500-9.500z"/><path d="M7.800 12h.01M9.800 8h.01M14.500 8h.01"/>',
  update: '<path d="M12 4v11M7.500 10.500L12 15l4.500-4.500M5 19.500h14"/>',
  shield: '<path d="M12 3.500l7 2.700v5.300c0 4.300-2.900 7.400-7 9-4.100-1.600-7-4.700-7-9V6.200z"/><path d="M9 11.800l2.200 2.200 4-4.200"/>',
};

/// step: "" (nothing new), new, load, end or an error's text.
const up = { version: '', step: '', percent: 0, back: '', mine: '' };
const upError = e => t(e === 'disk' ? 'up.disk' : e === 'file' ? 'up.file' : e === 'not installed' ? 'up.folder' : /^(internet|answer)/.test(e) ? 'up.net' : 'up.stuck');

function updateBar() {
  const bar = $('#update'), busy = up.step === 'load' || up.step === 'end';
  bar.hidden = !up.step;
  bar.className = 'update ' + (up.step === 'new' || busy ? up.step : 'bad');
  bar.style.setProperty('--p', (up.step === 'end' ? 100 : up.step === 'load' ? up.percent : 0) + '%');
  $('.update-text', bar).textContent = up.step === 'new' ? t('up.new', up.version) : busy ? t('up.' + up.step) : up.step ? upError(up.step) : '';
  $('.update-percent', bar).textContent = up.step === 'load' ? '\u200e' + up.percent + '%' : '';
  const button = $('button', bar);
  button.hidden = busy;
  button.textContent = t(up.step === 'new' ? 'up.do' : 'up.again');
}

function updateFound(all) {
  up.mine = all.version;
  up.back = all.updateFailed ?? '';
  if (all.updating && !['load', 'end'].includes(up.step)) up.step = 'load';
  else if (all.update && !up.step) [up.version, up.step] = [all.update.version, 'new'];
  updateBar();
}

async function updateNow() {
  up.step = 'load'; up.percent = 0;
  updateBar();
  try {
    await invoke('install_update');
    up.step = 'end';
    updateBar();
    // The installer ends this program within seconds.
    setTimeout(async () => { if (up.step === 'end' && !(await invoke('load')).updating) { up.step = 'stuck'; updateBar(); } }, 45000);
  } catch (e) {
    up.step = String(e);
    updateBar();
  }
}

/// The rows of the program's page.
function updateRows() {
  const note = h('span', { textContent: up.back ? t('check.back', up.back) : '\u200e' + up.mine });
  const button = h('button', { className: 'ghost', textContent: t('check.do'), onclick: async () => {
    button.disabled = true; note.textContent = t('check.wait');
    try {
      const found = await invoke('check_update');
      if (found) { [up.version, up.step] = [found.version, 'new']; updateBar(); }
      note.textContent = found ? t('up.new', found.version) : '\u200e' + up.mine + '\u200e · ' + t('check.none');
    } catch { note.textContent = t('check.fail'); }
    button.disabled = false;
  } });
  return [
    h('div', { className: 'row' }, h('div', { className: 'label' }, h('b', { textContent: t('check') }), note), button),
    row(t('updates'), t('updates.note'), toggle(() => S.updates, v => S.updates = v, t('updates'))),
  ];
}

/// Is version a newer than b?
const newer = (a, b) => { const [x, y] = [a, b].map(v => v.split('.').map(Number)), i = x.findIndex((n, i) => n !== y[i]); return i >= 0 && x[i] > y[i]; };
/// Once after each update, with every version that came since the last one
/// that was read. When it is asked for: all of them.
async function news(asked) {
  if ((S.seen === up.mine && !asked) || $('.news')) return;
  const all = await fetch('news.json').then(r => r.json()).catch(() => ({}));
  const lang = S.lang === 'en' ? 'en' : 'ar', from = /^\d+\.\d+\.\d+$/.test(S.seen) ? S.seen : null;
  const list = all[up.mine]?.[lang];
  const older = Object.keys(all).filter(v => newer(up.mine, v) && (asked || from && newer(v, from)));
  const read = () => { S.seen = up.mine; changed(true); };
  if (!list) return read();
  const close = () => { shade.classList.add('gone'); watch.disconnect(); setTimeout(() => shade.remove(), 200); read(); };
  const button = h('button', { className: 'go', textContent: t('news.ok'), onclick: close });
  const entries = list => list.map(([k, title, text]) => h('li', {}, h('div', { className: 'mod-badge', html: icon(k) }), h('div', {}, h('b', { textContent: title }), h('span', { textContent: text }))));
  const box = h('div', { className: 'news-list', tabIndex: 0 }, h('ul', {}, ...entries(list)), ...older.flatMap(v => [h('h3', { textContent: t('news.version', v) }), h('ul', {}, ...entries(all[v][lang]))]));
  // The edge fades where there is more to see.
  const edges = () => { box.classList.toggle('up', box.scrollTop > 4); box.classList.toggle('down', box.scrollTop + box.clientHeight < box.scrollHeight - 4); };
  box.onscroll = edges;
  const watch = new ResizeObserver(edges); watch.observe(box);
  const shade = h('div', { className: 'news', onkeydown: e => e.key === 'Escape' && close() },
    h('div', { className: 'news-card', role: 'dialog', ariaModal: 'true', ariaLabel: t('news.title') },
      h('div', { className: 'news-head' }, h('img', { src: 'mark.png', alt: '', draggable: false }), h('div', {}, h('small', { textContent: t('news.version', up.mine) }), h('h2', { textContent: t('news.title') }))),
      box, button));
  $('.app').append(shade);
  button.focus({ focusVisible: false });
}

/// From app.js, which has what this needs.
function updateListen() {
  const { listen } = window.__TAURI__.event;
  listen('update', e => { if (['load', 'end'].includes(up.step)) return; [up.version, up.step] = [e.payload.version, 'new']; updateBar(); });
  listen('update-progress', e => { up.step = 'load'; up.percent = e.payload; updateBar(); });
  $('#update button').onclick = updateNow;
}
