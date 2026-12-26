// Puts the app inside the setup exe. Run: npm run setup   (builds both programs first)
// Out: dist-setup/Zo7al-Code-Setup-<version>.exe, its .sig and latest.json for the app's updater.
// The private key is keys/zo7al-code-updater.key: never in git, and without it no update reaches the people who have the app.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { constants as z, zstdCompressSync } from 'node:zlib';

const root = resolve(import.meta.dirname, '..'), at = (p) => join(root, p), json = (p) => JSON.parse(readFileSync(at(p), 'utf8'));
const version = json('src-tauri/tauri.conf.json').version, toml = readFileSync(at('installer/Cargo.toml'), 'utf8').match(/^version = "(.+)"/m)[1];
if (json('installer/tauri.conf.json').version !== version || toml !== version) throw new Error(`the setup is ${toml}, the app is ${version}: give both the same version`);
if (!process.argv.includes('--only-pack')) {
  // the programs go out to everyone, so the folders of the PC they were built on are not written into them
  const hide = [[root, 'zo7al-code'], [process.env.CARGO_HOME ?? join(homedir(), '.cargo'), 'cargo'], [homedir(), 'home']].map(([from, to]) => `--remap-path-prefix=${from}=${to}`).reverse();
  const go = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, stdio: 'inherit', env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: hide.join('\x1f') } });
  go(process.execPath, [at('node_modules/@tauri-apps/cli/tauri.js'), 'build', '--no-bundle'], root);
  go('cargo', ['build', '--release'], at('installer'));
}
const files = [['zo7al-code.exe', 'src-tauri/target/release/zo7al-code.exe'], ['engine/engine.exe', 'engine/node_modules/@opencode/cli-windows-x64/bin/opencode.exe'], ['LICENSES.txt', 'LICENSES.txt']];
const stub = readFileSync(at('installer/target/release/zo7al-code-setup.exe')), raw = Buffer.concat(files.map(([, p]) => readFileSync(at(p))));
const packed = zstdCompressSync(raw, { params: { [z.ZSTD_c_compressionLevel]: 19, [z.ZSTD_c_windowLog]: 27, [z.ZSTD_c_enableLongDistanceMatching]: 1, [z.ZSTD_c_checksumFlag]: 1, [z.ZSTD_c_nbWorkers]: 6 }, pledgedSrcSize: raw.length });
const index = Buffer.from(JSON.stringify(files.map(([path, p]) => ({ path, size: statSync(at(p)).size })))), end = Buffer.alloc(24);
end.writeBigUInt64LE(BigInt(packed.length), 0); end.writeBigUInt64LE(BigInt(index.length), 8); end.write('ZO7ALPAY', 16, 'ascii');
mkdirSync(at('dist-setup'), { recursive: true });
const out = at(`dist-setup/Zo7al-Code-Setup-${version}.exe`);
writeFileSync(out, Buffer.concat([stub, packed, index, end]));
const mb = (n) => `${(n / 1048576).toFixed(1)} MB`;
console.log(`${out}\nsetup ${mb(stub.length)} + app ${mb(raw.length)} packed to ${mb(packed.length)} = ${mb(statSync(out).size)}`);

const key = at('keys/zo7al-code-updater.key'), notes = at(`github/notes-${version}.md`);
if (!existsSync(key)) { console.log('no signing key: not signed'); process.exit(0); }
execFileSync(process.execPath, [at('node_modules/@tauri-apps/cli/tauri.js'), 'signer', 'sign', out], { stdio: 'ignore', env: { ...process.env, TAURI_SIGNING_PRIVATE_KEY: readFileSync(key, 'utf8').trim(), TAURI_SIGNING_PRIVATE_KEY_PASSWORD: '' } });
const url = `https://github.com/iiZo7al/zo7al-code/releases/download/v${version}/Zo7al-Code-Setup-${version}.exe`;
writeFileSync(at('dist-setup/latest.json'), JSON.stringify({ version, notes: existsSync(notes) ? readFileSync(notes, 'utf8') : `Zo7al Code ${version}`, pub_date: new Date().toISOString().replace(/\.\d+Z$/, 'Z'), platforms: { 'windows-x86_64': { signature: readFileSync(`${out}.sig`, 'utf8'), url } } }, null, 2));
console.log('signed, latest.json written');
