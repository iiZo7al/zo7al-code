<script lang="ts">
  import { slide } from 'svelte/transition';
  import { api } from '../lib/api';
  import { reload, run, t, toast } from '../lib/store.svelte';
  import type { Plugin } from '../lib/types';
  /** Looks inside a GitHub repository and adds what the person ticks: skills, or whole plugins. */
  let { kind, ideas }: { kind: 'skill' | 'plugin'; ideas: string[] } = $props();
  type Found = { name: string; note: string; programs?: number; plugin?: Plugin };
  let source = $state(''), working = $state(false), q = $state('');
  let got = $state<{ id: string; from: string; list: Found[] } | null>(null);
  let on = $state<Record<string, boolean>>({});
  const chosen = $derived((got?.list || []).filter((s) => on[s.name]));
  const shown = $derived((got?.list || []).filter((s) => `${s.name} ${s.note}`.toLowerCase().includes(q.trim().toLowerCase())));
  async function look(from: string) {
    source = from; working = true;
    const r = await run<[string, Found[]]>(() => (kind === 'skill' ? api.skillLook(from) : api.pluginLook(from).then(([id, l]) => [id, l.map((p) => ({ name: p.name, note: p.note, plugin: p }))] as [string, Found[]])));
    working = false; q = '';
    // one thing is surely what they came for; from a long list they pick
    if (r) { got = { id: r[0], from, list: r[1] }; on = r[1].length === 1 ? { [r[1][0].name]: true } : {}; }
  }
  async function add() {
    working = true;
    const names = chosen.map((s) => s.name), wait = await run(() => (kind === 'skill' ? api.skillAdd(got!.id, names) : api.pluginAdd(got!.id, got!.from, names)));
    working = false;
    if (wait !== undefined) { got = null; source = ''; toast(t(wait ? 'engineWaits' : kind === 'skill' ? 'skillAdded' : 'pluginAdded')); await reload(); }
  }
  export const holds = (p: Plugin) => [p.skills.length && `${p.skills.length} ${t('nSkills')}`, p.commands.length && `${p.commands.length} ${t('nCommands')}`, p.agents.length && `${p.agents.length} ${t('nAgents')}`, p.mcp.length && `${p.mcp.length} MCP`].filter(Boolean).join(t('comma'));
</script>

<div class="item col">
  {#if !got}
    <form class="row" onsubmit={(e) => { e.preventDefault(); look(source.trim()); }}><input class="field mono" placeholder="github.com/owner/repo" aria-label={t(kind === 'skill' ? 'skillSource' : 'pluginSource')} bind:value={source} /><button class="btn" disabled={working || !source.trim()}>{t(working ? 'working' : kind === 'skill' ? 'skillFind' : 'pluginFind')}</button></form>
    <div class="row ideas"><span class="dim">{t('tryThese')}</span>{#each ideas as i}<button class="btn sm flat mono" disabled={working} onclick={() => look(i)}>{i}</button>{/each}</div>
  {:else}
    <p class="warn">{t(kind === 'skill' ? 'skillTrust' : 'pluginTrust')}</p>
    {#if got.list.length > 8}<input class="field" dir="auto" placeholder={t('search')} aria-label={t('search')} bind:value={q} />{/if}
    <div class="list">{#each shown as s (s.name)}<label class="one"><input type="checkbox" checked={!!on[s.name]} onchange={() => (on[s.name] = !on[s.name])} /><span class="grow"><b class="mono">{s.name}</b>{#if s.programs}<span class="warn"> {t('skillPrograms')}: {s.programs}</span>{/if}<span class="dim note" dir="auto">{s.note}</span>
      {#if s.plugin}<span class="dim note">{holds(s.plugin)}</span>{#if on[s.name]}<span class="runs" transition:slide={{ duration: 140 }}>{#each s.plugin.mcp as m}<span class="warn note">{t('willRun')} <span class="mono">{m.url || m.command.join(' ')}</span></span>{/each}{#if s.plugin.hooks}<span class="dim note">{t('hooksOff')}</span>{/if}</span>{/if}{/if}</span></label>{:else}<p class="dim">{t('noMatch')}</p>{/each}</div>
    <div class="row"><button class="btn main" disabled={working || !chosen.length} onclick={add}>{t(working ? 'working' : 'add')} ({chosen.length})</button><button class="btn flat" disabled={working} onclick={() => (got = null)}>{t('cancel')}</button></div>
  {/if}
</div>

<style>
  .item { padding: 12px 14px; }
  :global(.item) + .item { border-top: 1px solid var(--line); }
  .ideas { flex-wrap: wrap; gap: 2px; margin-top: -4px; }
  .list { max-height: 320px; overflow: auto; display: flex; flex-direction: column; }
  .one { display: flex; gap: 10px; padding: 7px 4px; border-radius: 6px; cursor: pointer; }
  .one:hover { background: var(--raise); }
  .note, .runs { display: block; overflow-wrap: anywhere; }
  .warn { color: var(--warn); font-size: 12.5px; }
  input[type='checkbox'] { width: 15px; height: 15px; margin: 2px 0 0; accent-color: var(--solid); flex: none; }
</style>
