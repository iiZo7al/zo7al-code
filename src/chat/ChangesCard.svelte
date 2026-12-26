<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { count, rise } from '../lib/motion';
  import { app, busy, openTab, run, t, undo } from '../lib/store.svelte';
  import type { Point } from '../lib/types';
  let { point, fresh = false }: { point: Point; fresh?: boolean } = $props();
  const sum = (k: 'added' | 'removed') => point.changes.reduce((n, c) => n + c[k], 0);
  function show(path = '') { openTab('changes'); app.panel.point = point.id; app.panel.file = path || point.changes[0]?.path || ''; }
  async function accept() { if (await run(() => api.accept(point.session, point.id).then(() => true))) { const p = app.points[point.session]?.find((x) => x.id === point.id); if (p) p.accepted = true; } }
</script>

{#if point.changes.length}
  <div class="card" class:undone={point.undone} in:rise={{ on: fresh }}>
    <div class="row head">
      <button class="grow row name" onclick={() => show()}><b>{point.changes.length} {t(point.changes.length === 1 ? 'changed1' : 'changedN')}</b><span class="mono good" {@attach count(sum('added'), fresh, '+')}></span><span class="mono poor" {@attach count(sum('removed'), fresh, '-')}></span></button>
      {#if point.undone}<span class="dim">{t('undone')}</span>
      {:else if point.accepted}<span class="dim row"><Icon name="check" size={14} />{t('accepted')}</span>
      {:else}
        <button class="btn sm flat" disabled={busy()} onclick={() => undo(point.session, point.id, null)}><Icon name="undo" size={14} />{t('undoAll')}</button>
        <button class="btn sm" onclick={accept}>{t('accept')}</button>
      {/if}
    </div>
    {#each point.changes.slice(0, 6) as c}
      <button class="file" onclick={() => show(c.path)}><span class="mono cut grow" class:gone={point.rejected.includes(c.path)}>{c.path}</span><span class="mono good">+{c.added}</span><span class="mono poor">-{c.removed}</span></button>
    {/each}
    {#if point.changes.length > 6}<button class="file dim" onclick={() => show()}>+{point.changes.length - 6}</button>{/if}
  </div>
{/if}
{#if point.skipped.length}<p class="dim" title={point.skipped.join('\n')}>{t('skipped')}: {point.skipped.length}</p>{/if}

<style>
.card { border: 1px solid var(--line2); border-radius: 8px; overflow: hidden; transition: opacity 0.2s; }
  .card.undone { opacity: 0.6; }
  .head { padding: 0 6px 0 12px; height: 38px; background: var(--raise); }
  :global([dir='rtl']) .head { padding: 0 12px 0 6px; }
  .name { height: 100%; text-align: start; }
  .name b { font-weight: 600; }
  .file { width: 100%; height: 30px; display: flex; align-items: center; gap: 10px; padding-inline: 12px; border-top: 1px solid var(--line); text-align: left; direction: ltr; }
  .file:hover { background: var(--raise); }
  .gone { text-decoration: line-through; color: var(--text-3); }
</style>
