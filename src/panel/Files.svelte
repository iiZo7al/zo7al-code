<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, confirm, menuFor, run, say, t, toast } from '../lib/store.svelte';
  import { md } from '../lib/md';
  import { editor } from './editor';
  let { dir }: { dir: string } = $props();
  type Node = { name: string; path: string; dir: boolean };
  let kids = $state<Record<string, Node[]>>({});
  let open = $state<Record<string, boolean>>({});
  let q = $state('');
  let found = $state<string[]>([]);
  let inside = $state<{ path: string; line: number; text: string }[]>([]);
  let wide = $state(0), tree = $state(true), line = 0;
  let over = $state(false);
  const deep = $derived(q.trimStart().startsWith('?'));
  let file = $state('');
  // a narrow panel has room for the file or the list, not both
  const narrow = $derived(wide > 0 && wide < 560);
  const listed = $derived(!file || (tree && !narrow) || (narrow && over));
  let error = $state('');
  let dirty = $state(false);
  let version = $state(0);
  let shown = $state('');
  const drawn = $derived(/\.(html?|svg|png|jpe?g|gif|webp|ico|pdf|mp4|webm|mp3)$/i.test(file) ? 'page' : /\.(md|markdown)$/i.test(file) ? 'md' : '');
  const only = $derived(/\.(png|jpe?g|gif|webp|ico|pdf|mp4|webm|mp3)$/i.test(file));
  async function draw() {
    if (shown) { shown = ''; version++; return; }
    if (drawn === 'md') { const d = await run(() => api.read(dir, file)); if (d) shown = md(d.text); }
    else { const base = await run(() => api.preview(dir)); if (base) shown = base + file.split('/').map(encodeURIComponent).join('/'); }
  }
  let view: ReturnType<typeof editor> | undefined;
  let doc = { stamp: '', crlf: false };
  const load = async (p: string) => { const l = await run(() => api.files(dir, p)); if (l) kids[p] = l; };
  $effect(() => { load(''); });
  $effect(() => { const f = app.openFile; if (f) { app.openFile = ''; const m = /^(.*?)(?::(\d+))?$/.exec(f)!; line = Number(m[2]) || 0; untrack(() => show(m[1])); } });
  async function toggle(n: Node) { if (!n.dir) return show(n.path); open[n.path] = !open[n.path]; if (open[n.path]) await load(n.path); }
  async function show(p: string) {
    if (dirty && await confirm({ title: t('unsaved'), text: file, yes: t('goOn2'), danger: true }) === null) return;
    dirty = false; error = ''; shown = ''; file = p; over = false; version++;
    if (only) await draw();
  }
  async function save() {
    if (!view || !dirty) return;
    try { doc.stamp = await api.write(dir, file, view.state.doc.toString(), doc.stamp, doc.crlf); dirty = false; } catch (e) { toast(say(e), true); }
  }
  function edit(node: HTMLElement) {
    let off = false;
    const p = file;
    api.read(dir, p).then((d) => { if (off) return; doc = d; view = editor(node, { path: p, text: d.text, onchange: () => (dirty = true), onsave: save }); if (line) { const l = view.state.doc.line(Math.min(line, view.state.doc.lines)); line = 0; view.dispatch({ selection: { anchor: l.from } }); view.requestMeasure({ read: () => {}, write: (_, v) => { const b = v.lineBlockAt(l.from); v.scrollDOM.scrollTop = Math.max(0, b.top - v.scrollDOM.clientHeight / 3); } }); } }).catch((e) => (error = say(e)));
    return () => { off = true; view?.destroy(); view = undefined; };
  }
  let wait: ReturnType<typeof setTimeout>;
  // a question mark first looks inside the files
  function find() {
    clearTimeout(wait);
    const s = q;
    wait = setTimeout(async () => {
      if (deep) { const r = s.trim().length > 2 ? await run(() => api.grep(dir, s.trim().slice(1).trim())) : []; if (s === q) inside = r ?? []; return; }
      const r = s.trim() ? await run(() => api.find(dir, s.trim())) : [];
      if (s === q) found = r ?? [];
    }, 140);
  }
  function again() { load(''); Object.keys(open).filter((k) => open[k]).forEach(load); }
</script>

