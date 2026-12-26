<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { app, reload, run, t, toast } from '../lib/store.svelte';
  import type { Brought } from '../lib/types';
  let list = $state<Brought[] | null>(null), off = $state<Record<string, boolean>>({}), working = $state(false);
  const load = async () => { list = (await run(api.bringLook)) ?? []; };
  onMount(load);
  const kinds: [Brought['kind'], Word, string][] = [['rules', 'instructions', 'file'], ['mcp', 'mcp', 'server'], ['skill', 'skills', 'plug'], ['command', 'commands', 'terminal'], ['agent', 'helpers', 'bot']];
  const fresh = $derived((list ?? []).filter((x) => !x.have));
  const chosen = $derived(fresh.filter((x) => !off[x.id]));
  async function add() {
    working = true;
    const r = await run(() => api.bringAdd(chosen.map((x) => x.id)));
    working = false;
    if (!r) return;
    toast(`${t('brought')} ${r[0]}${r[1] ? `\n${t('engineWaits')}` : ''}`);
    await reload(); await load();
  }
</script>

<p class="dim">{t('bringNote')}</p>
{#if !list}<p class="dim row"><Icon name="loader" size={14} />{t('working')}</p>
{:else if !list.length}<p class="dim">{t('bringNone')}</p>
{:else}
  {#each kinds as [k, w, icon]}{@const some = list.filter((x) => x.kind === k)}{#if some.length}
    <h3>{t(w)}</h3>
    <div class="box">{#each some as x (x.id)}<label class="item row" class:have={x.have}><input type="checkbox" checked={x.have || !off[x.id]} disabled={x.have || working} onchange={() => (off[x.id] = !off[x.id])} /><Icon name={icon} size={15} /><span class="grow"><b class={x.name ? 'mono' : ''}>{x.name || x.app}</b><span class="dim two" class:mono={k === 'mcp'} dir="auto">{x.note}</span>{#if x.secrets.length}<span class="warn">{t('bringSecrets')} {x.secrets.join(t('comma'))}</span>{/if}</span><span class="dim">{x.have ? t('bringHave') : x.app}</span></label>{/each}</div>
  {/if}{/each}
  <div class="row"><button class="btn main" disabled={working || !chosen.length || !app.loaded} onclick={add}>{t(working ? 'working' : 'bringThese')} ({chosen.length})</button><button class="btn flat" disabled={working} onclick={load}>{t('refresh')}</button></div>
{/if}

<style>
  .box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 9px 14px; min-height: 44px; align-items: flex-start; }
  .item > :global(svg) { margin-top: 3px; flex: none; }
  .item + .item { border-top: 1px solid var(--line); }
  .have { opacity: 0.6; }
  b { font-weight: 600; }
  input { width: 15px; height: 15px; margin: 3px 0 0; accent-color: var(--solid); flex: none; }
  .two { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; font-size: 12.5px; overflow-wrap: anywhere; }
  :global([dir='rtl']) .two { text-align: right; }
  .warn { color: var(--warn); font-size: 12.5px; }
</style>
