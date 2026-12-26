// Themes the model designs from a few words. It only proposes colours: everything is checked here, and a colour that is hard to read is corrected.
import type { Look } from './types';

type Rgb = [number, number, number];
const names = ['frame', 'panel', 'raise', 'raise2', 'raise3', 'text', 'text2', 'text3', 'accent', 'ok', 'warn', 'bad', 'key', 'str', 'num', 'fn', 'com', 'type', 'bubble', 'bubbleText'] as const;
type Name = (typeof names)[number];
const base: Record<'dark' | 'light', Record<Name, string>> = {
  dark: { frame: '#101011', panel: '#161617', raise: '#1c1c1e', raise2: '#252527', raise3: '#333336', text: '#ececee', text2: '#adadb4', text3: '#85858e', accent: '#ececee', ok: '#4fbf7c', warn: '#dcae45', bad: '#ec7063', key: '#c9a7f0', str: '#8fd3a5', num: '#e9b27a', fn: '#8fb8ea', com: '#7f7f88', type: '#7fd0d0', bubble: '#252527', bubbleText: '#ececee' },
  light: { frame: '#f4f4f5', panel: '#ffffff', raise: '#f7f7f8', raise2: '#ededef', raise3: '#dcdce0', text: '#18181b', text2: '#52525b', text3: '#6d6d77', accent: '#18181b', ok: '#1a7f45', warn: '#8a6100', bad: '#bd3d2c', key: '#7a3fb5', str: '#1a7f45', num: '#a2560d', fn: '#2b62a8', com: '#74747e', type: '#16737a', bubble: '#ededef', bubbleText: '#18181b' },
};
const fonts = { sans: '', serif: "Cambria, 'Sakkal Majalla', 'Times New Roman', serif", mono: "'Cascadia Mono', Consolas, 'Segoe UI', monospace", soft: "'Trebuchet MS', 'Segoe UI', sans-serif" };

