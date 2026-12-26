// The setup without its window: installs into a temporary folder, drives the installed app, installs over it while it runs, then removes it.
// tests/setup-window.mjs drives the window itself. The two share one Windows entry, so run them one after the other.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
const root = resolve(import.meta.dirname, '..'), version = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'))).version;
const setup = join(root, `dist-setup/Zo7al-Code-Setup-${version}.exe`), tmp = mkdtempSync(join(tmpdir(), 'z7set-')), dir = join(tmp, 'برنامج زحل');
const KEY = 'HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zo7al Code', listed = () => spawnSync('reg', ['query', KEY]).status === 0;
const ps = (s) => spawnSync('powershell', ['-NoProfile', '-Command', `[Console]::OutputEncoding=[Text.Encoding]::UTF8;${s}`], { encoding: 'utf8' }).stdout.trim();
const links = ps("'Desktop','Programs' | % { Join-Path ([Environment]::GetFolderPath($_)) 'Zo7al Code.lnk' }").split(/\r?\n/);
if (listed()) { console.log('Zo7al Code is already installed here; not touching it.'); process.exit(1); }
// the person's own copy is installed: its shortcuts are not ours to replace, so this run adds none
const theirs = links.filter((l) => existsSync(l)), stamp = () => theirs.map((l) => readFileSync(l).toString('hex')).join(), before = stamp();
let failed = 0; const check = (n, ok, more = '') => { console.log(ok ? 'PASS ' : 'FAIL ', n, ok ? '' : more); if (!ok) failed++; };
const wait = async (f) => { for (let i = 0; i < 60 && !f(); i++) await new Promise((r) => setTimeout(r, 250)); return f(); };
const install = () => spawnSync(setup, ['/S', ...(theirs.length ? ['/NOLINKS'] : []), `/D=${dir}`], { windowsVerbatimArguments: true }).status, exe = join(dir, 'zo7al-code.exe'), un = join(dir, 'Uninstall Zo7al Code.exe');
// cut short (an antivirus can hold the program back): the trial copy still goes away
process.on('uncaughtException', (e) => { console.log('FAIL ', e.message); if (existsSync(un)) spawnSync(un, ['--uninstall', '/S']); process.exit(1); });
check('installs', install() === 0 && existsSync(exe) && existsSync(join(dir, 'engine/engine.exe')) && existsSync(un) && listed());
if (!theirs.length) check('adds both shortcuts', links.length === 2 && links.every((l) => existsSync(l)));
if (!theirs.length) check('the shortcuts carry the app id notifications need', ps("(Get-StartApps | ? Name -eq 'Zo7al Code').AppID") === 'com.zo7al.code' || await wait(() => ps("(Get-StartApps | ? Name -eq 'Zo7al Code').AppID") === 'com.zo7al.code'));
const r = spawnSync('node', [join(root, 'tests/app.mjs')], { env: { ...process.env, EXE: exe }, encoding: 'utf8' }); process.stdout.write(r.stdout.split('\n').filter((l) => !l.startsWith('PASS')).join('\n')); check('the installed app passes the whole journey', r.status === 0);
const data = join(tmp, 'data'); mkdirSync(data); const app = spawn(exe, [], { env: { ...process.env, ZO7AL_CODE_DATA: data } }), left = new Promise((r) => app.on('exit', r)); await new Promise((r) => setTimeout(r, 4000));
writeFileSync(join(dir, 'uninstall.exe'), 'the first plain setup left this'); check('installs over itself while it is open', install() === 0 && existsSync(exe) && listed()); check('and closes the open copy', (await Promise.race([left.then(() => true), new Promise((r) => setTimeout(() => r(false), 3000))])));
check('replaces the first plain setup', !existsSync(join(dir, 'uninstall.exe'))); const half = readdirSync(dir, { recursive: true }).map(String).filter((f) => /\.(new|old)$/.test(f)); check('leaves no half files', !half.length, half.join());
const mine = join(dir, 'my-notes.txt'); writeFileSync(mine, 'x');
check('refuses a protected folder', spawnSync(setup, ['/S', '/NOLINKS', `/D=${join(process.env.windir, 'System32', 'Zo7al Code')}`], { windowsVerbatimArguments: true }).status === 1);
const quiet = ps(`(Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zo7al Code').QuietUninstallString`); check('Windows can remove it quietly', quiet === `"${un}" --uninstall /S`, quiet);
const book = join(process.env.LOCALAPPDATA, 'com.zo7al.code/book.json'), had = existsSync(book);
spawnSync(un, ['--uninstall', '/S']); check('uninstalls', await wait(() => !existsSync(exe) && !existsSync(un) && !listed())); check(theirs.length ? 'leaves the shortcuts of the other copy alone' : 'takes its shortcuts away', theirs.length ? stamp() === before : !links.some((l) => existsSync(l)));
check('other files and the saved data are left alone', existsSync(mine) && existsSync(book) === had);
rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); console.log(failed ? `${failed} failed` : 'all passed'); process.exit(failed ? 1 : 0);
