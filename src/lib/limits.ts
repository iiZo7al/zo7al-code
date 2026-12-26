// How much of a subscription is used, in one shape for every place that shows it.
import type { Word } from './i18n';
export type Used = { key: string; name: Word; percent: number; resetsAt: number };
const names: Record<string, Word> = { rolling: 'limitSession', weekly: 'limitWeek', monthly: 'limitMonth' };
export function used(l: any): Used[] {
  const out: Used[] = [];
  for (const [k, name] of Object.entries(names)) { const m = l?.go?.[k]; if (typeof m?.percent === 'number') out.push({ key: k, name, percent: m.percent, resetsAt: m.resetsAt ?? 0 }); }
  for (const b of l?.budgets ?? []) if (b.limit > 0 && typeof b.spent === 'number') out.push({ key: String(b.id), name: 'limitBudget', percent: (b.spent / b.limit) * 100, resetsAt: b.resetsAt ?? 0 });
  return out;
}
/** A day this week by its name, anything sooner by its hour. */
export const when = (at: number, lang: string) => new Date(at).toLocaleString(lang === 'ar' ? 'ar-SA-u-nu-latn-ca-gregory' : 'en', at - Date.now() < 86_400_000 ? { hour: 'numeric', minute: '2-digit' } : { weekday: 'long', hour: 'numeric', minute: '2-digit' });
