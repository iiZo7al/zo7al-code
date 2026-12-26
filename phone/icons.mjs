// Cuts the phone icons from the owner's logo: a dark tile with the Z well inside the round and rounded masks phones use.
// Run: node icons.mjs, then npx tauri icon src-tauri/icons/icon.json
import { readFileSync, writeFileSync } from 'node:fs';
import { chromium } from 'playwright-core';
const at = (f) => new URL(f, import.meta.url), b = await chromium.launch({ channel: 'msedge' }), p = await b.newPage();
const out = await p.evaluate(async (src) => {
  const i = new Image(); i.src = src; await i.decode();
  const draw = (part, back) => { const c = document.createElement('canvas'); c.width = c.height = 1024; const g = c.getContext('2d'); if (back) { g.fillStyle = back; g.fillRect(0, 0, 1024, 1024); } g.imageSmoothingQuality = 'high'; const s = 1024 * part; g.drawImage(i, (1024 - s) / 2, (1024 - s) / 2, s, s); return c.toDataURL('image/png').split(',')[1]; };
  return { icon: draw(0.66, '#161617'), front: draw(0.5) };
}, `data:image/png;base64,${readFileSync(at('../src-tauri/icons/icon.png')).toString('base64')}`);
writeFileSync(at('src-tauri/icons/icon.png'), Buffer.from(out.icon, 'base64')); writeFileSync(at('src-tauri/icons/front.png'), Buffer.from(out.front, 'base64')); await b.close();
