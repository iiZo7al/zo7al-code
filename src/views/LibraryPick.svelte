<script lang="ts">
  import { fade, sheet } from '../lib/motion';
  import { app, attach, run, t } from '../lib/store.svelte';
  import Library from './Library.svelte';
  const close = () => (app.choosing = false);
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); close(); } }} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade|global onclick={(e) => { if (e.target === e.currentTarget) close(); }}>
  <div class="dialog wide" transition:sheet|global role="dialog" aria-modal="true" aria-label={t('fromLibrary')}>
    <h2>{t('fromLibrary')}</h2>
    <Library take={async (i) => { if (await run(() => attach(i))) close(); }} />
    <div class="row end"><button class="btn flat" onclick={close}>{t('cancel')}</button></div>
  </div>
</div>

<style>
  .dialog.wide { width: min(760px, 100%); }
  .end { justify-content: flex-end; }
</style>
