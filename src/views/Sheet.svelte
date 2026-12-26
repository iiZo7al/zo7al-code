<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { acts, keyOf, keyParts, type Act } from '../lib/keys';
  import { fade, sheet } from '../lib/motion';
  import { app, t } from '../lib/store.svelte';
  const fixed = [['Ctrl+1-9', 'scNth'], ['Shift+Tab', 'scMode'], ['Shift+Enter', 'scLine'], ['Ctrl+Enter', 'scOther'], ['Tab', 'scIdea'], ['↑', 'scLast'], ['Esc', 'scStop']] as const;
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade|global onclick={(e) => { if (e.target === e.currentTarget) app.sheet = false; }}>
  <div class="dialog keys" transition:sheet|global role="dialog" aria-modal="true" aria-label={t('shortcuts')}>
    <div class="row"><h2 class="grow">{t('shortcuts')}</h2><button class="btn sm flat" onclick={() => { app.sheet = false; app.settingsTab = 'shortcuts'; }}>{t('changeThem')}</button><button class="ibtn" aria-label={t('close')} onclick={() => (app.sheet = false)}><Icon name="x" size={15} /></button></div>
    <div class="grid">{#each Object.keys(acts) as Act[] as a}<div class="row"><span class="grow">{t(acts[a][0])}</span><span dir="ltr">{#each keyParts(keyOf(a)) as k}<kbd>{k}</kbd>{/each}</span></div>{/each}{#each fixed as [k, w]}<div class="row"><span class="grow">{t(w)}</span><span dir="ltr">{#each k.split('+') as x}<kbd>{x}</kbd>{/each}</span></div>{/each}</div>
  </div>
</div>

<style>
  .keys { width: min(760px, 100%); max-height: 84vh; overflow: auto; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 2px 28px; }
  .grid .row { height: 32px; color: var(--text-2); }
  kbd { font: 400 12px var(--font); border: 1px solid var(--line2); background: var(--raise); border-radius: 5px; padding: 1px 7px; margin-inline-start: 4px; }
</style>
