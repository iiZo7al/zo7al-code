// Drives the real app window with a pretend model: open, ask, approve, compare, undo, panel, copies, settings.
// Build first: npx tauri build --debug --no-bundle
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { start } from './fake-model/server.mjs';
import { words } from '../src/lib/i18n.ts';

const root = resolve(import.meta.dirname, '..'), shots = process.env.SHOTS || join(tmpdir(), 'zo7al-code-shots');
mkdirSync(shots, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), 'z7app-')), proj = join(tmp, 'مشروع خالد'), data = join(tmp, 'data');
mkdirSync(join(proj, 'src'), { recursive: true }); mkdirSync(data);
const original = 'export function sum(a, b) {\r\n  return a - b;\r\n}\r\n';
writeFileSync(join(proj, 'src/حساب.js'), original);
writeFileSync(join(proj, 'index.html'), '<!doctype html><meta charset=utf-8><h1 id=x>أهلًا من المشروع</h1><script>window.parent.__TAURI_INTERNALS__</script>');
writeFileSync(join(proj, 'AGENTS.md'), 'قاعدة المشروع: SENTINEL');
const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: proj, stdio: 'pipe' }).toString();
git('init', '-b', 'main'); git('config', 'user.name', 't'); git('config', 'user.email', 't@t'); git('config', 'core.autocrlf', 'false'); git('add', '-A'); git('commit', '-m', 'أول');
const fake = await start(0);
writeFileSync(join(data, 'book.json'), JSON.stringify({ settings: { welcomed: false, custom: [{ id: 'custom-fake', name: 'Fake', url: fake.url, models: ['fake'] }], freeModels: false }, projects: [{ path: proj, trusted: true, always: [], opened: 1 }], chats: {} }));

