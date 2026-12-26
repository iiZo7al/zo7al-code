// Zo7al Code Setup: the screens and their words. The Rust side does the work.
const { core: { invoke }, event: { listen }, window: { getCurrentWindow } } = window.__TAURI__;
const win = getCurrentWindow(), $ = (s) => document.querySelector(s), all = (s) => [...document.querySelectorAll(s)];
const L = {
  ar: {
    bar: 'إعداد Zo7al Code', barUn: 'إزالة Zo7al Code', min: 'تصغير', close: 'إغلاق', lang: 'English',
    tagline: 'اطلب بالعربي، وهو يقرأ مشروعك ويكتب الكود ويشغّله',
    where: 'مكان التثبيت', browse: 'تصفح', need: 'يحتاج {n}', free: 'متاح {n} في هذا القرص', low: 'المساحة لا تكفي، المتاح {n} فقط',
    badDir: 'اكتب مسار مجلد كامل، مثل C:\\Apps\\Zo7al Code', here: 'موجود هنا من قبل. سيتحدث، ومحادثاتك وإعداداتك تبقى', open: 'Zo7al Code مفتوح الآن. احفظ شغلك، لأنه سيُغلق أثناء التثبيت',
    o_desk: 'اختصار على سطح المكتب', o_start: 'في قائمة ابدأ', install: 'ثبّت', again: 'حدّث',
    folder: 'تجهيز المجلد', files: 'فك الملفات', swap: 'وضع الملفات في مكانها', shortcuts: 'إضافة الاختصارات', windows: 'التسجيل في ويندوز', of: '{a} من {b}', cancel: 'إلغاء',
    done_h: 'Zo7al Code جاهز', done_sub: 'افتحه، واختر مجلد مشروعك، واكتب أول طلب', launch: 'افتح Zo7al Code', later: 'لاحقًا',
    access: ['ويندوز لا يسمح بالكتابة في هذا المجلد', 'لم يتغير شيء. اختر مجلدًا داخل مجلد المستخدم الخاص بك'], space: ['المساحة لا تكفي', 'لم يتغير شيء. فرّغ مساحة أو اختر قرصًا آخر'],
    filesE: ['تعذر وضع الملفات', 'قد يكون برنامج الحماية منع ملفًا، أو أن Zo7al Code ما زال مفتوحًا. أغلقه وحاول مرة أخرى'], other_: ['لم يكتمل التثبيت', 'حاول مرة أخرى، أو اختر مجلدًا آخر'], nopay: ['ملف الإعداد ناقص', 'حمّله مرة أخرى'],
    copy: 'انسخ التفاصيل', copied: 'نُسخت', other: 'مجلد آخر', retry: 'حاول مرة أخرى',
    un_h: 'تزيل Zo7al Code؟', un_sub: 'مشاريعك وملفاتها لا تتأثر في الحالتين', keep: 'أزل التطبيق فقط', keep_sub: 'محادثاتك وإعداداتك ومفاتيحك تبقى، وترجع إذا ثبّته مرة أخرى',
    wipe: 'أزل التطبيق وكل بياناته', wipeSub: 'تُحذف المحادثات ونقاط الرجوع والمفاتيح ({n})، ولا يمكن استرجاعها', stay: 'إلغاء', uninstall: 'أزل', removing: 'جاري الإزالة', rm_h: 'أُزيل Zo7al Code', rmKept: 'بياناتك ما زالت محفوظة على جهازك', rmAll: 'وحُذفت بياناته كلها',
  },
  en: {
    bar: 'Zo7al Code Setup', barUn: 'Uninstall Zo7al Code', min: 'Minimize', close: 'Close', lang: 'العربية',
    tagline: 'Say what you want. It reads your project, writes the code and runs it',
    where: 'Install to', browse: 'Browse', need: 'needs {n}', free: '{n} free on this drive', low: 'Not enough space, only {n} free',
    badDir: 'Type a full folder path, like C:\\Apps\\Zo7al Code', here: 'Already here. It will be updated, and your chats and settings stay', open: 'Zo7al Code is open. Save your work, because installing closes it',
    o_desk: 'Desktop shortcut', o_start: 'Start menu', install: 'Install', again: 'Update',
    folder: 'Preparing the folder', files: 'Unpacking files', swap: 'Putting files in place', shortcuts: 'Adding shortcuts', windows: 'Registering with Windows', of: '{a} of {b}', cancel: 'Cancel',
    done_h: 'Zo7al Code is ready', done_sub: 'Open it, pick your project folder and write your first request', launch: 'Open Zo7al Code', later: 'Later',
    access: ["Windows doesn't allow writing to this folder", 'Nothing was changed. Pick a folder inside your user folder'], space: ['Not enough space', 'Nothing was changed. Free some space or pick another drive'],
    filesE: ["Couldn't put the files in place", 'Your antivirus may have blocked a file, or Zo7al Code is still open. Close it and try again'], other_: ["Setup didn't finish", 'Try again, or pick another folder'], nopay: ['This setup file is incomplete', 'Download it again'],
    copy: 'Copy details', copied: 'Copied', other: 'Another folder', retry: 'Try again',
    un_h: 'Uninstall Zo7al Code?', un_sub: 'Your projects and their files are not touched either way', keep: 'Remove the app only', keep_sub: 'Your chats, settings and keys stay, and come back if you install it again',
    wipe: 'Remove the app and all its data', wipeSub: "Deletes chats, restore points and keys ({n}). This can't be undone", stay: 'Cancel', uninstall: 'Uninstall', removing: 'Removing', rm_h: 'Zo7al Code is uninstalled', rmKept: 'Your data is still on this PC', rmAll: 'All its data was deleted too',
  },
};
let lang = navigator.language.startsWith('ar') ? 'ar' : 'en', info, at = 'boot', failed = null, step = '', bytes = null, keep = true, busy = false, removed = false;
const t = (k, n = {}) => (L[lang][k] ?? k).replace(/\{(\w)\}/g, (_, x) => n[x]);
const size = (b) => { const u = lang === 'ar' ? ['ك.ب', 'م.ب', 'ج.ب', 'ت.ب'] : ['KB', 'MB', 'GB', 'TB']; let i = 0; b /= 1024; while (b >= 1000 && i < 3) { b /= 1024; i++; } return `${b.toFixed(i > 1 ? 1 : 0)} ${u[i]}`; };
const planet = Planet($('#planet'));
planet.watch((p) => { $('#pct').textContent = Math.round(p * 100); $('#planet').setAttribute('aria-valuenow', Math.round(p * 100)); });
const once = (cls, ms) => { $('#planet').classList.add(cls); setTimeout(() => $('#planet').classList.remove(cls), ms); };