{#snippet tree_(path: string, depth: number)}
  {#each kids[path] || [] as n (n.path)}
    <button class="node" class:on={n.path === file} style:padding-left="{10 + depth * 14}px" aria-expanded={n.dir ? !!open[n.path] : undefined} onclick={() => toggle(n)} oncontextmenu={(e) => menuFor(e, n.path)}>
      <span class="ar" class:open={open[n.path]}>{#if n.dir}<svg viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2.4"><path d="m9 18 6-6-6-6" /></svg>{/if}</span>
      <span class="cut" class:folder={n.dir}>{n.name}</span>
    </button>
    {#if n.dir && open[n.path]}{@render tree_(n.path, depth + 1)}{/if}
  {/each}
{/snippet}
<div class="wrap" bind:clientWidth={wide}>
  <div class="main" class:away={listed && narrow}>
    {#if file}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="row name" oncontextmenu={(e) => menuFor(e, file)}><span class="mono cut grow" title={file}>{file}</span>{#if drawn && !only}<button class="btn sm flat" onclick={draw}>{t(shown ? 'showCode' : 'showPage')}</button>{/if}{#if dirty}<button class="btn sm main" onclick={save}>{t('save')}</button>{/if}<button class="ibtn" title={t('reopen')} aria-label={t('reopen')} onclick={() => show(file)}><Icon name="refresh" size={14} /></button><button class="ibtn" aria-label={t('close')} onclick={async () => { await show(''); }}><Icon name="x" size={14} /></button><button class="ibtn" class:on={listed} title={t('fileList')} aria-label={t('fileList')} aria-pressed={listed} onclick={() => { if (narrow) over = !over; else tree = !tree; }}><Icon name="list" size={15} /></button></div>
      {#if shown && drawn === 'md'}<div class="md doc">{@html shown}</div>
      {:else if shown && /\.pdf$/i.test(file)}<iframe src={shown} title={file}></iframe>
      {:else if shown}<iframe src={shown} title={file} sandbox="allow-scripts allow-same-origin"></iframe>
      {:else if error}<p class="dim pad">{error}</p>{:else}{#key version}<div class="edit" {@attach edit}></div>{/key}{/if}
    {:else}<div class="empty"><Icon name="folder" size={24} /><b>{t('filesEmpty')}</b><p class="dim">{t('filesEmptyNote')}</p></div>{/if}
  </div>
  {#if listed}<div class="list" class:full={narrow}>
    <div class="row bar"><input class="field" dir="auto" placeholder={t('filterFiles')} aria-label={t('filterFiles')} bind:value={q} oninput={find} /><button class="ibtn" title={t('refresh')} aria-label={t('refresh')} onclick={again}><Icon name="refresh" size={15} /></button>{#if narrow && file}<button class="ibtn" aria-label={t('back')} onclick={() => (over = false)}><Icon name="x" size={15} /></button>{/if}</div>
    <div class="tree">{#if deep}{#each inside as f}<button class="node hit" onclick={() => { line = f.line; show(f.path); }}><span class="cut mono">{f.path}:{f.line}</span><span class="cut dim">{f.text}</span></button>{:else}<p class="dim pad">{t(q.trim().length > 2 ? 'noMatch' : 'grepNote')}</p>{/each}
      {:else if q.trim()}{#each found as f}<button class="node" class:on={f === file} onclick={() => show(f)} oncontextmenu={(e) => menuFor(e, f)}><span class="cut">{f}</span></button>{:else}<p class="dim pad">{t('noMatch')}</p>{/each}{:else}{@render tree_('', 0)}{/if}</div>
  </div>{/if}
</div>

<style>
  .wrap { height: 100%; display: flex; }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .main.away { display: none; }
  .list { flex: 0 0 min(240px, 42%); min-width: 0; min-height: 0; display: flex; flex-direction: column; border-inline-start: 1px solid var(--line); }
  .list.full { flex: 1; border: 0; }
  .empty { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 20px; text-align: center; color: var(--text-3); }
  .empty b { color: var(--text); font-weight: 600; }
  .empty p { max-width: 30ch; }
  .node.hit { height: auto; flex-direction: column; align-items: stretch; gap: 1px; padding-block: 5px; }
  .bar { padding: 8px; }
  .bar .field { height: 28px; }
  .tree { flex: 1; overflow: auto; direction: ltr; padding: 0 6px 6px; }
  .node { width: 100%; height: 26px; display: flex; align-items: center; gap: 4px; padding-inline: 10px; border-radius: 5px; color: var(--text-2); text-align: left; }
  .node:hover { background: var(--raise); }
  .node.on { background: var(--raise2); color: var(--text); }
  .folder { color: var(--text); }
  .ar { width: 14px; display: inline-flex; flex: none; color: var(--text-3); }
  .ar.open { rotate: 90deg; }
  .name { height: 38px; padding-inline: 12px 6px; gap: 4px; border-bottom: 1px solid var(--line); flex: none; }
  .doc { flex: 1; overflow: auto; padding: 16px 20px; }
  iframe { flex: 1; border: 0; background: #fff; }
  .edit { flex: 1; min-height: 0; overflow: hidden; }
  .pad { padding: 16px; }
</style>
