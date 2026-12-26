import { app, t } from './store.svelte';
import type { Word } from './i18n';
import type { Theme } from './types';
/** Every look the app has. The colours are in theme.css under the same names. */
export const themes: Theme[] = ['dark', 'black', 'navy', 'light', 'paper', 'dracula', 'nord', 'tokyo', 'gruvbox', 'catppuccin', 'system'];
/** The person's own designs come first. */
export const every = (): Theme[] => [...app.looks.map((l) => l.id as Theme), ...themes];
export const themeName = (k: Theme) => app.looks.find((l) => l.id === k)?.name || t((k.startsWith('my-') ? 'myTheme' : k) as Word);
