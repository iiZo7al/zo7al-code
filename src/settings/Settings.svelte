<script lang="ts">
  import { onMount } from 'svelte';
  import licences from '../../LICENSES.txt?raw';
  import { api, Channel, invoke } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { fade, glide, rise } from '../lib/motion';
  import { app, base, isHome, openSkills, ownSkill, project, reload, run, saveSettings, say, t, toast, windows } from '../lib/store.svelte';
  import type { Mcp, Mode } from '../lib/types';
  import Agents from './Agents.svelte';
  import Phone from './Phone.svelte';
  import Services from './Services.svelte';
  import AddFrom from './AddFrom.svelte';
  import Plugins from './Plugins.svelte';
  import Bring from './Bring.svelte';
  import Doctor from './Doctor.svelte';
  import Keys from './Keys.svelte';
  import Themes from './Themes.svelte';
  import Usage from './Usage.svelte';
  const tabs = [['general', 'gear'], ['services', 'key'], ['permissions', 'shield'], ['skills', 'plug'], ['mcp', 'server'], ['plugins', 'box'], ['bring', 'download'], ['agents', 'bot'], ['phone', 'phone'], ['usage', 'chart'], ['shortcuts', 'list'], ['doctor', 'wrench'], ['about', 'star']] as const;
  const s = $derived(app.settings);
  let suggested = $state<Mcp[]>([]);
  let status = $state<Record<string, { status: string; error?: string }>>({});
  let mcp = $state({ name: '', command: '', env: '' });
  let cmd = $state({ name: '', text: '' });
  let update = $state<{ version?: string; note?: string; got?: number }>({});
  let showLicences = $state(false);
  async function tools() {
    if (!app.project) return;
    suggested = (await api.projectMcp(app.project).catch(() => [])).filter((m) => !s.mcp.some((x) => x.name === m.name));
    status = Object.fromEntries((await api.mcp(app.project).catch(() => [])).map((m) => [m.name, m.status]));
  }
  onMount(tools);
  $effect(() => { if (app.engine === 'ready') tools(); });
  const ready: (Mcp & { note: Word })[] = ([
    { name: 'browser', note: 'mcpBrowser', command: ['npx', '-y', '@playwright/mcp@0.0.88'], url: '', env: {}, on: true },
    { name: 'computer', note: 'mcpComputer', command: ['uvx', 'windows-mcp@0.9.1'], url: '', env: {}, on: true },
    { name: 'devtools', note: 'mcpDevtools', command: ['npx', '-y', 'chrome-devtools-mcp@1.17.0', '--isolated'], url: '', env: {}, on: true },
    { name: 'context7', note: 'mcpDocs', command: [], url: 'https://mcp.context7.com/mcp', env: {}, on: true },
  ] as (Mcp & { note: Word })[]).filter((m) => windows() || m.name !== 'computer');
  // quotes keep a path with spaces in one piece
  const split = (c: string) => [...c.matchAll(/"([^"]*)"|(\S+)/g)].map((m) => m[1] ?? m[2]);
  /** Most programs publish their settings as a piece of JSON, so pasting it is enough. */
  function pasted(v: string) {
    if (!v.trim().startsWith('{') && !/^"[\w-]+"\s*:/.test(v.trim())) return false;
    try {
      const j = JSON.parse(v.trim().startsWith('{') ? v : `{${v}}`), all = j.mcpServers ?? j.servers ?? j;
      const list = Object.entries(all as Record<string, any>).filter(([n, x]) => /^[\w-]+$/.test(n) && (typeof x?.command === 'string' || typeof x?.url === 'string')).map(([name, x]) => ({ name, command: x.command ? [x.command, ...(x.args ?? [])].map(String) : [], url: x.command ? '' : x.url, env: Object.fromEntries(Object.entries(x.env ?? x.headers ?? {}).map(([k, e]) => [k, String(e)])), on: true }));
      if (!list.length) return false;
      saveSettings({ mcp: [...s.mcp.filter((m) => !list.some((l) => l.name === m.name)), ...list] });
      mcp = { name: '', command: '', env: '' };
      return true;
    } catch { return false; }
  }
  function addMcp() {
    const web = /^https:\/\//.test(mcp.command.trim());
    const env = Object.fromEntries(mcp.env.split('\n').map((l) => l.trim()).filter((l) => l.includes('=')).map((l) => [l.slice(0, l.indexOf('=')).trim(), l.slice(l.indexOf('=') + 1).trim()]));
    saveSettings({ mcp: [...s.mcp.filter((m) => m.name !== mcp.name.trim()), { name: mcp.name.trim(), command: web ? [] : split(mcp.command), url: web ? mcp.command.trim() : '', env, on: true }] });
    mcp = { name: '', command: '', env: '' };
  }
  async function bypass() { const v = await run(() => api.allowBypass(!s.bypassEnabled)); if (v !== undefined) await reload(); }
  async function check() { try { const v = await api.updateCheck(); update = v ? { version: v } : { note: t('upToDate') }; } catch (e) { update = { note: say(e) }; } }
  async function install() { const progress = new Channel<number>(); progress.onmessage = (n) => (update.got = n); update.got = 0; if ((await run(() => invoke('update_install', { progress }).then(() => true))) === undefined) update.got = undefined; }
