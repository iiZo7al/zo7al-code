<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { glide } from '../lib/motion';
  import { app, confirm, isHome, label, run, t, toast } from '../lib/store.svelte';
  import { ago } from '../lib/time';
  import type { Item } from '../lib/types';
  /** `take` turns the page into a list to choose from. `only` keeps it to one project. */
  let { take, only }: { take?: (i: Item) => void; only?: string } = $props();
  const kinds = [['all', 'grid'], ['image', 'image'], ['page', 'globe'], ['file', 'file'], ['mine', 'upload']] as const;
  const names: Record<string, Word> = { all: 'everything', image: 'images', page: 'pages', file: 'files', mine: 'uploaded' };
  let list = $state<Item[] | null>(null), kind = $state<string>('all'), q = $state(''), many = $state(60);
  let pick = $state<HTMLInputElement>();
  const load = async () => { list = (await run(api.library)) ?? list ?? []; };
  onMount(() => { if (app.engine === 'ready') load(); });
  $effect(() => { if (app.engine === 'ready' && !list) load(); });
  const own = (i: Item) => i.id.startsWith('mine:');
  const title = (i: Item) => i.name || t(i.kind === 'image' ? 'untitledImage' : i.kind === 'page' ? 'untitledPage' : 'untitledFile');
  const shown = $derived((list ?? []).filter((i) => (!only || i.project === only) && (kind === 'all' || (kind === 'mine' ? own(i) : i.kind === kind)) && `${title(i)} ${i.path}`.toLowerCase().includes(q.trim().toLowerCase())));
  $effect(() => { kind; q; many = 60; });
  const thumbs = $state<Record<string, string>>({});
  /** Pictures are read only when they come into view. */
  const lazy = (i: Item) => (node: HTMLElement) => {
    if (thumbs[i.id]) return;
    const o = new IntersectionObserver((e) => { if (e.some((x) => x.isIntersecting)) { o.disconnect(); api.libraryContent(i.id).then((c) => (thumbs[i.id] = `data:${c.mime};base64,${c.data}`)).catch(() => {}); } }, { rootMargin: '200px' });
    o.observe(node);
    return () => o.disconnect();
  };
  async function add(files: FileList | File[] | null | undefined) {
    let n = 0;
    // emptying the file box empties its list too, so it is copied first
    for (const f of [...(files || [])]) {
      if (f.size > 10 * 1024 * 1024) { toast(t('fileTooBig'), true); continue; }
      const uri = await new Promise<string>((ok, no) => { const r = new FileReader(); r.onload = () => ok(String(r.result)); r.onerror = no; r.readAsDataURL(f); });
      if (await run(() => api.libraryAdd(f.name, uri.slice(uri.indexOf(',') + 1)).then(() => true))) n++;
    }
    if (n) { toast(t('keptInLibrary')); await load(); }
  }
  async function remove(i: Item) {
    if ((await confirm({ title: t('removeFile'), text: i.name, yes: t('delete'), danger: true })) === null) return;
    if (await run(() => api.libraryRemove(i.id).then(() => true))) list = list!.filter((x) => x.id !== i.id);
  }
  const open = (i: Item) => (take ? take(i) : (app.viewing = i));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="lib" class:pick={take} ondragover={(e) => e.preventDefault()} ondrop={(e) => { e.preventDefault(); add(e.dataTransfer?.files); }}>
  <div class="row top">
    <div class="seg" {@attach glide()}>{#each kinds.filter((k) => !only || k[0] !== 'mine') as [k]}<button class:on={kind === k} onclick={() => (kind = k)}>{t(names[k])}</button>{/each}</div>
    <input class="field grow" dir="auto" placeholder={t('findInLibrary')} aria-label={t('findInLibrary')} bind:value={q} />
    {#if !only}<button class="btn" onclick={() => pick?.click()}><Icon name="upload" size={14} />{t('addFiles')}</button><input class="up" type="file" multiple hidden bind:this={pick} onchange={() => { add(pick?.files); pick!.value = ''; }} />{/if}
  </div>
  {#if !list}<p class="dim none">{t('working')}</p>
  {:else if !shown.length}<div class="none"><p class="dim">{t(q || kind !== 'all' ? 'noMatch' : 'libraryEmpty')}</p></div>
  {:else}
    <div class="grid">
      {#each shown.slice(0, many) as i (i.id)}
        <div class="card">
          <button class="open" title={i.path || title(i)} onclick={() => open(i)}>
            <span class="pic" {@attach i.kind === 'image' ? lazy(i) : undefined}>{#if thumbs[i.id]}<img src={thumbs[i.id]} alt="" />{:else}<Icon name={i.kind === 'image' ? 'image' : i.kind === 'page' ? 'globe' : 'file'} size={22} /><span class="ext mono">{(i.name.includes('.') ? i.name.split('.').pop() : '') || ''}</span>{/if}</span>
            <span class="name cut" dir="auto">{title(i)}</span>
            <span class="dim cut">{own(i) ? t('uploaded') : isHome(i.project) ? t('general1') : label(i.project)} <time>{ago(i.time)}</time></span>
          </button>
          {#if own(i) && !take}<button class="ibtn x" aria-label="{t('delete')} {i.name}" title={t('delete')} onclick={() => remove(i)}><Icon name="trash" size={14} /></button>{/if}
        </div>
      {/each}
    </div>
    {#if shown.length > many}<button class="btn more" onclick={() => (many += 60)}>{t('showMore')} ({shown.length - many})</button>{/if}
  {/if}
</div>

<style>
  .lib { display: flex; flex-direction: column; gap: 16px; min-height: 0; }
  .top { flex-wrap: wrap; }
  .top .field { min-width: 160px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 16px 12px; }
  .pick .grid { max-height: 52vh; overflow: auto; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); }
  .card { position: relative; min-width: 0; }
  .open { display: flex; flex-direction: column; width: 100%; text-align: start; }
  .pic { height: 104px; margin-bottom: 7px; border: 1px solid var(--line); border-radius: 8px; background: var(--raise); overflow: hidden; display: flex; flex-direction: column; gap: 6px; align-items: center; justify-content: center; color: var(--text-3); transition: border-color 0.12s; }
  .pick .pic { height: 80px; }
  .open:hover .pic { border-color: var(--text-3); }
  .pic img { width: 100%; height: 100%; object-fit: cover; }
  .ext { font-size: 11px; }
  .open .name { font-weight: 600; display: block; }
  .open .dim { font-size: 12px; }
  .x { position: absolute; top: 5px; inset-inline-end: 5px; background: var(--raise2); opacity: 0; }
  .card:hover .x, .x:focus-visible { opacity: 1; }
  .none { text-align: center; padding: 48px 16px; }
  .more { align-self: center; }
</style>
