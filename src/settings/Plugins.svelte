<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, confirm, reload, run, saveSettings, t, toast } from '../lib/store.svelte';
  import type { Plugin } from '../lib/types';
  import AddFrom from './AddFrom.svelte';
  let open = $state('');
  const kept = (name: string) => app.settings.plugins.find((p) => p.name === name);
  const turn = (name: string) => saveSettings({ plugins: app.settings.plugins.map((p) => (p.name === name ? { ...p, on: !p.on } : p)) });
  async function remove(name: string) {
    if ((await confirm({ title: `${t('pluginRemove')} ${name}`, yes: t('remove'), danger: true })) === null) return;
    const wait = await run(() => api.pluginRemove(name));
    await reload();
    if (wait) toast(t('engineWaits'));
  }
  const parts = (p: Plugin) => [[t('skills'), p.skills.map((s) => `/${s}`)], [t('commands'), p.commands.map((c) => `/${c.name}`)], [t('nAgents'), p.agents.map((a) => a.name)], ['MCP', p.mcp.map((m) => `${m.name}: ${m.url || m.command.join(' ')}`)]].filter((x) => x[1].length) as [string, string[]][];
</script>

<p class="dim">{t('pluginsNote')}</p>
{#if app.plugins.length}<div class="box">
  {#each app.plugins as p (p.name)}
    <div class="item plug">
      <div class="row"><button class="row grow head" aria-expanded={open === p.name} onclick={() => (open = open === p.name ? '' : p.name)}><span class="turn" class:down={open === p.name}><Icon name="right" size={14} /></span><span class="grow"><b class="mono">{p.name}</b> <span class="dim">{[p.version, p.author].filter(Boolean).join(t('comma'))}</span><span class="dim cut note" dir="auto">{p.note}</span></span></button>
        <button class="switch" class:on={kept(p.name)?.on} role="switch" aria-checked={!!kept(p.name)?.on} aria-label={p.name} onclick={() => turn(p.name)}></button><button class="ibtn" aria-label="{t('remove')} {p.name}" onclick={() => remove(p.name)}><Icon name="trash" size={14} /></button></div>
      {#if open === p.name}<dl>{#each parts(p) as [k, l]}<dt class="dim">{k}</dt><dd>{#each l as x}<span class="mono">{x}</span>{/each}</dd>{/each}</dl>{#if p.hooks}<p class="dim more">{t('hooksOff')}</p>{/if}{/if}
    </div>
  {/each}
</div>{/if}
<h3>{t('pluginGet')}</h3>
<div class="box"><AddFrom kind="plugin" ideas={['anthropics/claude-plugins-official', 'obra/superpowers']} /></div>

<style>
  .box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 10px 14px; }
  .item + .item { border-top: 1px solid var(--line); }
  .head { text-align: start; }
  .note { display: block; }
  .turn { display: inline-flex; color: var(--text-3); transition: rotate 0.15s; }
  .turn.down { rotate: 90deg; }
  :global([dir='rtl']) .turn.down { rotate: -90deg; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 6px 16px; margin: 10px 0 2px; padding-inline-start: 22px; }
  dd { margin: 0; display: flex; flex-wrap: wrap; gap: 4px 12px; min-width: 0; overflow-wrap: anywhere; }
  .more { padding-inline-start: 22px; margin-top: 6px; }
</style>
