<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { used, when } from '../lib/limits';
  import { service } from '../lib/brands';
  import Logo from '../lib/Logo.svelte';
  import { account, idle, installClaude, loginClaude, on, provider, rows, trouble, useAccount, type Row } from '../lib/services';
  import { app, link, pickModels, refreshModels, reload, run, saveSettings, say, setModel, t, toast } from '../lib/store.svelte';
  let { short = false }: { short?: boolean } = $props();
  // sign-in works before any project is open too
  const place = $derived(app.project ?? '');
  let open = $state('');
  let value = $state('');
  let more = $state(false);
  let found = $state<{ ollama: string[] | null; claude: string } | null>(null);
  let attempt = $state<{ row: string; id: string; attempt: string; mode: string; code: string; note?: string } | null>(null);
  let custom = $state({ name: '', url: '', key: '', models: '' });
  let limits = $state<any>(null);
  let timer: ReturnType<typeof setInterval> | undefined;
  let list = $state<HTMLElement>();
  const mb = (n: number) => Math.round(n / 1048576);
  const count = (id: string) => app.models.filter((m) => m.providerID === id).length;
  async function choose(id: string, name: string) { const m = await pickModels(name, false, id); if (m) { await setModel(m[0]); toast(`${t('nowUsing')} ${app.models.find((x) => x.id === m[0].id && x.providerID === m[0].providerID)?.name ?? m[0].id}`); } }
  // came here from a model or a logo: show that service, ready to connect
  onMount(async () => {
    const at = app.serviceAt; app.serviceAt = '';
    if (!at || !list) return;
    const r = rows.find((x) => x.name === at);
    if (r?.key && !on(r)) open = r.name;
    await tick();
    const el = [...list.querySelectorAll<HTMLElement>('[data-service]')].find((x) => x.dataset.service === at);
    el?.scrollIntoView({ block: 'center' }); el?.classList.add('lit');
    el?.querySelector<HTMLElement>('input, button')?.focus({ preventScroll: true });
  });
  // looking for installed programs can take seconds on a busy computer, so the accounts do not wait for it
  onMount(() => { run(refreshModels); });
  onMount(async () => { const turn = app.claude.turn, calm = !app.claude.doing; found = await api.detect().catch(() => null); /* an answer from before an installation is out of date */ if (found && calm && turn === app.claude.turn) app.claude.state = found.claude as typeof app.claude.state; if (place) limits = await api.limits(place).catch(() => null); });
  onDestroy(() => { clearInterval(timer); if (attempt) api.signInCancel(place, attempt.id, attempt.attempt).catch(() => {}); });

  async function saveKey(id: string, v: string) {
    const wait = await run(() => api.setKey(id, v));
    if (wait === undefined) return;
    value = ''; open = '';
    await reload();
    toast(wait ? t('engineWaits') : v ? t('keySaved') : t('done'));
  }
  async function signIn(r: Row) {
    const [id, method] = r.oauth!;
    const a = await run(() => api.signIn(place, id, method));
    if (!a) return;
    attempt = { row: r.name, id, attempt: a.attemptID, mode: a.mode, code: '', note: a.instructions };
    link(a.url);
    clearInterval(timer);
    timer = setInterval(async () => {
      if (!attempt) return;
      const s = await api.signInStatus(place, id, a.attemptID).catch(() => null);
      if (!s || s.status === 'pending') return;
      clearInterval(timer);
      attempt = null;
      if (s.status === 'complete') { toast(`${r.name}: ${t('connected')}`); await run(refreshModels); } else toast(`${t('signInFailed')}${s.message ? `: ${s.message}` : ''}`, true);
    }, 1500);
  }
  async function out(r: Row) {
    if (r.key) return saveKey(r.key, '');
    const c = account(r);
    if (c?.id) await run(async () => { await api.signOut(c.id); await refreshModels(); });
  }
  async function addCustom(id: string, name: string, url: string, key: string, models: string[]) {
    if (!/^https:\/\/\S+$/.test(url) && !/^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?(\/\S*)?$/.test(url)) { toast(t('badUrl'), true); return; }
    // some engines hide a service without a key, so a local one gets a placeholder
    if (await run(() => api.setKey(id, key || 'none')) === undefined) return;
    await saveSettings({ custom: [...app.settings.custom.filter((c) => c.id !== id), { id, name, url: url.replace(/\/$/, ''), models }] });
    await reload();
    custom = { name: '', url: '', key: '', models: '' };
    open = '';
    toast(`${name}: ${t('connected')}`);
  }
  async function dropCustom(id: string) { await run(() => api.setKey(id, '')); await saveSettings({ custom: app.settings.custom.filter((c) => c.id !== id) }); await reload(); }
  const plan = $derived(used(limits));
