<script lang="ts">
  import { t } from '../lib/store.svelte';
  import Library from './Library.svelte';
</script>

<div class="page"><div class="in"><div><h1>{t('library')}</h1><p class="sub">{t('libraryNote')}</p></div><Library /></div></div>

<style>
  .page { height: 100%; overflow: auto; }
  .in { width: min(980px, 100%); margin-inline: auto; padding: 30px 24px; display: flex; flex-direction: column; gap: 18px; }
  h1 { font-size: 18px; }
</style>
