<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { drawing, picture, refine, withScene } from '../lib/looks';
  import { api } from '../lib/api';
  import type { Theme } from '../lib/types';
  import { app, dropLook, keepLooks, model, paint, run, saveSettings, say, stopPainting, t, toast } from '../lib/store.svelte';
  import { every, themeName } from '../lib/themes';
  let words = $state('');
  const scene = (id: string) => app.looks.find((l) => l.id === id)?.scene ?? '';
  async function design() { const s = words.trim(); if (!s || app.painting) return; if (!model()) { toast(t('noModels'), true); return; } if (await paint(s)) words = ''; }
  let pick = $state<HTMLInputElement>();
  async function give(k: string) { const l = app.looks.find((x) => x.id === k)!; if (await run(() => api.save(`${themeName(k as Theme)}.json`, JSON.stringify({ zo7al: 1, name: l.name, mode: l.light ? 'light' : 'dark', colors: l.colors, font: l.font, round: l.round, scene: l.scene }, null, 2)))) toast(t('saved')); }
  /** A file from someone else is only colours and a drawing, and both go through the same checks as a design of the model. */
  async function take(f: File | undefined) {
    if (!f) return;
    try {
      const raw = JSON.parse(await f.text());
      if (f.size > 400_000 || raw?.zo7al !== 1 || typeof raw.colors !== 'object') throw 'bad-look';
      const id = `my-${Date.now().toString(36)}`, svg = typeof raw.scene === 'string' ? drawing(raw.scene) : '';
      let l = refine({ name: raw.name, mode: raw.mode, colors: raw.colors, font: raw.font, round: raw.round }, id);
      if (svg) l = await withScene(l, svg);
      await keepLooks([l, ...app.looks]);
      await saveSettings({ theme: id as Theme });
    } catch { toast(say('bad-look'), true); }
  }
</script>

<form class="row" onsubmit={(e) => { e.preventDefault(); design(); }}>
  <input class="field grow" dir="auto" placeholder={t('designHint')} aria-label={t('designIt')} disabled={!!app.painting} bind:value={words} />
  {#if app.painting}<button type="button" class="btn" onclick={stopPainting}><Icon name="loader" size={14} />{t('cancel')}</button>{:else}<button class="btn main" disabled={!words.trim()}><Icon name="spark" size={14} />{t('designIt')}</button>{/if}
</form>
<div class="row"><input type="file" accept=".json" hidden bind:this={pick} onchange={() => { take(pick?.files?.[0]); pick!.value = ''; }} /><button class="btn sm flat" onclick={() => pick?.click()}><Icon name="upload" size={13} />{t('takeLook')}</button></div>

<!-- each picture is drawn in its own theme's colours -->
<div class="grid">{#each every() as k (k)}<div class="one"><button class:on={app.settings.theme === k} aria-pressed={app.settings.theme === k} onclick={() => saveSettings({ theme: k })}>
  <span class="pic" aria-hidden="true">{#each k === 'system' ? ['dark', 'light'] : [k] as p}<span class="half" data-theme={p}>{#if scene(p)}<img src={picture(scene(p), true)} alt="" />{/if}<i class="bar"></i><i class="body"><i style:width="70%" style:background="var(--text)"></i><i style:width="45%" style:background="var(--s-fn)"></i><i style:width="58%" style:background="var(--s-str)"></i><i class="act"></i></i></span>{/each}</span><span class="cut" dir="auto">{themeName(k)}</span></button>{#if k.startsWith('my-')}<button class="ibtn drop give" title={t('shareLook')} aria-label="{t('shareLook')} {themeName(k)}" onclick={() => give(k)}><Icon name="download" size={13} /></button><button class="ibtn drop" title={t('delete')} aria-label="{t('delete')} {themeName(k)}" onclick={() => dropLook(k)}><Icon name="trash" size={13} /></button>{/if}</div>{/each}</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 12px; }
  .one { position: relative; min-width: 0; }
  .one > button:first-child { width: 100%; display: flex; flex-direction: column; gap: 6px; text-align: start; font-size: 12.5px; color: var(--text-2); border-radius: 8px; }
  .one > button.on { color: var(--text); font-weight: 600; }
  .pic { display: flex; height: 66px; border-radius: 7px; overflow: hidden; border: 1px solid var(--line2); }
  .one > button:hover .pic { border-color: var(--text-3); }
  .on .pic { outline: 2px solid var(--brand); outline-offset: 1px; }
  .half img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0.6; }
  .half > i { position: relative; }
  .drop { position: absolute; top: 4px; inset-inline-end: 4px; background: var(--raise2); opacity: 0; }
  .give { inset-inline-end: 36px; }
  .one:hover .drop, .drop:focus-visible { opacity: 1; }
  .half { position: relative; flex: 1; display: flex; min-width: 0; background: var(--panel); }
  .bar { width: 26%; background: var(--frame); border-inline-end: 1px solid var(--line2); }
  .body { flex: 1; min-width: 0; padding: 10px 9px; display: flex; flex-direction: column; gap: 6px; }
  .body i { height: 4px; border-radius: 2px; }
  .body .act { width: 22px; height: 9px; margin-top: auto; border-radius: 3px; background: var(--solid); }
</style>
