<script lang="ts">
  import { icon } from './icons';
  let { name, size = 16 }: { name: string; size?: number } = $props();
</script>
<span class="ic" style:--i="{size}px">{@html icon(name)}</span>
<style>.ic :global(.icon) { width: var(--i); height: var(--i); }</style>
