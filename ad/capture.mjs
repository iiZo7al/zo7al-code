// Films the real app for the ad and the website. The answers come from a scripted demo model; the window, the files it writes,
// the permission, the preview and the phone are all real. Run: node ad/capture.mjs <out folder>   (after: npx tauri build --debug --no-bundle)
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
const root = resolve(import.meta.dirname, '..'), out = resolve(process.argv[2] ?? 'ad/shots'); mkdirSync(out, { recursive: true });
const T = {
  ar: {
    dir: 'rtl', name: 'متجر القهوة', shop: 'محمصة سدرة', line: 'قهوة مختصة تتحمص كل صباح في الرياض', go: 'شوف المنيو', about: 'نشتري البن من المزارع مباشرة ونحمصه بكميات صغيرة.', menu: 'المنيو', cur: 'ر.س',
    ask: 'سوي صفحة منيو بنفس شكل الموقع، وحط رابطها في الرئيسية', title: 'صفحة المنيو', others: ['سرعة تحميل الصور', 'نموذج حجز طاولة'],
    items: [['لاتيه', 'حليب مبخر وجرعتين إسبريسو', 18], ['في ستين', 'إثيوبي قوجي، تقطير هادي', 22], ['كورتادو', 'توازن بين القهوة والحليب', 16], ['قهوة سعودية', 'هيل وزعفران', 14], ['كولد برو', 'منقوع ١٦ ساعة', 19], ['موكا', 'شوكولاتة داكنة', 21]],
    say: ['خلصت. ', 'صفحة المنيو جاهزة ', 'بنفس ألوان الموقع وخطه، ', 'وفيها ست مشروبات بأسعارها.\n\n', '- `menu.html`: ', 'صفحة جديدة، وتتصفح زين على الجوال.\n', '- `index.html`: ', 'زر الرئيسية صار يفتح المنيو.\n\n', 'تقدر تشوفها الحين ', 'في المتصفح اللي بالجنب.'],
    ask2: 'ضيف قسم للحلى تحت المشروبات', say2: ['أبشر، ', 'أضيف قسم الحلى ', 'تحت المشروبات.'], w: { allow: 'اسمح', pair: 'اربط', show: 'اعرض المشروع' },
  },
  en: {
    dir: 'ltr', name: 'Coffee shop', shop: 'Sidra Roasters', line: 'Specialty coffee, roasted every morning in Riyadh', go: 'See the menu', about: 'We buy beans straight from the farms and roast them in small batches.', menu: 'Menu', cur: 'SAR',
    ask: 'Make a menu page that matches the site, and link it from the home page', title: 'Menu page', others: ['Faster image loading', 'Table booking form'],
    items: [['Latte', 'Steamed milk, double espresso', 18], ['V60', 'Ethiopian Guji, slow pour', 22], ['Cortado', 'Equal parts coffee and milk', 16], ['Saudi coffee', 'Cardamom and saffron', 14], ['Cold brew', 'Steeped for 16 hours', 19], ['Mocha', 'Dark chocolate', 21]],
    say: ['Done. ', 'The menu page is ready ', 'in the same colours and font, ', 'with six drinks and their prices.\n\n', '- `menu.html`: ', 'a new page that also reads well on a phone.\n', '- `index.html`: ', 'the home button now opens the menu.\n\n', 'You can see it now ', 'in the browser beside this chat.'],
    ask2: 'Add a desserts section under the drinks', say2: ['Sure, ', 'adding desserts ', 'under the drinks.'], w: { allow: 'Allow', pair: 'Pair', show: 'Show the project' },
  },
};
const css = `*{box-sizing:border-box;margin:0}body{font-family:'Baloo Bhaijaan 2','Segoe UI',sans-serif;background:#f3e9dc;color:#2b1a12;min-height:100vh}
header{display:flex;justify-content:space-between;align-items:center;padding:22px 28px}header b{font-size:20px}header a{color:inherit;text-decoration:none;font-weight:600}
.hero{padding:44px 28px 40px;background:#2f4a3c;color:#f6efe4;margin:0 16px;border-radius:26px}.hero h1{font-size:44px;line-height:1.1}.hero p{margin:14px 0 24px;font-size:17px;opacity:.86}
.hero a{display:inline-block;background:#e9b44c;color:#2b1a12;padding:12px 24px;border-radius:12px;text-decoration:none;font-weight:700}.about{padding:30px 28px;font-size:17px;max-width:46ch;line-height:1.7}
.list{padding:8px 28px 40px;display:grid;gap:0}.list h1{font-size:38px;margin:14px 0 18px}.item{display:flex;justify-content:space-between;gap:16px;padding:15px 0;border-top:1px solid #d9c9b4}.item b{font-size:19px;display:block}.item span{opacity:.7;font-size:14px}.item i{font-style:normal;font-weight:700;color:#2f4a3c;white-space:nowrap}\n`;
const page_ = (t, title, body) => `<!doctype html>\n<html lang="${t.dir === 'rtl' ? 'ar' : 'en'}" dir="${t.dir}">\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width">\n<title>${title}</title>\n<link rel="stylesheet" href="style.css">\n<body>\n${body}\n</body>\n</html>\n`;
const top = (t) => `<header>\n  <b>${t.shop}</b>\n  <a href="index.html">${t.dir === 'rtl' ? 'الرئيسية' : 'Home'}</a>\n</header>`;
const home = (t) => page_(t, t.shop, `${top(t)}\n<section class="hero">\n  <h1>${t.shop}</h1>\n  <p>${t.line}</p>\n  <a href="#">${t.go}</a>\n</section>\n<p class="about">${t.about}</p>`);
const menu = (t) => page_(t, t.menu, `${top(t)}\n<main class="list">\n  <h1>${t.menu}</h1>\n${t.items.map(([n, d, p]) => `  <div class="item">\n    <div><b>${n}</b><span>${d}</span></div>\n    <i>${p} ${t.cur}</i>\n  </div>`).join('\n')}\n</main>`);
const wait = (ms) => new Promise((r) => setTimeout(r, ms));

