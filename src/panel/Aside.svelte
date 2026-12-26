<script lang="ts">
  import { tick } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { md } from '../lib/md';
  import { rise } from '../lib/motion';
  import { app, model, run, sideAsk, sideKey, t, toast, windows } from '../lib/store.svelte';
  let text = $state(''), area = $state<HTMLTextAreaElement>(), box = $state<HTMLElement>();
  const list = $derived(app.sides[sideKey()] ?? []);
  const waits = $derived(list.some((x) => x.text === null));
  $effect(() => { list.length; waits; tick().then(() => box?.scrollTo({ top: box.scrollHeight })); });
  $effect(() => { app.chat; area?.focus(); });
  $effect(() => { const s = app.sideDraft; if (s) { app.sideDraft = ''; text = s; tick().then(() => { grow(); area?.focus(); }); } });
  function go() { const s = text.trim(); if (!s || waits) return; if (!model()) { toast(t('noModels'), true); return; } text = ''; sideAsk(s); tick().then(grow); }
  function grow() { if (area) { area.style.height = 'auto'; area.style.height = `${Math.min(area.scrollHeight, 180)}px`; } }
</script>

<div class="wrap">
  {#if list.length}<div class="list" bind:this={box}>{#each list as x (x.id)}<div class="ask sel" dir="auto" in:rise>{x.ask}</div>{#if x.text === null}<p class="dim">{t('thinking')}</p>{:else}<div class="md" in:rise>{@html md(x.text)}</div>{/if}{/each}</div>
  {:else}<div class="empty"><Icon name="chat" size={24} /><b>{t('sideEmpty')}</b><p class="dim">{t('sideNote')}</p></div>{/if}
  <div class="box">
    {#if list.length}<button class="ibtn" title={t('clear')} aria-label={t('clear')} onclick={() => delete app.sides[sideKey()]}><Icon name="trash" size={15} /></button>{/if}
    <textarea rows="1" dir="auto" bind:this={area} bind:value={text} oninput={grow} placeholder={t('sideAsk')} aria-label={t('sideAsk')} onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) { e.preventDefault(); go(); } }}></textarea>
    {#if windows()}<button class="ibtn" title={t('dictate')} aria-label={t('dictate')} onclick={() => { area?.focus(); run(api.dictate); }}><Icon name="mic" size={15} /></button>{/if}
    <button class="ibtn" title={t('send')} aria-label={t('send')} disabled={!text.trim() || waits} onclick={go}><Icon name={waits ? 'loader' : 'send'} size={15} /></button>
  </div>
</div>

<style>
  .wrap { height: 100%; display: flex; flex-direction: column; }
  .list { flex: 1; overflow: auto; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
  .ask { align-self: flex-end; max-width: 86%; background: var(--bubble); color: var(--bubble-text); border-radius: var(--bubble-round); padding: 7px 12px; white-space: pre-wrap; overflow-wrap: anywhere; }
  .empty { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 24px; text-align: center; color: var(--text-3); }
  .empty b { color: var(--text); font-weight: 600; }
  .empty p { max-width: 34ch; }
  .box { margin: 8px; display: flex; align-items: flex-end; gap: 2px; padding: 6px; background: var(--raise); border: 1px solid var(--line2); border-radius: 10px; }
  .box:focus-within { border-color: var(--text-3); }
  textarea { flex: 1; min-width: 0; background: none; border: 0; outline: 0; resize: none; padding: 5px 6px; line-height: 1.4; user-select: text; }
  .ibtn:disabled { color: var(--text-3); }
</style>