function paint() {
  const h = document.documentElement; h.lang = lang; h.dir = lang === 'ar' ? 'rtl' : 'ltr';
  all('[data-t]').forEach((e) => (e.textContent = t(e.dataset.t)));
  all('[data-l]').forEach((e) => { e.title = t(e.dataset.l); e.setAttribute('aria-label', e.title); });
  $('#bar').textContent = t(info.mode === 'uninstall' ? 'barUn' : 'bar'); $('#lang').textContent = t('lang');
  $('#need').textContent = info.needed ? t('need', { n: size(info.needed) }) : '';
  $('#wipeSub').textContent = t('wipeSub', { n: size(info.dataBytes) }); $('#uninst').textContent = t(busy ? 'removing' : 'uninstall'); $('#rmSub').textContent = t(keep ? 'rmKept' : 'rmAll');
  progressText(); if (failed) failText(); if (at !== 'uninstall') hint();
}
function show(id) {
  at = id; $('.win').dataset.at = id; $('#close').disabled = id === 'installing';
  all('section').forEach((s) => { s.classList.toggle('on', s.id === `s-${id}`); s.inert = s.id !== `s-${id}`; });
  $(`#s-${id} .main`)?.focus({ focusVisible: false });
}

let turn = 0;
async function hint() {
  const n = ++turn, d = await invoke('place', { path: $('#dir').value });
  if (n !== turn) return;
  const low = d.free > 0 && d.free < info.needed, bad = !d.ok || low;
  $('#hint').className = `hint ${bad ? 'bad' : d.running ? 'warn' : ''}`;
  $('#hint span').textContent = !d.ok ? t('badDir') : low ? t('low', { n: size(d.free) }) : d.running ? t('open') : d.exists ? t('here') : d.free ? t('free', { n: size(d.free) }) : '';
  $('#go').textContent = t(d.exists ? 'again' : 'install'); $('#go').disabled = bad;
}
const on = (k) => $(`[data-opt=${k}]`).getAttribute('aria-checked') === 'true';
async function go() {
  if (busy) return;
  if (!info.hasPayload) return fail({ kind: 'nopay', code: 0, path: '', msg: 'no app inside' });
  busy = true; failed = null; step = 'folder'; bytes = null; planet.reset(); $('#cancel').disabled = false; progressText(); show('installing');
  await invoke('install', { opts: { dir: $('#dir').value, desk: on('desk'), start: on('start') } }).catch((e) => fail({ kind: 'other', code: 0, path: '', msg: String(e) }));
}
function progressText() {
  if (!step) return;
  if ($('#now').textContent !== t(step)) { $('#now').textContent = t(step); $('#now').classList.remove('turn'); void $('#now').offsetWidth; $('#now').classList.add('turn'); }
  $('#mb').textContent = step === 'files' && bytes ? t('of', { a: size(bytes[0]), b: size(bytes[1]) }) : '';
}
listen('progress', ({ payload: [s, done, total] }) => {
  step = s; if (s === 'files') bytes = [done, total];
  planet.set({ folder: 0.01, files: 0.02 + 0.9 * (done / total || 0), swap: 0.93, shortcuts: 0.96, windows: 0.98 }[s]);
  if (s === 'swap') $('#cancel').disabled = true;
  progressText();
});
listen('done', async ({ payload: dir }) => {
  planet.set(1); info.installed = dir;
  // the ring closes before the screen changes
  for (let i = 0; i < 60 && !planet.settled(); i++) await new Promise((r) => setTimeout(r, 30));
  busy = false;
  if (info.mode === 'update') return invoke('launch', { dir });
  show('done'); once('pop', 1000);
});
listen('cancelled', () => { busy = false; planet.reset(); show('welcome'); hint(); });
listen('fail', (e) => fail(e.payload));
function fail(f) { busy = false; failed = f; failText(); show('error'); }
function failText() {
  const [h, s] = L[lang][{ access: 'access', space: 'space', files: 'filesE', nopay: 'nopay' }[failed.kind] ?? 'other_'];
  $('#errH').textContent = h; $('#errSub').textContent = s; $('#errPath').textContent = failed.path; $('#retry').hidden = $('#other').hidden = failed.kind === 'nopay'; $('#other').hidden ||= removed;
}

