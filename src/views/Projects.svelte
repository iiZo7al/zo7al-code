<script lang="ts">
  import { flip } from 'svelte/animate';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { glide, moved } from '../lib/motion';
  import { app, askTrust, base, busy, confirm, isHome, label, openChat, openProject, pickProject, reload, removeProject, run, t } from '../lib/store.svelte';
  import { ago } from '../lib/time';
  import type { Action } from '../lib/types';
  import Library from './Library.svelte';
  let q = $state(''), tab = $state<'chats' | 'files' | 'rules'>('chats');
  const chats = (p: string) => app.sessions.filter((s) => app.chats[s.id]?.project === p && !app.chats[s.id].archived);
  const last = (p: string) => Math.max(0, ...chats(p).map((s) => s.time.updated ?? s.time.created));
  const list = $derived(app.projects.filter((p) => !isHome(p.path) && `${label(p.path)} ${p.path}`.toLowerCase().includes(q.trim().toLowerCase())).sort((a, b) => Math.max(last(b.path), b.opened) - Math.max(last(a.path), a.opened)));
  const one = $derived(app.projects.find((p) => p.path === app.shelf));
  $effect(() => { app.shelf; tab = 'chats'; act = { name: '', command: '', setup: false }; });
  let act = $state<Action>({ name: '', command: '', setup: false });
  const keep = (path: string, actions: Action[]) => run(async () => { await api.saveActions(path, $state.snapshot(actions)); await reload(); });
  const edit = (path: string, change: { name?: string; instructions?: string }) => run(async () => { const p = app.projects.find((x) => x.path === path)!; await api.editProject(path, change.name ?? p.name, change.instructions ?? p.instructions); await reload(); });
  async function make() {
    const v = await confirm({ title: t('newProject'), text: t('newProjectNote'), input: t('projectName'), yes: t('create') });
    if (!v?.trim()) return;
    const p = await run(() => api.newProject(v.trim()));
    if (p) { await reload(); app.shelf = p.path; }
  }
  async function rename(path: string) { const v = await confirm({ title: t('rename'), input: base(path), value: label(path), yes: t('save') }); if (v?.trim()) await edit(path, { name: v.trim() === base(path) ? '' : v.trim() }); }
</script>

