<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { words, type Word } from '../lib/i18n';
  import { held } from '../lib/keys';
  import { app, busy, chat, compare, confirm, dir, exportChat, flag, fork, goal, isHome, label, look, loop, mode, model, newChat, openPath, openSkills, openTab, pickModels, project, reload, renameChat, rewind, run, saveSettings, second, send, sendQueued, session, paint, setMode, showProject, stopPainting, undo, unpaint, sideAsk, stop, t, toast, windows } from '../lib/store.svelte';
  import { every, themeName } from '../lib/themes';
  import type { Job, Mode, Theme } from '../lib/types';
  import type { Listed } from '../lib/types';
  import { fold, pop } from '../lib/motion';
  import Gauge from './Gauge.svelte';
  import ModelPicker from './ModelPicker.svelte';

  let text = $state('');
  let files = $state<{ uri: string; name: string; mime: string }[]>([]);
  let area = $state<HTMLTextAreaElement>();
  let pick = $state<HTMLInputElement>();
  let menu = $state<'' | 'mode' | 'model' | 'clip'>('');
  $effect(() => { if (app.attached.length) { files.push(...app.attached.splice(0)); area?.focus(); } });
  let early = $state(false);
  /** The last message to this same chat is still on its way. */
  const taking = () => !!app.sent?.on && app.sent.chat === app.chat;
  // sent while the engine was still starting, or right after another: it goes as soon as it can
  $effect(() => { if (early && app.engine === 'ready' && (model() || text.startsWith('/')) && !taking()) { early = false; go(); } });
  let hints = $state<{ key: string; label: string; note: string; act: () => void; theme?: Theme }[]>([]);
  // walking through the themes shows each one; leaving without choosing brings the old one back
  let peeking = false;
  $effect(() => { const k = hints[at]?.theme; if (k) { peeking = true; look(k); } else if (peeking) { peeking = false; look(); } });
  $effect(() => { if (hints.length) document.querySelectorAll('.hints .opt')[at]?.scrollIntoView({ block: 'nearest' }); });
  onDestroy(() => { if (peeking) look(); });
  const brought = $derived(app.plugins.filter((p) => app.settings.plugins.some((x) => x.name === p.name && x.on)).flatMap((p) => p.commands.map((c) => ({ ...c, from: p.name }))));
  let at = $state(0);
  const modes = $derived((['plan', 'ask', 'edits', 'auto', 'bypass'] as Mode[]).filter((m) => m !== 'bypass' || app.settings.bypassEnabled));
  const pics: Record<Mode, string> = { plan: 'map', ask: 'shield', edits: 'pen', auto: 'bolt', bypass: 'warn' };
  const cost = $derived(session()?.cost ?? 0);
  const queue = $derived(app.chat ? (app.queue[app.chat] ?? []) : []);
  // text put here from somewhere else: a quote, a file, a log
  $effect(() => { const w = app.write; if (w) untrack(() => { app.write = ''; text = text.trim() ? `${text.trimEnd()}${w.startsWith('>') ? '\n\n' : ' '}${w}` : w; tick().then(() => { grow(); area?.focus(); area?.setSelectionRange(text.length, text.length); }); }); });

  let jobs = $state<Job[]>([]);
  // work a chat left running behind it, such as a dev server or a long test
  $effect(() => {
    const id = app.chat; app.running.length;
    jobs = [];
    if (!id || app.engine !== 'ready') return;
    const look = () => api.jobs(id).then((l) => { if (id === app.chat) jobs = l.filter((j) => j.status === 'running'); }).catch(() => {});
    look();
    const n = setInterval(look, 4000);
    return () => clearInterval(n);
  });
  const count = (x: number) => x.toLocaleString('en', { notation: x > 9999 ? 'compact' : 'standard', maximumFractionDigits: 1 });
  const lastReply = () => (app.messages[app.chat!] ?? []).filter((m) => m.type === 'assistant').map((m) => (m.content ?? []).map((p) => (p.type === 'text' ? p.text : '')).join('\n\n').trim()).filter(Boolean).pop() ?? '';
  const lastAsk = () => (app.messages[app.chat!] ?? []).filter((m) => m.type === 'user' && m.text?.trim()).pop();
  /** `10m do this`, `2h do that`, or only the request. */
  function repeat(s: string) { const m = /^(\d{1,4})\s*(m|min|h)\b\s*([\s\S]*)$/i.exec(s), what = (m ? m[3] : s).trim(); if (what) loop(what, Math.max(1, m ? Number(m[1]) * (/h/i.test(m[2]) ? 60 : 1) : 10)); }
  /** Commands that take words after them. */
  const typed: Record<string, (s: string) => unknown> = {
    goal, btw: sideAsk, loop: repeat, skills: (s) => openSkills(s),
    rename: (s) => app.chat && run(async () => { await api.rename(app.chat!, s); const x = session(); if (x) x.title = s; }),
    remember: async (s) => { if (!isHome(app.project) && (await run(() => api.remember(dir()!, s).then(() => true)))) toast(t('remembered')); },
  };
  async function asked(title: string, input: string, yes: string, then: (v: string) => unknown) { const v = await confirm({ title, input, yes }); if (v?.trim()) await then(v.trim()); area?.focus(); }
  async function many() {
    const s = text.trim();
    if (!s) { toast(t('compareFirst')); return; }
    const m = await pickModels(t('compareTitle'), true);
    if (!m || m.length < 2) return;
    const keep = files;
    text = ''; files = []; tick().then(grow);
    if (!(await compare(s, keep, m))) { text = s; files = keep; }
  }
  export function put(s: string) { text = s; area?.focus(); tick().then(grow); }
  function grow() { if (area) { area.style.height = 'auto'; area.style.height = `${Math.min(area.scrollHeight, 260)}px`; } }
  $effect(() => { app.chat; app.project; area?.focus(); });

  function word() { const before = text.slice(0, area?.selectionStart ?? text.length); return /(^|\s)([@/])([^\s]*)$/.exec(before); }
  function swap(s: string) { const end = area?.selectionStart ?? text.length, m = word()!; const start = end - m[3].length - 1; text = text.slice(0, start) + s + text.slice(end); hints = []; tick().then(() => { grow(); area?.focus(); area?.setSelectionRange(start + s.length, start + s.length); }); }
  let turn = 0;
  async function hint() {
    grow();
    const m = word(), mine = ++turn, looks = /^\/theme\s+(.*)$/.exec(text);
    at = 0;
    if (looks) {
      const q = looks[1].trim().toLowerCase();
      const said = looks[1].trim();
      hints = every().filter((k) => `${k} ${k in words ? words[k as Word].join(' ') : themeName(k)}`.toLowerCase().includes(q)).map((k) => ({ key: k, theme: k as Theme | undefined, label: themeName(k), note: k === app.settings.theme ? t('nowOn') : '', act: () => { saveSettings({ theme: k }); text = ''; hints = []; tick().then(grow); } }));
      // a word that names a theme picks it; anything else is a description for the model
      hints.unshift({ key: 'ai', label: t('designIt'), note: said || t('designHint'), act: () => (said ? design(said) : area?.focus()) });
      const on = hints.findIndex((h) => h.key === app.settings.theme);
      at = on > 0 ? on : hints.length > 1 ? 1 : 0;
      return;
    }
    const shop = /^\/skills\s+(.*)$/.exec(text);
    if (shop) {
      const q = shop[1].trim(), low = q.toLowerCase();
      const here = app.skills.filter((k) => k.name.toLowerCase().includes(low)).slice(0, 5).map((k) => ({ key: `have ${k.name}`, label: `/${k.name}`, note: k.description || t('cmdSkill'), act: () => { hints = []; put(`/${k.name} `); } }));
      const all = { key: 'shop', label: 'skills.sh', note: q || t('browseSkills'), act: () => { text = ''; hints = []; openSkills(q); } };
      hints = [all, ...here];
      if (q.length < 2) return;
      await new Promise((ok) => setTimeout(ok, 260));
      if (mine !== turn) return;
      const found = await api.shopSearch(q).then((x) => x.skills).catch(() => [] as Listed[]);
      if (mine === turn) hints = [all, ...here, ...found.slice(0, 12).map((k) => ({ key: `${k.source}/${k.slug}`, label: k.name, note: `${k.source}  ${count(k.installs)}`, act: () => { text = ''; hints = []; openSkills(q, k); } }))];
      return;
    }
    if (!m) { hints = []; return; }
    if (m[2] === '@') {
      if (!dir()) return;
      const found = await api.find(dir()!, m[3], true).catch(() => []);
      if (mine === turn) hints = found.slice(0, 9).map((f) => ({ key: f, label: f, note: '', act: () => swap(`@${f} `) }));
      return;
    }
    if (text.trimStart() !== text || text.indexOf('/') !== 0) { hints = []; return; }
    const clear = (f: () => void) => () => { text = ''; hints = []; f(); tick().then(grow); };
    const page = (k: string) => clear(() => (app.settingsTab = k));
    // a saved request, put in the box so the person can add to it before sending
    const ready = (key: string, note: Word, what: Word) => [{ key, note: t(note), act: () => { hints = []; put(t(what)); } }];
    const all = [
      { key: 'new', note: t('cmdNew'), act: clear(newChat) },
      { key: 'clear', note: t('cmdNew'), act: clear(newChat) },
      { key: 'temp', note: t('tempNew'), act: clear(() => { newChat(); app.draft.temp = true; }) },
      ...(app.chat ? [{ key: 'compact', note: t('cmdCompact'), act: clear(() => run(() => api.compact(app.chat!))) }] : []),
      { key: 'btw', note: t('cmdAside'), act: clear(() => openTab('aside')) },
      { key: 'loop', note: t('cmdLoop'), act: clear(() => asked(t('loopTitle'), t('loopInput'), t('start'), repeat)) },
      { key: 'goal', note: t('cmdGoal'), act: clear(() => asked(t('goalTitle'), t('goalInput'), t('start'), goal)) },
      ...(app.chat ? [
        { key: 'second', note: t('cmdSecond'), act: clear(() => second(app.chat!)) },
        { key: 'export', note: t('cmdExport'), act: clear(() => exportChat(app.chat!)) },
        { key: 'copy', note: t('cmdCopy'), act: clear(() => { const s = lastReply(); if (s) { navigator.clipboard.writeText(s); toast(t('copied')); } else toast(t('errEmpty')); }) },
        { key: 'rename', note: t('rename'), act: clear(() => renameChat(app.chat!)) },
        { key: 'fork', note: t('cmdFork'), act: clear(() => fork(app.chat!, null)) },
        ...(busy() ? [] : [
          { key: 'rewind', note: t('cmdRewind'), act: clear(() => { const m = lastAsk(); if (m) rewind(app.chat!, m.id); }) },
          { key: 'undo', note: t('cmdUndo'), act: clear(() => { const p = (app.points[app.chat!] ?? []).filter((x) => !x.undone && x.changes.length).pop(); if (p) undo(app.chat!, p.id, null); else toast(t('noChanges')); }) },
        ]),
        { key: 'find', note: t('findHere'), act: clear(() => (app.finding = true)) },
        { key: 'context', note: t('contextUsed'), act: clear(() => (app.contextOpen = true)) },
        { key: 'pin', note: t(chat()?.pin ? 'unpin' : 'pin'), act: clear(() => flag(app.chat!, { pin: !chat()?.pin })) },
        { key: 'archive', note: t('archive'), act: clear(() => flag(app.chat!, { archived: true })) },
        ...ready('recap', 'cmdRecap', 'recapText'),
      ] : []),
      ...(isHome(app.project) ? [] : [
        { key: 'diff', note: t('changes'), act: clear(() => openTab('changes')) }, { key: 'files', note: t('files'), act: clear(() => openTab('files')) }, { key: 'terminal', note: t('terminal'), act: clear(() => openTab('terminal')) },
        { key: 'browser', note: t('browser'), act: clear(() => openTab('preview')) }, { key: 'git', note: t('cmdGit'), act: clear(() => openTab('git')) }, { key: 'commit', note: t('commit'), act: clear(() => openTab('git')) }, { key: 'pr', note: t('pr'), act: clear(() => openTab('git')) },
        { key: 'memory', note: t('cmdMemory'), act: clear(() => openPath('AGENTS.md')) },
        { key: 'add-dir', note: t('addFolder'), act: clear(async () => { await run(() => api.addFolder(app.project!)); await reload(); }) },
        ...ready('code-review', 'cmdCodeReview', 'codeReviewText'), ...ready('simplify', 'cmdSimplify', 'simplifyText'), ...ready('verify', 'cmdVerify', 'verifyText'), ...ready('run', 'cmdRun', 'runText'), ...ready('debug', 'cmdDebug', 'debugText'),
      ]),
      ...(isHome(app.project) ? [] : [{ key: 'remember', note: t('cmdRemember'), act: clear(() => asked(t('cmdRemember'), t('rememberInput'), t('save'), async (v) => { if (await run(() => api.remember(dir()!, v).then(() => true))) toast(t('remembered')); })) }]),
      { key: 'research', note: t('cmdResearch'), act: () => { hints = []; put(t('researchText')); } },
      { key: 'security', note: t('cmdSecurity'), act: () => { hints = []; put(t('securityText')); } },
      { key: 'schedule', note: t('tasks'), act: clear(() => (app.view = 'tasks')) },
      { key: 'plan', note: t('cmdPlan'), act: clear(() => setMode('plan')) },
      { key: 'init', note: t('cmdInit'), act: () => { hints = []; put(t('initText')); } },
      { key: 'review', note: t('cmdReview'), act: () => { hints = []; put(t('reviewText')); } },
      { key: 'search', note: t('search'), act: clear(() => (app.palette = 'all')) },
      { key: 'library', note: t('library'), act: clear(() => (app.view = 'library')) },
      { key: 'projects', note: t('projects'), act: clear(() => showProject('')) },
      { key: 'theme', note: t('cmdTheme'), act: () => { text = '/theme '; tick().then(() => { area?.focus(); hint(); }); } },
      { key: 'model', note: t('cmdModel'), act: clear(() => (menu = 'model')) },
      { key: 'effort', note: t('effort'), act: clear(() => (menu = 'model')) },
      { key: 'skills', note: t('browseSkills'), act: () => { text = '/skills '; tick().then(() => { area?.focus(); hint(); }); } },
      { key: 'permissions', note: t('permissions'), act: page('permissions') }, { key: 'usage', note: t('usage'), act: page('usage') }, { key: 'agents', note: t('agents'), act: page('agents') }, { key: 'hooks', note: t('hooks'), act: page('agents') },
      { key: 'output-style', note: t('styleSet'), act: page('general') }, { key: 'import', note: t('bring'), act: page('bring') }, { key: 'doctor', note: t('doctor'), act: page('doctor') }, { key: 'keybindings', note: t('shortcuts'), act: page('shortcuts') },
      { key: 'settings', note: t('settings'), act: page('general') }, { key: 'help', note: t('shortcuts'), act: clear(() => (app.sheet = true)) },
      { key: 'mcp', note: t('mcp'), act: page('mcp') },
      { key: 'plugins', note: t('plugins'), act: page('plugins') },
      ...app.settings.commands.map((c) => ({ key: c.name, note: c.text, act: () => { hints = []; put(c.text); } })),
      ...brought.map((c) => ({ key: c.name, note: `${t('fromPlugin')} ${c.from}`, act: () => swap(`/${c.name} `) })),
      ...app.skills.map((s) => ({ key: s.name, note: s.description || t('cmdSkill'), act: () => swap(`/${s.name} `) })),
    ];
    hints = all.filter((c) => c.key.toLowerCase().includes(m[3].toLowerCase())).filter((c, i, l) => l.findIndex((x) => x.key === c.key) === i).sort((a, b) => Number(b.key.startsWith(m[3])) - Number(a.key.startsWith(m[3]))).slice(0, 40).map((c) => ({ ...c, label: `/${c.key}` }));
  }
  async function add(list: FileList | File[] | null | undefined) {
    // emptying the file box empties its list too, so it is copied first
    for (const f of [...(list || [])]) {
      if (f.size > 10 * 1024 * 1024) { toast(t('fileTooBig'), true); continue; }
      const uri = await new Promise<string>((ok, no) => { const r = new FileReader(); r.onload = () => ok(String(r.result)); r.onerror = no; r.readAsDataURL(f); });
      files.push({ uri: f.type ? uri : uri.replace(/^data:[^;,]*/, 'data:text/plain'), name: f.name || 'image.png', mime: f.type || 'text/plain' });
    }
  }
  function paste(e: ClipboardEvent) {
    const d = e.clipboardData, s = d?.getData('text/plain') ?? '';
    if (d?.files.length) { e.preventDefault(); add(d.files); }
    // a very long text would bury the request, so it goes along as a file
    else if (s.length > 20_000) { e.preventDefault(); add([new File([s], `pasted-${files.length + 1}.txt`, { type: 'text/plain' })]); }
  }
  async function design(s: string) {
    if (app.engine !== 'ready' || app.painting) return;
    if (!model()) { menu = 'model'; return; }
    text = ''; hints = []; tick().then(grow);
    if (!(await paint(s)) && !text) { text = `/theme ${s}`; tick().then(grow); }
  }
  async function go(other = false) {
    const s = text.trim();
    if ((!s && !files.length && !app.remarks.length)) return;
    if (/^\/theme$/.test(s)) { text = '/theme '; hint(); return; }
    const look = /^\/theme\s+([\s\S]+)$/.exec(s);
    if (look) { design(look[1]); return; }
    const cmd = /^\/([a-z-]+)\s+([\s\S]+)$/.exec(s);
    if (cmd && Object.hasOwn(typed, cmd[1]) && !app.skills.some((k) => k.name === cmd[1])) { if (app.engine !== 'ready') { early = true; return; } text = ''; hints = []; tick().then(grow); typed[cmd[1]](cmd[2].trim()); return; }
    if (app.engine !== 'ready' || taking()) { early = true; return; }
    if (!model()) { menu = 'model'; return; }
    const skill = app.skills.find((k) => s.startsWith(`/${k.name}`) && !/\S/.test(s[k.name.length + 1] ?? ' '));
    // a plugin's command is a saved request with a place for what the person adds
    const c = skill ? undefined : brought.find((x) => s.startsWith(`/${x.name}`) && !/\S/.test(s[x.name.length + 1] ?? ' ')), rest = c ? s.slice(c.name.length + 1).trim() : '';
    const whole = !c ? s : c.text.includes('$ARGUMENTS') ? c.text.replaceAll('$ARGUMENTS', () => rest) : `${c.text}\n\n${rest}`.trim();
    const keep = { text, files }, wait = busy() && (app.settings.during === 'queue') !== other;
    text = ''; files = []; hints = [];
    tick().then(grow);
    const sent = await send(whole, keep.files, skill ? [{ id: skill.id }] : [], wait);
    if (!sent && !text) { text = keep.text; files = keep.files; tick().then(grow); }
    area?.focus();
  }
  function keys(e: KeyboardEvent) {
    if (hints.length) {
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { at = (at + (e.key === 'ArrowDown' ? 1 : hints.length - 1)) % hints.length; e.preventDefault(); return; }
      if (e.key === 'Enter' || (e.key === 'Tab' && !e.shiftKey)) { hints[at].act(); e.preventDefault(); return; }
      if (e.key === 'Escape') { hints = []; e.stopPropagation(); return; }
    }
    if (e.key === 'Enter' && !e.isComposing) {
      const ctrl = app.settings.sendKey === 'ctrl';
      if (ctrl ? held(e) : !e.shiftKey) { e.preventDefault(); go(ctrl ? e.shiftKey : held(e)); }
    }
    else if (e.key === 'Tab' && !e.shiftKey && !text && app.chat && app.ideas[app.chat]?.length && !busy()) { e.preventDefault(); put(app.ideas[app.chat][0]); }
    else if (e.key === 'ArrowUp' && !text && app.chat) { const s = lastAsk()?.text; if (s) { e.preventDefault(); put(s); } }
  }
