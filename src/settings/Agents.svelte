<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import Logo from '../lib/Logo.svelte';
  import { app, logoOf, modelName, pickModels, saveSettings, t } from '../lib/store.svelte';
  import type { Helper, Hook } from '../lib/types';
  const s = $derived(app.settings);
  const blank = (): Helper => ({ name: '', note: '', text: '', model: null, writes: false });
  let f = $state<Helper>(blank());
  let h = $state<Hook>({ event: 'done', command: '', on: true });
  const events: [Hook['event'], Word][] = [['start', 'hookStart'], ['done', 'hookDone'], ['ask', 'hookAsk']];
  function add() { const name = f.name.trim().toLowerCase(); saveSettings({ helpers: [...s.helpers.filter((x) => x.name !== name), { ...$state.snapshot(f), name }] }); f = blank(); }
</script>

<p class="dim">{t('helpersNote')}</p>
<div class="box">
  {#each s.helpers as x (x.name)}
    <div class="item row"><button class="grow name" onclick={() => (f = { ...$state.snapshot(x) })}><b class="mono">{x.name}</b><p class="dim" dir="auto">{x.note}</p>{#if x.model}<p class="dim row by"><Logo id={logoOf(x.model)} name={modelName(x.model)} size={13} />{modelName(x.model)}</p>{/if}</button><span class="dim">{t(x.writes ? 'helperWrites' : 'helperReads')}</span><button class="ibtn" aria-label={t('remove')} onclick={() => saveSettings({ helpers: s.helpers.filter((y) => y.name !== x.name) })}><Icon name="trash" size={14} /></button></div>
  {/each}
  <form class="item col" onsubmit={(e) => { e.preventDefault(); add(); }}>
    <div class="row"><input class="field mono one" placeholder={t('helperName')} aria-label={t('helperName')} pattern="[A-Za-z][A-Za-z0-9\-]*" bind:value={f.name} /><input class="field two" dir="auto" placeholder={t('helperWhen')} aria-label={t('helperWhen')} bind:value={f.note} /></div>
    <textarea class="field" rows="3" dir="auto" placeholder={t('helperText')} aria-label={t('helperText')} bind:value={f.text}></textarea>
    <div class="row"><button type="button" class="btn sm" onclick={async () => { const m = await pickModels(t('pickModel')); if (m) f.model = m[0]; }}>{#if f.model}<Logo id={logoOf(f.model)} name={modelName(f.model)} size={14} />{/if}{modelName(f.model) || t('helperModel')}</button><label class="row grow"><input type="checkbox" bind:checked={f.writes} />{t('helperWrites')}</label><button class="btn" disabled={!f.name.trim() || !f.note.trim() || !f.text.trim()}>{t('add')}</button></div>
  </form>
</div>
<h3>{t('hooks')}</h3><p class="dim">{t('hooksNote')}</p>
<div class="box">
  {#each s.hooks as x, i}
    <div class="item row"><div class="grow"><b>{t(events.find((e) => e[0] === x.event)![1])}</b><p class="dim mono cut">{x.command}</p></div><button class="switch" class:on={x.on} role="switch" aria-checked={x.on} aria-label={x.command} onclick={() => saveSettings({ hooks: s.hooks.map((y, j) => (j === i ? { ...y, on: !y.on } : y)) })}></button><button class="ibtn" aria-label={t('remove')} onclick={() => saveSettings({ hooks: s.hooks.filter((_, j) => j !== i) })}><Icon name="trash" size={14} /></button></div>
  {/each}
  <form class="item row" onsubmit={(e) => { e.preventDefault(); saveSettings({ hooks: [...s.hooks, { ...h, command: h.command.trim() }] }); h.command = ''; }}>
    <select class="field pick" aria-label={t('hooks')} bind:value={h.event}>{#each events as [k, w]}<option value={k}>{t(w)}</option>{/each}</select>
    <input class="field mono" placeholder="npm test" aria-label={t('hookCommand')} bind:value={h.command} /><button class="btn" disabled={!h.command.trim()}>{t('add')}</button>
  </form>
</div>

<style>
  .by { gap: 6px; }
.box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 10px 14px; }
  .item + .item { border-top: 1px solid var(--line); }
  .name { text-align: start; }
  b { font-weight: 600; }
  .one { flex: 1; }
  .two { flex: 2; }
  .pick { width: 170px; flex: none; }
  input[type='checkbox'] { width: 15px; height: 15px; accent-color: var(--solid); }
</style>
