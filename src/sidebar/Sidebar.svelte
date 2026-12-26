<script lang="ts">
  import { flip } from 'svelte/animate';
  import { keyParts, keyOf } from '../lib/keys';
  import Icon from '../lib/Icon.svelte';
  import { fold, glide, moved, pop } from '../lib/motion';
  import { app, askTrust, busy, chatsOf, exportChat, flag, fork, isHome, label, newChat, openChat, openProject, openSkills, pickProject, places, removeChat, renameChat, saveSettings, showProject, t, waits } from '../lib/store.svelte';
  import { ago } from '../lib/time';

  let menu = $state('');
  let old = $state(false);
  const hidden = $derived(app.sessions.filter((s) => app.chats[s.id]?.archived).length);
  $effect(() => { if (old && !hidden) old = false; });
  const orders = [['updated', 'orderUpdated'], ['created', 'orderCreated'], ['name', 'orderName']] as const;
</script>

<svelte:window onclick={() => (menu = '')} />
<nav aria-label={t('projects')}>
  <div class="go">
    <button onclick={newChat} disabled={!app.project}><Icon name="pen" size={15} /><span class="grow">{t('newChat')}</span><kbd aria-hidden="true">{keyParts(keyOf('new')).join(' ')}</kbd></button>
    <button onclick={() => (app.palette = 'all')}><Icon name="search" size={15} /><span class="grow">{t('search')}</span><kbd aria-hidden="true">{keyParts(keyOf('palette')).join(' ')}</kbd></button>
    <button class:on={app.view === 'library'} onclick={() => (app.view = 'library')}><Icon name="layers" size={15} /><span class="grow">{t('library')}</span></button>
    <button class:on={app.view === 'projects'} onclick={() => showProject('')}><Icon name="folder" size={15} /><span class="grow">{t('projects')}</span></button>
    <button class:on={app.view === 'skills'} onclick={() => openSkills()}><Icon name="plug" size={15} /><span class="grow">{t('skills')}</span></button>
    <button class:on={app.view === 'tasks'} onclick={() => (app.view = 'tasks')}><Icon name="clock" size={15} /><span class="grow">{t('tasks')}</span></button>
  </div>
  <div class="scroll"><div class="all" {@attach glide('.chat.on')}>
    {#each places() as p (p.path)}
      {@const chats = chatsOf(p.path, old)}
      {#if chats.length || !old}
        <section>
          <div class="head" class:on={p.path === app.project}>
            <button class="grow row" title={p.path} onclick={() => openProject(p.path)}><Icon name={isHome(p.path) ? 'chat' : 'folder'} size={15} /><span class="cut" dir="auto">{label(p.path)}</span></button>
            {#if !p.trusted}<button class="ibtn s warn" title={t('untrusted')} aria-label={t('untrusted')} onclick={() => askTrust(p.path)}><Icon name="shield" size={14} /></button>{/if}
            {#if !isHome(p.path)}<button class="ibtn s x" title={t('projectPage')} aria-label="{t('projectPage')} {label(p.path)}" onclick={() => showProject(p.path)}><Icon name="dots" size={14} /></button>{/if}
          </div>
          {#if app.gone.includes(p.path)}<p class="dim pad">{t('folderGone')}</p>
          {:else}
            {#each chats as s (s.id)}
              <div class="chat" class:on={s.id === app.chat && app.view === 'chat'} animate:flip={moved} in:fold={{ on: Date.now() - s.time.created < 4000 }} out:fold>
                <button class="grow row" onclick={() => openChat(s.id)}>
                  <i class:busy={busy(s.id)} class:waits={waits(s.id)} class:unread={!busy(s.id) && !waits(s.id) && app.chats[s.id]?.unread} title={app.chats[s.id]?.unread ? t('unread') : undefined}></i>
                  <span class="cut" class:fresh={app.chats[s.id]?.unread} dir="auto">{s.title || t('newChat')}</span>
                  {#if app.chats[s.id]?.pin}<Icon name="pin" size={12} />{/if}
                  {#if app.chats[s.id]?.branch}<Icon name="branch" size={12} />{/if}
                  {#if app.chats[s.id]?.temp}<Icon name="ghost" size={12} />{/if}
                  <time>{ago(s.time.updated ?? s.time.created)}</time>
                </button>
                <button class="ibtn s x" aria-label={t('settings')} aria-expanded={menu === s.id} onclick={(e) => { e.stopPropagation(); menu = menu === s.id ? '' : s.id; }}><Icon name="dots" size={14} /></button>
                {#if menu === s.id}
                  <div class="menu" transition:pop>
                    <button onclick={() => renameChat(s.id)}><Icon name="pen" size={14} />{t('rename')}</button>
                    <button onclick={() => flag(s.id, { pin: !app.chats[s.id].pin })}><Icon name="pin" size={14} />{t(app.chats[s.id].pin ? 'unpin' : 'pin')}</button>
                    <button onclick={() => flag(s.id, { unread: !app.chats[s.id].unread })}><Icon name="check" size={14} />{t(app.chats[s.id].unread ? 'markRead' : 'markUnread')}</button>
                    {#if app.chats[s.id].group}<button onclick={() => { app.group = app.chats[s.id].group!; app.view = 'compare'; }}><Icon name="rows" size={14} />{t('compareOpen')}</button>{/if}
                    <button onclick={() => exportChat(s.id)}><Icon name="download" size={14} />{t('cmdExport')}</button>
                    <button onclick={() => flag(s.id, { archived: !app.chats[s.id].archived })}><Icon name="archive" size={14} />{t(app.chats[s.id].archived ? 'unarchive' : 'archive')}</button>
                    <button onclick={() => fork(s.id, null)}><Icon name="copy" size={14} />{t('copy')}</button>
                    <button class="poor" onclick={() => removeChat(s.id)}><Icon name="trash" size={14} />{t('delete')}</button>
                  </div>
                {/if}
              </div>
            {:else}{#if p.path === app.project}<p class="dim pad">{t('noChats')}</p>{/if}{/each}
          {/if}
        </section>
      {/if}
    {/each}
  </div></div>
  {#if hidden || old}<button class="btn flat sm" aria-pressed={old} onclick={() => (old = !old)}><Icon name={old ? 'back' : 'archive'} size={14} />{old ? t('back') : `${t('archived')} (${hidden})`}</button>{/if}
  <div class="foot">
    <button class="btn flat sm" onclick={pickProject}><Icon name="plus" size={14} />{t('openFolder')}</button>
    <span class="grow"></span>
    <div class="hold"><button class="ibtn" title={t('orderBy')} aria-label={t('orderBy')} aria-expanded={menu === 'order'} onclick={(e) => { e.stopPropagation(); menu = menu === 'order' ? '' : 'order'; }}><Icon name="rows" size={14} /></button>{#if menu === 'order'}<div class="menu up" transition:pop={{ from: 8 }}>{#each orders as [k, w]}<button onclick={() => saveSettings({ order: k })}><span class="grow">{t(w)}</span>{#if app.settings.order === k}<Icon name="check" size={13} />{/if}</button>{/each}</div>{/if}</div>
    <button class="ibtn" title="{t('settings')} ({keyParts(keyOf('settings')).join('+')})" aria-label={t('settings')} onclick={() => (app.settingsTab = 'general')}><Icon name="gear" size={15} /></button>
  </div>
</nav>

<style>
nav { width: 248px; flex: none; display: flex; flex-direction: column; gap: 6px; padding: 8px 8px 6px; background: var(--frame); border-inline-end: 1px solid var(--line); }
  .go { display: grid; gap: 1px; }
  .go button { height: 30px; padding-inline: 8px; border-radius: 6px; color: var(--text-2); display: flex; align-items: center; gap: 9px; text-align: start; }
  .go button:hover:not(:disabled) { background: var(--raise2); color: var(--text); }
  .go .on { background: var(--chosen); color: var(--text); }
  kbd { font: 400 11px var(--font); color: var(--text-3); direction: ltr; }
  .scroll { flex: 1; overflow: auto; margin-inline: 0 -8px; padding-inline-end: 8px; padding-top: 4px; }
  section { margin-bottom: 12px; }
  .head { display: flex; align-items: center; height: 28px; color: var(--text-3); font-size: 12px; font-weight: 600; padding-inline-start: 8px; border-radius: 6px; }
  .head.on { color: var(--text-2); }
  .head:hover { color: var(--text); }
  .head > button.grow, .chat > button.grow { height: 100%; text-align: start; }
  .chat { position: relative; display: flex; align-items: center; height: 30px; border-radius: 6px; padding-inline-start: 8px; color: var(--text-2); }
  .chat:hover { background: var(--raise); color: var(--text); }
  .chat.on { background: none; color: var(--text); }
  .all { --g-round: 6px; --g-fill: var(--chosen); }
  .chat .cut { flex: 1; }
  time { font-size: 11.5px; color: var(--text-3); padding-inline-end: 8px; font-variant-numeric: tabular-nums; flex: none; }
  .chat > .x { position: absolute; inset-inline-end: 2px; }
  .chat:hover time, .chat:has(.x:focus-visible, .x[aria-expanded='true']) time { visibility: hidden; }
  i { width: 15px; height: 15px; flex: none; display: grid; place-items: center; }
  i.busy::after { content: ''; width: 11px; height: 11px; border: 1.5px solid var(--raise3); border-top-color: var(--text); border-radius: 50%; animation: spin 0.9s linear infinite; }
  i.waits::after { content: ''; width: 7px; height: 7px; border: 0; border-radius: 50%; background: var(--brand); animation: none; }
  i.unread::after { content: ''; width: 7px; height: 7px; border-radius: 50%; background: var(--m-plan); }
  .fresh { color: var(--text); font-weight: 600; }
  .hold { position: relative; }
  .menu.up { top: auto; bottom: 32px; }
  .s { width: 24px; height: 24px; }
  .x { opacity: 0; }
  .head:hover .x, .chat:hover .x, .x:focus-visible, .x[aria-expanded='true'] { opacity: 1; }
  .warn { color: var(--warn); }
  .menu { top: 28px; inset-inline-end: 0; min-width: 180px; }
  .pad { padding: 3px 32px; }
  .foot { display: flex; justify-content: space-between; align-items: center; border-top: 1px solid var(--line); margin-inline: -8px; padding: 6px 8px 0; }
</style>