</script>

<svelte:window onclick={() => (menu = '')} onkeydown={(e) => { if (e.key === 'Escape') menu = ''; }} />
<div class="dock" data-mode={mode()}>
  {#if hints.length}
    <div class="menu hints" role="listbox" transition:pop={{ from: 8 }}>
      {#each hints as h, i (h.key)}<button class="opt" class:at={i === at} role="option" aria-selected={i === at} onpointermove={() => { at = i; }} onclick={h.act}>{#if h.theme}<span class="swatch" data-theme={h.theme === 'system' ? null : h.theme}><i style:background="var(--panel)"></i><i style:background="var(--solid)"></i><i style:background="var(--s-str)"></i></span><span>{h.label}</span>{:else if h.key === 'ai'}<Icon name="spark" size={15} /><span>{h.label}</span>{:else}<span class="mono">{h.label}</span>{/if}<span class="dim cut grow" dir="auto">{h.note}</span></button>{/each}
    </div>
  {/if}
  {#if app.painting}<div class="strip" role="status" transition:fold><Icon name="loader" size={14} /><span class="grow cut" dir="auto">{t('designing')} {app.painting}</span><button class="btn sm flat" onclick={stopPainting}>{t('cancel')}</button></div>
  {:else if app.painted}<div class="strip painted" role="status" transition:fold><Icon name="spark" size={14} /><span class="grow cut" dir="auto"><b>{themeName(app.painted.id)}</b> <span class="dim">{t('designMore')}</span></span><button class="btn sm flat" onclick={() => { text = '/theme '; tick().then(() => { grow(); area?.focus(); }); }}>{t('adjust')}</button><button class="btn sm flat" onclick={unpaint}>{t('takeBack')}</button><button class="ibtn" aria-label={t('close')} onclick={() => (app.painted = null)}><Icon name="x" size={14} /></button></div>{/if}
  {#if app.chat && app.goals[app.chat]}<div class="strip" transition:fold><Icon name="flag" size={14} /><span class="grow cut" dir="auto">{t('goalOn')} {app.goals[app.chat].round}: {app.goals[app.chat].text}</span><button class="btn sm flat" onclick={() => delete app.goals[app.chat!]}>{t('goalOff')}</button></div>{/if}
  {#if app.chat && app.loops[app.chat]}<div class="strip" transition:fold><Icon name="refresh" size={14} /><span class="grow cut" dir="auto">{t('every')} {app.loops[app.chat].minutes} {t('minutes')}: {app.loops[app.chat].text}</span><button class="btn sm flat" onclick={() => delete app.loops[app.chat!]}>{t('stop')}</button></div>{/if}
  {#each queue as q (q.id)}<div class="strip wait" transition:fold><Icon name="clock" size={14} /><span class="grow cut" dir="auto">{q.text}</span><button class="btn sm flat" onclick={() => sendQueued(app.chat!, q.id)}>{t('sendNow')}</button><button class="ibtn" title={t('edit')} aria-label={t('edit')} onclick={() => { app.queue[app.chat!] = queue.filter((x) => x !== q); files = [...files, ...q.files]; put(q.text); }}><Icon name="pen" size={13} /></button><button class="ibtn" title={t('remove')} aria-label={t('remove')} onclick={() => (app.queue[app.chat!] = queue.filter((x) => x !== q))}><Icon name="x" size={13} /></button></div>{/each}
  {#each jobs as j (j.id)}<div class="strip" transition:fold><Icon name="loader" size={14} /><button class="grow cut mono job" dir="ltr" title={t('jobs')} onclick={() => openTab('jobs')}>{j.command || j.title || j.kind}</button><button class="btn sm flat" onclick={async () => { await run(() => api.jobStop(j.id)); jobs = jobs.filter((x) => x !== j); }}>{t('stop')}</button></div>{/each}
  {#if app.chat && app.ideas[app.chat] && !busy() && !text}<div class="ideas">{#each app.ideas[app.chat] as i}<button class="btn sm" dir="auto" onclick={() => put(i)}>{i}</button>{/each}</div>{/if}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="box" ondragover={(e) => e.preventDefault()} ondrop={(e) => { e.preventDefault(); add(e.dataTransfer?.files); }}>
    {#if files.length}
      <div class="row files">{#each files as f, i}<span class="chip">{#if f.mime.startsWith('image/')}<img src={f.uri} alt="" />{:else}<Icon name="file" size={14} />{/if}<span class="cut">{f.name}</span><button aria-label={t('remove')} onclick={() => files.splice(i, 1)}><Icon name="x" size={13} /></button></span>{/each}</div>
    {/if}
    {#if app.remarks.length}<div class="row files">{#each app.remarks as r, i}<span class="chip" title={r.text}><Icon name="chat" size={13} /><span class="mono cut">{r.path.split('/').pop()}:{r.line}</span><button aria-label={t('remove')} onclick={() => app.remarks.splice(i, 1)}><Icon name="x" size={13} /></button></span>{/each}</div>{/if}
    <textarea id="box" rows="1" dir="auto" bind:this={area} bind:value={text} oninput={hint} onkeydown={keys} onpaste={paste} placeholder={t(busy() ? 'placeholderBusy' : 'placeholder')} aria-label={t('placeholder')}></textarea>
    <div class="row tools">
      <div class="hold"><button class="ibtn" title={t('attach')} aria-label={t('attach')} aria-expanded={menu === 'clip'} onclick={(e) => { e.stopPropagation(); menu = menu === 'clip' ? '' : 'clip'; }}><Icon name="clip" /></button>
        {#if menu === 'clip'}<div class="menu up clip" transition:pop={{ from: 8 }}><button onclick={() => pick?.click()}><Icon name="upload" size={14} />{t('fromComputer')}</button><button onclick={() => (app.choosing = true)}><Icon name="layers" size={14} />{t('fromLibrary')}</button></div>{/if}</div>
      <input type="file" multiple hidden bind:this={pick} onchange={() => { add(pick?.files); pick!.value = ''; }} />
      {#if windows()}<button class="ibtn" title={t('dictate')} aria-label={t('dictate')} onclick={() => { area?.focus(); run(api.dictate); }}><Icon name="mic" /></button>{/if}
      <div class="hold">
        <button class="btn flat sm mode" aria-label={t('mode')} title="{t('mode')} (Shift+Tab)" aria-expanded={menu === 'mode'} onclick={(e) => { e.stopPropagation(); menu = menu === 'mode' ? '' : 'mode'; }}><Icon name={pics[mode()]} size={14} />{t(mode() as Word)}</button>
        {#if menu === 'mode'}
          <div class="menu up" transition:pop={{ from: 8 }}>{#each modes as m}<button data-mode={m} onclick={() => setMode(m)}><span class="tint"><Icon name={pics[m]} /></span><span class="grow"><b>{t(m as Word)}</b><span class="dim note">{t(`${m}Note` as Word)}</span></span>{#if m === mode()}<Icon name="check" size={14} />{/if}</button>{/each}</div>
        {/if}
      </div>
      <ModelPicker bind:open={() => menu === 'model', (v) => (menu = v ? 'model' : '')} />
      <span class="grow"></span>
      {#if busy() && app.live && jobs.length === 0}<button class="ibtn" title={t('toBackground')} aria-label={t('toBackground')} onclick={() => run(() => api.background(app.chat!))}><Icon name="layers" size={15} /></button>{/if}
      {#if busy() && !text.trim()}<button class="orb busy" title="{t('stop')} (Esc)" aria-label={t('stop')} onclick={stop}><Icon name="stop" size={14} /></button>
      {:else}<button class="orb" class:busy={busy()} disabled={(!text.trim() && !files.length && !app.remarks.length) || early} title={t(busy() ? (app.settings.during === 'queue' ? 'duringQueue' : 'duringSteer') : 'send')} aria-label={t('send')} onclick={() => go()}><Icon name="send" size={15} /></button>{/if}
    </div>
  </div>
  <div class="row under">
    <span class="dim row"><Icon name={isHome(app.project) ? 'chat' : 'folder'} size={13} /><span class="cut" dir="auto">{app.project ? label(app.project) : ''}</span></span>
    {#if !app.chat && project()?.trusted && !isHome(app.project)}<button class="btn flat sm" class:picked={app.draft.separate} aria-pressed={app.draft.separate} title={t('separateNote')} onclick={() => (app.draft.separate = !app.draft.separate)}><Icon name={app.draft.separate ? 'check' : 'branch'} size={13} />{t('separate')}</button>{/if}
    {#if !app.chat && project()?.trusted}<button class="btn flat sm" title={t('compareNote')} onclick={many}><Icon name="rows" size={13} />{t('compare')}</button>{/if}
    {#if !app.chat}<button class="btn flat sm" class:picked={app.draft.temp} aria-pressed={app.draft.temp} title={t('tempNote')} onclick={() => (app.draft.temp = !app.draft.temp)}><Icon name={app.draft.temp ? 'check' : 'ghost'} size={13} />{t('temp')}</button>{/if}
    <span class="grow"></span>
    <Gauge />
    {#if cost > 0}<span class="dim num" title={t('cost')}>${cost < 0.1 ? cost.toFixed(4) : cost.toFixed(2)}</span>{/if}
  </div>
</div>

<style>
.dock { position: relative; width: min(780px, 100%); margin-inline: auto; padding: 0 24px 8px; flex: none; }
  .dock, [data-mode='ask'] { --tint: var(--m-ask); }
  .dock[data-mode='plan'], [data-mode='plan'] { --tint: var(--m-plan); }
  .dock[data-mode='edits'], [data-mode='edits'] { --tint: var(--m-edits); }
  .dock[data-mode='auto'], [data-mode='auto'] { --tint: var(--m-auto); }
  .dock[data-mode='bypass'], [data-mode='bypass'] { --tint: var(--m-bypass); }
  .box { background: var(--raise); border: 1px solid var(--line2); border-radius: 10px; padding: 4px 6px 6px; transition: border-color 0.15s; }
  .box:focus-within { border-color: var(--text-3); }
  .dock[data-mode='bypass'] .box { border-color: var(--m-bypass); }
  textarea { display: block; width: 100%; background: none; border: 0; outline: 0; resize: none; padding: 8px 8px 10px; line-height: 1.55; font-size: 14px; user-select: text; min-height: 58px; }
  .tools { gap: 2px; }
  .under { height: 30px; gap: 4px; padding-inline: 8px 6px; }
  .under > .dim { gap: 6px; max-width: 220px; margin-inline-end: 6px; }
  .under .btn { font-size: 12px; height: 24px; }
  .strip { display: flex; align-items: center; gap: 9px; height: 32px; padding-inline: 10px 4px; margin-bottom: 6px; border: 1px solid var(--line); border-radius: 7px; color: var(--text-2); }
  .strip :global(svg) { flex: none; }
  .ideas { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
  .ideas .btn { max-width: 100%; overflow: hidden; text-overflow: ellipsis; background: none; border: 1px solid var(--line2); font-weight: 400; color: var(--text-2); }
  .ideas .btn:hover { background: var(--raise2); color: var(--text); }
  .job { text-align: left; }
  .job:hover { color: var(--text); text-decoration: underline; }
  .mode, .mode:hover:not(:disabled) { color: var(--tint); }
  .picked, .picked:hover:not(:disabled) { color: var(--text); background: var(--raise2); }
  .num { display: inline-flex; align-items: center; gap: 6px; font-variant-numeric: tabular-nums; padding-inline: 5px; font-size: 12px; }
  .hold { position: relative; }
  .menu.up { bottom: 32px; inset-inline-start: 0; width: 330px; }
  .menu.up.clip { width: 190px; }
  .menu b { font-weight: 600; display: block; }
  .note { display: block; font-size: 12px; line-height: 1.45; }
  .tint { color: var(--tint); display: inline-flex; }
  .hints { bottom: calc(100% + 4px); inset-inline: 24px; max-height: min(340px, 50vh); overflow: auto; }
  .swatch { display: inline-flex; border: 1px solid var(--line2); border-radius: 4px; overflow: hidden; flex: none; }
  .swatch i { width: 11px; height: 14px; }
  .files { flex-wrap: wrap; padding: 6px 6px 0; }
  .chip { display: inline-flex; align-items: center; gap: 7px; background: var(--raise2); border-radius: 5px; padding: 3px 7px; max-width: 220px; font-size: 12.5px; }
  .chip img { width: 24px; height: 24px; object-fit: cover; border-radius: 4px; }
  .orb { width: 28px; height: 28px; margin-inline-start: 6px; border-radius: 7px; background: var(--solid); color: var(--on-solid); display: grid; place-items: center; flex: none; transition: background 0.12s, color 0.12s; }
  .orb:not(:disabled):hover { opacity: 0.88; }
  .orb:disabled { opacity: 1; background: var(--raise2); color: var(--text-3); }
</style>
