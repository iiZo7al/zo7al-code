// Drives the setup's own window: language, a bad folder, cancel, install, update over it, uninstall. Nothing lands outside a temporary folder.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
const root = resolve(import.meta.dirname, '..'), out = join(root, 'dist-setup'), version = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'))).version;
const setup = join(out, `Zo7al-Code-Setup-${version}.exe`), shots = process.env.SHOTS, tmp = mkdtempSync(join(tmpdir(), 'z7win-')), local = join(tmp, 'local'), dir = join(tmp, 'برامجي أنا', 'Zo7al Code');
const KEY = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zo7al Code', listed = () => spawnSync('reg', ['query', KEY]).status === 0;
if (listed()) { console.log('Zo7al Code is already installed here; not touching it.'); process.exit(1); }
let failed = 0; const check = (n, ok) => { console.log(ok ? 'PASS ' : 'FAIL ', n); if (!ok) failed++; }, sleep = (ms) => new Promise((r) => setTimeout(r, ms));
if (shots) mkdirSync(shots, { recursive: true });
mkdirSync(join(local, 'com.zo7al.code/chats'), { recursive: true }); writeFileSync(join(local, 'com.zo7al.code/chats/a.json'), 'x');
const env = { ...process.env, LOCALAPPDATA: local };
async function open(exe, args = [], port = 9450 + Math.floor(Math.random() * 300)) {
  const p = spawn(exe, args, { env: { ...env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` } }), left = new Promise((r) => p.on('exit', r));
  for (let i = 0; i < 80; i++) try { const b = await chromium.connectOverCDP(`http://127.0.0.1:${port}`), page = b.contexts()[0].pages()[0]; if (page) { page.on('pageerror', (e) => check(`no script error: ${e.message}`, false)); return { p, b, page, left }; } await b.close(); } catch { await sleep(150); }
  throw new Error('no window');
}
const shot = (page, n) => shots && page.screenshot({ path: join(shots, `${n}.png`) }), at = (page, id, timeout = 60000) => page.waitForSelector(`#s-${id}.on`, { timeout });
const files = (d) => (existsSync(d) ? readdirSync(d, { recursive: true }).map(String).sort() : []);
try {
  let { p, page, left } = await open(setup);
  await at(page, 'welcome'); if (shots) for (const ms of [120, 350, 700]) { await sleep(ms === 120 ? 120 : 260); await shot(page, `open-${ms}`); }
  await sleep(1500); await shot(page, 'welcome');
  check('starts at the usual folder', (await page.inputValue('#dir')) === join(local, 'Programs', 'Zo7al Code'));
  const was = await page.getAttribute('html', 'lang'); await page.click('#lang'); await shot(page, 'welcome-other');
  check('switches language', (await page.getAttribute('html', 'lang')) !== was); await page.click('#lang');
  await page.fill('#dir', 'Zo7al'); await sleep(500); check('refuses a half path', await page.isDisabled('#go')); await shot(page, 'welcome-bad');
  await page.fill('#dir', join(process.env.windir, 'System32', 'Zo7al Code')); await sleep(500); await page.click('#go'); await at(page, 'error'); await sleep(900); await shot(page, 'error');
  check('says when Windows refuses the folder', (await page.textContent('#errPath')).includes('System32')); await page.click('#other');
  await page.fill('#dir', dir); await sleep(500); for (const o of await page.$$('.opt')) await o.click();
  await page.click('#go'); await at(page, 'installing'); await page.waitForFunction(() => +document.querySelector('#pct').textContent > 8); await page.click('#cancel'); await at(page, 'welcome');
  check('cancel leaves nothing behind', files(dir).length === 0 && !listed());
  await sleep(900); await page.click('#go'); await at(page, 'installing');
  for (const n of [20, 55, 85]) { await page.waitForFunction((n) => +document.querySelector('#pct').textContent >= n, n, { polling: 20 }); await shot(page, `installing-${n}`); }
  const t = Date.now(); await at(page, 'done'); await sleep(250); await shot(page, 'done-pop'); await sleep(1200); await shot(page, 'done');
  check('installs every file', files(dir).join() === ['LICENSES.txt', 'Uninstall Zo7al Code.exe', 'engine', join('engine', 'engine.exe'), 'zo7al-code.exe'].join() && listed());
  check('the files are the ones packed', [['zo7al-code.exe', 'src-tauri/target/release/zo7al-code.exe'], ['engine/engine.exe', 'engine/node_modules/@opencode/cli-windows-x64/bin/opencode.exe']].every(([a, b]) => readFileSync(join(dir, a)).equals(readFileSync(join(root, b)))));
  await page.click('#s-done [data-quit]').catch(() => {}); await Promise.race([left, sleep(5000)]); check('closes', p.exitCode === 0);

  ({ p, page, left } = await open(setup)); await at(page, 'welcome'); await sleep(1600);
  check('finds the installed copy', (await page.inputValue('#dir')) === dir); await shot(page, 'welcome-again');
  await page.click('#close').catch(() => {}); await Promise.race([left, sleep(5000)]);

  const un = join(dir, 'Uninstall Zo7al Code.exe'), copy = join(tmp, 'un.exe'); writeFileSync(copy, readFileSync(un));
  process.env.ZO7AL_SETUP_COPIED = env.ZO7AL_SETUP_COPIED = '1'; writeFileSync(join(dir, 'mine.txt'), 'x');
  ({ p, page, left } = await open(copy, ['--uninstall', `/D=${dir}`])); await at(page, 'uninstall'); await sleep(1500); await shot(page, 'uninstall');
  await page.click('[data-keep="0"]'); await shot(page, 'uninstall-all');
  const keys = spawnSync('cmdkey', ['/list'], { encoding: 'utf8' }).stdout.includes('.zo7al-code');
  if (keys) await page.click('[data-keep="1"]'); // real keys are saved on this PC: leave them be
  await page.click('#uninst'); await at(page, 'removed'); await sleep(1000); await shot(page, 'removed');
  check('uninstalls, and leaves a file that is not ours', files(dir).join() === 'mine.txt' && !listed());
  if (!keys) check('deletes the data when asked', !existsSync(join(local, 'com.zo7al.code')));
  await page.click('#s-removed [data-quit]').catch(() => {}); await Promise.race([left, sleep(5000)]); await sleep(4000);
  check('the uninstaller removes itself', !existsSync(copy));
  check('no browser files are left in temp', !readdirSync(tmpdir()).some((f) => f.startsWith('zo7al-code-setup-')));
} catch (e) { check(`ran to the end: ${e.message}`, false); }
if (listed()) spawnSync('reg', ['delete', KEY, '/f']);
try { rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch {}
console.log(failed ? `${failed} failed` : 'all passed'); process.exit(failed ? 1 : 0);
