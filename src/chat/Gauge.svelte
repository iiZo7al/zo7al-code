<script lang="ts">
  import { api } from '../lib/api';
  import type { Word } from '../lib/i18n';
  import { used, when, type Used } from '../lib/limits';
  import { pop } from '../lib/motion';
  import { app, busy, dir, run, t } from '../lib/store.svelte';
  const c = $derived(app.chat ? app.context[app.chat] : undefined);
  const full = $derived(c?.window.limit ? c.window.measured / c.window.limit : 0);
  let plan = $state<Used[]>([]);
  const names: Record<string, Word> = { baseline: 'ctxBase', chat: 'ctxChat', files: 'ctxFiles', shell: 'ctxShell', reasoning: 'thought', skills: 'skills', mcp: 'mcp', agents: 'ctxAgents', agents_global: 'ctxRules', agents_local: 'ctxRules', media: 'images', compaction: 'summary', codemode: 'ctxTools', cm_catalog: 'ctxTools', notices: 'ctxOther' };
  const hues = ['var(--s-fn)', 'var(--s-key)', 'var(--s-str)', 'var(--s-num)', 'var(--s-type)', 'var(--warn)', 'var(--brand)', 'var(--text-3)'];
  // two sources with one name are one line to the person
  const rows = $derived.by(() => {
    const m = new Map<Word, { tokens: number; count: number }>();
    for (const b of c?.buckets ?? []) { if (!b.tokens) continue; const k = names[b.id] ?? 'ctxOther', x = m.get(k) ?? { tokens: 0, count: 0 }; m.set(k, { tokens: x.tokens + b.tokens, count: x.count + (b.count ?? 0) }); }
    return [...m].map(([name, x]) => ({ name, ...x })).sort((a, b) => b.tokens - a.tokens).map((x, i) => ({ ...x, hue: hues[Math.min(i, hues.length - 1)] }));
  });
  const left = $derived(c?.window.compactionTrigger ? Math.max(0, c.window.compactionTrigger - c.window.measured) : 0);
  const n = (x: number) => x.toLocaleString('en', { notation: x > 999 ? 'compact' : 'standard', maximumFractionDigits: 1 });
  const part = (x: number) => { const p = (x / (c?.window.limit || 1)) * 100; return p > 0 && p < 0.1 ? '<0.1%' : `${p.toFixed(1)}%`; };
  // numbers of now, not of the end of the last request
  $effect(() => {
    if (!app.contextOpen) return;
    const id = app.chat, d = dir();
    if (id) api.context(id).then((x) => (app.context[id] = x)).catch(() => {});
    if (d) api.limits(d).then((l) => (plan = used(l))).catch(() => (plan = []));
  });
</script>

<svelte:window onclick={() => (app.contextOpen = false)} onkeydown={(e) => { if (e.key === 'Escape' && app.contextOpen) { e.stopPropagation(); app.contextOpen = false; } }} />
{#if app.chat && (full > 0.001 || app.contextOpen)}
  <div class="hold">
    <button class="num dim" title={t('contextUsed')} aria-label={t('contextUsed')} aria-expanded={app.contextOpen} onclick={(e) => { e.stopPropagation(); app.contextOpen = !app.contextOpen; }}><i class="gauge" style:--full="{Math.round(full * 100)}%"></i>{Math.round(full * 100)}%</button>
    {#if app.contextOpen}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="menu ctx" role="dialog" aria-label={t('contextUsed')} tabindex="-1" transition:pop={{ from: 8 }} onclick={(e) => e.stopPropagation()}>
        <div class="row"><b class="grow">{t('contextUsed')} {Math.round(full * 100)}%</b><span class="dim mono">{n(c?.window.measured ?? 0)} / {n(c?.window.limit ?? 0)}</span></div>
        <div class="bar">{#each rows as r (r.name)}<i style:width="{(r.tokens / (c?.window.limit || 1)) * 100}%" style:background={r.hue}></i>{/each}</div>
        <div class="list">{#each rows as r (r.name)}<div class="line"><i class="key" style:background={r.hue}></i><span class="grow">{t(r.name)}{#if r.count > 1}{' '}<span class="dim">({r.count})</span>{/if}</span><span class="dim mono">{n(r.tokens)}</span><span class="mono pc">{part(r.tokens)}</span></div>{/each}</div>
        <div class="row foot"><span class="dim grow">{#if left}{n(left)} {t('untilCompact')}{/if}</span><button class="btn sm" disabled={busy()} onclick={() => { app.contextOpen = false; run(() => api.compact(app.chat!)); }}>{t('compactNow')}</button></div>
        {#if plan.length}<div class="plan"><b>{t('planLimits')}</b>{#each plan as u (u.key)}<div><div class="line"><span class="grow">{t(u.name)}</span><span class="mono">{Math.round(u.percent)}%</span></div><div class="bar"><i style:width="{Math.min(100, u.percent)}%" style:background={u.percent > 90 ? 'var(--bad)' : 'var(--solid)'}></i></div>{#if u.resetsAt}<p class="dim">{t('resets')} {when(u.resetsAt, app.settings.lang)}</p>{/if}</div>{/each}<button class="btn sm flat" onclick={() => { app.contextOpen = false; app.settingsTab = 'usage'; }}>{t('seeAll')}</button></div>{/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .hold { position: relative; }
  .num { display: inline-flex; align-items: center; gap: 6px; height: 24px; font-variant-numeric: tabular-nums; padding-inline: 6px; font-size: 12px; border-radius: 6px; }
  .num:hover { background: var(--raise2); color: var(--text); }
  .gauge { width: 12px; height: 12px; border-radius: 50%; background: conic-gradient(var(--text-2) var(--full), var(--raise3) 0); mask: radial-gradient(circle, transparent 3.5px, #000 4px); }
  .ctx { bottom: 30px; inset-inline-end: 0; width: 330px; padding: 14px; display: flex; flex-direction: column; gap: 11px; cursor: default; }
  .ctx b { font-weight: 600; }
  .bar { height: 7px; display: flex; gap: 1px; border-radius: 4px; overflow: hidden; background: var(--raise3); }
  .bar i { height: 100%; flex: none; }
  .list { display: flex; flex-direction: column; gap: 2px; }
  .line { display: flex; align-items: center; gap: 9px; min-height: 24px; }
  .key { width: 8px; height: 8px; border-radius: 2px; flex: none; }
  .pc { width: 48px; text-align: end; font-variant-numeric: tabular-nums; }
  .foot { border-top: 1px solid var(--line); padding-top: 10px; }
  .plan { display: flex; flex-direction: column; gap: 10px; border-top: 1px solid var(--line); padding-top: 11px; }
  .plan .btn { align-self: flex-start; margin-inline-start: -9px; }
</style>
