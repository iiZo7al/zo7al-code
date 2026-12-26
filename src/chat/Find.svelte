<script lang="ts">
  import { onDestroy } from 'svelte';
  import Icon from '../lib/Icon.svelte';
  import { pop } from '../lib/motion';
  import { app, t } from '../lib/store.svelte';
  let { box, watch }: { box: HTMLElement | undefined; watch: unknown } = $props();
  let q = $state(''), at = $state(0), spots = $state.raw<Range[]>([]);
  const wipe = () => { CSS.highlights.delete('find'); CSS.highlights.delete('find-now'); };
  function scan(s: string) {
    const out: Range[] = [];
    if (!box || !s) return out;
    const walk = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node && out.length < 2000; node = walk.nextNode()) {
      const text = node.nodeValue!.toLowerCase();
      for (let i = text.indexOf(s); i >= 0; i = text.indexOf(s, i + s.length)) { const r = new Range(); r.setStart(node, i); r.setEnd(node, Math.min(i + s.length, node.nodeValue!.length)); out.push(r); }
    }
    return out;
  }
  $effect(() => {
    watch; const s = q.trim().toLowerCase();
    const n = setTimeout(() => { spots = scan(s); if (at >= spots.length) at = 0; }, 80);
    return () => clearTimeout(n);
  });
  $effect(() => {
    wipe();
    if (!spots.length) return;
    CSS.highlights.set('find', new Highlight(...spots));
    CSS.highlights.set('find-now', new Highlight(spots[at]));
    spots[at].startContainer.parentElement?.scrollIntoView({ block: 'center' });
  });
  onDestroy(wipe);
  const step = (by: number) => { if (spots.length) at = (at + by + spots.length) % spots.length; };
</script>

<div class="find" role="search" transition:pop>
  <Icon name="search" size={14} />
  <!-- svelte-ignore a11y_autofocus -->
  <input dir="auto" autofocus placeholder={t('findHere')} aria-label={t('findHere')} bind:value={q} oninput={() => (at = 0)} onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); step(e.shiftKey ? -1 : 1); } }} />
  <span class="dim mono" aria-live="polite">{q.trim() ? `${spots.length ? at + 1 : 0}/${spots.length}` : ''}</span>
  <button class="ibtn" aria-label={t('previous')} disabled={!spots.length} onclick={() => step(-1)}><Icon name="chevup" size={14} /></button><button class="ibtn" aria-label={t('next')} disabled={!spots.length} onclick={() => step(1)}><Icon name="chevdown" size={14} /></button><button class="ibtn" aria-label={t('close')} onclick={() => (app.finding = false)}><Icon name="x" size={14} /></button>
</div>

<style>
  .find { position: absolute; z-index: 20; top: 10px; inset-inline-end: 18px; width: min(360px, calc(100% - 36px)); display: flex; align-items: center; gap: 4px; padding: 4px; padding-inline-start: 11px; background: var(--raise); border: 1px solid var(--line2); border-radius: 9px; box-shadow: var(--shadow); color: var(--text-3); }
  input { flex: 1; min-width: 0; background: none; border: 0; outline: 0; padding: 4px 6px; color: var(--text); }
</style>
