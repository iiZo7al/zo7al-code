<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, link, openTab, run, t, toast, type Tab, windows } from '../lib/store.svelte';
  let { tab, dir }: { tab: Tab; dir: string } = $props();
  let past = $state<string[]>([]), at = $state(-1);
  let typed = $state('');
  let turn = $state(0);
  let programs = $state<{ name: string; command: string; port: number }[]>([]);
  const url = $derived(past[at] ?? '');
  function go(n: number) { at += n; typed = past[at]; name(); }
  const name = () => { try { tab.title = new URL(url).host; } catch { tab.title = ''; } };
  function open(u: string) {
    let s = u.trim();
    if (/^\d+$/.test(s)) s = `localhost:${s}`;
    if (!/^https?:/.test(s)) s = `http://${s}`;
    if (!/^http:\/\/(localhost|127\.0\.0\.1)(:\d+)?(\/|$)/.test(s)) { toast(t('previewLocal'), true); return; }
    past = [...past.slice(0, at + 1), s]; at = past.length - 1; typed = s; turn++; name();
  }
  $effect(() => { const u = tab.url; if (u) { tab.url = ''; open(u); } });
  const site = () => run(async () => open(await api.preview(dir)));
  // what the project itself says starts it: .claude/launch.json, then package.json
  $effect(() => {
    const d = dir; let off = false;
    Promise.all([api.read(d, '.claude/launch.json').then((f) => JSON.parse(f.text).configurations ?? []).catch(() => []), api.scripts(d).catch(() => [])]).then(([l, s]) => {
      if (off) return;
      const quote = (x: string) => (/^[\w@%+=:,./\\-]+$/.test(x) ? x : `'${x.replaceAll("'", windows() ? "''" : "'\\''")}'`);
      programs = [
        ...(Array.isArray(l) ? l : []).filter((c) => typeof c?.runtimeExecutable === 'string').map((c) => ({ name: String(c.name ?? c.runtimeExecutable), command: `${!windows() || quote(c.runtimeExecutable) === c.runtimeExecutable ? '' : '& '}${[c.runtimeExecutable, ...(c.runtimeArgs ?? [])].map((x) => quote(String(x))).join(' ')}`, port: Number(c.port) || 0 })),
        ...s.filter(([n]) => /^(dev|start|serve|preview)$/.test(n)).map(([n, command]) => ({ name: n, command, port: 0 })),
      ];
    });
    return () => { off = true; };
  });
  let waiting = $state('');
  // the page opens by itself once the program says where it is
  $effect(() => { const s = app.servers.at(-1); if (waiting && s && !old.includes(s)) { waiting = ''; open(s); } });
  let old: string[] = [];
  function start(p: (typeof programs)[number]) {
    old = [...app.servers]; waiting = p.name;
    openTab('terminal', { fresh: true, title: p.name, command: p.command, dir });
    app.panel.at = tab.id;
    if (p.port) { const u = `http://localhost:${p.port}`; const n = setInterval(async () => { if (!waiting) { clearInterval(n); return; } if (await api.portOpen(p.port).catch(() => false)) { clearInterval(n); if (waiting) { waiting = ''; open(u); } } }, 1000); setTimeout(() => clearInterval(n), 90_000); }
  }
</script>

<div class="wrap">
  <form class="row bar" onsubmit={(e) => { e.preventDefault(); if (typed.trim()) open(typed); }}>
    <button type="button" class="ibtn" title={t('back')} aria-label={t('back')} disabled={at < 1} onclick={() => go(-1)}><Icon name="left" size={15} /></button>
    <button type="button" class="ibtn" title={t('forward')} aria-label={t('forward')} disabled={at >= past.length - 1} onclick={() => go(1)}><Icon name="fore" size={15} /></button>
    <button type="button" class="ibtn" title={t('refresh')} aria-label={t('refresh')} disabled={!url} onclick={() => turn++}><Icon name="refresh" size={15} /></button>
    <input class="field mono" placeholder="localhost:3000" aria-label={t('previewNote')} bind:value={typed} />
    <button type="button" class="ibtn" title={t('openBrowser')} aria-label={t('openBrowser')} disabled={!url} onclick={() => link(url)}><Icon name="external" size={15} /></button>
  </form>
  {#if url}{#key `${at} ${turn}`}<iframe src={url} title={t('preview')} sandbox="allow-scripts allow-forms allow-same-origin allow-modals" referrerpolicy="no-referrer"></iframe>{/key}
  {:else}
    <div class="empty">
      <div class="servers">
        {#each app.servers as s}<button class="one" onclick={() => open(s)}><Icon name="globe" size={15} /><span class="grow">{t('foundServer')}</span><span class="mono dim">{s.replace(/^https?:\/\//, '')}</span></button>{/each}
        {#each programs as p}<div class="one"><Icon name="server" size={15} /><span class="grow cut" title={p.command}>{p.name}</span>{#if p.port}<span class="mono dim">:{p.port}</span>{/if}<button class="ibtn play" title="{t('startServer')}: {p.command}" aria-label="{t('startServer')} {p.name}" disabled={!!waiting} onclick={() => start(p)}><Icon name={waiting === p.name ? 'loader' : 'play'} size={13} /></button></div>{/each}
        <button class="one" onclick={site}><Icon name="file" size={15} /><span class="grow">{t('previewSite')}</span></button>
      </div>
    </div>
    <p class="dim tip">{t('previewNote')}</p>
  {/if}
</div>

<style>
  .wrap { height: 100%; display: flex; flex-direction: column; }
  .bar { padding: 6px 8px; gap: 2px; border-bottom: 1px solid var(--line); direction: ltr; }
  .bar .field { height: 28px; text-align: left; margin-inline: 4px; }
  .bar .ibtn:disabled { color: var(--text-3); }
  iframe { flex: 1; border: 0; background: #fff; }
  .empty { flex: 1; display: grid; place-items: center; padding: 24px; }
  .servers { width: min(400px, 100%); display: flex; flex-direction: column; gap: 8px; }
  .one { width: 100%; height: 46px; display: flex; align-items: center; gap: 10px; padding-inline: 12px 10px; border: 1px solid var(--line); border-radius: 8px; color: var(--text-2); text-align: start; }
  button.one:hover { background: var(--raise); color: var(--text); }
  .play { background: var(--raise3); color: var(--text); }
  .tip { text-align: center; padding: 0 24px 20px; }
</style>