</script>

{#snippet toggle(label: Word, note: Word, on: boolean, f: () => void)}
  <div class="item row"><div class="grow"><b>{t(label)}</b><p class="dim">{t(note)}</p></div><button class="switch" class:on role="switch" aria-checked={on} aria-label={t(label)} onclick={f}></button></div>
{/snippet}
{#snippet choice(label: Word, note: Word | null, now: string, all: [string, Word][], f: (v: string) => void)}
  <div class="item row"><div class="grow"><b>{t(label)}</b>{#if note}<p class="dim">{t(note)}</p>{/if}</div><div class="seg" role="group" aria-label={t(label)} {@attach glide()}>{#each all as [k, w]}<button class:on={now === k} aria-pressed={now === k} onclick={() => f(k)}>{t(w)}</button>{/each}</div></div>
{/snippet}
<div class="win" transition:fade|global role="dialog" aria-modal="true" aria-label={t('settings')}>
    <nav {@attach glide()}><button class="back" onclick={() => (app.settingsTab = null)}><Icon name="back" size={15} />{t('back')}</button>{#each tabs as [k, i]}<button class:on={app.settingsTab === k} onclick={() => (app.settingsTab = k)}><Icon name={i} size={15} />{t(k)}</button>{/each}</nav>
    {#key app.settingsTab}<div class="page"><div class="in" in:rise={{ y: 4 }}>
      <h2>{t(app.settingsTab as Word)}</h2>
      {#if app.settingsTab === 'general'}
        <div class="box">
          <div class="item row"><b class="grow">{t('language')}</b><div class="seg" {@attach glide()}><button class:on={s.lang === 'ar'} onclick={() => saveSettings({ lang: 'ar' })}>العربية</button><button class:on={s.lang === 'en'} onclick={() => saveSettings({ lang: 'en' })}>English</button></div></div>
          <div class="item row"><b class="grow">{t('textSize')}</b><div class="seg" {@attach glide()}>{#each [90, 100, 110, 125] as z}<button class:on={(s.scale || 100) === z} onclick={() => saveSettings({ scale: z })}>{z}%</button>{/each}</div></div>
          {@render toggle('motion', 'motionNote', s.motion, () => saveSettings({ motion: !s.motion }))}
          {@render toggle('suggest', 'suggestNote', s.suggest, () => saveSettings({ suggest: !s.suggest }))}
          {@render toggle('notify', 'notifyNote', s.notify, () => saveSettings({ notify: !s.notify }))}
          {@render toggle('awake', 'awakeNote', s.awake, () => saveSettings({ awake: !s.awake }))}
        </div>
        <h3>{t('chats')}</h3>
        <div class="box">
          {@render choice('during', 'duringNote', s.during, [['steer', 'duringSteer'], ['queue', 'duringQueue']], (v) => saveSettings({ during: v as typeof s.during }))}
          {@render choice('sendKey', null, s.sendKey, [['enter', 'keyEnter'], ['ctrl', 'keyCtrl']], (v) => saveSettings({ sendKey: v as typeof s.sendKey }))}
          {@render choice('viewMode', 'viewModeNote', s.view, [['normal', 'view_normal'], ['full', 'view_full'], ['clean', 'view_clean']], (v) => saveSettings({ view: v as typeof s.view }))}
          <div class="item row"><div class="grow"><b>{t('styleSet')}</b><p class="dim">{t('styleNote')}</p></div><select class="field pick" aria-label={t('styleSet')} value={s.style} onchange={(e) => saveSettings({ style: e.currentTarget.value as typeof s.style })}>{#each [['', 'styleUsual'], ['brief', 'styleBrief'], ['explain', 'styleExplain'], ['learn', 'styleLearn'], ['simple', 'styleSimple']] as const as [k, w]}<option value={k}>{t(w)}</option>{/each}</select></div>
        </div>
        <h3>{t('theme')}</h3>
        <Themes />
        <h3>{t('instructions')}</h3><p class="dim">{t('instructionsNote')}</p>
        <textarea class="field" rows="6" dir="auto" placeholder={t('instructionsHint')} aria-label={t('instructions')} value={s.instructions} onchange={(e) => saveSettings({ instructions: e.currentTarget.value })}></textarea>
      {:else if app.settingsTab === 'agents'}<Agents />
      {:else if app.settingsTab === 'phone'}<Phone />
      {:else if app.settingsTab === 'usage'}<Usage />
      {:else if app.settingsTab === 'services'}<Services />
      {:else if app.settingsTab === 'permissions'}
        <h3>{t('defaultMode')}</h3>
        <div class="box modes">{#each ['plan', 'ask', 'edits', 'auto'] as Mode[] as m}<button class="item row" aria-pressed={s.defaultMode === m} onclick={() => { saveSettings({ defaultMode: m }); if (!app.chat) app.draft.mode = m; }}><div class="grow"><b>{t(m as Word)}</b><p class="dim">{t(`${m}Note` as Word)}</p></div>{#if s.defaultMode === m}<Icon name="check" />{/if}</button>{/each}</div>
        <div class="box">
          {@render toggle('bypassSet', 'bypassSetNote', s.bypassEnabled, bypass)}
          <div class="item row"><div class="grow"><b>{t('costCap')}</b><p class="dim">{t('costCapNote')}</p></div><input class="field num" type="number" min="0" step="0.5" aria-label={t('costCap')} value={s.costCap} onchange={(e) => saveSettings({ costCap: Math.max(0, Number(e.currentTarget.value) || 0) })} /></div>
        </div>
        {#if project() && !isHome(app.project)}
          <h3>{t('folders')}: {base(app.project!)}</h3><p class="dim">{t('foldersNote')}</p>
          <div class="box">{#each project()!.folders as f}<div class="item row"><span class="mono cut grow">{f}</span><button class="ibtn" aria-label={t('remove')} onclick={async () => { await run(() => api.removeFolder(app.project!, f)); await reload(); }}><Icon name="trash" size={14} /></button></div>{/each}<div class="item"><button class="btn sm" onclick={async () => { await run(() => api.addFolder(app.project!)); await reload(); }}><Icon name="plus" size={14} />{t('addFolder')}</button></div></div>
          <h3>{t('alwaysList')}</h3>
          {#if project()!.always.length}<div class="box">{#each project()!.always as a}<div class="item row"><span class="mono grow wrap">{a.action}: {a.pattern}</span><button class="ibtn" aria-label="{t('remove')} {a.pattern}" onclick={async () => { await run(() => api.dropAlways(app.project!, a.action, a.pattern)); await reload(); }}><Icon name="trash" size={14} /></button></div>{/each}</div><button class="btn sm" onclick={async () => { await run(() => api.updateProject(app.project!, null, true)); await reload(); }}>{t('forgetAll')}</button>
          {:else}<p class="dim">{t('alwaysNone')}</p>{/if}
        {/if}
      {:else if app.settingsTab === 'plugins'}<Plugins />
      {:else if app.settingsTab === 'mcp'}
        <p class="dim">{t('mcpNote')}</p>
        <div class="box">
          {#each s.mcp as m (m.name)}
            <div class="item row"><div class="grow"><b>{m.name}</b> {#if status[m.name]}<span class="s" class:good={status[m.name].status === 'connected'} class:poor={status[m.name].status === 'failed'}>{status[m.name].status === 'connected' ? t('connected') : status[m.name].error || status[m.name].status}</span>{/if}<p class="dim mono cut">{m.url || m.command.join(' ')}</p></div><button class="switch" class:on={m.on} role="switch" aria-checked={m.on} aria-label={m.name} onclick={() => saveSettings({ mcp: s.mcp.map((x) => (x.name === m.name ? { ...x, on: !x.on } : x)) })}></button><button class="ibtn" aria-label={t('remove')} onclick={() => saveSettings({ mcp: s.mcp.filter((x) => x.name !== m.name) })}><Icon name="trash" size={14} /></button></div>
          {/each}
          <form class="item col" onsubmit={(e) => { e.preventDefault(); addMcp(); }}><div class="row"><input class="field mono" style:flex="1" placeholder={t('serviceName')} aria-label={t('serviceName')} pattern="[A-Za-z0-9_\-]+" bind:value={mcp.name} /><input class="field mono" style:flex="2" placeholder={t('mcpCommand')} aria-label={t('mcpCommand')} bind:value={mcp.command} onpaste={(e) => { if (pasted(e.clipboardData?.getData('text') ?? '')) e.preventDefault(); }} /></div><textarea class="field mono" rows="2" placeholder={t('mcpEnv')} aria-label={t('mcpEnv')} bind:value={mcp.env}></textarea><button class="btn" disabled={!mcp.name.trim() || !mcp.command.trim()}>{t('add')}</button><p class="dim">{t('mcpPaste')}</p></form>
        </div>
        {#if ready.some((r) => !s.mcp.some((m) => m.name === r.name))}<h3>{t('mcpReady')}</h3><p class="dim">{t('mcpReadyNote')}</p><div class="box">{#each ready.filter((r) => !s.mcp.some((m) => m.name === r.name)) as { note, ...m }}<div class="item row"><div class="grow"><b>{m.name}</b><p class="dim">{t(note)}</p></div><button class="btn sm" onclick={() => saveSettings({ mcp: [...s.mcp, m] })}>{t('add')}</button></div>{/each}</div>{/if}
        {#if suggested.length}<h3>{t('mcpSuggested')}</h3><div class="box">{#each suggested as m}<div class="item row"><div class="grow"><b>{m.name}</b><p class="dim mono wrap">{m.url || m.command.join(' ')}</p></div><button class="btn sm" onclick={() => { saveSettings({ mcp: [...s.mcp, m] }); suggested = suggested.filter((x) => x !== m); }}>{t('add')}</button></div>{/each}</div>{/if}
      {:else if app.settingsTab === 'skills'}
        <p class="dim">{t('skillsIntro')}</p>
        <button class="btn wideb" onclick={() => openSkills()}><Icon name="plug" size={14} />{t('browseSkills')}</button>
        <div class="box">{@render toggle('claudeSkills', 'skillsNote', s.claudeSkills, () => saveSettings({ claudeSkills: !s.claudeSkills }))}{#each app.skills as k}<div class="item row"><div class="grow"><b class="mono">/{k.name}</b><p class="dim" dir="auto">{k.description}</p></div>{#if ownSkill(k.path)}<button class="ibtn" aria-label={t('remove')} onclick={() => run(async () => { if (await api.skillRemove(ownSkill(k.path))) toast(t('engineWaits')); })}><Icon name="trash" size={14} /></button>{/if}</div>{/each}</div>
        <h3>{t('skillGet')}</h3><div class="box"><AddFrom kind="skill" ideas={['anthropics/skills', 'obra/superpowers']} /></div>
        <h3>{t('myCommands')}</h3><p class="dim">{t('myCommandsNote')}</p>
        <div class="box">
          {#each s.commands as c (c.name)}<div class="item row"><div class="grow"><b class="mono">/{c.name}</b><p class="dim cut" dir="auto">{c.text}</p></div><button class="ibtn" aria-label={t('remove')} onclick={() => saveSettings({ commands: s.commands.filter((x) => x.name !== c.name) })}><Icon name="trash" size={14} /></button></div>{/each}
          <form class="item col" onsubmit={(e) => { e.preventDefault(); const name = cmd.name.trim().replace(/^\/|\s+/g, ''); saveSettings({ commands: [...s.commands.filter((c) => c.name !== name), { name, text: cmd.text }] }); cmd = { name: '', text: '' }; }}><input class="field" dir="auto" placeholder={t('commandName')} aria-label={t('commandName')} bind:value={cmd.name} /><textarea class="field" rows="2" dir="auto" placeholder={t('commandText')} aria-label={t('commandText')} bind:value={cmd.text}></textarea><button class="btn" disabled={!cmd.name.trim() || !cmd.text.trim()}>{t('add')}</button></form>
        </div>
      {:else if app.settingsTab === 'shortcuts'}
        <Keys />
      {:else if app.settingsTab === 'bring'}<Bring />
      {:else if app.settingsTab === 'doctor'}<Doctor />
      {:else}
        <p>{t('aboutText')}</p>
        <div class="box"><div class="item row"><div class="grow"><b>{t('version')} {app.version}</b>{#if update.note}<p class="dim">{update.note}</p>{/if}</div>{#if update.version}<button class="btn main sm" disabled={update.got !== undefined} onclick={install}>{update.got !== undefined ? `${update.got}%` : `${t('updateNow')} ${update.version}`}</button>{:else}<button class="btn sm" onclick={check}>{t('checkUpdate')}</button>{/if}</div></div>
        <button class="btn sm flat" onclick={() => (showLicences = !showLicences)}>{t('licences')}</button>
        {#if showLicences}<pre class="lic sel">{licences}</pre>{/if}
      {/if}
    </div></div>{/key}
</div>

<style>
.win { position: fixed; z-index: 40; inset: var(--bar) 0 0; background: var(--panel); display: flex; }
  nav { width: 248px; flex: none; padding: 8px; display: flex; flex-direction: column; gap: 1px; background: var(--frame); border-inline-end: 1px solid var(--line); --g-round: 6px; --g-fill: var(--chosen); }
  nav button { height: 30px; flex: none; display: flex; align-items: center; gap: 9px; padding-inline: 8px; border-radius: 6px; color: var(--text-2); }
  nav button:hover { background: var(--raise); color: var(--text); }
  nav .on, nav .on:hover { background: none; color: var(--text); }
  nav .back { margin-bottom: 10px; color: var(--text-3); }
  .page { flex: 1; min-width: 0; overflow: auto; }
  .in { width: min(740px, 100%); margin-inline: auto; padding: 28px 28px 48px; display: flex; flex-direction: column; gap: 10px; }
  .in > :global(*) { flex: none; }
  h2 { margin-bottom: 8px; }
  .in > :global(h3) { margin-top: 18px; }
  .in > :global(h3 + .dim) { margin-top: -8px; }
  .box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 10px 14px; width: 100%; text-align: start; min-height: 46px; }
  .item + .item { border-top: 1px solid var(--line); }
  .modes .item:hover { background: var(--raise); }
  b { font-weight: 600; }
  .item > b { font-weight: 400; }
  .item .grow > b:first-child { font-weight: 400; }
  .num { width: 90px; flex: none; }
  .s { font-size: 12px; }
  .pick { width: 190px; flex: none; }
  .wideb { align-self: flex-start; }
  .wrap { overflow-wrap: anywhere; }
  .lic { white-space: pre-wrap; font: 400 12px/1.6 var(--mono); direction: ltr; text-align: left; border: 1px solid var(--line); padding: 14px; border-radius: 8px; max-height: 320px; overflow: auto; }
</style>
