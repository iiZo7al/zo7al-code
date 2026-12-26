<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import Logo from '../lib/Logo.svelte';
  import { on, rows, serviceLogo, serviceName as name, showService } from '../lib/services';
  import { pop } from '../lib/motion';
  import { app, logoOf, model, setModel, t } from '../lib/store.svelte';
  import type { Model } from '../lib/types';
  let { open = $bindable(false) }: { open?: boolean } = $props();
  let q = $state('');
  const free = (m: Model) => m.providerID === 'opencode' && m.cost.every((c) => !c.input && !c.output);
  const now = $derived(app.models.find((m) => m.id === model()?.id && m.providerID === model()?.providerID));
  // one button for each company that is not connected yet
  const rest = $derived(rows.filter((r) => !on(r) && !rows.some((x) => x !== r && x.logo === r.logo && (on(x) || rows.indexOf(x) < rows.indexOf(r)))));
  const go = (at: string) => { open = false; showService(at); };
  const groups = $derived.by(() => {
    const g: Record<string, Model[]> = {};
    for (const m of app.models) if (`${m.name} ${m.id} ${name(m.providerID)} ${logoOf(m)}`.toLowerCase().includes(q.trim().toLowerCase())) (g[m.providerID] ??= []).push(m);
    return Object.entries(g).sort(([a], [b]) => Number(a === 'opencode') - Number(b === 'opencode') || a.localeCompare(b));
  });
</script>

<div class="hold">
  <button class="btn flat sm" class:none={!now} aria-label={t('pickModel')} aria-expanded={open} onclick={(e) => { e.stopPropagation(); open = !open; q = ''; }}>{#if now}<Logo id={logoOf(now)} name={now.name} size={15} />{/if}<span class="cut name">{now?.name ?? t('pickModel')}</span><Icon name="chevdown" size={13} /></button>
  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="menu up" transition:pop={{ from: 8 }} onclick={(e) => e.stopPropagation()}>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" dir="auto" autofocus placeholder={t('findModel')} aria-label={t('findModel')} bind:value={q} />
      {#if now?.variants.length}
        <div class="row effort"><span class="dim">{t('effort')}</span><select class="field" aria-label={t('effort')} value={model()?.variant ?? ''} onchange={(e) => setModel({ id: now.id, providerID: now.providerID, ...(e.currentTarget.value ? { variant: e.currentTarget.value } : {}) })}><option value="">{t('effortAuto')}</option>{#each now.variants as v}<option value={v.id}>{v.id}</option>{/each}</select></div>
      {/if}
      <div class="list">
        {#each groups as [id, list]}
          <button class="group" title={t('serviceSettings')} aria-label="{t('serviceSettings')}: {name(id)}" onclick={() => go(id)}><Logo id={serviceLogo(id)} name={name(id)} size={14} /><span class="cut grow" dir="auto">{name(id)}</span><Icon name="gear" size={13} /></button>
          {#if id === 'opencode'}<p class="dim warn">{t('freeNote')}</p>{/if}
          {#each list as m (m.id)}
            <button class="opt" onclick={() => { setModel({ id: m.id, providerID: m.providerID }); open = false; }}><Logo id={logoOf(m)} name={m.name} /><span class="cut grow" dir="ltr">{m.name}</span>{#if free(m)}<span class="good s">{t('free')}</span>{/if}{#if m === now}<Icon name="check" size={14} />{/if}</button>
          {/each}
        {:else}<p class="dim pad">{t(app.models.length ? 'noMatch' : app.filling ? 'modelsLoading' : 'noModels')}</p>{/each}
      </div>
      <div class="foot"><button class="opt" onclick={() => go('')}><Icon name="plus" size={14} />{t('welcomeService')}</button><div class="rest">{#each rest as r (r.name)}<button class="ibtn" title="{t('connect')} {r.name}" aria-label="{t('connect')} {r.name}" onclick={() => go(r.name)}><Logo id={r.logo} size={17} /></button>{/each}</div></div>
    </div>
  {/if}
</div>

<style>
  .hold { position: relative; min-width: 0; }
  .name { max-width: 190px; color: var(--text); }
  .none { color: var(--warn); }
  .menu.up { bottom: 32px; inset-inline-start: 0; width: 310px; max-height: min(500px, calc(100vh - 110px)); display: flex; flex-direction: column; gap: 5px; overflow: hidden; }
  .menu.up > :global(*) { flex: none; }
  .menu.up > .list { overflow: auto; flex: 0 1 auto; min-height: 60px; }
  .group { width: 100%; display: flex; align-items: center; gap: 8px; margin-top: 4px; padding: 5px 10px; border-radius: 5px; font-size: 12.5px; color: var(--text-3); text-align: start; }
  .group:hover, .group:focus-visible { color: var(--text); background: var(--raise2); }
  .warn { padding: 0 10px 4px; font-size: 12px; line-height: 1.5; }
  .opt .cut { text-align: start; }
  .s { font-size: 12px; }
  .effort { padding-inline: 8px; }
  .effort select { height: 30px; flex: 1; background: var(--raise); }
  .pad { padding: 12px; }
  .foot { border-top: 1px solid var(--line); padding-top: 4px; color: var(--text-2); }
  .rest { display: grid; grid-template-columns: repeat(6, 1fr); justify-items: center; gap: 2px; padding: 2px 4px; }
</style>
