<script lang="ts">
  import { logos } from './brands';
  let { id, name = '', size = 16 }: { id: string; name?: string; size?: number } = $props();
  const l = $derived(logos[id]);
</script>
<span class="logo" data-logo={id || null} style:--i="{size}px" aria-hidden="true">{#if l?.svg}{@html l.svg}{:else if l}<img src={l.src} alt="" />{:else}<i>{[...name.trim()][0]?.toUpperCase() ?? ''}</i>{/if}</span>
<style>
  .logo { flex: none; width: var(--i); height: var(--i); display: grid; place-items: center; color: var(--text); }
  .logo :global(svg), img { width: 100%; height: 100%; display: block; }
  i { width: 100%; height: 100%; display: grid; place-items: center; border-radius: 4px; background: var(--raise3); color: var(--text-2); font: 600 calc(var(--i) * 0.6)/1 var(--font); }
</style>
