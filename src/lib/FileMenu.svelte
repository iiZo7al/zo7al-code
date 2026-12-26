<script lang="ts">
  import { api } from './api';
  import Icon from './Icon.svelte';
  import { pop } from './motion';
  import { app, dir, openPath, run, t, toast, windows } from './store.svelte';
  const m = $derived(app.menuAt!);
  let w = $state(0), h = $state(0);
  const full = () => windows() ? `${dir()}\\${m.path.replaceAll('/', '\\')}` : `${dir()}/${m.path}`;
  const copy = (s: string) => { navigator.clipboard.writeText(s); toast(t('copied')); };
  const open = (what: string) => run(() => api.pathOpen(dir()!, m.path, what));
</script>

<div class="menu at" transition:pop bind:offsetWidth={w} bind:offsetHeight={h} style:left="{Math.max(4, Math.min(m.x, innerWidth - w - 8))}px" style:top="{Math.max(4, Math.min(m.y, innerHeight - h - 8))}px">
  <button onclick={() => openPath(m.path)}><Icon name="file" size={14} />{t('openIt')}</button>
  <button onclick={() => (app.write = `@${m.path} `)}><Icon name="chat" size={14} />{t('mentionIt')}</button>
  {#each app.editors as [id, n]}<button onclick={() => open(id)}><Icon name="external" size={14} />{n}</button>{/each}
  <button onclick={() => open('explorer')}><Icon name="folder" size={14} />{t('showInFolder')}</button>
  <button onclick={() => copy(m.path)}><Icon name="copy" size={14} />{t('copyPath')}</button>
  <button onclick={() => copy(full())}><Icon name="copy" size={14} />{t('copyFullPath')}</button>
</div>

<style>
  .at { position: fixed; z-index: 45; }
</style>
