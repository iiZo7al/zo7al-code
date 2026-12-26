// Drives the phone page against the real window: on the same network, and away through the real relay.
// Build first: npx tauri build --debug --no-bundle.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { start } from './fake-model/server.mjs';

const root = resolve(import.meta.dirname, '..'), shots = process.env.SHOTS || join(tmpdir(), 'zo7al-code-shots');
mkdirSync(shots, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), 'z7phone-')), proj = join(tmp, 'متجر القهوة'), data = join(tmp, 'data');
mkdirSync(join(proj, 'src'), { recursive: true }); mkdirSync(data); writeFileSync(join(proj, 'src/app.js'), 'const a = 1;\n');
const fake = await start(0), ref = { id: 'fake', providerID: 'custom-fake' };
writeFileSync(join(data, 'book.json'), JSON.stringify({ settings: { welcomed: true, model: ref, custom: [{ id: 'custom-fake', name: 'Fake', url: fake.url, models: ['fake'] }], freeModels: false }, projects: [{ path: proj, trusted: true, opened: 1 }], chats: {} }));
let failed = 0; const check = (n, ok, more = '') => { console.log(ok ? 'PASS ' : 'FAIL ', n, ok ? '' : more); if (!ok) failed++; };
let app, win, page, turn = 0;
async function launch() {
  const port = 9800 + Math.floor(Math.random() * 90);
  app = spawn(join(root, 'src-tauri/target/debug/zo7al-code.exe'), { env: { ...process.env, ZO7AL_CODE_TEST: '1', ZO7AL_CODE_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(tmp, `web${turn++}`), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` } });
  win = null; for (let i = 0; i < 80 && !win; i++) { try { win = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await new Promise((r) => setTimeout(r, 300)); } }
  page = win.contexts()[0].pages()[0]; await page.locator('#box').waitFor(); await page.waitForTimeout(1500);
}
const call = (c, a) => page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [c, a]);
const until = async (f, ms = 15000) => { for (const end = Date.now() + ms; Date.now() < end;) { if (await f()) return true; await new Promise((r) => setTimeout(r, 100)); } return false; };
const b = await chromium.launch({ channel: 'msedge', headless: true }), bad = [];
const open = async () => { const c = await b.newContext({ viewport: { width: 390, height: 800 }, deviceScaleFactor: 2, locale: 'ar-SA', colorScheme: 'dark', hasTouch: true, isMobile: true }), p = await c.newPage(); p.setDefaultTimeout(15000); p.on('pageerror', (e) => bad.push(String(e))); return p; };
const shot = (p, n) => p.screenshot({ path: join(shots, `p-${n}.png`) });
try {
  await launch();
  // near: the page the computer serves
  let link = await call('remote_start', { far: false }); const url = link.urls[0];
  check('a link for this network only says so', !link.far && !url.endsWith('~'));
  const ph = await open(); await ph.goto(url); await ph.locator('.empty', { hasText: 'محادثات' }).waitFor();
  await ph.getByRole('button', { name: 'محادثة جديدة' }).click(); await ph.locator('textarea').fill(`CALL write ${JSON.stringify({ path: 'phone.txt', content: 'p' })}`); await shot(ph, '01-new'); await ph.getByRole('button', { name: 'ابدأ' }).click();
  await ph.locator('.card .go').waitFor(); await shot(ph, '02-ask'); check('nothing is written before the yes', !existsSync(join(proj, 'phone.txt')));
  await ph.locator('.card .go').click(); check('the phone starts a chat and approves', await until(() => existsSync(join(proj, 'phone.txt'))));
  await ph.locator('.step', { hasText: 'phone.txt' }).waitFor(); await ph.locator('#text').fill('SAY من الجوال'); await ph.locator('#send').click(); await ph.locator('.me', { hasText: 'من الجوال' }).waitFor(); await ph.waitForTimeout(2500); await shot(ph, '03-chat');
  await ph.getByRole('button', { name: 'قبول التعديلات' }).click(); check('the phone changes the mode', await until(async () => Object.values((await call('state')).chats).some((c) => c.mode === 'edits')));
  await ph.goBack(); await ph.locator('.chat').waitFor(); await shot(ph, '04-list');
  const r = await fetch(new URL('/api', url), { method: 'POST', body: JSON.stringify({ n: 'a', b: '00', s: '00'.repeat(32) }) }); check('a stranger on the network is refused', r.status === 403);
  // the app away from home: no address answers, so everything passes through the relay
  link = await call('remote_start', { far: true }); const far = link.urls[0]; check('pairing for anywhere keeps the key', far.endsWith('~') && far.split('#')[1].replace('~', '') === url.split('#')[1]);
  const native = async (p, near) => { await p.exposeFunction('nearby', async (at, body) => { if (!near()) throw Error('off'); const r = await fetch(`http://${at}/api`, { method: 'POST', body }); return r.text(); }); await p.addInitScript(() => { window.__TAURI_INTERNALS__ = { invoke: async (c, a) => { if (c === 'near') return window.nearby(a.at, a.body); throw Error(c); } }; }); await p.route('http://tauri.localhost/**', (x) => x.fulfill({ contentType: 'text/html', body: readFileSync(join(root, 'src-tauri/src/remote.html'), 'utf8') })); await p.goto('http://tauri.localhost/'); };
  const ap = await open(); let home = false; const frames = []; ap.on('websocket', (s) => { s.on('framesent', (f) => frames.push(String(f.payload))); s.on('framereceived', (f) => frames.push(String(f.payload))); });
  await native(ap, () => home); await ap.locator('.pair').waitFor(); await shot(ap, '05-pair');
  await ap.locator('input').fill('https://example.com'); await ap.getByRole('button', { name: 'اربط', exact: true }).click(); await ap.locator('.toast').waitFor(); check('a strange code is refused', true);
  await ap.locator('input').fill(far); await ap.getByRole('button', { name: 'اربط', exact: true }).click(); await ap.locator('.chat').waitFor(); check('the app reaches the computer through the relay', await ap.locator('.net', { hasText: 'من بعيد' }).count() === 1); await shot(ap, '06-far');
  await ap.locator('.chat').first().click(); await ap.locator('.me').first().waitFor(); await ap.locator('#text').fill('SAY سر من بعيد'); await ap.locator('#send').click();
  const t0 = Date.now(); await ap.locator('.it', { hasText: 'تم يا خالد' }).nth(0).waitFor(); await ap.locator('.me', { hasText: 'سر من بعيد' }).waitFor(); check('news arrives by itself', Date.now() - t0 < 12000, String(Date.now() - t0)); await ap.waitForTimeout(3000); await shot(ap, '07-far-chat');
  const key = far.split('#')[1].replace('~', ''), all = frames.join('\n'); check('the relay never sees the words or the key', frames.length > 3 && !all.includes('بعيد') && !all.includes('\\u0628') && !all.includes(key) && !all.includes('phone.txt'));
  const n0 = frames.length; await ap.waitForTimeout(6000); check('a quiet chat costs the relay almost nothing', frames.length - n0 <= 3, String(frames.length - n0));
  home = true; await ap.evaluate(() => document.dispatchEvent(new Event('visibilitychange'))); await ap.locator('.net', { hasText: 'نفس الشبكة' }).waitFor(); check('back home it talks straight', true); home = false;
  // no phone can open "skip everything"
  await call('bypass_allow', { on: true }); const st = await call('state');
  const own = readFileSync(join(root, 'src-tauri/src/remote.html'), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1]; const { seal, open_ } = new Function('document', `${own}; return { seal, open_ };`)({ getElementById: () => null });
  const raw = async (q) => { const r = await fetch(new URL('/api', far), { method: 'POST', body: JSON.stringify(seal(key, 'up', { t: Date.now(), ...q })) }); return r.ok ? open_(key, 'down', await r.json()) : r.status; };
  check('a phone cannot choose to skip everything', st.settings.bypassEnabled && (await raw({ do: 'mode', id: Object.keys(st.chats)[0], mode: 'bypass' })).error === 'mode' && (await raw({ do: 'new', mode: 'bypass', text: 'x' })).error === 'mode');
  check('an unknown folder is refused', (await raw({ do: 'new', mode: 'ask', text: 'x', project: 'C:\\Windows' })).error === 'untrusted'); check('an old order is refused', (await raw({ do: 'look', t: Date.now() - 9e5 })).error === 'clock');
  const once = JSON.stringify(seal(key, 'up', { do: 'look', t: Date.now() })), post = () => fetch(new URL('/api', far), { method: 'POST', body: once }).then((r) => r.status); check('a copied order works once', (await post()) === 200 && (await post()) === 403);
  await call('settings_save', { settings: { ...st.settings, phone: '' } }); check('the page itself cannot change who gets in', (await call('state')).settings.phone === 'far');
  // the app restarts: the phone is still paired
  app.kill(); await new Promise((r) => setTimeout(r, 1500)); await ap.waitForTimeout(500); await launch(); const again = (await call('state')).remote; check('pairing survives a restart', again?.far && again.urls[0].split('#')[1] === far.split('#')[1]);
  await ap.reload(); await ap.locator('.chat').waitFor({ timeout: 30000 }); check('the phone finds the computer again', true);
  await page.keyboard.press('Control+,'); await page.locator('.win nav').waitFor(); await page.locator('.win nav button', { hasText: 'الجوال' }).click(); await page.locator('.code svg').waitFor(); await page.waitForTimeout(700); await page.screenshot({ path: join(shots, 'p-08-settings.png') });
  await call('remote_stop'); check('turning it off closes the door and drops the key', !existsSync(join(data, 'phone.key')) && await fetch(again.urls[0]).then(() => false, () => true));
  await ap.reload(); await ap.locator('.empty', { hasText: 'ما يرد' }).waitFor({ timeout: 40000 }); await shot(ap, '09-off'); check('a phone turned off says what to do', true);
  check('the phone page has no errors', !bad.length, bad.join());
} catch (e) { check('ran to the end', false, String(e).split('\n').slice(0, 5).join(' | ')); for (const c of b.contexts()) for (const [i, p] of c.pages().entries()) await shot(p, `fail-${b.contexts().indexOf(c)}-${i}`).catch(() => {}); }
await b.close(); app.kill(); fake.close?.(); await new Promise((r) => setTimeout(r, 1200)); try { rmSync(tmp, { recursive: true, force: true }); } catch {}
console.log(failed ? `${failed} failed` : 'all passed'); process.exit(failed ? 1 : 0);
