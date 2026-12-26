<script lang="ts">
  import { api } from '../lib/api';
  import Logo from '../lib/Logo.svelte';
  import { app, logoOf, modelName, run, t } from '../lib/store.svelte';
  import { glide } from '../lib/motion';
  import { used, when, type Used } from '../lib/limits';
  import type { Stats } from '../lib/types';
  let days = $state(30);
  let s = $state<Stats | null>(null);
  let plan = $state<Used[]>([]);
  $effect(() => { const d = app.project; if (d && app.engine === 'ready') api.limits(d).then((l) => (plan = used(l))).catch(() => {}); });
  $effect(() => { const d = days; if (app.engine === 'ready') run(() => api.stats(Date.now() - d * 86_400_000, Date.now())).then((r) => { if (r && d === days) s = r; }); });
  const all = (x: Stats['tokens']) => x.input + x.output + x.reasoning + x.cache.read + x.cache.write;
  const n = (x: number) => x.toLocaleString('en', { notation: x > 99_999 ? 'compact' : 'standard', maximumFractionDigits: 1 });
  const money = (x: number) => `$${x < 0.1 && x > 0 ? x.toFixed(4) : x.toFixed(2)}`;
</script>

{#if plan.length}<h3>{t('planLimits')}</h3>{#each plan as u (u.key)}<div class="row"><span class="grow">{t(u.name)}</span>{#if u.resetsAt}<span class="dim">{t('resets')} {when(u.resetsAt, app.settings.lang)}</span>{/if}<progress max="100" value={u.percent}></progress><span class="mono">{Math.round(u.percent)}%</span></div>{/each}{/if}
<div class="row"><p class="dim grow">{t('usageNote')}</p><div class="seg" {@attach glide()}>{#each [7, 30, 365] as const as d}<button class:on={days === d} onclick={() => (days = d)}>{t(d === 7 ? 'week' : d === 30 ? 'month' : 'year')}</button>{/each}</div></div>
{#if s}
  <table>
    <tbody>
      <tr><th scope="row">{t('cost')}</th><td>{money(s.cost)}</td></tr>
      <tr><th scope="row">{t('tokens')}</th><td>{n(all(s.tokens))}</td></tr>
      <tr><th scope="row">{t('requests')}</th><td>{n(s.prompts)}</td></tr>
      <tr><th scope="row">{t('chats')}</th><td>{n(s.sessions)}</td></tr>
      <tr><th scope="row">{t('activeDays')}</th><td>{n(s.activeDays)}</td></tr>
    </tbody>
  </table>
  {#if s.models.length}
    <h3>{t('byModel')}</h3>
    <table>
      <thead><tr><th scope="col">{t('model')}</th><th scope="col">{t('tokens')}</th><th scope="col">{t('cost')}</th></tr></thead>
      <tbody>{#each [...s.models].sort((a, b) => all(b.tokens) - all(a.tokens)) as m}<tr><th scope="row"><span class="by"><Logo id={logoOf(m.model)} name={modelName(m.model)} /><span class="cut" dir="ltr">{modelName(m.model)}</span></span></th><td>{n(all(m.tokens))}</td><td>{money(m.cost)}</td></tr>{/each}</tbody>
    </table>
  {/if}
{/if}

<style>
  progress { width: 160px; height: 6px; accent-color: var(--solid); }
.by { display: flex; align-items: center; gap: 9px; min-width: 0; }
table { width: 100%; border-collapse: separate; border-spacing: 0; border: 1px solid var(--line); border-radius: 8px; }
  th, td { padding: 9px 14px; text-align: start; font-weight: 400; }
  td { font-variant-numeric: tabular-nums; width: 130px; }
  thead th { color: var(--text-3); font-size: 12.5px; }
  tr + tr > *, tbody tr:first-child:not(:only-child) > * { border-top: 1px solid var(--line); }
</style>
