// Every shortcut in one place, so the person can change any of them.
import type { Word } from './i18n';
import { app } from './store.svelte';
export const acts = {
  new: ['newChat', 'Ctrl+KeyN'], palette: ['palette', 'Ctrl+KeyK'], find: ['findHere', 'Ctrl+KeyF'], findAll: ['searchChats', 'Ctrl+Shift+KeyK'], findFile: ['findFile', 'Ctrl+KeyP'],
  side: ['toggleSide', 'Ctrl+KeyB'], panel: ['togglePanel', 'Ctrl+KeyJ'], wide: ['expand', 'Ctrl+Shift+KeyE'],
  changes: ['changes', 'Ctrl+Shift+KeyD'], preview: ['browser', 'Ctrl+Shift+KeyB'], files: ['files', 'Ctrl+Shift+KeyF'], terminal: ['terminal', 'Ctrl+Backquote'], aside: ['sideChat', 'Ctrl+Semicolon'], jobs: ['jobs', 'Ctrl+Shift+KeyJ'], git: ['git', 'Ctrl+Shift+KeyG'],
  next: ['nextChat', 'Ctrl+Tab'], prev: ['prevChat', 'Ctrl+Shift+Tab'], waiting: ['nextWaiting', 'Ctrl+Shift+KeyA'],
  view: ['viewMode', 'Ctrl+KeyO'], settings: ['settings', 'Ctrl+Comma'], keys: ['shortcuts', 'Ctrl+Slash'],
} as const satisfies Record<string, readonly [Word, string]>;
export type Act = keyof typeof acts;
/** Ctrl, or ⌘ on a Mac. */
export const held = (e: KeyboardEvent) => e.ctrlKey || (app.os === 'macos' && e.metaKey);
/** By position, so shortcuts work with an Arabic keyboard too. */
export const combo = (e: KeyboardEvent) => [held(e) && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.code].filter(Boolean).join('+');
export const keyOf = (a: Act): string => app.settings.keys[a] ?? acts[a][1];
export const actOf = (c: string) => (Object.keys(acts) as Act[]).find((a) => keyOf(a) === c);
const names: Record<string, string> = { Comma: ',', Period: '.', Slash: '/', Backslash: '\\', Semicolon: ';', Quote: "'", Backquote: '`', Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→' };
export const keyParts = (c: string) => c.split('+').map((k) => names[k] ?? (k === 'Ctrl' && app.os === 'macos' ? '⌘' : k.replace(/^(Key|Digit)/, '')));
export const keyName = (a: Act) => keyParts(keyOf(a)).join('+');
