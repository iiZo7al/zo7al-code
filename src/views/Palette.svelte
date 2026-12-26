<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { fade, glide, sheet } from '../lib/motion';
  import { app, dir, isHome, kinds, label, newChat, openAt, openChat, openPath, openProject, openSkills, openTab, type Kind, pickProject, saveSettings, showProject, t } from '../lib/store.svelte';
  import { every, themeName } from '../lib/themes';
  import { ago } from '../lib/time';
  import type { Hit, Item } from '../lib/types';
  type Row = { key: string; group: Word; icon: string; text: string; side?: string; time?: number; parts?: [string, boolean][]; act: () => void };
  const groups = [['all', 'everything'], ['chats', 'chats'], ['projects', 'projects'], ['library', 'library'], ['files', 'files'], ['commands', 'commands']] as const;
  let q = $state(''), at = $state(0), only = $state<string>(app.palette === 'chats' || app.palette === 'files' ? app.palette : 'all');
  let hits = $state<Hit[]>([]), files = $state<string[]>([]), kept = $state<Item[]>([]), looking = $state(false);
  // reopened while it was still closing, it is the same box: it must not keep the old search
  $effect(() => { if (app.palette) { q = ''; at = 0; only = first(); } });
  const go = (f: () => void) => () => { app.palette = ''; f(); };
  const first = () => (app.palette === 'chats' || app.palette === 'files' ? app.palette : 'all');
  const low = $derived(q.trim().toLowerCase());
  // reading every chat again takes a moment, so it waits for a pause in the typing
  $effect(() => {
    const s = q.trim(); let off = false;
    if (!s) { hits = []; files = []; looking = false; return; }
    looking = true;
    const d = isHome(dir()) ? null : dir();
    const n = setTimeout(async () => {
      const [h, f] = await Promise.all([app.engine === 'ready' ? api.searchChats(s).catch(() => []) : [], d ? api.find(d, s).catch(() => []) : []]);
      if (!off) { hits = h; files = f; looking = false; }
    }, 160);
    return () => { off = true; clearTimeout(n); };
  });
  $effect(() => { if (app.engine === 'ready') api.library().then((l) => (kept = l)).catch(() => {}); });
  const place = (p?: string) => (p && !isHome(p) ? label(p) : '');
  const commands = $derived<Row[]>([
    { icon: 'pen', text: t('newChat'), act: newChat },
    { icon: 'folder', text: t('openFolder'), act: pickProject },
    { icon: 'layers', text: t('library'), act: () => (app.view = 'library') },
    { icon: 'folder', text: t('projects'), act: () => showProject('') },
    { icon: 'clock', text: t('tasks'), act: () => (app.view = 'tasks') },
    { icon: 'plug', text: t('skills'), act: () => openSkills() },
    { icon: 'ghost', text: t('tempNew'), act: () => { newChat(); app.draft.temp = true; } },
    ...(isHome(dir()) ? [] : (Object.keys(kinds) as Kind[])).map((k) => ({ icon: kinds[k][1], text: t(kinds[k][0]), act: () => openTab(k) })),
    ...(['general', 'services', 'permissions', 'skills', 'mcp', 'plugins', 'bring', 'agents', 'phone', 'usage', 'shortcuts', 'about'] as const).map((k) => ({ icon: 'gear', text: `${t('settings')}: ${t(k)}`, act: () => (app.settingsTab = k) })),
    ...every().map((k) => ({ icon: 'sun', text: `${t('theme')}: ${themeName(k)}`, act: () => saveSettings({ theme: k }) })),
  ].map((c, i) => ({ ...c, key: `c${c.text}${i}`, group: 'commands' as Word })));
  const rows = $derived.by(() => {
    const is = (s: string) => s.toLowerCase().includes(low), take = (g: string, l: Row[]) => (only === 'all' ? l.slice(0, low ? (g === 'chats' ? 12 : 5) : g === 'chats' ? 6 : g === 'commands' ? 8 : 0) : only === g ? l : []);
    // titles match at once; what was said inside the chats joins below them
    const named = app.sessions.filter((s) => is(s.title || t('newChat'))), ids = new Set(named.map((s) => s.id));
    const chats: Row[] = [
      ...named.map((s) => ({ key: s.id, group: 'chats' as Word, icon: 'chat', text: s.title || t('newChat'), side: place(app.chats[s.id]?.project), time: s.time.updated ?? s.time.created, act: () => openChat(s.id) })),
      ...(low ? hits : []).filter((h) => h.message || !ids.has(h.session)).map((h) => ({ key: `${h.session}${h.message}`, group: 'chats' as Word, icon: 'chat', text: h.title || t('newChat'), side: place(h.project), time: h.time, parts: h.message ? h.parts : undefined, act: () => (h.message ? openAt(h.session, h.message) : openChat(h.session)) })),
    ];
    const projects: Row[] = app.projects.filter((p) => !isHome(p.path) && is(`${label(p.path)} ${p.path}`)).map((p) => ({ key: `p${p.path}`, group: 'projects', icon: 'folder', text: label(p.path), act: () => showProject(p.path) }));
    const library: Row[] = kept.filter((i) => i.name && is(i.name)).slice(0, 60).map((i) => ({ key: i.id, group: 'library', icon: i.kind === 'image' ? 'image' : i.kind === 'page' ? 'globe' : 'file', text: i.name, side: place(i.project), time: i.time, act: () => (app.viewing = i) }));
    const inside: Row[] = files.map((f) => ({ key: `f${f}`, group: 'files', icon: 'file', text: f, act: () => openPath(f) }));
    return [...take('chats', chats), ...take('projects', projects), ...take('library', library), ...take('files', low ? inside : []), ...take('commands', commands.filter((c) => is(c.text)))].slice(0, 120);
  });
  $effect(() => { if (at >= rows.length) at = 0; });
  const enter = () => rows[at] && go(rows[at].act)();
  // someone faster than the search gets the first answer when it arrives
  let early = $state(false);
  $effect(() => { if (early && !looking) { early = false; enter(); } });
  function keys(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { at = (at + (e.key === 'ArrowDown' ? 1 : rows.length - 1)) % Math.max(rows.length, 1); e.preventDefault(); document.querySelectorAll('.pal .opt')[at]?.scrollIntoView({ block: 'nearest' }); }
    else if (e.key === 'Tab') { e.preventDefault(); const k = groups.findIndex((g) => g[0] === only); only = groups[(k + (e.shiftKey ? groups.length - 1 : 1)) % groups.length][0]; at = 0; }
    else if (e.key === 'Enter' && !e.isComposing) { e.preventDefault(); if (rows[at]) enter(); else early = looking; }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil top" transition:fade|global onclick={(e) => { if (e.target === e.currentTarget) app.palette = ''; }}>
  <div class="pal" transition:sheet|global role="dialog" aria-modal="true" aria-label={t('palette')}>
    <div class="ask"><Icon name={looking ? 'loader' : 'search'} size={16} />
      <!-- svelte-ignore a11y_autofocus -->
      <input dir="auto" autofocus placeholder={t('paletteNote')} aria-label={t('paletteNote')} bind:value={q} oninput={() => { at = 0; early = false; }} onkeydown={keys} /></div>
    <div class="tabs" {@attach glide()}>{#each groups as [k, w]}<button class:on={only === k} tabindex="-1" onclick={() => { only = k; at = 0; document.querySelector<HTMLInputElement>('.pal input')?.focus(); }}>{t(w)}</button>{/each}</div>
    <div class="list">{#each rows as x, i (x.key)}
      {#if only === 'all' && x.group !== rows[i - 1]?.group}<h3>{t(!low && x.group === 'chats' ? 'recent' : x.group)}</h3>{/if}
      <button class="opt" class:at={i === at} onpointermove={() => (at = i)} onclick={go(x.act)}><Icon name={x.icon} size={15} /><span class="grow"><span class="cut one" dir="auto">{x.text}</span>{#if x.parts}<span class="said" dir="auto">{#each x.parts as [s, m]}{#if m}<mark>{s}</mark>{:else}{s}{/if}{/each}</span>{/if}</span>{#if x.side}<span class="dim cut side" dir="auto">{x.side}</span>{/if}{#if x.time}<time class="dim">{ago(x.time)}</time>{/if}</button>
    {:else}<p class="dim none">{t(looking ? 'working' : 'noMatch')}</p>{/each}</div>
  </div>
</div>

<style>
  .top { place-items: start center; padding-top: 11vh; }
  .pal { width: min(680px, 100%); background: var(--panel); border: 1px solid var(--line2); border-radius: 10px; box-shadow: var(--shadow); overflow: hidden; }
  .ask { display: flex; align-items: center; gap: 10px; padding-inline: 16px; color: var(--text-3); }
  input { flex: 1; min-width: 0; background: none; border: 0; outline: 0; padding: 13px 0; font-size: 14px; color: var(--text); }
  .tabs { display: flex; gap: 2px; padding: 0 10px 8px; border-bottom: 1px solid var(--line); --g-round: 5px; --g-fill: var(--raise2); }
  .tabs button { height: 24px; padding-inline: 9px; border-radius: 5px; font-size: 12.5px; color: var(--text-3); }
  .tabs button:hover, .tabs .on { color: var(--text); }
  .list { max-height: 52vh; overflow: auto; padding: 4px; }
  h3 { font-size: 12px; color: var(--text-3); padding: 9px 12px 3px; }
  .opt { width: 100%; display: flex; align-items: center; gap: 10px; min-height: 32px; padding: 5px 12px; border-radius: 6px; text-align: start; color: var(--text-2); }
  .opt.at { background: var(--raise2); color: var(--text); }
  .one { display: block; }
  .said { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; font-size: 12.5px; color: var(--text-3); overflow-wrap: anywhere; }
  mark { background: none; color: var(--brand); font-weight: 600; }
  .side { max-width: 130px; }
  time { font-variant-numeric: tabular-nums; }
  .none { padding: 14px; }
</style>
