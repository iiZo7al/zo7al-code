<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { app, dir, isHome, label, model, modelName, run, t } from '../lib/store.svelte';
  type Row = { name: string; state: 'good' | 'warn' | 'poor'; text: string };
  let tools = $state<Row[] | null>(null), servers = $state<Row[]>([]);
  const notes: Record<string, Word> = { git: 'docGit', node: 'docNode', gh: 'docGh', uv: 'docUv' };
  async function look() {
    tools = null;
    const [p, m] = await Promise.all([run(api.doctor), app.project && app.engine === 'ready' ? api.mcp(app.project).catch(() => []) : []]);
    servers = (m ?? []).map((x) => ({ name: x.name, state: x.status.status === 'connected' ? 'good' : x.status.status === 'failed' ? 'poor' : 'warn', text: x.status.status === 'connected' ? t('connected') : x.status.error || x.status.status }));
    tools = (p ?? []).map(([name, v]) => ({ name, state: v ? 'good' : 'warn', text: v ?? t(notes[name] ?? 'docMissing') }));
  }
  onMount(look);
  const own = $derived<Row[]>([
    { name: t('engine'), state: app.engine === 'ready' ? 'good' : 'poor', text: t(app.engine === 'ready' ? 'engineReady' : app.engine === 'failed' ? 'engineFailed' : 'engineStarting') },
    { name: t('model'), state: model() ? 'good' : 'poor', text: model() ? modelName(model()) : t('noModels') },
    ...(isHome(dir()) || !dir() ? [] : [{ name: label(app.project!), state: app.projects.find((p) => p.path === app.project)?.trusted ? 'good' : 'warn', text: app.projects.find((p) => p.path === app.project)?.trusted ? dir()! : t('untrusted') } as Row]),
  ]);
</script>

{#snippet rows(l: Row[])}<div class="box">{#each l as r}<div class="item row"><span class={r.state}><Icon name={r.state === 'good' ? 'check' : 'warn'} size={15} /></span><b>{r.name}</b><span class="grow dim cut" dir="auto" title={r.text}>{r.text}</span></div>{/each}</div>{/snippet}
<p class="dim">{t('doctorNote')}</p>
{@render rows(own)}
<h3>{t('programs')}</h3>
{#if tools}{@render rows(tools)}{:else}<p class="dim row"><Icon name="loader" size={14} />{t('checking')}</p>{/if}
{#if servers.length}<h3>{t('mcp')}</h3>{@render rows(servers)}{/if}
<button class="btn sm" disabled={!tools} onclick={look}>{t('checkAgain')}</button>

<style>
  .box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 9px 14px; min-height: 42px; }
  .item + .item { border-top: 1px solid var(--line); }
  b { font-weight: 600; min-width: 90px; }
  .warn { color: var(--warn); }
  .btn { align-self: flex-start; }
  span { display: inline-flex; }
  span.cut { display: block; }
</style>
