// Writes LICENSES.txt: every library that ships inside the app, with its own licence text. Run: node scripts/licenses.mjs
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
const old = readFileSync('LICENSES.txt', 'utf8'), keep = old.slice(0, old.search(/^== (svelte MIT|Libraries) ==/m)).trimEnd();
const list = [];
const add = (name, version, license, dir) => {
  const files = existsSync(dir) ? readdirSync(dir).filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && !/\.(js|ts|rs)$/i.test(f)) : [];
  let texts = files.map((f) => { try { return readFileSync(join(dir, f), 'utf8').replace(/\r/g, '').trim(); } catch { return ''; } }).filter(Boolean);
  list.push({ name, version, license: license || 'see text', texts });
};
const npm = execFileSync('npm', ['ls', '--omit=dev', '--all', '--parseable'], { shell: true }).toString().split(/\r?\n/).filter((d) => d.includes('node_modules'));
// Svelte is built into the page although it is only listed as a tool
for (const d of new Set([...npm, join(process.cwd(), 'node_modules/svelte')])) { const p = JSON.parse(readFileSync(join(d, 'package.json'), 'utf8')); add(p.name, p.version, typeof p.license === 'string' ? p.license : p.license?.type, d); }
// the app, its setup and the phone's remote are three programs, and each system brings libraries of its own; one used twice is listed once
const had = new Set();
const desktop = ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu', 'aarch64-apple-darwin', 'x86_64-apple-darwin'];
for (const [manifest, system] of [...desktop.map((t) => ['src-tauri/Cargo.toml', t]), ['installer/Cargo.toml', desktop[0]], ['phone/src-tauri/Cargo.toml', 'aarch64-linux-android'], ['phone/src-tauri/Cargo.toml', 'aarch64-apple-ios']]) {
  const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version=1', '--locked', `--filter-platform=${system}`, `--manifest-path=${manifest}`], { maxBuffer: 1 << 28 }));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n])), seen = new Set(), todo = [meta.resolve.root];
  while (todo.length) { const id = todo.pop(); if (seen.has(id)) continue; seen.add(id); for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) todo.push(d.pkg); }
  for (const p of meta.packages) if (seen.has(p.id) && p.id !== meta.resolve.root && !had.has(p.id)) { had.add(p.id); add(p.name, p.version, p.license, dirname(p.manifest_path)); }
}
list.sort((a, b) => a.name.localeCompare(b.name));
const same = new Map();
for (const x of list) for (const t of x.texts) { const k = t.replace(/\s+/g, ' '); if (!same.has(k)) same.set(k, { t, who: [] }); same.get(k).who.push(`${x.name} ${x.version}`); }
const none = list.filter((x) => !x.texts.length);
writeFileSync('LICENSES.txt', `${keep}\n\n== Libraries ==\n${list.map((x) => `${x.name} ${x.version}: ${x.license}`).join('\n')}\n\n${[...same.values()].map((s) => `== ${s.who.join(', ')} ==\n${s.t}\n`).join('\n')}`);
console.log(list.length, 'libraries,', same.size, 'texts; without a text of their own:', none.map((x) => `${x.name} (${x.license})`).join(', '));
console.log('licences:', [...new Set(list.map((x) => x.license))].join(' | '));