</script>

{#snippet models(id: string, name: string)}{#if count(id) && !short}<button class="btn sm flat" onclick={() => choose(id, name)}>{t('nModels')} ({count(id)})</button>{/if}{/snippet}
{#snippet row(r: Row)}
  <div class="one" data-service={r.name}>
    <div class="row">
      <Logo id={r.logo} size={22} />
      <div class="grow"><b>{r.name}</b><p class="dim">{t(r.note)}</p></div>
      {#if r.external && app.claude.doing}
        {#if app.claude.doing === 'install'}<span class="dim s">{app.claude.size ? `${t('downloading')} ${mb(app.claude.got)} / ${mb(app.claude.size)} MB` : t('installing')}</span>{#if app.claude.size}<button class="btn sm flat" onclick={() => api.stopClaude()}>{t('cancel')}</button>{/if}{:else}<span class="dim s">{t('claudeLoginWait')}</span>{/if}
      {:else if r.external && on(r) && trouble(r) && app.claude.state === 'none'}<button class="btn sm main" onclick={installClaude}>{t('install')}</button>
      {:else if r.external && on(r) && trouble(r) && app.claude.state === 'out'}<button class="btn sm" onclick={() => loginClaude(place)}>{t('signIn')}</button>
      {:else if on(r)}{#if idle(r)}<button class="btn sm" onclick={() => useAccount(r)}>{t('useThis')}</button>{/if}{#if !trouble(r)}<span class="good row s"><Icon name="check" size={14} />{t('connected')}</span>{/if}{#if !idle(r)}{@render models(provider(r), r.name)}{/if}<button class="btn sm flat" onclick={() => out(r)}>{t('disconnect')}</button>
      {:else if r.key}<button class="btn sm" onclick={() => { open = open === r.name ? '' : r.name; value = ''; }}>{t('connect')}</button>
      {:else if r.oauth}<button class="btn sm" disabled={app.engine !== 'ready' || attempt?.row === r.name} onclick={() => signIn(r)}>{t('signIn')}</button>
      {:else if app.claude.state === 'none'}<button class="btn sm main" onclick={installClaude}>{t('install')}</button>
      {:else if app.claude.state}<button class="btn sm" disabled={!place} onclick={() => loginClaude(place)}>{t(app.claude.state === 'in' ? 'connect' : 'signIn')}</button>
      {:else}<span class="dim s">{t('checking')}</span>{/if}
    </div>
    {#if r.external && app.claude.doing === 'install'}<div class="bar" class:setup={!app.claude.size} role="progressbar" aria-label={t('install')} aria-valuemin="0" aria-valuemax="100" aria-valuenow={app.claude.size ? Math.round((app.claude.got / app.claude.size) * 100) : undefined}><i style:width="{app.claude.size ? (app.claude.got / app.claude.size) * 100 : 100}%"></i></div>{/if}
    {#if trouble(r) && !(r.external && app.claude.state !== 'in')}<p class="warn s" dir="auto">{trouble(r)}</p>{/if}
    {#if open === r.name && r.key}
      <form class="row" onsubmit={(e) => { e.preventDefault(); if (value.trim()) saveKey(r.key!, value); }}><input class="field mono" type="password" autocomplete="off" placeholder={t('key')} aria-label="{r.name} {t('key')}" bind:value /><button class="btn main" disabled={!value.trim()}>{t('save')}</button><button type="button" class="btn flat" onclick={() => link(r.get!)}>{t('getKey')}</button></form>
    {/if}
    {#if attempt?.row === r.name}
      <p class="sub">{t('signInWait')}</p>
      {#if attempt.note && /\w{4}-\w{4}/.test(attempt.note)}<p class="mono sel big">{attempt.note.match(/\w{4}-\w{4}/)![0]}</p>{/if}
      {#if attempt.mode === 'code'}<form class="row" onsubmit={(e) => { e.preventDefault(); run(() => api.signInCode(place, attempt!.id, attempt!.attempt, attempt!.code.trim())); }}><input class="field mono" placeholder={t('signInCode')} aria-label={t('signInCode')} bind:value={attempt.code} /><button class="btn main" disabled={!attempt.code.trim()}>{t('next')}</button></form>{/if}
    {/if}
  </div>
{/snippet}

<div class="all" bind:this={list}>
<div class="list">
  {#each rows.filter((r) => !r.more) as r}{@render row(r)}{/each}
  <div class="one" data-service="custom-ollama"><div class="row"><Logo id="ollama" size={22} /><div class="grow"><b>Ollama</b><p class="dim">{found && !found.ollama ? t('ollamaMissing') : t('ollamaNote')}</p></div>
    {#if app.settings.custom.some((c) => c.id === 'custom-ollama')}<span class="good row s"><Icon name="check" size={14} />{t('connected')}</span>{@render models('custom-ollama', 'Ollama')}<button class="btn sm flat" onclick={() => dropCustom('custom-ollama')}>{t('disconnect')}</button>
    {:else if found?.ollama}<button class="btn sm" onclick={() => addCustom('custom-ollama', 'Ollama', 'http://127.0.0.1:11434/v1', '', found!.ollama!)}>{t('connect')} ({found.ollama.length})</button>
    {:else}<button class="btn sm flat" onclick={() => link('https://ollama.com/download')}>{t('howInstall')}</button>{/if}</div></div>
  <div class="one" data-service="opencode"><div class="row"><Logo id="opencode" size={22} /><div class="grow"><b>{t('freeModels')}</b><p class="dim">{t('freeNote')}</p></div><button class="switch" class:on={app.settings.freeModels} role="switch" aria-checked={app.settings.freeModels} aria-label={t('freeModels')} onclick={() => saveSettings({ freeModels: !app.settings.freeModels })}></button></div></div>
</div>
{#if more || !short}
  <h3>{t('moreServices')}</h3>
  <div class="list">
    {#each rows.filter((r) => r.more) as r}{@render row(r)}{/each}
    {#each app.settings.custom.filter((c) => c.id !== 'custom-ollama') as c}<div class="one" data-service={c.id}><div class="row"><Logo id={service(`${c.name} ${c.url}`)} name={c.name} size={22} /><div class="grow"><b dir="auto">{c.name}</b><p class="dim mono cut">{c.url}</p></div>{@render models(c.id, c.name)}<button class="btn sm flat" onclick={() => dropCustom(c.id)}>{t('remove')}</button></div></div>{/each}
    <div class="one">
      <div class="row"><b class="grow">{t('customService')}</b><button class="btn sm" onclick={() => (open = open === '+' ? '' : '+')}>{t('add')}</button></div>
      {#if open === '+'}
        <form class="col" onsubmit={(e) => { e.preventDefault(); addCustom(`custom-${Date.now().toString(36)}`, custom.name.trim(), custom.url.trim(), custom.key.trim(), custom.models.split(/[,\u060c]/).map((m) => m.trim()).filter(Boolean)); }}>
          <input class="field" dir="auto" placeholder={t('serviceName')} aria-label={t('serviceName')} bind:value={custom.name} />
          <input class="field mono" placeholder={t('serviceUrl')} aria-label={t('serviceUrl')} bind:value={custom.url} />
          <input class="field mono" type="password" autocomplete="off" placeholder={t('key')} aria-label={t('key')} bind:value={custom.key} />
          <input class="field mono" placeholder={t('serviceModels')} aria-label={t('serviceModels')} bind:value={custom.models} />
          <button class="btn main" disabled={!custom.name.trim() || !custom.url.trim()}>{t('save')}</button>
        </form>
      {/if}
    </div>
  </div>
{:else}<button class="btn flat sm" onclick={() => (more = true)}>{t('moreServices')}</button>{/if}
</div>
{#if plan.length}<h3>{t('planLimits')}</h3>{#each plan as u (u.key)}<div class="row"><span class="grow sub">{t(u.name)}</span>{#if u.resetsAt}<span class="dim">{t('resets')} {when(u.resetsAt, app.settings.lang)}</span>{/if}<span class="mono">{Math.round(u.percent)}%</span></div>{/each}{/if}
<p class="dim">{t('keyNote')} {t('tokenNote')}</p>

<style>
.all { display: flex; flex-direction: column; gap: inherit; }
  .one:global(.lit) { background: var(--raise); box-shadow: inset 0 0 0 1px var(--line2); border-radius: 8px; }
.list { border: 1px solid var(--line); border-radius: 8px; }
  .one { padding: 11px 14px; display: flex; flex-direction: column; gap: 10px; }
  .one + .one { border-top: 1px solid var(--line); }
  b { font-weight: 600; }
  .s { font-size: 12.5px; gap: 5px; }
  .big { font-size: 18px; }
  .warn { color: var(--warn); }
  .bar { height: 4px; border-radius: 2px; background: var(--raise3); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 2px; background: var(--solid); transition: width 0.25s linear; }
  .bar.setup i { animation: wait 1.2s ease-in-out infinite alternate; }
  @keyframes wait { from { opacity: 0.35; } to { opacity: 1; } }
</style>