let failed = 0; const check = (n, ok, more = '') => { console.log(ok ? 'PASS ' : 'FAIL ', n, ok ? '' : more); if (!ok) failed++; };
const port = 9300 + Math.floor(Math.random() * 500);
const app = spawn(process.env.EXE || join(root, 'src-tauri/target/debug/zo7al-code.exe'), { env: { ...process.env, ...(process.env.OFFLINE && { HTTP_PROXY: 'http://127.0.0.1:9', HTTPS_PROXY: 'http://127.0.0.1:9', NO_PROXY: '127.0.0.1,localhost' }), ZO7AL_CODE_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(tmp, 'web'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
let browser; for (let i = 0; i < 60 && !browser; i++) { try { browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await new Promise((r) => setTimeout(r, 300)); } }
const page = browser.contexts()[0].pages()[0]; page.setDefaultTimeout(9000);
const errors = []; const log = []; page.on('pageerror', (e) => { if (!/reading 'plugins'|cross-origin frame/.test(String(e))) errors.push(String(e)); }); // those two come from the previewed page being refused page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
let L = 0; const w = (k) => words[k][L];
const btn = (k, o = {}) => page.getByRole('button', { name: typeof k === 'string' && words[k] ? w(k) : k, exact: true, ...o });
const shot = async (n) => { await page.evaluate(() => Promise.race([new Promise((r) => setTimeout(r, 900)), Promise.allSettled(document.getAnimations().filter((a) => a.effect?.getTiming().iterations !== Infinity).map((a) => a.finished))])).catch(() => {}); return page.screenshot({ path: join(shots, `${n}.png`) }); };
const box = page.locator('#box');
// the panel starts empty: a kind is opened from its tab, or from the list
const panel = async (k) => { if (!(await page.locator('.side .wrap > .top:has([role=tablist])').count())) { await page.keyboard.press('Control+j'); await page.locator('.side .wrap > .top:has([role=tablist])').waitFor(); } const tab = page.getByRole('tab', { name: w(k), exact: true }); if (await tab.count()) return tab.last().click(); const list = page.locator('.start .choices button', { hasText: w(k) }); if (!(await list.count())) await btn('newTab').click(); await page.locator('.choices button, .hold .menu button', { hasText: w(k) }).first().click(); };
const ask = async (t) => { await box.fill(t); await box.press('Enter'); };
const idle = () => page.waitForFunction(() => !document.querySelector('.orb.busy'));
const file = join(proj, 'src/حساب.js');
// OFFLINE=1 cuts the internet for the app and runs only the main steps
const offline = !!process.env.OFFLINE;
const step = async (n, f) => {
  if (offline && !/welcome|model|undo|stop/.test(n)) return; const t0 = Date.now(); try { await f(); } catch (e) { check(n, false, String(e).split('\n').slice(0, 4).join(' | ')); await shot(`fail-${n.replace(/\W+/g, '-')}`); } if (process.env.TIME) console.log(`      ${n} ${Date.now() - t0}ms`); };
try {
  await step('welcome', async () => {
    await btn('start').waitFor(); await shot('01-welcome'); await btn('start').click();
    await page.waitForTimeout(250); await shot('02-folder'); await btn('next').click();
    await page.getByText('DeepSeek').first().waitFor(); await page.waitForTimeout(600); await shot('03-services'); await btn('start').click();
    await box.waitFor(); await page.waitForTimeout(300); await shot('04-empty'); check('welcome leads to the chat', true);
  });
  await step('pick a model', async () => {
    await page.getByRole('button', { name: w('pickModel') }).click(); await page.waitForTimeout(150); await shot('05-models');
    await page.locator('.menu .opt', { hasText: 'fake' }).first().click({ timeout: 25000 }); check('a model can be picked', true);
  });
  if (failed) throw new Error('cannot go on without a model');
  await step('ask, approve, compare, undo', async () => {
    await ask(`صلح الدالة  CALL edit ${JSON.stringify({ path: file, oldString: 'a - b', newString: 'a + b' })}`);
    await btn('allow').waitFor(); await page.waitForTimeout(300); await shot('06-question');
    check('nothing changes before approval', readFileSync(file, 'utf8') === original);
    await btn('allow').click(); await btn('undoAll').first().waitFor(); await idle();
    check('approval changes the file', readFileSync(file, 'utf8').includes('a + b'));
    check('the project notes reach the model', JSON.stringify(fake.seen).includes('SENTINEL'));
    await page.locator('.card .file').first().click(); await page.locator('.cm-deletedChunk').waitFor(); await page.waitForTimeout(400); await shot('07-diff');
    await btn('undoAll').first().click(); await page.getByText(w('undoDone')).waitFor();
    check('undo is exact', readFileSync(file, 'utf8') === original); check('undo leaves Git clean', git('status', '--porcelain') === '');
  });
  await step('stop and steer', async () => {
    await ask('SLOW'); await page.getByText('كلمة3').first().waitFor(); await shot('08-working');
    await page.getByRole('button', { name: w('stop') }).click(); await idle(); check('stop works', !(await page.getByText('كلمة199').count()));
    const n = await page.locator('.md').last().textContent(); check('the partial answer stays', n.includes('كلمة1'));
  });
  await step('a plain reply', async () => {
    await ask('SAY'); await page.getByText('تم يا خالد', { exact: true }).nth(1).waitFor(); await idle(); await page.waitForTimeout(300);
    check('the reply is shown once', (await page.getByText('تم يا خالد', { exact: true }).count()) === 2, `${await page.getByText('تم يا خالد', { exact: true }).count()} copies`);
  });
  await step('@ files, / commands, rename, attach, Arabic keys', async () => {
    await box.pressSequentially('@حسا', { delay: 40 }); await page.locator('.hints .opt').first().waitFor(); await page.waitForTimeout(200); await shot('08b-files-hint'); await box.press('Enter');
    check('@ puts the file in the message', (await box.inputValue()).trim() === '@src/حساب.js', await box.inputValue());
    await box.fill(''); await box.pressSequentially('/', { delay: 30 }); await page.locator('.hints .opt').first().waitFor(); const cmds = await page.locator('.hints').innerText(); await shot('08c-commands');
    check('/ lists commands and hides the engine\'s own skills', cmds.includes('/compact') && !/opencode|report/i.test(cmds), cmds); await box.press('Escape'); await box.fill('');
    await page.locator('input[type=file]').setInputFiles([{ name: 'أ.txt', mimeType: 'text/plain', buffer: Buffer.from('1') }, { name: 'ب.txt', mimeType: 'text/plain', buffer: Buffer.from('2') }]); await page.locator('.chip', { hasText: 'ب.txt' }).waitFor(); check('several files are attached at once', (await page.locator('.chip', { hasText: '.txt' }).count()) === 2);
    await page.locator('input[type=file]').setInputFiles({ name: 'صورة.png', mimeType: 'image/png', buffer: Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64') });
    await box.fill('SAY صورة'); await box.press('Enter'); await page.getByText('تم يا خالد', { exact: true }).nth(2).waitFor(); await idle();
    check('a picture reaches the model', JSON.stringify(fake.seen.slice(-3)).includes('image_url'));
    const row = page.locator('.chat').first(); await row.hover(); await row.locator('button[aria-expanded]').click(); await page.locator('.chat .menu button').first().click(); await page.waitForTimeout(150); await shot('08d-rename');
    await page.locator('[role=alertdialog] input').fill('إصلاح الجمع'); await page.keyboard.press('Enter'); await page.locator('.chat', { hasText: 'إصلاح الجمع' }).waitFor(); check('a chat can be renamed', true);
  });
  await step('files and editor', async () => {
    await panel('files'); await page.locator('.node', { hasText: 'src' }).click(); await page.locator('.node', { hasText: 'حساب.js' }).click();
    const cm = page.locator('.edit .cm-content'); await cm.waitFor(); await cm.click(); await page.keyboard.press('Control+End'); await page.keyboard.type('// يد'); await page.waitForTimeout(150); await shot('09-files'); await page.keyboard.press('Control+s'); await page.waitForTimeout(400);
    check('the editor saves and keeps line endings', readFileSync(file, 'utf8') === `${original}// يد`, JSON.stringify(readFileSync(file, 'utf8')));
    writeFileSync(file, original);
  });
  await step('preview', async () => {
    await panel('browser'); await btn('previewSite').click();
    const f = page.frameLocator('iframe'); await f.locator('#x').waitFor(); await page.waitForTimeout(200); await shot('10-preview');
    const frame = page.frames().find((x) => x.url().startsWith('http://127.0.0.1'));
    const r = await frame.evaluate(async () => { const t = window.__TAURI_INTERNALS__; let top = 'blocked'; try { top = String(window.parent.document.title); } catch { /* expected */ } if (!t?.invoke) return { top, call: 'none' }; return { top, call: await Promise.race([t.invoke('state').then(() => 'OPEN', (e) => `refused ${e}`), new Promise((x) => setTimeout(() => x('no answer'), 1500))]) }; });
    check('the previewed page cannot reach the app', r.top === 'blocked' && r.call !== 'OPEN', JSON.stringify(r)); console.log('      preview call:', r.call);
  });
  await step('terminal', async () => {
    await panel('terminal'); await page.locator('.xterm').waitFor(); await page.waitForTimeout(1800);
    await page.keyboard.type("Set-Content t.txt 'ok'\r"); for (let i = 0; i < 60 && !existsSync(join(proj, 't.txt')); i++) await page.waitForTimeout(100);
    await shot('11-terminal'); check('the terminal runs in the project', existsSync(join(proj, 't.txt')));
  });
  await step('git', async () => {
    await panel('git'); await page.getByLabel(w('commitMsg')).fill('أضفت ملف'); await shot('12-git');
    await page.getByRole('button', { name: new RegExp(w('commit')) }).last().click(); await page.getByText(w('clean')).waitFor(); check('commit works', git('log', '-1', '--format=%s').trim() === 'أضفت ملف');
  });
  await step('two chats at once in separate copies', async () => {
    for (const n of ['one', 'two']) {
      await page.keyboard.press('Control+n'); await btn('separate').click(); await box.press('Shift+Tab'); 
      await ask(`${n} CALL write ${JSON.stringify({ path: `${n}.txt`, content: n })}`); await page.locator('.bubble', { hasText: n }).waitFor();
    }
    await page.waitForFunction(() => document.querySelectorAll('.card').length > 0); await idle(); await shot('13-copy');
    check('a copy does not touch the project', !existsSync(join(proj, 'one.txt')) && !existsSync(join(proj, 'two.txt')));
    await btn('mergeCopy').click(); await page.getByText(w('merged')).first().waitFor(); check('a copy merges back', existsSync(join(proj, 'two.txt')));
  });
  await step('settings', async () => {
    await page.keyboard.press('Control+,'); await shot('14-settings');
    for (const [i, k] of ['permissions', 'mcp', 'about'].entries()) { await page.locator('.win nav button', { hasText: w(k) }).click(); await page.waitForTimeout(150); await shot(`15-${i}-${k}`); }
    await page.locator('.win nav button', { hasText: w('general') }).click(); await page.getByRole('button', { name: 'English' }).click(); L = 1; await btn('light').click(); await page.waitForTimeout(200); await shot('16-settings-light');
    await page.keyboard.press('Escape'); await page.waitForTimeout(150); check('English flips the page', (await page.evaluate(() => document.documentElement.dir)) === 'ltr');
    await page.locator('.chat button.row', { hasText: 'إصلاح الجمع' }).click(); await page.waitForTimeout(500); await panel('changes'); await page.waitForTimeout(500); await shot('17-light-chat');
    await page.keyboard.press('Control+j'); await page.keyboard.press('Control+n'); await page.getByRole('button', { name: w('mode') }).click(); await page.waitForTimeout(150); await shot('18-light-modes');
    check('bypass is hidden until Settings allows it', !(await page.locator('.menu', { hasText: w('bypass') }).count()));
  });
  check('no errors in the window', !errors.length, errors.slice(0, 5).join('\n'));
} catch (e) { console.log(String(e)); console.log(await page.evaluate(() => window.__TAURI_INTERNALS__.invoke('state').then((s) => JSON.stringify(s))).catch(String)); failed++;
} finally {
  await browser.close().catch(() => {}); app.kill(); fake.close(); await new Promise((r) => setTimeout(r, 800));
  if (!offline) { const left = execFileSync('powershell', ['-NoProfile', '-Command', `(Get-CimInstance Win32_Process -Filter "ParentProcessId=${app.pid}").Name`]).toString(); check('the engine closes with the app', !left.includes('opencode.exe'), left); }
  try { rmSync(tmp, { recursive: true, force: true }); } catch { /* Windows may still hold a file */ }
}
console.log(failed ? `${failed} failed` : 'all passed', shots); process.exit(failed ? 1 : 0);
