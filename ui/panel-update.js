// New versions: the bar under the title, the rows of the program's page, and
// what is new, told once after an update. The work is done in src/update.rs.
const UPDATE_TEXT = {
  ar: {
    'up.new': v => `في تحديث جديد: \u200e${v}\u200e`, 'up.do': 'حدّث الآن', 'up.load': 'عم ينزل التحديث…', 'up.end': 'عم يتركّب التحديث. البرنامج بيسكّر وبيرجع لحاله',
    'up.again': 'جرّب مرة ثانية', 'up.disk': 'التحديث ما زبط: ما قدر يكتب على القرص. تأكد إنه في مكان فاضي', 'up.file': 'التحديث ما زبط: الملف ما وصل كامل',
    'up.net': 'التحديث ما زبط: تأكد من الإنترنت', 'up.folder': 'هي النسخة مو مركّبة على الجهاز. نزّل ملف التركيب من صفحة المشروع', 'up.stuck': 'التحديث ما كمّل. نسختك الحالية مثل ما هي',
    updates: 'التحديث التلقائي', 'updates.note': 'بيشوف لحاله إذا في نسخة جديدة. ما بينزل شي قبل ما تضغط إنت',
    check: 'نسخة البرنامج', 'check.do': 'شوف إذا في جديد', 'check.wait': 'عم يشوف…', 'check.none': 'عندك آخر نسخة', 'check.fail': 'ما قدر يوصل لصفحة التحديث. تأكد من الإنترنت',
    'check.back': v => `النسخة \u200e${v}\u200e ما اشتغلت على جهازك، فرجعت نسختك القديمة مع إعداداتها`,
    made: 'من شو معمول GlassBar', 'made.note': 'كل المشاريع والناس اللي اعتمد عليهم', 'made.do': 'افتح الصفحة',
    'news.title': 'شو الجديد', 'news.version': v => `النسخة \u200e${v}\u200e`, 'news.ok': 'تمام، يلا',
  },
  en: {
    'up.new': v => `Update available: ${v}`, 'up.do': 'Update now', 'up.load': 'Downloading the update…', 'up.end': 'Installing the update. GlassBar closes and comes back by itself',
    'up.again': 'Try again', 'up.disk': "The update didn't work: it couldn't be saved. Check that there is free space", 'up.file': "The update didn't work: the file didn't arrive whole",
    'up.net': "The update didn't work: check your internet", 'up.folder': "This copy isn't installed. Get the installer from the project's page", 'up.stuck': "The update didn't finish. Your version is as it was",
    updates: 'Look for updates', 'updates.note': 'Tells you about new versions. Nothing is downloaded before you press the button',
    check: 'Version', 'check.do': 'Look for a new one', 'check.wait': 'Looking…', 'check.none': 'You have the latest version', 'check.fail': "Couldn't reach the update page. Check your internet",
    'check.back': v => `Version ${v} didn't start on this computer, so your old one came back with its settings`,
    made: 'What GlassBar is made of', 'made.note': 'All the projects and people it builds on', 'made.do': 'Open the page',
    'news.title': "What's new", 'news.version': v => `Version ${v}`, 'news.ok': 'Got it',
  },
};
const UPDATE_ICON = {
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
const madeRow = () => row(t('made'), t('made.note'), h('button', { className: 'ghost', textContent: t('made.do'), onclick: () => invoke('project_page') }));

/// Once after each update.
async function news() {
  if (S.seen === up.mine || $('.news')) return;
  const all = await fetch('news.json').then(r => r.json()).catch(() => ({}));
  const list = all[up.mine]?.[S.lang === 'en' ? 'en' : 'ar'];
  const read = () => { S.seen = up.mine; changed(true); };
  if (!list) return read();
  const close = () => { shade.classList.add('gone'); setTimeout(() => shade.remove(), 200); read(); };
  const button = h('button', { className: 'go', textContent: t('news.ok'), onclick: close });
  const shade = h('div', { className: 'news', onkeydown: e => e.key === 'Escape' && close() },
    h('div', { className: 'news-card', role: 'dialog', ariaModal: 'true', ariaLabel: t('news.title') },
      h('div', { className: 'news-head' }, h('img', { src: 'mark.png', alt: '', draggable: false }), h('div', {}, h('small', { textContent: t('news.version', up.mine) }), h('h2', { textContent: t('news.title') }))),
      h('ul', {}, ...list.map(([k, title, text]) => h('li', {}, h('div', { className: 'mod-badge', html: icon(k) }), h('div', {}, h('b', { textContent: title }), h('span', { textContent: text }))))),
      button));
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
