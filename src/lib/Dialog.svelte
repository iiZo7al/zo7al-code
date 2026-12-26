<script lang="ts">
  import { fade, sheet } from './motion';
  import { app, t } from './store.svelte';
  let value = $state('');
  $effect(() => { value = app.ask?.value ?? ''; });
  const a = $derived(app.ask);
</script>
<svelte:window onkeydown={(e) => { if (a && e.key === 'Escape') { e.stopPropagation(); a.done(null); } }} />
{#if a}
  <div class="veil" transition:fade>
    <form class="dialog" transition:sheet|global role="alertdialog" aria-modal="true" aria-label={a.title} onsubmit={(e) => { e.preventDefault(); a.done(value); }}>
      <h2>{a.title}</h2>
      {#if a.text}<p class="sub text" dir="auto">{a.text}</p>{/if}
      {#if a.list}<div class="list">{#each a.list as x}<div class="mono cut">{x}</div>{/each}</div>{/if}
      <!-- svelte-ignore a11y_autofocus -->
      {#if a.input !== undefined}<input class="field" dir="auto" placeholder={a.input} aria-label={a.input || a.title} bind:value autofocus />{/if}
      <div class="row end">
        <button type="button" class="btn flat" onclick={() => a.done(null)}>{a.no ?? t('cancel')}</button>
        <!-- svelte-ignore a11y_autofocus -->
        <button class="btn {a.danger ? 'danger' : 'main'}" disabled={a.input !== undefined && !value.trim()} autofocus={a.input === undefined && !a.danger}>{a.yes}</button>
      </div>
    </form>
  </div>
{/if}
<style>
  .text { white-space: pre-line; overflow-wrap: anywhere; }
  .list { max-height: 160px; overflow: auto; background: var(--raise); border-radius: 6px; padding: 8px 12px; }
  .end { justify-content: flex-end; margin-top: 4px; }
</style>
