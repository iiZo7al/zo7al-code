<script lang="ts">
  import { tick } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { fold, pop } from '../lib/motion';
  import { app, busy, confirm, menuFor, openPath, run, saveSettings, say, t, undo } from '../lib/store.svelte';
  import { ago } from '../lib/time';
  import type { Change } from '../lib/types';
  import { differ } from './editor';
  let { dir }: { dir: string } = $props();
  const list = $derived((app.chat ? app.points[app.chat] || [] : []).filter((p) => p.changes.length).slice().reverse());
  const ask = (m: string) => app.messages[app.chat!]?.find((x) => x.id === m)?.text ?? '';
  // what is compared: a request of this chat, or something Git knows. A request is the point's id.
  let pick = $state(''), commits = $state<[string, string, number][]>([]), branch = $state(''), menu = $state<'' | 'scope' | 'files' | 'more'>('');
  // a request picked in another chat is not one of this chat
  const here = (s: string) => list.some((p) => p.id === s) || (!!branch && (s === 'work' || s === 'branch' || commits.some((c) => c[0] === s)));
  const scope = $derived([app.panel.point, pick].find((s) => s && here(s)) || list[0]?.id || (branch ? 'work' : ''));
  const point = $derived(list.find((p) => p.id === scope));
  let git = $state<Change[] | null>(null), error = $state('');
  $effect(() => { app.running.length; api.git(dir).then((s) => { branch = s.repo ? s.branch || 'HEAD' : ''; if (s.repo) api.commits(dir).then((c) => (commits = c)).catch(() => {}); }).catch(() => (branch = '')); });
  $effect(() => {
    const s = scope; app.running.length;
    if (!s || point) { git = null; error = ''; return; }
    let off = false;
    api.gitChanges(dir, s).then((c) => { if (!off) { git = c; error = ''; } }).catch((e) => { if (!off) { git = []; error = say(e); } });
    return () => { off = true; };
  });
  const changes = $derived(point ? point.changes : (git ?? []));
  const title = $derived(point ? ask(point.message).slice(0, 60) || new Date(point.time).toLocaleTimeString() : scope === 'work' ? t('scopeWork') : scope === 'branch' ? t('scopeBranch') : commits.find((c) => c[0] === scope)?.[1] ?? '');
  const choose = (s: string) => { pick = s; app.panel.point = ''; app.panel.file = ''; menu = ''; };
  // every changed file is on one page; a long list opens only its first files
  let set = $state<Record<string, boolean>>({}), seen = $state<Record<string, boolean>>({});
  const key = (path: string) => `${scope} ${path}`;
  const open = (path: string, i: number) => set[key(path)] ?? i < 6;
  const gone = (path: string) => !!point && (point.undone || point.rejected.includes(path));
  const sum = (k: 'added' | 'removed') => changes.reduce((n, c) => n + c[k], 0);
  const every = (on: boolean) => { changes.forEach((c) => (set[key(c.path)] = on)); menu = ''; };
  let page = $state<HTMLElement>();
  $effect(() => {
    const path = app.panel.file;
    if (!path || !changes.length) return;
    set[key(path)] = true;
    tick().then(() => page?.querySelector(`[data-path="${CSS.escape(path)}"]`)?.scrollIntoView({ block: 'start' }));
  });
  async function remark(path: string, line: number, code: string) {
    const text = await confirm({ title: `${path}:${line}`, input: t('remark'), yes: t('add') });
    if (text?.trim()) app.remarks.push({ path, line, code, text: text.trim() });
  }
  const diff = (from: string, path: string, split: boolean, noSpaces: boolean) => (node: HTMLElement) => {
    let view: { destroy(): void } | undefined, off = false;
    (point ? api.pair(app.chat!, from, path) : api.gitPair(dir, from, path)).then(([before, after]) => { if (!off) view = differ(node, { path, before, after, split, noSpaces, onpick: (l, c) => remark(path, l, c) }); }).catch((e) => { if (!off) { node.textContent = say(e); node.classList.add('poor'); } });
    return () => { off = true; view?.destroy(); };
  };
  const flip = (e: MouseEvent, m: typeof menu) => { e.stopPropagation(); menu = menu === m ? '' : m; };
