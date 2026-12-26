// Mermaid diagrams. The program that draws them is large, so it loads with the first diagram.
import type { Attachment } from 'svelte/attachments';
const kept = new Map<string, string>();
let n = 0;
async function picture(code: string, theme: string) {
  const key = `${theme} ${code}`, had = kept.get(key);
  if (had) return had;
  const { default: mermaid } = await import('mermaid'), css = getComputedStyle(document.documentElement), v = (k: string) => css.getPropertyValue(k).trim();
  mermaid.initialize({ startOnLoad: false, securityLevel: 'strict', theme: css.colorScheme.includes('dark') ? 'dark' : 'default', fontFamily: "'Segoe UI', sans-serif" });
  const { svg } = await mermaid.render(`diagram${++n}`, code);
  // shown only as a picture, where nothing in it can run or load
  const d = new DOMParser().parseFromString(svg, 'image/svg+xml').documentElement, box = d.getAttribute('viewBox')?.split(/[\s,]+/).map(Number);
  if (box?.length === 4) { d.setAttribute('width', String(Math.ceil(box[2]))); d.setAttribute('height', String(Math.ceil(box[3]))); }
  d.style.maxWidth = ''; d.style.background = v('--panel') ? 'transparent' : '';
  const uri = `data:image/svg+xml,${encodeURIComponent(new XMLSerializer().serializeToString(d))}`;
  if (kept.size > 60) kept.clear();
  kept.set(key, uri);
  return uri;
}
/** Draws the diagrams of a finished text; its words and the theme are named so a change draws again. */
export const draw = (_text: string, ready: boolean, theme: string): Attachment<HTMLElement> => (box) => {
  if (!ready) return;
  let off = false;
  box.querySelectorAll<HTMLElement>('.code[data-diagram]').forEach(async (e) => {
    const code = e.querySelector('pre')?.textContent ?? '';
    // a diagram with a mistake stays as its code
    const uri = await picture(code, theme).catch(() => '');
    if (off || !uri) return;
    const img = e.querySelector<HTMLImageElement>('img') ?? new Image();
    img.src = uri; img.alt = code.slice(0, 200);
    if (!img.parentElement) e.querySelector('.code-top')!.after(img);
    e.classList.add('drawn');
  });
  return () => { off = true; };
};
