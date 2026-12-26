<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { acts, combo, held, keyOf, keyParts, type Act } from '../lib/keys';
  import { app, saveSettings, t } from '../lib/store.svelte';
  let on = $state<Act | ''>(''), wrong = $state('');
  const all = Object.keys(acts) as Act[];
  const fixed = [['Ctrl+1-9', 'scNth'], ['Shift+Tab', 'scMode'], ['Shift+Enter', 'scLine'], ['Ctrl+Enter', 'scOther'], ['Tab', 'scIdea'], ['↑', 'scLast'], ['Esc', 'scStop']] as const;
  function press(e: KeyboardEvent) {
    if (!on) return;
    e.preventDefault(); e.stopPropagation();
    if (e.code === 'Escape') { on = ''; wrong = ''; return; }
    if (/^(Control|Shift|Alt|Meta)/.test(e.code)) return;
    // a plain letter would be impossible to type afterwards
    if (!held(e) && !e.altKey && !/^F\d+$/.test(e.code)) { wrong = t('keyNeeds'); return; }
    const c = combo(e), has = all.find((a) => a !== on && keyOf(a) === c);
    if (has || /^Ctrl\+(Key[ACVXZY]|Digit\d|Enter)$/.test(c)) { wrong = `${t('keyTaken')}${has ? ` ${t(acts[has][0])}` : ''}`; return; }
    saveSettings({ keys: { ...app.settings.keys, [on]: c } });
    on = ''; wrong = '';
  }
  const back = (a: Act) => { const { [a]: _, ...keys } = app.settings.keys; saveSettings({ keys }); };
</script>

<svelte:window onkeydowncapture={press} />
<p class="dim">{t('keysNote')}</p>
<div class="box">
  {#each all as a}<div class="item row"><span class="grow">{t(acts[a][0])}</span>{#if on === a}<span class={wrong ? 'warn' : 'dim'}>{wrong || t('keyPress')}</span>{/if}{#if app.settings.keys[a]}<button class="ibtn" title={t('keyBack')} aria-label="{t('keyBack')} {t(acts[a][0])}" onclick={() => back(a)}><Icon name="undo" size={13} /></button>{/if}<button class="keys" class:on={on === a} dir="ltr" aria-label="{t('changeKey')} {t(acts[a][0])}" onclick={() => { on = on === a ? '' : a; wrong = ''; }}>{#each keyParts(keyOf(a)) as k}<kbd>{k}</kbd>{/each}</button></div>{/each}
</div>
<h3>{t('keysFixed')}</h3>
<div class="box">{#each fixed as [k, w]}<div class="item row"><span class="grow">{t(w)}</span><span class="keys" dir="ltr">{#each k.split('+') as x}<kbd>{x}</kbd>{/each}</span></div>{/each}</div>

<style>
  .box { border: 1px solid var(--line); border-radius: 8px; }
  .item { padding: 6px 14px; min-height: 42px; }
  .item + .item { border-top: 1px solid var(--line); }
  .keys { display: flex; gap: 4px; padding: 4px; border-radius: 7px; }
  button.keys:hover, .keys.on { background: var(--raise2); }
  .keys.on { outline: 1px solid var(--text-3); }
  kbd { font: 400 12px var(--font); border: 1px solid var(--line2); background: var(--raise); border-radius: 5px; padding: 1px 7px; color: var(--text-2); }
  .warn { color: var(--warn); }
</style>
