<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { onMount } from 'svelte';
  import { flip } from 'svelte/animate';
  import Chat from './chat/Chat.svelte';
  import FileMenu from './lib/FileMenu.svelte';
  import { actOf, combo, held, keyName, type Act } from './lib/keys';
  import Sheet from './views/Sheet.svelte';
  import Skills from './views/Skills.svelte';
  import { api } from './lib/api';
  import Dialog from './lib/Dialog.svelte';
  import Icon from './lib/Icon.svelte';
  import Mark from './lib/Mark.svelte';
  import { fade, fold, moved, pop, toastIn, wide } from './lib/motion';
  import { app, busy, label, link, mode, newChat, say, session, setMode, stop, t, toast } from './lib/store.svelte';
  import { boot, chat, dir, isHome, menuFor, nextWaiting, openNth, openPath, openTab, project, run, saveSettings, showPage, stepChat, type Kind } from './lib/store.svelte';
  import type { Mode } from './lib/types';
  import Panel from './panel/Panel.svelte';
  import Settings from './settings/Settings.svelte';
  import Sidebar from './sidebar/Sidebar.svelte';
  import Compare from './views/Compare.svelte';
  import Palette from './views/Palette.svelte';
  import LibraryPage from './views/LibraryPage.svelte';
  import LibraryPick from './views/LibraryPick.svelte';
  import Pick from './views/Pick.svelte';
  import Projects from './views/Projects.svelte';
  import Viewer from './views/Viewer.svelte';
  import Tasks from './views/Tasks.svelte';
  import Welcome from './welcome/Welcome.svelte';

  const win = getCurrentWindow();
  let failed = $state('');
  let opening = $state<'' | 'in' | 'run'>('');
  let scripts = $state<[string, string][]>([]);
  // a general chat gets its folder with its first message
  const place = $derived(isHome(dir()) ? null : dir());
  let width = $state(Number(localStorage.getItem('panel')) || 460);
  // nothing stands beside the chat until the person opens it
  const flipPanel = () => { app.panel.open = !app.panel.open; if (!app.panel.open) app.panel.wide = false; };
  const beside = $derived(app.panel.open && !!app.project && app.view === 'chat');
  const inPanel = (k: Kind) => { const p = app.panel, now = p.tabs.find((x) => x.id === p.at); if (beside && now?.kind === k) flipPanel(); else openTab(k); };
  const views = ['normal', 'full', 'clean'] as const;
  const act: Record<Act, () => void> = {
    new: newChat, palette: () => (app.palette = app.palette ? '' : 'all'), find: () => { if (app.chat) { app.view = 'chat'; app.finding = true; } else app.palette = 'chats'; }, findAll: () => (app.palette = 'chats'), findFile: () => (app.palette = 'files'),
    side: () => (app.side = !app.side), panel: flipPanel, wide: () => { if (beside) app.panel.wide = !app.panel.wide; },
    changes: () => inPanel('changes'), preview: () => inPanel('preview'), files: () => inPanel('files'), terminal: () => inPanel('terminal'), aside: () => inPanel('aside'), jobs: () => inPanel('jobs'), git: () => inPanel('git'),
    next: () => stepChat(1), prev: () => stepChat(-1), waiting: nextWaiting,
    view: () => { const v = views[(views.indexOf(app.settings.view) + 1) % views.length]; saveSettings({ view: v }); toast(`${t('viewMode')}: ${t(`view_${v}`)}`); },
    settings: () => (app.settingsTab = app.settingsTab ? null : 'general'), keys: () => (app.sheet = !app.sheet),
  };
  async function runMenu(e: MouseEvent) { e.stopPropagation(); if (opening === 'run') { opening = ''; return; } opening = 'run'; scripts = (await api.scripts(place!).catch(() => [])) ?? []; }
  const launch = (title: string, command: string) => openTab('terminal', { fresh: true, title, command });
  const PATH = /^[^\s:*?"<>|`]+(?: [^\s:*?"<>|`]+)*\.[A-Za-z0-9]{1,8}(:\d+)?$/;
  const pathAt = (el: HTMLElement) => { const c = el.closest<HTMLElement>('.md :not(pre) > code'), s = c?.textContent?.trim() ?? ''; return place && c && PATH.test(s) && (/[\\/]/.test(s) || /\.(tsx?|jsx?|mjs|cjs|svelte|vue|css|html?|json|md|rs|py|go|java|kt|cs|cpp|[ch]|php|rb|swift|toml|ya?ml|sh|ps1|sql|txt)(:\d+)?$/i.test(s)) ? s : ''; };
  onMount(() => { boot().then(news).catch((e) => (failed = say(e))); });
  /** Says once at the start when a newer version is out; with no network it stays quiet. */
  async function news() { const v = await api.updateCheck().catch(() => null); if (v) toast(`${t('updateReady')} ${v}`); }

  const kindActs: Act[] = ['changes', 'preview', 'files', 'terminal', 'aside', 'jobs', 'git'];
  function keys(e: KeyboardEvent) {
    if (app.ask || app.pick || app.viewing || app.choosing || !app.loaded) return;
    const k = e.code, typing = (e.target as HTMLElement).closest('.cm-editor'), found = actOf(combo(e));
    if (app.sheet && k === 'Escape') { app.sheet = false; return; }
    if (held(e) && !e.shiftKey && !e.altKey && /^Digit[1-9]$/.test(k)) { openNth(Number(k.slice(5)) - 1); e.preventDefault(); }
    else if (found && !(found === 'find' && typing)) {
      if (!app.settings.welcomed) return;
      if (kindActs.includes(found) && !place && found !== 'aside' && found !== 'jobs') return;
      act[found](); e.preventDefault();
    } else if (e.shiftKey && k === 'Tab' && !app.settingsTab && (e.target as HTMLElement).id === 'box') {
      const all: Mode[] = ['plan', 'ask', 'edits', 'auto', ...(app.settings.bypassEnabled ? (['bypass'] as Mode[]) : [])];
      setMode(all[(all.indexOf(mode()) + 1) % all.length]);
      e.preventDefault();
    } else if (k === 'Escape') {
      if (app.menuAt) app.menuAt = null;
      else if (app.palette) app.palette = '';
      else if (app.finding) app.finding = false;
      else if (app.settingsTab) app.settingsTab = null;
      else if (busy() && !document.querySelector('.menu')) stop();
    }
  }
  function clicks(e: MouseEvent) {
    const el = e.target as HTMLElement;
    const a = el.closest('a');
    if (a) { e.preventDefault(); link(a.getAttribute('href') || ''); }
    const f = pathAt(el);
    if (f && !getSelection()?.toString()) openPath(f);
    const p = el.closest<HTMLElement>('[data-show]');
    if (p) showPage(p.closest('.code')?.querySelector('pre')?.textContent ?? '', p.dataset.show === 'svg');
    const c = el.closest<HTMLElement>('[data-copy]');
    if (c) { navigator.clipboard.writeText(c.closest('.code')?.querySelector('pre')?.textContent ?? ''); c.classList.add('ok'); setTimeout(() => c.classList.remove('ok'), 1200); toast(t('copied')); }
  }
  function drag(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const x = e.clientX, w = width, sign = document.documentElement.dir === 'rtl' ? 1 : -1;
    const move = (m: PointerEvent) => (width = Math.min(Math.max(w + (m.clientX - x) * sign, 320), innerWidth * 0.6));
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', () => { el.removeEventListener('pointermove', move); localStorage.setItem('panel', String(width)); }, { once: true });
  }
</script>

<svelte:window onkeydown={keys} onclick={() => { opening = ''; app.menuAt = null; }} />
<svelte:document onclick={clicks} oncontextmenu={(e) => { const f = pathAt(e.target as HTMLElement); if (f) menuFor(e, f.replace(/:\d+$/, '')); else if (!(e.target as HTMLElement).closest('.sel, .md, input, textarea')) e.preventDefault(); }} />

<div class="app">
  <header data-tauri-drag-region>
    <div class="brand" class:wide={app.side && app.loaded && app.settings.welcomed} data-tauri-drag-region><Mark size={18} /><b class="grow" data-tauri-drag-region>Zo7al Code</b>
      {#if app.loaded && app.settings.welcomed}<button class="ibtn" title="{t('toggleSide')} ({keyName('side')})" aria-label={t('toggleSide')} onclick={() => (app.side = !app.side)}><Icon name="side" size={15} /></button>{/if}
    </div>
    <div class="grow mid" data-tauri-drag-region>
      {#if app.loaded && app.settings.welcomed && app.project}
        <b class="cut" dir="auto" data-tauri-drag-region>{app.settingsTab ? t('settings') : app.view === 'tasks' ? t('tasks') : app.view === 'compare' ? t('compare') : app.view === 'library' ? t('library') : app.view === 'projects' ? t('projects') : app.view === 'skills' ? t('skills') : session()?.title || t('newChat')}</b>
        {#if app.view === 'chat' && !app.settingsTab}<span class="dim cut" title={app.project} data-tauri-drag-region dir="auto">{label(app.project)}</span>{#if chat()?.temp || (!app.chat && app.draft.temp)}<span class="dim row temp"><Icon name="ghost" size={13} />{t('temp')}</span>{/if}{/if}
      {/if}
    </div>
    {#if app.loaded}
      {#if app.settings.welcomed && place && app.view === 'chat' && !app.settingsTab}
        <div class="hold"><button class="ibtn" title={t('actions')} aria-label={t('actions')} aria-expanded={opening === 'run'} onclick={runMenu}><Icon name="play" size={13} /></button>
          {#if opening === 'run'}<div class="menu" transition:pop>{#each project()?.actions ?? [] as a}<button title={a.command} onclick={() => launch(a.name, a.command)}><Icon name="bolt" size={14} /><span class="cut" dir="auto">{a.name}</span></button>{/each}{#each scripts as [n, c]}<button title={c} onclick={() => launch(n, c)}><Icon name="terminal" size={14} /><span class="mono cut">{c}</span></button>{/each}<button onclick={() => { app.shelf = app.project!; app.view = 'projects'; }}><Icon name="plus" size={14} />{t('editActions')}</button></div>{/if}</div>
        <div class="hold"><button class="ibtn" title={t('openIn')} aria-label={t('openIn')} aria-expanded={opening === 'in'} onclick={(e) => { e.stopPropagation(); opening = opening === 'in' ? '' : 'in'; }}><Icon name="external" size={15} /></button>
          {#if opening === 'in'}<div class="menu" transition:pop><button onclick={() => run(() => api.openIn(place!, 'explorer'))}><Icon name="folder" size={14} />{t('explorer')}</button>{#each app.editors as [id, n]}<button onclick={() => run(() => api.openIn(place!, id))}><Icon name="external" size={14} />{n}</button>{/each}</div>{/if}</div>
      {/if}
      {#if app.settings.welcomed && app.project && app.view === 'chat' && !app.settingsTab}<button class="ibtn" class:on={app.panel.open} title="{t('togglePanel')} ({keyName('panel')})" aria-label={t('togglePanel')} onclick={flipPanel}><Icon name="panel" /></button>{/if}
      <div class="win">
        <button title={t('minimize')} aria-label={t('minimize')} onclick={() => win.minimize()}><Icon name="minus" /></button>
        <button title={t('maximize')} aria-label={t('maximize')} onclick={() => win.toggleMaximize()}><Icon name="square" size={13} /></button>
        <button class="x" title={t('close')} aria-label={t('close')} onclick={() => win.close()}><Icon name="x" /></button>
      </div>
    {/if}
  </header>

  {#if failed}<main class="stage alone"><p class="poor">{failed}</p></main>
  {:else if !app.loaded}<main class="stage alone"><div class="boot"><Mark size={40} /><i></i></div></main>
  {:else}
    {#if app.engine !== 'ready' && app.settings.welcomed}
      <div class="bar" role="status" transition:fold>
        <span>{t(app.engine === 'failed' ? 'engineFailed' : app.engine === 'stopped' ? 'engineStopped' : 'engineStarting')}</span>
        {#if app.engine === 'failed'}<button class="btn sm" onclick={() => location.reload()}>{t('retry')}</button>{/if}
      </div>
    {/if}
    {#if !app.settings.welcomed}<Welcome />
    {:else}
      <div class="body">
        {#if app.side}<div class="aisle" transition:wide><Sidebar /></div>{/if}
        <main class="stage" class:away={beside && app.panel.wide}>{#key app.view}<div class="view" in:fade>{#if app.view === 'tasks'}<Tasks />{:else if app.view === 'compare'}<Compare />{:else if app.view === 'library'}<LibraryPage />{:else if app.view === 'projects'}<Projects />{:else if app.view === 'skills'}<Skills />{:else}<Chat />{/if}</div>{/key}</main>
        <!-- hidden, not gone, so terminals and open files stay as they were -->
        {#if beside || app.panel.tabs.length}
          <div class="aisle beside" class:fill={app.panel.wide} hidden={!beside}>{#if !app.panel.wide}<div class="grip" role="separator" aria-orientation="vertical" onpointerdown={drag}></div>{/if}
          <aside class="stage side" style:width={app.panel.wide ? '100%' : `${width}px`}><Panel /></aside></div>
        {/if}
      </div>
    {/if}
    {#if app.settingsTab}<Settings />{/if}
    {#if app.palette}<Palette />{/if}
    {#if app.viewing}<Viewer />{/if}
    {#if app.choosing}<LibraryPick />{/if}
    {#if app.pick}<Pick />{/if}
    {#if app.sheet}<Sheet />{/if}
    {#if app.menuAt}<FileMenu />{/if}
  {/if}
</div>
<Dialog />
<div class="toasts" role="status" aria-live="polite">{#each app.toasts as x (x.id)}<div class="toast" class:bad={x.bad} animate:flip={moved} transition:toastIn>{x.text}</div>{/each}</div>

<style>
.app { height: 100%; display: flex; flex-direction: column; }
  header { height: var(--bar); flex: none; display: flex; align-items: center; gap: 4px; border-bottom: 1px solid var(--line); background: var(--panel); }
  .brand { display: flex; align-items: center; gap: 8px; height: 100%; padding-inline: 14px 6px; background: var(--frame); border-inline-end: 1px solid var(--line); }
  .brand.wide { width: 248px; }
  .brand b { font-weight: 600; white-space: nowrap; }
  .mid { align-self: stretch; display: flex; align-items: center; gap: 10px; padding-inline: 14px; }
  .mid b { font-weight: 600; max-width: 60%; }
  .hold { position: relative; }
  .hold .menu { top: 32px; inset-inline-end: 0; }
  .win { display: flex; align-self: stretch; margin-inline-start: 4px; }
  .win button { width: 44px; display: grid; place-items: center; color: var(--text-2); }
  .win button:hover { background: var(--raise2); color: var(--text); }
  .win .x:hover { background: #c4402f; color: #fff; }
  .body { flex: 1; display: flex; min-height: 0; }
  .stage { flex: 1; min-width: 0; background: var(--panel); overflow: hidden; position: relative; }
  .aisle { display: flex; flex: none; min-height: 0; position: relative; }
  .aisle[hidden], .stage.away { display: none; }
  .beside { animation: beside 0.2s var(--e-out); }
  @keyframes beside { from { opacity: 0; transform: translateX(16px); } }
  :global([dir='rtl']) .beside { animation-name: besideR; }
  @keyframes besideR { from { opacity: 0; transform: translateX(-16px); } }
  .fill { flex: 1; min-width: 0; }
  .temp { gap: 5px; }
  .view { height: 100%; }
  .stage.alone { display: grid; place-items: center; }
  .stage.side { flex: none; border-inline-start: 1px solid var(--line); }
  .boot { display: grid; justify-items: center; gap: 18px; }
  .boot i { width: 120px; height: 2px; border-radius: 2px; background: var(--raise2); overflow: hidden; position: relative; }
  .boot i::after { content: ''; position: absolute; inset-block: 0; width: 40%; background: var(--brand); animation: slip 1.1s ease-in-out infinite; }
  @keyframes slip { from { left: -40%; } to { left: 100%; } }
  .grip { position: absolute; z-index: 5; inset-block: 0; inset-inline-start: -4px; width: 8px; cursor: col-resize; touch-action: none; }
  .grip:hover, .grip:active { background: linear-gradient(90deg, transparent 3px, var(--text-3) 3px 5px, transparent 5px); }
  .bar { padding: 5px 14px; background: var(--warn-bg); border-bottom: 1px solid var(--line); color: var(--warn); display: flex; align-items: center; gap: 12px; font-size: 12.5px; }
  .toasts { position: fixed; top: 52px; inset-inline: 0; display: grid; justify-items: center; gap: 6px; z-index: 60; pointer-events: none; }
  .toast { background: var(--raise2); color: var(--text); border: 1px solid var(--line2); padding: 7px 12px; border-radius: 7px; max-width: min(520px, 80vw); box-shadow: var(--shadow); overflow-wrap: anywhere; white-space: pre-line; }
  .toast.bad { border-color: var(--bad); color: var(--bad); }
</style>