$('#lang').onclick = () => { lang = lang === 'ar' ? 'en' : 'ar'; paint(); };
$('#min').onclick = () => win.minimize();
$('#close').onclick = () => invoke('quit');
all('[data-quit]').forEach((b) => (b.onclick = () => invoke('quit')));
all('.opt').forEach((o) => (o.onclick = () => o.setAttribute('aria-checked', String(o.getAttribute('aria-checked') !== 'true'))));
let typing; $('#dir').oninput = () => { clearTimeout(typing); typing = setTimeout(hint, 180); };
$('#dir').onkeydown = (e) => { if (e.key === 'Enter' && !$('#go').disabled) go(); };
$('#browse').onclick = async () => { const p = await invoke('pick', { current: $('#dir').value }); if (p) { $('#dir').value = p; hint(); } };
$('#go').onclick = go;
$('#cancel').onclick = () => { $('#cancel').disabled = true; invoke('cancel'); };
$('#launch').onclick = () => invoke('launch', { dir: info.installed }).catch((e) => fail({ kind: 'other', code: 0, path: info.installed, msg: String(e) }));
$('#retry').onclick = () => (removed ? remove() : go());
$('#other').onclick = () => { failed = null; planet.reset(); show('welcome'); hint(); $('#dir').select(); };
$('#copy').onclick = () => { navigator.clipboard.writeText(`Zo7al Code Setup ${info.version}\n${failed.kind} ${failed.code}\n${failed.path}\n${failed.msg}`); $('#copy').textContent = t('copied'); setTimeout(() => ($('#copy').textContent = t('copy')), 1400); };
const choose = (c) => { keep = c.dataset.keep === '1'; all('.choices button').forEach((x) => x.setAttribute('aria-checked', String(x === c))); };
all('.choices button').forEach((c) => (c.onclick = () => choose(c)));
async function remove() {
  busy = removed = true; $('#uninst').disabled = true; paint();
  try { await invoke('uninstall', { dir: info.dir, keep }); busy = false; paint(); show('removed'); } catch (e) { fail(e.kind ? e : { kind: 'other', code: 0, path: info.dir, msg: String(e) }); }
}
$('#uninst').onclick = remove;
addEventListener('keydown', (e) => { if (e.key === 'Escape' && !busy) invoke('quit'); });
addEventListener('contextmenu', (e) => e.preventDefault());

// stars: the same field twice, side by side, so the drift never shows an edge
all('.stars i').forEach((s, i) => {
  let seed = 7 + i * 31; const r = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  s.style.boxShadow = Array.from({ length: i ? 14 : 46 }, () => { const x = Math.round(r() * 780), y = Math.round(r() * 510), a = (0.15 + r() * 0.5).toFixed(2); return `${x}px ${y}px rgba(255,255,255,${a}),${x + 780}px ${y}px rgba(255,255,255,${a})`; }).join();
});
(async () => {
  info = await invoke('info'); $('#dir').value = info.dir; paint();
  await document.fonts.ready; await win.show(); await win.setFocus();
  show(info.mode === 'uninstall' ? 'uninstall' : 'welcome'); once('open', 1700);
  if (info.mode === 'update') go();
})();
