// A real update from the published release: installs the setup in a temporary folder, puts an older build (OLD=path to an exe with a lower version) in it, and updates from inside the app.
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { words } from '../src/lib/i18n.ts';
const root = resolve(import.meta.dirname, '..'), version = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'))).version, tmp = mkdtempSync(join(tmpdir(), 'z7up-')), dir = join(tmp, 'app'), data = join(tmp, 'data'), exe = join(dir, 'zo7al-code.exe'), un = join(dir, 'Uninstall Zo7al Code.exe');
const KEY = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zo7al Code', listed = () => spawnSync('reg', ['query', KEY]).status === 0;
if (listed()) { console.log('Zo7al Code is already installed here; not touching it.'); process.exit(1); }
// an update points existing shortcuts at the copy it updates: the person's own ones are put back at the end
const links = [[process.env.APPDATA, 'Microsoft/Windows/Start Menu/Programs'], [process.env.USERPROFILE, 'Desktop']].map(([a, b]) => join(a, b, 'Zo7al Code.lnk')).filter((l) => existsSync(l)).map((l) => [l, readFileSync(l)]);
let failed = 0; const check = (n, ok, more = '') => { console.log(ok ? 'PASS ' : 'FAIL ', n, ok ? '' : more); if (!ok) failed++; }, sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const released = readFileSync(join(root, 'src-tauri/target/release/zo7al-code.exe')), same = () => { try { return readFileSync(exe).equals(released); } catch { return false; } };
mkdirSync(data); writeFileSync(join(data, 'book.json'), JSON.stringify({ settings: { welcomed: true, freeModels: false }, projects: [], chats: {} }));
try {
  check('installs', spawnSync(join(root, `dist-setup/Zo7al-Code-Setup-${version}.exe`), ['/S', '/NOLINKS', `/D=${dir}`], { windowsVerbatimArguments: true }).status === 0); copyFileSync(process.env.OLD, exe);
  const port = 9900 + Math.floor(Math.random() * 90); spawn(exe, [], { env: { ...process.env, ZO7AL_CODE_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(tmp, 'web'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
  let b; for (let i = 0; i < 60 && !b; i++) try { b = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await sleep(300); }
  const page = b.contexts()[0].pages()[0]; page.setDefaultTimeout(15000);
  await page.getByText(words.updateReady[0]).waitFor(); check('says at the start that a new version is out', true); if (process.env.SHOTS) await page.screenshot({ path: join(process.env.SHOTS, 'update-toast.png') });
  await page.keyboard.press('Control+,'); await page.locator('.win nav button').last().click(); await page.getByRole('button', { name: words.checkUpdate[0], exact: true }).click();
  const now = page.getByRole('button', { name: `${words.updateNow[0]} ${version}` }); await now.waitFor(); if (process.env.SHOTS) await page.screenshot({ path: join(process.env.SHOTS, 'update-button.png') }); await now.click();
  for (let i = 0; i < 360 && !same(); i++) await sleep(250); check('downloads it from GitHub, checks the signature and installs it', same());
  const running = () => spawnSync('powershell', ['-NoProfile', '-Command', `@(Get-Process zo7al-code -ErrorAction SilentlyContinue | ? Path -eq '${exe}').Count`], { encoding: 'utf8' }).stdout.trim() !== '0';
  let up = false; for (let i = 0; i < 15 && !(up = running()); i++) await sleep(500); check('opens again by itself', up); await sleep(4000);
  const half = readdirSync(dir, { recursive: true }).map(String).filter((f) => /\.(new|old)$/.test(f)); check('leaves no half files', !half.length, half.join()); check('keeps the saved data', existsSync(join(data, 'book.json')));
} catch (e) { check('ran to the end', false, String(e).slice(0, 500)); }
if (existsSync(un)) spawnSync(un, ['--uninstall', '/S']); for (let i = 0; i < 40 && listed(); i++) await sleep(250); for (const [l, was] of links) writeFileSync(l, was); check('goes away again', !listed() && !existsSync(exe));
try { rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); } catch {} console.log(failed ? `${failed} failed` : 'all passed'); process.exit(failed ? 1 : 0);
