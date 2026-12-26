<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { glide, still } from '../lib/motion';
  import Mark from '../lib/Mark.svelte';
  import { app, base, pickProject, saveSettings, t } from '../lib/store.svelte';
  import Services from '../settings/Services.svelte';
  let step = $state(0);
  let back = false;
  const go = (n: number) => { back = n < step; step = n; };
  // the next step comes from the side reading goes to, a step back from the other
  function turn(_: Element) {
    const side = (document.documentElement.dir === 'rtl' ? -1 : 1) * (back ? -1 : 1);
    return { duration: still() ? 0 : 260, easing: (x: number) => 1 - (1 - x) ** 4, css: (x: number, u: number) => `opacity: ${x}; transform: translateX(${u * 24 * side}px)` };
  }
</script>

<main>
  <div class="inner">
    <div class="row at"><Mark size={30} /><span class="grow"></span>{#each [0, 1, 2] as n}<i class:done={n <= step}></i>{/each}</div>
    {#key step}
      <div class="step" in:turn>
        {#if step === 0}
          <h1>{t('welcomeTitle')}</h1>
          <p class="sub big">{t('welcomeText')}</p>
          <div class="looks">
            <div class="row"><span class="grow">{t('language')}</span><div class="seg" {@attach glide()}><button class:on={app.settings.lang === 'ar'} onclick={() => saveSettings({ lang: 'ar' })}>العربية</button><button class:on={app.settings.lang === 'en'} onclick={() => saveSettings({ lang: 'en' })}>English</button></div></div>
            <div class="row"><span class="grow">{t('theme')}</span><div class="seg" {@attach glide()}>{#each ['dark', 'black', 'navy', 'light'] as const as k}<button class:on={app.settings.theme === k} onclick={() => saveSettings({ theme: k })}>{t(k)}</button>{/each}</div></div>
          </div>
          <button class="btn main go" onclick={() => go(1)}>{t('start')}</button>
        {:else if step === 1}
          <h1>{t('welcomeFolder')}</h1>
          <p class="sub big">{t('welcomeFolderText')}</p>
          {#if app.project}<div class="picked row"><Icon name="folder" /><b dir="auto">{base(app.project)}</b><span class="dim mono cut">{app.project}</span></div>{/if}
          <div class="row"><button class="btn {app.project ? '' : 'main'} go" onclick={pickProject}><Icon name="folder" />{t('openFolder')}</button>{#if app.project}<button class="btn main go" onclick={() => go(2)}>{t('next')}</button>{:else}<button class="btn flat go" onclick={() => saveSettings({ welcomed: true })}>{t('later')}</button>{/if}</div>
        {:else}
          <h1>{t('welcomeService')}</h1>
          <p class="sub big">{t('welcomeServiceText')}</p>
          <div class="services"><Services short /></div>
          <div class="row last"><button class="btn flat" onclick={() => go(1)}>{t('back')}</button><button class="btn main go" onclick={() => saveSettings({ welcomed: true })}>{t('start')}</button></div>
        {/if}
      </div>
    {/key}
  </div>
</main>

<style>
main { flex: 1; min-height: 0; background: var(--panel); overflow: hidden auto; display: flex; padding: 32px 28px; }
  .inner { margin: auto; width: min(560px, 100%); display: flex; flex-direction: column; gap: 22px; }
  .at i { width: 22px; height: 3px; border-radius: 2px; background: var(--raise3); transition: background 0.2s; }
  .at i.done { background: var(--brand); }
  .step { display: flex; flex-direction: column; align-items: flex-start; gap: 14px; }
  .step > .row { max-width: 100%; }
  h1 { font-size: 26px; }
  .big { font-size: 14px; max-width: 60ch; margin-top: -8px; }
  .looks { width: 100%; border: 1px solid var(--line); border-radius: 8px; margin-block: 6px; }
  .looks > .row { padding: 9px 14px; }
  .looks > .row + .row { border-top: 1px solid var(--line); }
  .go { height: 34px; padding-inline: 20px; }
  .services { width: 100%; display: flex; flex-direction: column; gap: 10px; }
  .last { position: sticky; bottom: -32px; width: 100%; padding-block: 12px 32px; margin-bottom: -32px; background: var(--panel); border-top: 1px solid var(--line); }
  .picked { border: 1px solid var(--line); padding: 9px 14px; border-radius: 8px; width: 100%; }
</style>