function model(t) {
  const srv = createServer(async (req, res) => {
    let raw = ''; for await (const c of req) raw += c;
    if (req.url.endsWith('/models')) return res.end(JSON.stringify({ data: [{ id: 'demo', object: 'model' }] }));
    const body = JSON.parse(raw || '{}'), text = (m) => (typeof m?.content === 'string' ? m.content : (m?.content || []).map((p) => p.text || '').join('\n')), msgs = body.messages || [];
    res.writeHead(200, { 'content-type': 'text/event-stream' });
    const send = (delta, finish = null) => res.write(`data: ${JSON.stringify({ id: 'f', object: 'chat.completion.chunk', model: 'demo', choices: [{ index: 0, delta, finish_reason: finish }], ...(finish && { usage: { prompt_tokens: 4200, completion_tokens: 310, total_tokens: 4510 } }) })}\n\n`);
    const at = msgs.findLastIndex((m) => m.role === 'user' && (text(m).includes(t.ask) || text(m).includes(t.ask2))), second = at >= 0 && text(msgs[at]).includes(t.ask2), done = msgs.slice(at + 1).filter((m) => m.role === 'tool').length;
    const steps = second ? [] : [['read', { path: 'index.html' }], ['write', { path: 'menu.html', content: menu(t) }], ['edit', { path: 'index.html', oldString: `<a href="#">${t.go}</a>`, newString: `<a href="menu.html">${t.go}</a>` }]];
    if (body.tools?.length && at >= 0 && done < steps.length) { await wait(500); const [name, args] = steps[done]; send({ role: 'assistant', tool_calls: [{ index: 0, id: `c${Date.now()}`, type: 'function', function: { name, arguments: JSON.stringify(args) } }] }); send({}, 'tool_calls'); }
    else { const words = !body.tools?.length ? [t.title] : second ? t.say2 : t.say; for (const w of words) for (const p of w.match(/\S+\s*|\s+/g)) { send({ role: 'assistant', content: p }); await wait(body.tools?.length ? 45 : 1); } send({}, 'stop'); }
    res.end('data: [DONE]\n\n');
  });
  return new Promise((ok) => srv.listen(0, '127.0.0.1', () => ok({ url: `http://127.0.0.1:${srv.address().port}/v1`, close: () => { srv.closeAllConnections(); srv.close(); } })));
}
/** Real frames as they are drawn, with their times, turned into a 30 a second film later. */
async function film(page, name) {
  const c = await page.context().newCDPSession(page), list = []; mkdirSync(join(out, name), { recursive: true }); let n = 0;
  await c.send('Emulation.setDeviceMetricsOverride', { width: 1360, height: 850, deviceScaleFactor: 2, mobile: false });
  c.on('Page.screencastFrame', (f) => { const p = `${String(n++).padStart(5, '0')}.jpg`; writeFileSync(join(out, name, p), Buffer.from(f.data, 'base64')); list.push([p, f.metadata.timestamp]); c.send('Page.screencastFrameAck', { sessionId: f.sessionId }).catch(() => {}); });
  await c.send('Page.startScreencast', { format: 'jpeg', quality: 90, maxWidth: 2720, maxHeight: 1700, everyNthFrame: 1 }); const t0 = Date.now() / 1000;
  return { mark: () => Date.now() / 1000 - t0, stop: async (marks) => { await c.send('Page.stopScreencast'); const end = Date.now() / 1000; writeFileSync(join(out, `${name}.json`), JSON.stringify({ marks, end: end - t0 })); writeFileSync(join(out, name, 'list.txt'), list.map(([p, t], i) => `file '${p}'\nduration ${Math.max(0.001, (list[i + 1]?.[1] ?? end) - (i ? t : t0)).toFixed(4)}`).join('\n') + `\nfile '${list.at(-1)[0]}'\n`); } };
}
async function one(lang) {
  const t = T[lang], tmp = mkdtempSync(join(tmpdir(), 'z7ad-')), proj = join(tmp, t.name), data = join(tmp, 'data'); mkdirSync(proj); mkdirSync(data);
  writeFileSync(join(proj, 'index.html'), home(t)); writeFileSync(join(proj, 'style.css'), css); writeFileSync(join(proj, 'README.md'), `# ${t.shop}\n`);
  const git = (...a) => execFileSync('git', a, { cwd: proj, stdio: 'pipe' }); git('init', '-b', 'main'); git('config', 'user.name', 'demo'); git('config', 'user.email', 'demo@example.com'); git('config', 'core.autocrlf', 'false'); git('add', '-A'); git('commit', '-m', 'site');
  const m = await model(t), port = 9400 + Math.floor(Math.random() * 90);
  writeFileSync(join(data, 'book.json'), JSON.stringify({ settings: { lang, welcomed: true, model: { id: 'demo', providerID: 'custom-demo' }, custom: [{ id: 'custom-demo', name: 'Demo', url: m.url, models: ['demo'] }], freeModels: false }, projects: [{ path: proj, trusted: true, always: [], opened: 1 }], chats: {} }));
  const app = spawn(join(root, 'src-tauri/target/debug/zo7al-code.exe'), { env: { ...process.env, ZO7AL_CODE_TEST: '1', ZO7AL_CODE_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(tmp, 'web'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --force-device-scale-factor=2` }, stdio: 'ignore' });
  let b; for (let i = 0; i < 60 && !b; i++) { try { b = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await wait(300); } }
  const p = b.contexts()[0].pages()[0]; p.setDefaultTimeout(20000); await p.locator('#box').waitFor();
  const cdp = await p.context().newCDPSession(p); await cdp.send('Emulation.setDeviceMetricsOverride', { width: 1360, height: 850, deviceScaleFactor: 2, mobile: false });
  await p.waitForFunction(() => !/نجهز المحرك|Starting the engine/.test(document.body.innerText)); await wait(1500); const shot = async (q, n) => { const f = join(out, `${lang}-${n}.png`); if (q !== p) return q.screenshot({ path: f }); writeFileSync(f, Buffer.from((await cdp.send('Page.captureScreenshot', { format: 'png' })).data, 'base64')); }, call = (c, a) => p.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [c, a]);
  try {
    await shot(p, 'start');
    const f = await film(p, `${lang}-chat`), marks = {}; await p.locator('#box').click(); await wait(300);
    marks.type = f.mark(); await p.keyboard.type(t.ask, { delay: 28 }); await wait(250); marks.sent = f.mark(); await p.keyboard.press('Enter');
    const yes = p.getByRole('button', { name: t.w.allow, exact: true }); await yes.waitFor(); await wait(900); marks.ask = f.mark(); await shot(p, 'ask'); await wait(500); marks.yes = f.mark(); const box = await yes.boundingBox(); marks.at = [box.x + box.width / 2, box.y + box.height / 2]; await yes.click();
    await wait(1200); await yes.waitFor(); await wait(500); await yes.click(); await p.getByText('index.html').last().waitFor(); await wait(3500); marks.done = f.mark(); await f.stop(marks); await shot(p, 'done');
    await p.keyboard.press('Control+Shift+d'); await p.locator('.diff .cm-content').first().waitFor(); await wait(900); await shot(p, 'changes');
    await p.keyboard.press('Control+Shift+b'); await p.getByRole('button', { name: t.w.show }).first().click(); const site = p.frameLocator('iframe').first(); await site.getByText(t.go).waitFor(); await wait(900); await shot(p, 'site');
    await site.getByText(t.go).click(); await site.getByText(t.items[1][0]).waitFor(); await wait(900); await shot(p, 'menu');
    // the phone, away from home, through the real relay
    const link = (await call('remote_start', { far: true })).urls[0], e = await chromium.launch({ channel: 'msedge' }), c = await e.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, locale: lang === 'ar' ? 'ar-SA' : 'en-US', colorScheme: 'dark', hasTouch: true, isMobile: true }), ph = await c.newPage();
    await ph.addInitScript(() => { window.__TAURI_INTERNALS__ = { invoke: async () => { throw Error('off'); } }; }); await ph.route('http://tauri.localhost/**', (x) => x.fulfill({ contentType: 'text/html', body: readFileSync(join(root, 'src-tauri/src/remote.html'), 'utf8') })); await ph.goto('http://tauri.localhost/');
    await ph.locator('.pair').waitFor(); await wait(400); await shot(ph, 'phone-pair'); await ph.locator('input').fill(link); await ph.getByRole('button', { name: t.w.pair, exact: true }).click(); await ph.locator('.chat').first().waitFor(); await wait(800); await shot(ph, 'phone-home');
    // the same request started from the phone, in a clean copy of the project
    git('checkout', '--', '.'); git('clean', '-fdq'); await ph.locator('#foot button').last().click(); await ph.locator('textarea').fill(t.ask); await wait(400); await shot(ph, 'phone-new'); await ph.locator('main button, section button').last().click().catch(() => ph.getByRole('button').last().click());
    await ph.locator('.card .go').waitFor(); await wait(600); await shot(ph, 'phone-ask'); await shot(p, 'from-phone'); await ph.locator('.card .go').click(); await wait(1500); await ph.locator('.card .go').waitFor(); await ph.locator('.card .go').click(); await ph.getByText('menu.html').last().waitFor(); await wait(6000); await shot(ph, 'phone-done');
    await e.close(); console.log(lang, 'ok');
  } catch (e) { console.log(lang, 'FAILED', e.message.split('\n').slice(0, 6).join('\n')); await shot(p, 'failed').catch(() => {}); }
  finally { await b.close().catch(() => {}); app.kill(); m.close(); }
}
for (const l of (process.argv[3] ?? 'ar,en').split(',')) await one(l);
process.exit();