</script>

<svelte:window onclick={() => (menu = '')} />
{#if !scope}<div class="empty dim"><Icon name="plusminus" size={22} /><p>{t('noChanges')}</p><p>{t('skipNote')}</p></div>
{:else}
  <div class="wrap">
    <div class="row top">
      <div class="hold grow"><button class="scope" aria-label={t('compareWith')} aria-expanded={menu === 'scope'} onclick={(e) => flip(e, 'scope')}>{#if branch && !point}<span class="mono dim">{branch}</span>{/if}<b class="cut" dir="auto">{title}</b><Icon name="chevdown" size={13} /></button>
        {#if menu === 'scope'}<div class="menu wide" transition:pop>
          {#if list.length}<h4>{t('requests')}</h4>{#each list.slice(0, 12) as p}<button onclick={() => choose(p.id)}><span class="grow cut" dir="auto">{ask(p.message) || new Date(p.time).toLocaleTimeString()}</span><time class="dim">{ago(p.time)}</time>{#if p.id === scope}<Icon name="check" size={13} />{/if}</button>{/each}{/if}
          {#if branch}<h4>{t('git')}</h4>{#each [['work', 'scopeWork'], ['branch', 'scopeBranch']] as const as [k, w]}<button onclick={() => choose(k)}><span class="grow">{t(w)}</span>{#if k === scope}<Icon name="check" size={13} />{/if}</button>{/each}
            {#if commits.length}<h4>{t('commits')}</h4>{#each commits.slice(0, 20) as [h, s, at]}<button onclick={() => choose(h)}><span class="mono dim">{h}</span><span class="grow cut" dir="auto">{s}</span><time class="dim">{ago(at * 1000)}</time>{#if h === scope}<Icon name="check" size={13} />{/if}</button>{/each}{/if}{/if}
        </div>{/if}</div>
      <span class="mono good">+{sum('added')}</span><span class="mono poor">-{sum('removed')}</span>
      {#if point && !point.undone}<button class="btn sm flat" disabled={busy()} onclick={() => undo(app.chat!, point.id, null)}><Icon name="undo" size={13} />{t('undoAll')}</button>{/if}
      <div class="hold"><button class="ibtn" title={t('files')} aria-label={t('files')} aria-expanded={menu === 'files'} onclick={(e) => flip(e, 'files')}><Icon name="list" size={15} /></button>{#if menu === 'files'}<div class="menu end wide ltr" transition:pop>{#each changes as c}<button onclick={() => { app.panel.file = ''; tick().then(() => (app.panel.file = c.path)); }}><i class={c.kind}></i><span class="mono cut grow">{c.path}</span><span class="mono good">+{c.added}</span><span class="mono poor">-{c.removed}</span></button>{/each}</div>{/if}</div>
      <div class="hold"><button class="ibtn" title={t('moreOptions')} aria-label={t('moreOptions')} aria-expanded={menu === 'more'} onclick={(e) => flip(e, 'more')}><Icon name="dots" size={15} /></button>{#if menu === 'more'}<div class="menu end" transition:pop>
        <button aria-pressed={app.settings.split} onclick={() => saveSettings({ split: !app.settings.split })}><span class="grow">{t('splitView')}</span>{#if app.settings.split}<Icon name="check" size={13} />{/if}</button>
        <button aria-pressed={app.settings.noSpaces} onclick={() => saveSettings({ noSpaces: !app.settings.noSpaces })}><span class="grow">{t('hideSpaces')}</span>{#if app.settings.noSpaces}<Icon name="check" size={13} />{/if}</button>
        <button onclick={() => every(true)}>{t('openAll')}</button><button onclick={() => every(false)}>{t('closeAll')}</button></div>{/if}</div>
    </div>
    <div class="page" bind:this={page}>
      {#if error}<p class="pad poor">{error}</p>{:else if git && !git.length && !point}<p class="pad dim">{t(scope === 'work' ? 'clean' : 'errEmpty')}</p>{/if}
      {#key scope}{#each changes as c, i (c.path)}
        <section data-path={c.path}>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="head" oncontextmenu={(e) => menuFor(e, c.path)}>
            <button class="grow row" aria-expanded={open(c.path, i)} onclick={() => (set[key(c.path)] = !open(c.path, i))}><span class="chev" class:shut={!open(c.path, i)}><Icon name="chevdown" size={13} /></span><i class={c.kind}></i><span class="mono cut" class:gone={gone(c.path)} title={c.path}>{c.path}</span><span class="mono good">+{c.added}</span><span class="mono poor">-{c.removed}</span></button>
            <button class="ibtn" title={t('seen')} aria-label="{t('seen')} {c.path}" aria-pressed={!!seen[key(c.path)]} onclick={() => { const on = !seen[key(c.path)]; seen[key(c.path)] = on; set[key(c.path)] = !on; }}><span class="dot" class:on={seen[key(c.path)]}>{#if seen[key(c.path)]}<Icon name="check" size={10} />{/if}</span></button>
            {#if c.kind !== 'deleted' && !gone(c.path)}<button class="ibtn" title={t('openIt')} aria-label="{t('openIt')} {c.path}" onclick={() => openPath(c.path)}><Icon name="external" size={13} /></button>{/if}
            {#if point && !gone(c.path)}<button class="ibtn" title={t('undoFile')} aria-label={t('undoFile')} disabled={busy()} onclick={() => run(() => undo(app.chat!, point.id, c.path))}><Icon name="undo" size={13} /></button>{/if}
          </div>
          {#if open(c.path, i)}<div transition:fold>{#if c.binary}<p class="pad dim">{t('binary')}</p>{:else}{#key `${c.added} ${c.removed}`}<div class="diff" {@attach diff(scope, c.path, app.settings.split, app.settings.noSpaces)}></div>{/key}{/if}</div>{/if}
        </section>
      {/each}{/key}
      {#if changes.length}<p class="dim tip">{t('remarkTip')}</p>{/if}
    </div>
  </div>
{/if}

<style>
  .wrap { height: 100%; display: flex; flex-direction: column; }
  .top { height: 38px; padding-inline: 6px; gap: 6px; flex: none; border-bottom: 1px solid var(--line); }
  .hold { position: relative; min-width: 0; }
  .scope { max-width: 100%; height: 28px; display: flex; align-items: center; gap: 7px; padding-inline: 7px; border-radius: 6px; }
  .scope:hover { background: var(--raise2); }
  .scope b { font-weight: 600; }
  .menu { top: 32px; inset-inline-start: 0; }
  .menu.end { inset-inline: auto 0; }
  .menu.wide { width: 340px; }
  .menu.ltr { direction: ltr; }
  h4 { font-size: 12px; font-weight: 400; color: var(--text-3); padding: 7px 8px 2px; margin: 0; }
  .page { flex: 1; overflow: auto; }
  section { border-bottom: 1px solid var(--line); }
  .head { position: sticky; top: 0; z-index: 3; height: 32px; display: flex; align-items: center; padding-inline: 8px 4px; background: var(--raise); direction: ltr; }
  .head > .grow { height: 100%; min-width: 0; text-align: left; }
  .chev { display: inline-flex; color: var(--text-3); transition: rotate 0.16s var(--e-out); }
  .chev.shut { rotate: -90deg; }
  i { width: 7px; height: 7px; border-radius: 2px; background: var(--m-auto); flex: none; }
  i.added { background: var(--ok); }
  i.deleted { background: var(--bad); }
  .dot { width: 14px; height: 14px; border: 1.5px solid var(--text-3); border-radius: 50%; display: grid; place-items: center; }
  .dot.on { background: var(--ok); border-color: var(--ok); color: var(--panel); }
  .gone { text-decoration: line-through; color: var(--text-3); }
  .diff { min-height: 32px; direction: ltr; }
  .diff:global(.poor) { padding: 10px 14px; }
  .diff :global(.cm-lineNumbers .cm-gutterElement) { cursor: pointer; }
  .diff :global(.cm-lineNumbers .cm-gutterElement:hover) { color: var(--text); background: var(--raise3); border-radius: 4px; }
  .pad, .tip { padding: 10px 14px; font-size: 12px; }
  .empty { height: 100%; padding: 0 40px; text-align: center; display: grid; align-content: center; justify-items: center; gap: 8px; }
</style>
