<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { keyName } from '../lib/keys';
  import { pop } from '../lib/motion';
  import { app, busy, closeTab, dir, isHome, kinds, openTab, t, type Kind } from '../lib/store.svelte';
  import Aside from './Aside.svelte';
  import Changes from './Changes.svelte';
  import Files from './Files.svelte';
  import Git from './Git.svelte';
  import Jobs from './Jobs.svelte';
  import Preview from './Preview.svelte';
  import Terminal from './Terminal.svelte';
  let more = $state(false);
  let sum = $state<[number, number] | null>(null);
  // a general chat has no folder before its first message
  const free = (k: Kind) => k === 'aside' || k === 'jobs';
  const place = $derived(isHome(dir()) ? null : dir());
  const all = $derived((Object.keys(kinds) as Kind[]).filter((k) => place || free(k)));
  const tabs = $derived(app.panel.tabs.filter((x) => place || free(x.kind)));
  const now = $derived(tabs.find((x) => x.id === app.panel.at));
  // what is not saved in Git yet, else what the last request changed
  $effect(() => {
    const d = place, id = app.chat; app.running.length;
    if (app.panel.tabs.length || !app.panel.open || !d || busy()) return;
    let off = false;
    const add = (l: { added: number; removed: number }[]) => { if (!off) sum = l.length ? [l.reduce((n, c) => n + c.added, 0), l.reduce((n, c) => n + c.removed, 0)] : null; };
    api.gitChanges(d, 'work').then(add).catch(() => add((id ? app.points[id] ?? [] : []).at(-1)?.changes ?? []));
    return () => { off = true; };
  });
  const open = (k: Kind, fresh = false) => { more = false; openTab(k, { fresh: fresh && (k === 'terminal' || k === 'preview') }); };
  const names = (k: Kind, title?: string) => title || t(kinds[k][0]);
</script>

<svelte:window onclick={() => (more = false)} />
{#snippet choices(fresh: boolean)}{#each all as k}<button onclick={() => open(k, fresh)}><Icon name={kinds[k][1]} size={16} /><span class="grow">{t(kinds[k][0])}{#if k === 'changes' && sum && !fresh}<span class="sum mono"><span class="good">+{sum[0].toLocaleString('en')}</span> <span class="poor">-{sum[1].toLocaleString('en')}</span></span>{/if}</span><kbd dir="ltr">{keyName(k)}</kbd></button>{/each}{/snippet}
<div class="wrap">
  <div class="top">
    <div class="tabs" class:tight={tabs.length > 3 && !app.panel.wide} role="tablist">
      {#each tabs as x (x.id)}<div class="tab" class:on={x.id === app.panel.at}><button role="tab" aria-selected={x.id === app.panel.at} title={names(x.kind, x.title)} onclick={() => (app.panel.at = x.id)} onauxclick={(e) => { if (e.button === 1) closeTab(x.id); }}><Icon name={kinds[x.kind][1]} size={14} /><span class="cut" dir="auto">{names(x.kind, x.title)}</span></button>{#if x.id === app.panel.at}<button class="cl" aria-label="{t('close')} {names(x.kind, x.title)}" onclick={() => closeTab(x.id)}><Icon name="x" size={12} /></button>{/if}</div>{/each}
    </div>
    <div class="hold"><button class="ibtn" title={t('newTab')} aria-label={t('newTab')} aria-expanded={more} onclick={(e) => { e.stopPropagation(); more = !more; }}><Icon name="plus" size={16} /></button>{#if more}<div class="menu" transition:pop>{@render choices(true)}</div>{/if}</div>
    <span class="grow"></span>
    <button class="ibtn" class:on={app.panel.wide} title="{t(app.panel.wide ? 'shrink' : 'expand')} ({keyName('wide')})" aria-label={t(app.panel.wide ? 'shrink' : 'expand')} aria-pressed={app.panel.wide} onclick={() => (app.panel.wide = !app.panel.wide)}><Icon name={app.panel.wide ? 'shrink' : 'expand'} size={14} /></button>
  </div>
  {#if !now}<div class="start"><div class="choices">{@render choices(false)}</div></div>{/if}
  {#each app.panel.tabs as x (x.id)}
    {@const shown = x === now}
    <div class="pane" role="tabpanel" hidden={!shown}>
      {#if x.kind === 'terminal'}<Terminal tab={x} {shown} />
      {:else if x.kind === 'aside'}<Aside />
      {:else if x.kind === 'jobs'}<Jobs />
      {:else if place}
        {#if x.kind === 'preview'}<Preview tab={x} dir={place} />
        {:else}{#key place}{#if x.kind === 'files'}<Files dir={place} />{:else if shown && x.kind === 'git'}<Git dir={place} />{:else if shown}<Changes dir={place} />{/if}{/key}{/if}
      {/if}
    </div>
  {/each}
</div>

<style>
  .wrap { height: 100%; display: flex; flex-direction: column; }
  .top { height: 40px; flex: none; display: flex; align-items: center; gap: 4px; padding-inline: 8px; border-bottom: 1px solid var(--line); }
  .tabs { display: flex; gap: 3px; min-width: 0; overflow-x: auto; scrollbar-width: none; }
  .tab { display: flex; align-items: center; height: 28px; border: 1px solid transparent; border-radius: 7px; color: var(--text-2); flex: 0 1 auto; min-width: 32px; }
  .tab > button:first-child { height: 100%; min-width: 0; display: flex; align-items: center; gap: 7px; padding-inline: 9px; font-size: 13px; }
  .tab :global(svg) { flex: none; }
  .tab .cut { max-width: 130px; }
  /* a name cut to one letter says less than its picture */
  .tight .tab:not(.on) .cut { display: none; }
  .tight .tab { flex: none; }
  .tab:hover { color: var(--text); }
  .tab.on { background: var(--raise2); border-color: var(--line2); color: var(--text); flex: none; }
  .cl { display: inline-flex; padding: 4px; margin-inline-end: 4px; border-radius: 5px; }
  .cl:hover { background: var(--raise3); }
  .hold { position: relative; flex: none; }
  .menu { top: 32px; inset-inline-end: -60px; width: 250px; }
  .start { flex: 1; display: grid; place-items: center; padding: 20px; }
  .choices { width: min(290px, 100%); }
  .choices button { width: 100%; height: 40px; display: flex; align-items: center; gap: 9px; padding-inline: 12px; border-radius: 7px; text-align: start; font-size: 14px; }
  .choices button:hover { background: var(--raise2); }
  kbd { font: 400 12px var(--font); color: var(--text-3); }
  .sum { margin-inline: 9px; display: inline-block; }
  .pane { flex: 1; min-height: 0; position: relative; }
  .pane[hidden] { display: none; }
</style>