<div class="page"><div class="in">
  {#if !one}
    <div class="row"><div class="grow"><h1>{t('projects')}</h1><p class="sub">{t('projectsNote')}</p></div><button class="btn" onclick={async () => { if (await pickProject()) app.view = 'projects'; }}><Icon name="folder" size={14} />{t('openFolder')}</button><button class="btn main" onclick={make}><Icon name="plus" size={14} />{t('newProject')}</button></div>
    {#if app.projects.length > 6}<input class="field" dir="auto" placeholder={t('findProject')} aria-label={t('findProject')} bind:value={q} />{/if}
    {#if list.length}<div class="box">
      {#each list as p (p.path)}
        {@const n = chats(p.path).length}
        <button class="item" animate:flip={moved} onclick={() => (app.shelf = p.path)}><Icon name="folder" size={18} /><span class="grow"><b class="cut" dir="auto">{label(p.path)}</b><span class="dim mono cut path">{p.path}</span>{#if app.gone.includes(p.path)}<span class="poor">{t('folderGone')}</span>{/if}</span><span class="dim">{n ? `${n} ${t('nChats')}` : t('noChats')}</span>{#if last(p.path)}<time class="dim">{ago(last(p.path))}</time>{/if}<Icon name="right" size={14} /></button>
      {/each}
    </div>{:else}<p class="dim none">{t(q ? 'noMatch' : 'noProjects')}</p>{/if}
  {:else}
    {@const n = chats(one.path)}
    <button class="btn flat sm back" onclick={() => (app.shelf = '')}><Icon name="back" size={14} />{t('projects')}</button>
    <div class="row head"><div class="grow"><h1 class="cut" dir="auto">{label(one.path)}</h1><p class="dim mono cut path" title={one.path}>{one.path}</p></div>
      <button class="ibtn" title={t('rename')} aria-label={t('rename')} onclick={() => rename(one.path)}><Icon name="pen" size={15} /></button>
      <button class="ibtn" title={t('removeProject')} aria-label={t('removeProject')} onclick={async () => { if (await removeProject(one.path)) app.shelf = ''; }}><Icon name="trash" size={15} /></button>
      <button class="btn main" disabled={app.gone.includes(one.path)} onclick={() => openProject(one.path)}><Icon name="pen" size={14} />{t('newChat')}</button></div>
    {#if app.gone.includes(one.path)}<p class="poor">{t('folderGone')}</p>{:else if !one.trusted}<div class="row trust"><Icon name="shield" size={15} /><span class="grow">{t('untrusted')}</span><button class="btn sm" onclick={() => askTrust(one.path)}>{t('trust')}</button></div>{/if}
    <div class="seg tabs" {@attach glide()}>{#each [['chats', 'chats'], ['files', 'madeHere'], ['rules', 'instructions1']] as const as [k, w]}<button class:on={tab === k} onclick={() => (tab = k)}>{t(w)}</button>{/each}</div>
    {#if tab === 'chats'}
      {#if n.length}<div class="box">{#each n as s (s.id)}<button class="item small" onclick={() => openChat(s.id)}><Icon name={busy(s.id) ? 'loader' : app.chats[s.id].branch ? 'branch' : 'chat'} size={15} /><span class="grow cut" dir="auto">{s.title || t('newChat')}</span><time class="dim">{ago(s.time.updated ?? s.time.created)}</time></button>{/each}</div>
      {:else}<p class="dim none">{t('noChats')}</p>{/if}
    {:else if tab === 'files'}<Library only={one.path} />
    {:else}
      <div class="col"><div><h3>{t('projectRules')}</h3><p class="dim">{t('projectRulesNote')}</p></div>{#key one.path}<textarea class="field" rows="8" dir="auto" placeholder={t('projectRulesHint')} aria-label={t('projectRules')} value={one.instructions} onchange={(e) => edit(one.path, { instructions: e.currentTarget.value })}></textarea>{/key}</div>
      <div class="col"><div><h3>{t('actions')}</h3><p class="dim">{t('actionsNote')}</p></div>
        <div class="box">{#each one.actions as a, i}<div class="item small"><Icon name="bolt" size={14} /><span class="grow"><span dir="auto">{a.name}</span> <span class="mono dim">{a.command}</span></span>{#if a.setup}<span class="dim">{t('actionSetup')}</span>{/if}<button class="ibtn" aria-label="{t('remove')} {a.name}" onclick={() => keep(one.path, one.actions.filter((_, j) => j !== i))}><Icon name="trash" size={14} /></button></div>{/each}
          <form class="item small act" onsubmit={(e) => { e.preventDefault(); keep(one.path, [...one.actions, { ...act, name: act.name.trim(), command: act.command.trim() }]); act = { name: '', command: '', setup: false }; }}><input class="field" dir="auto" placeholder={t('actionName')} aria-label={t('actionName')} bind:value={act.name} /><input class="field mono" placeholder="pnpm test" aria-label={t('hookCommand')} bind:value={act.command} /><label class="row dim"><input type="checkbox" bind:checked={act.setup} />{t('actionSetup')}</label><button class="btn sm" disabled={!act.name.trim() || !act.command.trim()}>{t('add')}</button></form></div></div>
      <div class="col"><div><h3>{t('folders')}</h3><p class="dim">{t('foldersNote')}</p></div>
        <div class="box">{#each one.folders as f}<div class="item small"><span class="mono cut grow">{f}</span><button class="ibtn" aria-label={t('remove')} onclick={async () => { await run(() => api.removeFolder(one.path, f)); await reload(); }}><Icon name="trash" size={14} /></button></div>{/each}<div class="item small"><button class="btn sm" onclick={async () => { await run(() => api.addFolder(one.path)); await reload(); }}><Icon name="plus" size={14} />{t('addFolder')}</button></div></div></div>
    {/if}
  {/if}
</div></div>

<style>
  .page { height: 100%; overflow: auto; }
  .in { width: min(820px, 100%); margin-inline: auto; padding: 30px 24px; display: flex; flex-direction: column; gap: 16px; }
  h1 { font-size: 18px; }
  .box { border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
  .item { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 56px; padding: 8px 14px; text-align: start; color: var(--text-2); }
  .item.small { min-height: 40px; padding-block: 5px; }
  .item + .item { border-top: 1px solid var(--line); }
  button.item:hover { background: var(--raise); color: var(--text); }
  .item b { display: block; font-weight: 600; color: var(--text); }
  .path { display: block; text-align: start; font-size: 11.5px; }
  :global([dir='rtl']) .path { text-align: right; }
  .back { align-self: flex-start; margin-inline-start: -9px; margin-block: -10px -8px; }
  .trust { padding: 7px 8px 7px 12px; padding-inline: 12px 8px; border-radius: 7px; background: var(--warn-bg); color: var(--warn); }
  .tabs { align-self: flex-start; }
  .none { text-align: center; padding: 40px; }
  .act label { flex: none; white-space: nowrap; }
  .act .field:first-child { width: 170px; flex: none; }
</style>
