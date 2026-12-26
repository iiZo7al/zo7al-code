import { app } from './store.svelte';
/** How long ago, as short as the language allows. */
export function ago(ms: number) {
  const m = Math.max(0, (Date.now() - ms) / 60000), [n, unit] = m < 60 ? [Math.max(1, m), 'minute'] : m < 1440 ? [m / 60, 'hour'] : m < 10080 ? [m / 1440, 'day'] : [m / 10080, 'week'];
  return new Intl.NumberFormat(app.settings.lang === 'ar' ? 'ar-u-nu-latn' : 'en', { style: 'unit', unit, unitDisplay: 'narrow', maximumFractionDigits: 0 }).format(Math.floor(n));
}
