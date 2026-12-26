// After `npm run setup`, desktop/linux.sh and desktop/mac.sh: signs the Linux and Mac files for the app's updater and adds them to dist-setup/latest.json.
// Then dist-setup/release/ holds everything a release is made of. Nothing is uploaded here. Run: node desktop/publish.mjs
import { execFileSync } from 'node:child_process';
import { existsSync, linkSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
const root = resolve(import.meta.dirname, '..'), at = (p) => join(root, p), { version } = JSON.parse(readFileSync(at('src-tauri/tauri.conf.json'), 'utf8'));
const latest = JSON.parse(readFileSync(at('dist-setup/latest.json'), 'utf8')), to = at('dist-setup/release'), env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY: readFileSync(at('keys/zo7al-code-updater.key'), 'utf8').trim(), TAURI_SIGNING_PRIVATE_KEY_PASSWORD: '' };
if (latest.version !== version) throw new Error(`latest.json is ${latest.version}, the app is ${version}`);
const name = (x) => `Zo7al-Code-${x.replace('*', version)}`;
const updates = { 'linux-x86_64': 'Linux-*.AppImage', 'linux-x86_64-deb': 'Linux-*.deb', 'darwin-aarch64': 'Mac-Apple-Silicon-*.app.tar.gz', 'darwin-x86_64': 'Mac-Intel-*.app.tar.gz' };
rmSync(to, { recursive: true, force: true }); mkdirSync(to, { recursive: true });
for (const [system, file] of Object.entries(updates)) {
  const f = at(`desktop/out/${name(file)}`); execFileSync(process.execPath, [at('node_modules/@tauri-apps/cli/tauri.js'), 'signer', 'sign', f], { stdio: 'ignore', env });
  latest.platforms[system] = { signature: readFileSync(`${f}.sig`, 'utf8'), url: `https://github.com/iiZo7al/zo7al-code/releases/download/v${version}/${name(file)}` };
}
writeFileSync(at('dist-setup/latest.json'), JSON.stringify(latest, null, 2));
for (const f of ['dist-setup/latest.json', `dist-setup/${name('Setup-*.exe')}`, ...Object.values(updates).map((x) => `desktop/out/${name(x)}`), `desktop/out/${name('Mac-Apple-Silicon-*.zip')}`, `desktop/out/${name('Mac-Intel-*.zip')}`, `phone/out/${name('Android-*.apk')}`, `phone/out/${name('iPhone-*.ipa')}`]) {
  if (!existsSync(at(f))) throw new Error(`missing: ${f}`); linkSync(at(f), join(to, f.split('/').at(-1)));
}
for (const f of readdirSync(to)) console.log(`${(statSync(join(to, f)).size / 1048576).toFixed(1).padStart(7)} MB  ${f}`);
console.log('for updates:', Object.keys(latest.platforms).join(', '));
