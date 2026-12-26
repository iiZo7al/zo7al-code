<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { app, busy, openPath, put, t } from '../lib/store.svelte';
  import type { Finding } from '../lib/findings';
  let { list }: { list: Finding[] } = $props();
  let on = $state<Record<number, boolean>>({});
  const chosen = $derived(list.filter((_, i) => on[i] ?? true));
  const levels = { high: 'levelHigh', medium: 'levelMedium', low: 'levelLow' } as const;
  const fix = () => put(`${t('fixFindings')}\n\n${chosen.map((f) => `- ${f.path}${f.line ? `:${f.line}` : ''} ${f.title}`).join('\n')}`);
</script>

{#if !list.length}<div class="card clean"><Icon name="check" size={15} />{t('findingsNone')}</div>
{:else}<div class="card">
  {#each list as f, i}<div class="one"><input type="checkbox" checked={on[i] ?? true} aria-label={f.title} onchange={() => (on[i] = !(on[i] ?? true))} /><div class="grow"><p dir="auto"><span class="level {f.level}">{t(levels[f.level])}</span> <b>{f.title}</b></p>{#if f.note}<p class="sub" dir="auto">{f.note}</p>{/if}<button class="mono dim path" onclick={() => openPath(`${f.path}${f.line ? `:${f.line}` : ''}`)}>{f.path}{f.line ? `:${f.line}` : ''}</button></div></div>{/each}
  <div class="end"><button class="btn sm main" disabled={!chosen.length || busy() || !app.chat} onclick={fix}>{t('fixThese')} ({chosen.length})</button></div>
</div>{/if}

<style>
  .card { border: 1px solid var(--line2); border-radius: 8px; overflow: hidden; }
  .clean { display: flex; align-items: center; gap: 9px; padding: 11px 13px; color: var(--ok); }
  .one { display: flex; gap: 11px; padding: 11px 13px; border-bottom: 1px solid var(--line); }
  .one b { font-weight: 600; }
  input { width: 15px; height: 15px; margin: 3px 0 0; accent-color: var(--solid); flex: none; }
  .level { font-size: 12px; font-weight: 600; margin-inline-end: 5px; color: var(--text-3); }
  .level.high { color: var(--bad); }
  .level.medium { color: var(--warn); }
  .path { font-size: 12px; direction: ltr; margin-top: 3px; }
  .path:hover { color: var(--text); text-decoration: underline; }
  .end { padding: 8px 10px; display: flex; justify-content: flex-end; }
</style>
