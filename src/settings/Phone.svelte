<script lang="ts">
  import { renderSVG } from 'uqr';
  import { api } from '../lib/api';
  import { app, run, t, toast } from '../lib/store.svelte';
  let at = $state(0);
  let working = $state(false);
  const url = $derived(app.phone?.urls[at] ?? app.phone?.urls[0]);
  async function on(far: boolean) { working = true; const r = await run(() => api.phoneOn(far)); working = false; if (r) app.phone = r; }
  async function copy() { await navigator.clipboard.writeText(url!); toast(t('copied')); }
  async function off() { await run(api.phoneOff); app.phone = null; at = 0; }
</script>

<p>{t('phoneText')}</p>
{#if app.phone && url}
  <div class="pair">
    <div class="code" aria-label={t('phoneScan')}>{@html renderSVG(url, { border: 2, ecc: 'M' })}</div>
    <div class="col">
      <h3>{t('phoneScan')}</h3>
      <p class="sub">{t(app.phone.far ? 'phoneSame' : 'phoneNearSame')}</p>
      {#if app.phone.urls.length > 1}<label class="col"><span class="dim">{t('phoneOther')}</span><select class="field mono" bind:value={at}>{#each app.phone.urls as u, i}<option value={i}>{u.split('/')[2]}</option>{/each}</select></label>{/if}
      <div class="row"><button class="btn" onclick={copy}>{t('phoneCopy')}</button><button class="btn danger" onclick={off}>{t('phoneOff')}</button></div>
    </div>
  </div>
{:else}
  <div class="row"><button class="btn main" disabled={working} onclick={() => on(true)}>{t('phoneOn')}</button><button class="btn" disabled={working} onclick={() => on(false)}>{t('phoneNear')}</button></div>
  <p class="dim">{t('phoneRelay')}</p>
{/if}
<p class="dim">{t('phoneSafe')}</p>

<style>
  .pair { display: flex; gap: 22px; align-items: center; background: var(--raise); border-radius: 14px; padding: 18px; }
  .code { width: 210px; flex: none; border-radius: 12px; overflow: hidden; background: #fff; }
  .code :global(svg) { display: block; }
</style>
