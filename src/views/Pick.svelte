<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { fade, sheet } from '../lib/motion';
  import Logo from '../lib/Logo.svelte';
  import { app, logoOf, t } from '../lib/store.svelte';
  import type { Model } from '../lib/types';
  let q = $state('');
  let chosen = $state<Model[]>([]);
  const p = $derived(app.pick!);
  const list = $derived(app.models.filter((m) => (!p.from || m.providerID === p.from) && `${m.name} ${m.id} ${app.providers[m.providerID] ?? ''} ${logoOf(m)}`.toLowerCase().includes(q.trim().toLowerCase())));
  const ref = (m: Model) => ({ id: m.id, providerID: m.providerID });
  function take(m: Model) {
    if (!p.many) { p.done([ref(m)]); return; }
    if (chosen.includes(m)) chosen = chosen.filter((x) => x !== m);
    else if (chosen.length < 4) chosen = [...chosen, m];
  }
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') p.done(null); }} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade|global onclick={(e) => { if (e.target === e.currentTarget) p.done(null); }}>
  <div class="dialog" transition:sheet|global role="dialog" aria-modal="true" aria-label={p.title}>
    <h2>{p.title}</h2>
    {#if p.many}<p class="sub">{t('compareNote')}</p>{/if}
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" dir="auto" autofocus placeholder={t('findModel')} aria-label={t('findModel')} bind:value={q} />
    <div class="list">
      {#each list as m (m.providerID + m.id)}<button class="opt" aria-pressed={chosen.includes(m)} onclick={() => take(m)}><Logo id={logoOf(m)} name={m.name} /><span class="cut grow" dir="ltr">{m.name}</span><span class="dim">{app.providers[m.providerID] ?? m.providerID}</span>{#if chosen.includes(m)}<Icon name="check" size={14} />{/if}</button>
      {:else}<p class="dim">{t(app.models.length ? 'noMatch' : app.filling ? 'modelsLoading' : 'noModels')}</p>{/each}
    </div>
    <div class="row end"><button class="btn flat" onclick={() => p.done(null)}>{t('cancel')}</button>{#if p.many}<button class="btn main" disabled={chosen.length < 2} onclick={() => p.done(chosen.map(ref))}>{t('compare')} ({chosen.length})</button>{/if}</div>
  </div>
</div>

<style>
  .list { max-height: 320px; overflow: auto; }
  .opt { width: 100%; display: flex; align-items: center; gap: 10px; padding: 6px 9px; border-radius: 6px; text-align: start; }
  .opt:hover, .opt[aria-pressed='true'] { background: var(--raise2); }
  .end { justify-content: flex-end; }
</style>
