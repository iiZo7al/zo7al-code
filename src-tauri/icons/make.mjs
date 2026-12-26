// Cuts the app icon and the in-app mark from the owner's logo. Run: node src-tauri/icons/make.mjs, then npx tauri icon src-tauri/icons/icon.png -o <temp folder>
import { readFileSync, writeFileSync } from 'node:fs';
import { chromium } from 'playwright-core';
const at = (f) => new URL(f, import.meta.url), b = await chromium.launch({ channel: 'msedge' }), p = await b.newPage();
const out = await p.evaluate(async (src) => {
  const i = new Image(); i.src = src; await i.decode();
  const c = document.createElement('canvas'); c.width = i.width; c.height = i.height; const g = c.getContext('2d'); g.drawImage(i, 0, 0);
  const d = g.getImageData(0, 0, c.width, c.height).data; let [l, t, r, m] = [c.width, c.height, 0, 0];
  for (let y = 0; y < c.height; y++) for (let x = 0; x < c.width; x++) if (d[(y * c.width + x) * 4 + 3] > 20) { l = Math.min(l, x); r = Math.max(r, x); t = Math.min(t, y); m = Math.max(m, y); }
  const cut = (size, pad, type) => { const o = document.createElement('canvas'); o.width = o.height = size; const k = (size * (1 - 2 * pad)) / Math.max(r - l, m - t), w = (r - l) * k, h = (m - t) * k; const q = o.getContext('2d'); q.imageSmoothingQuality = 'high'; q.drawImage(i, l, t, r - l, m - t, (size - w) / 2, (size - h) / 2, w, h); return o.toDataURL(type, 0.92).split(',')[1]; };
  return { corner: d[3], box: [l, t, r, m], icon: cut(1024, 0.03, 'image/png'), mark: cut(384, 0, 'image/webp') };
}, `data:image/webp;base64,${readFileSync(at('logo.webp')).toString('base64')}`);
console.log('corner alpha', out.corner, 'box', out.box);
writeFileSync(at('icon.png'), Buffer.from(out.icon, 'base64')); writeFileSync(at('../../src/lib/mark.webp'), Buffer.from(out.mark, 'base64')); await b.close();
