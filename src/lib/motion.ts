// How things move. Everything here stands still when motion is off in Settings or in Windows.
import type { Attachment } from 'svelte/attachments';
import { cubicIn } from 'svelte/easing';

export const still = () => document.documentElement.dataset.motion === 'off' || matchMedia('(prefers-reduced-motion: reduce)').matches;
/** Fast start, long soft landing. */
const calm = (t: number) => 1 - (1 - t) ** 4;
type Way = { direction: 'in' | 'out' };
/** Comes in one way and leaves quicker, with less travel. Svelte calls the inner function again for each direction. */
const make = (inMs: number, outMs: number, ease: (t: number) => number, css: (t: number, u: number, out: boolean) => string) => (_: Element, __?: unknown) => (o?: Way) => {
  const out = o?.direction === 'out';
  return { duration: still() ? 0 : out ? outMs : inMs, easing: out ? (t: number) => 1 - cubicIn(1 - t) : ease, css: (t: number, u: number) => css(t, u, out) };
};
export const fade = make(200, 130, calm, (t) => `opacity: ${t}`);
/** Menus open out of the button they belong to. */
export const pop = (n: Element, p: { from?: number } = {}) => make(140, 80, calm, (t, u) => `opacity: ${t}; transform: translateY(${u * (p.from ?? -4)}px)`)(n);
export const sheet = make(180, 100, calm, (t, u, out) => `opacity: ${t}; transform: translateY(${u * (out ? 3 : 8)}px)`);
export const toastIn = make(200, 120, calm, (t, u) => `opacity: ${t}; transform: translateY(${u * -8}px)`);
/** Something new in the chat. `on` is false for what was already there when the chat was opened. */
export const rise = (_: Element, p: { on?: boolean; y?: number } = {}) => ({ duration: still() || p.on === false ? 0 : 240, easing: calm, css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * (p.y ?? 8)}px)` });
/** A row that opens or closes its own height. */
export const fold = (n: Element, p: { on?: boolean } = {}) => {
  const h = (n as HTMLElement).offsetHeight;
  return { duration: still() || p.on === false ? 0 : 170, easing: calm, css: (t: number) => `overflow: hidden; min-height: 0; height: ${h * t}px; opacity: ${t}` };
};
/** A side column that opens its own width; what is in it keeps its size. */
export const wide = (n: Element) => {
  const w = (n as HTMLElement).offsetWidth;
  return { duration: still() ? 0 : 200, easing: calm, css: (t: number) => `overflow: hidden; width: ${w * t}px; opacity: ${t}` };
};
export const moved = { duration: (d: number) => (still() ? 0 : Math.min(220, 120 + d)), easing: calm };

/** Slides one mark behind the chosen item. The edge in front leaves first and the other catches up, so the mark stretches as it goes. */
export function glide(pick = ':scope > .on'): Attachment<HTMLElement> {
  return (el) => {
    let was = '';
    // places are measured from the list itself, from the very first time
    el.style.position = 'relative';
    const place = (jump: boolean) => {
      const on = el.querySelector<HTMLElement>(pick);
      if (!on || !on.offsetWidth) { was = ''; el.classList.remove('glide'); return; }
      const [l, t] = [on.offsetLeft, on.offsetTop], now = `${l} ${t} ${on.offsetWidth} ${on.offsetHeight}`;
      if (now === was && el.classList.contains('glide')) return;
      const [pl, pt] = was.split(' ').map(Number), quiet = jump || !was || still();
      was = now;
      el.classList.toggle('g-still', quiet);
      el.classList.toggle('g-more', t === pt ? l > pl : t > pt);
      el.classList.add('glide');
      const s = el.style;
      s.setProperty('--gl', `${l}px`); s.setProperty('--gr', `${l + on.offsetWidth}px`); s.setProperty('--gt', `${t}px`); s.setProperty('--gb', `${t + on.offsetHeight}px`);
      if (quiet) { void el.offsetWidth; el.classList.remove('g-still'); }
    };
    place(true);
    const seen = new MutationObserver((l) => { if (l.some((m) => m.target !== el || m.type === 'childList')) place(false); });
    seen.observe(el, { attributes: true, attributeFilter: ['class'], childList: true, subtree: true });
    const sized = new ResizeObserver(() => place(true));
    sized.observe(el);
    // another language turns the page round without resizing anything
    const turned = new MutationObserver(() => requestAnimationFrame(() => place(true)));
    turned.observe(document.documentElement, { attributes: true, attributeFilter: ['dir', 'lang'] });
    return () => { seen.disconnect(); sized.disconnect(); turned.disconnect(); };
  };
}

/** Counts up to a number that has just become known. */
export function count(end: number, on: boolean, sign = ''): Attachment<HTMLElement> {
  return (el) => {
    const put = (n: number) => (el.textContent = sign + n);
    if (!on || still() || end < 2) { put(end); return; }
    const from = performance.now();
    let id = 0;
    const step = (now: number) => { const t = Math.min(1, (now - from) / 650); put(Math.round(end * calm(t))); if (t < 1) id = requestAnimationFrame(step); };
    put(0); id = requestAnimationFrame(step);
    return () => cancelAnimationFrame(id);
  };
}

let last = { x: innerWidth / 2, y: innerHeight / 2 };
addEventListener('pointerdown', (e) => { last = { x: e.clientX, y: e.clientY }; }, true);
/** The new theme opens as a circle from where the person clicked. */
export function reveal(change: () => void) {
  if (still() || document.hidden) { change(); return; }
  const { x, y } = last, r = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  const go = document.startViewTransition(change);
  go.ready.then(() => document.documentElement.animate({ clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${r}px at ${x}px ${y}px)`] }, { duration: 380, easing: 'cubic-bezier(.3, .7, .2, 1)', pseudoElement: '::view-transition-new(root)' })).catch(() => {});
}
