<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { fold } from '../lib/motion';
  import { app, run, t } from '../lib/store.svelte';
  import type { Job } from '../lib/types';
  let list = $state<Job[]>([]), open = $state<Record<string, boolean>>({}), done = $state(false), now = $state(Date.now());
  const load = async (id: string) => { const l = await api.jobs(id).catch(() => null); now = Date.now(); if (l && id === app.chat) list = l; };
  $effect(() => {
    const id = app.chat; app.running.length;
    list = [];
    if (!id || app.engine !== 'ready') return;
    load(id);
    const n = setInterval(() => load(id), 2000);
    return () => clearInterval(n);
  });
  const on = $derived(list.filter((j) => j.status === 'running'));
  const off = $derived(list.filter((j) => j.status !== 'running' && !app.cleared.includes(j.id)).sort((a, b) => (b.time?.started ?? 0) - (a.time?.started ?? 0)));
  const bad = $derived(off.filter((j) => j.status === 'error').length);
  const took = (j: Job) => { const s = Math.max(0, Math.round(((j.time?.completed ?? now) - (j.time?.started ?? now)) / 1000)); return s < 60 ? `${s}s` : `${Math.floor(s / 60)}m ${s % 60}s`; };
  const name = (j: Job) => j.title || j.description || j.command || j.kind;
</script>

{#snippet one(j: Job)}
  <div class="card"><div class="row"><button class="grow row name" aria-expanded={!!open[j.id]} onclick={() => (open[j.id] = !open[j.id])}><Icon name={j.kind === 'subagent' ? 'bot' : 'terminal'} size={14} /><span class="cut" dir="auto">{name(j)}</span></button>{#if j.status === 'error'}<span class="poor">{t('failed')}</span>{/if}<span class="dim num" dir="ltr">{took(j)}</span>{#if j.status === 'running'}<button class="ibtn" title={t('stop')} aria-label="{t('stop')} {name(j)}" onclick={async () => { await run(() => api.jobStop(j.id)); if (app.chat) load(app.chat); }}><Icon name="stop" size={12} /></button>{/if}</div>
    {#if open[j.id]}<pre class="sel" transition:fold>{j.command || j.description || name(j)}</pre>{/if}</div>
{/snippet}
<div class="wrap">
  {#if !on.length && !off.length}<div class="empty dim"><Icon name="jobs" size={22} /><p>{t('jobsNone')}</p></div>
  {:else}
    <h3>{t('jobsOn')} {on.length}</h3>
    {#each on as j (j.id)}{@render one(j)}{/each}
    {#if off.length}
      <div class="row"><button class="head grow" aria-expanded={done} onclick={() => (done = !done)}>{t('jobsDone')} {off.length}{#if bad}<span class="poor">&nbsp;({bad} {t('failed')})</span>{/if}<Icon name={done ? 'chevdown' : 'right'} size={13} /></button><button class="ibtn" title={t('clear')} aria-label={t('clear')} onclick={() => app.cleared.push(...off.map((j) => j.id))}><Icon name="trash" size={14} /></button></div>
      {#if done}<div class="col" transition:fold>{#each off as j (j.id)}{@render one(j)}{/each}</div>{/if}
    {/if}
  {/if}
</div>

<style>
  .wrap { height: 100%; overflow: auto; padding: 14px 12px; display: flex; flex-direction: column; gap: 8px; }
  h3, .head { font-size: 13px; font-weight: 400; color: var(--text-2); }
  .head { display: flex; align-items: center; gap: 6px; height: 34px; text-align: start; }
  .card { background: var(--raise); border-radius: 8px; padding: 3px 6px 3px 12px; }
  :global([dir='rtl']) .card { padding: 3px 12px 3px 6px; }
  .name { height: 36px; min-width: 0; text-align: start; }
  .num { font-variant-numeric: tabular-nums; }
  pre { margin: 0 0 8px; font: 400 12px/1.6 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; direction: ltr; text-align: left; color: var(--text-2); }
  .empty { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; text-align: center; }
</style>