const read = (h: string): Rgb => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) as Rgb;
const hex = (c: number[]) => `#${c.map((v) => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, '0')).join('')}`;
export const mix = (a: string, b: string, part: number) => { const x = read(a), y = read(b); return hex(x.map((v, i) => v + (y[i] - v) * part)); };
const light = (h: string) => { const [r, g, b] = read(h).map((v) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
export const contrast = (a: string, b: string) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
/** Moves a colour towards black or white only as far as it must to be read on all of these. */
function clear(c: string, on: string[], least: number, to: string) {
  for (let i = 0; i <= 20; i++) { const x = mix(c, to, i / 20); if (on.every((b) => contrast(x, b) >= least)) return x; }
  return to;
}
const flat = (c: string) => c.toLowerCase().replace(/^#([0-9a-f])([0-9a-f])([0-9a-f])$/, '#$1$1$2$2$3$3');

/** A look that can be used, made from whatever the model answered. */
export function refine(raw: any, id: string, was?: Look): Look {
  const bright = raw?.mode === 'light', from = raw?.edit && was && was.light === bright ? (was.colors as Record<Name, string>) : base[bright ? 'light' : 'dark'], far = bright ? '#000000' : '#ffffff', near = bright ? '#ffffff' : '#000000';
  const given = raw?.colors ?? {}, c = Object.fromEntries(names.map((n) => { const v = typeof given[n] === 'string' ? flat(given[n].trim()) : ''; return [n, /^#[0-9a-f]{6}$/.test(v) ? v : from[n]]; })) as Record<Name, string>;
  // surfaces first: dark enough, or light enough, for words to stand on
  for (const [n, least] of [['frame', 11], ['panel', 11], ['raise', 10], ['raise2', 9], ['raise3', 6.5]] as const) c[n] = clear(c[n], [far], least, near);
  for (const [n, least, part] of [['raise', 1.03, 0.035], ['raise2', 1.1, 0.09], ['raise3', 1.25, 0.17]] as const) if (contrast(c[n], c.panel) < least) c[n] = mix(c.panel, far, part);
  const under = [c.frame, c.panel, c.raise, c.raise2];
  c.text = clear(c.text, under, 7, far);
  c.text2 = clear(c.text2, under, 5, far);
  c.text3 = clear(c.text3, under, 4.5, far);
  for (const n of ['ok', 'warn', 'bad', 'key', 'str', 'num', 'fn', 'com', 'type'] as const) c[n] = clear(c[n], [c.panel, c.frame, c.raise], 4.5, far);
  c.accent = clear(c.accent, [c.panel, c.raise], 3, far);
  if (!given.bubbleText && given.bubble) c.bubbleText = c.text;
  if (contrast(c.bubbleText, c.bubble) < 4.5) c.bubbleText = contrast('#ffffff', c.bubble) > contrast('#000000', c.bubble) ? '#ffffff' : '#000000';
  const name = String(raw?.name ?? '').replace(/\s+/g, ' ').trim().slice(0, 40);
  const font = raw?.font in fonts ? raw.font : raw?.edit && was ? was.font : 'sans', round = Number.isFinite(raw?.round) ? Math.min(22, Math.max(0, raw.round)) : raw?.edit && was ? was.round : 10;
  return { id, name, light: bright, colors: c, font, round, scene: '', veil: 1 };
}

/** The drawing, if it is one that can be shown. It is only ever shown as a picture, where nothing in it can run or load. */
export function drawing(text: string): string {
  const s = /<svg[\s\S]*<\/svg>/i.exec(text)?.[0] ?? '';
  if (!s || s.length > 60_000 || /<(script|foreignobject|image|iframe)\b|@import|href\s*=\s*["'](?!#)|url\(\s*["']?(?!#|["']#)/i.test(s)) return '';
  const d = new DOMParser().parseFromString(/^<svg[^>]*\sxmlns=/i.test(s) ? s : s.replace(/^<svg/i, '<svg xmlns="http://www.w3.org/2000/svg"'), 'image/svg+xml'), r = d.documentElement;
  if (d.querySelector('parsererror') || r.nodeName !== 'svg' || !r.getAttribute('viewBox')) return '';
  r.setAttribute('width', '1600'); r.setAttribute('height', '1000'); r.setAttribute('preserveAspectRatio', 'xMidYMid slice');
  return new XMLSerializer().serializeToString(r);
}
export const picture = (svg: string, still = false) => `data:image/svg+xml,${encodeURIComponent(still ? svg.replace(/<(animate\w*|set)\b[^>]*(\/>|>[\s\S]*?<\/\1>)/g, '').replace(/<\/svg>\s*$/, '<style>*{animation:none!important}</style></svg>') : svg)}`;
/** How much of the panel's colour must lie over the drawing so words on it can be read, even on its worst spot. */
export function veilFor(worst: string, c: Look['colors']) {
  for (let v = 0.3; v < 1; v += 0.02) { const b = mix(worst, c.panel, v); if (contrast(c.text, b) >= 6 && contrast(c.text2, b) >= 4.5 && contrast(c.text3, b) >= 3.6) return Math.round(v * 100) / 100; }
  return 0.98;
}
export async function withScene(l: Look, svg: string): Promise<Look> {
  const img = new Image(); img.src = picture(svg);
  try { await img.decode(); } catch { return l; }
  const k = document.createElement('canvas'); k.width = 80; k.height = 50;
  const x = k.getContext('2d', { willReadFrequently: true })!; x.fillStyle = l.colors.panel; x.fillRect(0, 0, 80, 50); x.drawImage(img, 0, 0, 80, 50);
  const d = x.getImageData(0, 0, 80, 50).data, all: string[] = [];
  for (let i = 0; i < d.length; i += 4) all.push(hex([d[i], d[i + 1], d[i + 2]]));
  all.sort((a, b) => light(a) - light(b));
  return { ...l, scene: svg, veil: veilFor(all[l.light ? 0 : all.length - 1], l.colors) };
}

const clean = (h: unknown) => (typeof h === 'string' && /^#[0-9a-f]{6}$/.test(h) ? h : '#808080');
/** The rules that put a look on screen. Written only from checked values. */
export function css(l: Look) {
  if (!/^my-[a-z0-9]+$/.test(l.id)) return '';
  const c = Object.fromEntries(names.map((n) => [n, clean(l.colors[n])])) as Record<Name, string>, see = (h: string, a: number) => `rgba(${read(h).join(', ')}, ${a})`, on = contrast('#ffffff', c.accent) > contrast('#000000', c.accent) ? '#ffffff' : '#000000';
  const v: Record<string, string> = {
    frame: c.frame, panel: c.panel, raise: c.raise, raise2: c.raise2, raise3: c.raise3, chosen: c.raise2, line: see(c.text, 0.09), line2: see(c.text, 0.16), text: c.text, 'text-2': c.text2, 'text-3': c.text3, solid: c.accent, 'on-solid': on, brand: c.accent,
    ok: c.ok, warn: c.warn, bad: c.bad, 'ok-bg': see(c.ok, 0.12), 'bad-bg': see(c.bad, 0.12), 'warn-bg': see(c.warn, 0.1), 'm-plan': c.fn, 'm-ask': c.text2, 'm-edits': c.ok, 'm-auto': c.warn, 'm-bypass': l.light ? '#c4402f' : '#e5604f',
    's-key': c.key, 's-str': c.str, 's-num': c.num, 's-fn': c.fn, 's-com': c.com, 's-type': c.type, bubble: c.bubble, 'bubble-text': c.bubbleText, 'bubble-round': `${Number(l.round) || 0}px`,
    shadow: l.light ? '0 8px 28px rgba(30, 30, 50, 0.16)' : '0 8px 28px rgba(0, 0, 0, 0.42)',
  };
  const font = fonts[l.font as keyof typeof fonts]; if (font) v.font = `${font.replace(/, (serif|sans-serif|monospace)$/, '')}, 'Segoe UI', $1`.replace('$1', /[a-z-]+$/.exec(font)![0]);
  return `[data-theme='${l.id}'] { ${Object.entries(v).map(([k, x]) => `--${k}: ${x};`).join(' ')} color-scheme: ${l.light ? 'light' : 'dark'}; }`;
}

/** What the model is asked. The person's words come last. */
export function brief(ask: string, now: Look | null, bright: boolean, lang: string) {
  const was = now ? JSON.stringify({ name: now.name, mode: now.light ? 'light' : 'dark', font: now.font, round: now.round, scene: !!now.scene, colors: now.colors }) : 'one of the built-in themes';
  return `THEME DESIGN
You design the look of a desktop coding app: a sidebar, a chat with message bubbles, code and diffs. Make one theme from the person's words.

Answer with one JSON block and nothing before it:
\`\`\`json
{"edit": false, "name": "...", "mode": "dark", "font": "sans", "round": 10, "scene": "none", "colors": {"frame": "#...", "panel": "#...", "raise": "#...", "raise2": "#...", "raise3": "#...", "text": "#...", "text2": "#...", "text3": "#...", "accent": "#...", "ok": "#...", "warn": "#...", "bad": "#...", "key": "#...", "str": "#...", "num": "#...", "fn": "#...", "com": "#...", "type": "#...", "bubble": "#...", "bubbleText": "#..."}}
\`\`\`
- edit: true when the words adjust the look on screen now ("darker", "without the picture"). Then change only what was asked and copy the rest. False for a new look.
- name: two or three words in ${lang === 'ar' ? 'Arabic' : 'English'}. mode: "dark" or "light"; ${bright ? 'light' : 'dark'} if the words do not say.
- frame is the sidebar and the ground of code, panel the page, raise cards, raise2 buttons and hover, raise3 a stronger step. Tint all of them with the look's hue and keep neighbours a few percent apart. No pure black or white unless asked.
- text at least 7:1 on every surface, text2 and text3 at least 4.5:1.
- accent colours the main button and marks. ok stays a green, warn an amber, bad a red, tuned to the look.
- key, str, num, fn, com, type colour code: keywords, strings, numbers, functions, comments, types. Keep them apart from each other.
- bubble and bubbleText colour the person's messages; round is their corner, 0 to 22. font: sans, serif, mono or soft.
- scene: "new" when the words name a place, weather, a time of day or ask for a picture or movement; "keep" to leave the present one; else "none".
Only when scene is "new", add one \`\`\`svg block after the JSON: a calm background, viewBox="0 0 1600 1000", pure vector in the theme's own colours and close to panel in brightness, under 12000 characters, no text, links or images. Keep the subject near the edges, for words sit in the middle. Move it slowly with CSS inside its <style>, nothing that flashes, and let it look finished standing still. Never copy a company's logo or art.

The look on screen now: ${was}

The person's words: ${ask}`;
}
/** Reads the answer. Throws when there is no theme in it. */
export function parse(answer: string): any {
  const s = answer.replace(/<svg[\s\S]*<\/svg>/i, ''), from = s.indexOf('{'), to = s.lastIndexOf('}');
  const v = JSON.parse(s.slice(from, to + 1));
  if (!v || typeof v.colors !== 'object' || !v.colors || !/^#[0-9a-f]{3,6}$/i.test(v.colors.panel ?? '')) throw new Error('no theme');
  return v;
}
