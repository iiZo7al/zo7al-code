<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { md } from '../lib/md';
  import { glide } from '../lib/motion';
  import AddFrom from '../settings/AddFrom.svelte';
  import { app, link, openSkills, ownSkill, put, run, say, t, toast } from '../lib/store.svelte';
  import type { Got, Listed, Origin } from '../lib/types';
  let list = $state<Listed[]>([]), more = $state(false), total = $state(0), page = 0, loading = $state(false), error = $state('');
  let origins = $state<Record<string, Origin>>({}), newer = $state<Record<string, Origin> | null>(null), working = $state('');
  let got = $state<Got | null>(null), risks = $state<Record<string, string> | null>(null), wrong = $state('');
  const pick = $derived(app.shop.pick);
  const home = 'https://skills.sh';
  const learn = () => api.origins().then((o) => (origins = o)).catch(() => {});
  onMount(learn);
  const nameOf = (s: { source: string; slug: string }) => Object.entries(origins).find(([, o]) => o.source === s.source && o.slug === s.slug)?.[0];
  let turn = 0;
  async function load(next = false) {
    const q = app.shop.q.trim(), mine = ++turn;
    loading = true; error = '';
    try {
      const r = q.length > 1 ? await api.shopSearch(q) : await api.shopTop(next ? page + 1 : 0);
      if (mine !== turn) return;
      page = next ? page + 1 : 0;
      const seen = new Set(next ? list.map((x) => `${x.source}/${x.slug}`) : []);
      list = [...(next ? list : []), ...r.skills.filter((x) => { const k = `${x.source}/${x.slug}`; return !seen.has(k) && seen.add(k); })];
      more = r.more; if (q.length < 2) total = r.total;
    } catch (e) { if (mine === turn) { error = say(e); if (!next) list = []; } } finally { if (mine === turn) loading = false; }
  }
  // a pause in the typing asks once, not for every letter
  $effect(() => { app.shop.q; if (app.shop.mine) return; const n = setTimeout(() => load(), list.length || app.shop.q ? 260 : 0); return () => clearTimeout(n); });
  $effect(() => {
    const p = pick; let off = false;
    got = null; risks = null; wrong = '';
    if (!p) return;
    api.shopGet(p.source, p.slug).then((g) => { if (!off) got = g; }).catch((e) => { if (!off) wrong = say(e); });
    api.shopAudit(p.source, p.slug).then((r) => { if (!off) risks = r; }).catch(() => { if (!off) risks = {}; });
    return () => { off = true; };
  });
  async function install(p: { source: string; slug: string }, ready: Got | null = null) {
    working = `${p.source}/${p.slug}`;
    const wait = await run(async () => { const g = ready ?? (await api.shopGet(p.source, p.slug)); return api.skillAdd(g.id, [g.name]); });
    working = '';
    if (wait === undefined) return;
    toast(t(wait ? 'engineWaits' : 'skillAdded'));
    await learn();
    if (newer) { const k = nameOf(p); if (k) delete newer[k]; }
  }
  async function drop(name: string) { working = name; if (await run(() => api.skillRemove(name))) toast(t('engineWaits')); working = ''; delete origins[name]; await learn(); }
  async function check() { working = 'check'; const r = await run(api.shopNewer); working = ''; if (r) { newer = Object.fromEntries(r); if (!r.length) toast(t('allNew')); } }
  const mine = $derived(app.skills.map((s) => ({ ...s, own: ownSkill(s.path) })).sort((a, b) => Number(!!b.own) - Number(!!a.own)));
  // the engine lists a new skill only after it starts again
  const waiting = $derived(Object.keys(origins).filter((n) => !mine.some((m) => m.own === n)));
  const n = (x: number) => x.toLocaleString('en', { notation: x > 9999 ? 'compact' : 'standard', maximumFractionDigits: 1 });
  const scanners: Record<string, string> = { ath: 'Gen Agent Trust Hub', socket: 'Socket', snyk: 'Snyk' };
  const levels = { safe: 'riskSafe', low: 'riskLow', medium: 'riskMedium', high: 'riskHigh', critical: 'riskCritical' } as const;
  const level = (r: string) => (r in levels ? t(levels[r as keyof typeof levels]) : r);
  const text = $derived(got ? got.text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, '') : '');
  const bad = $derived(Object.values(risks ?? {}).some((r) => r === 'high' || r === 'critical'));
</script>

<div class="page"><div class="in">
  {#if pick}
    {@const have = nameOf(pick)}
    <button class="btn flat sm back" onclick={() => (app.shop.pick = null)}><Icon name="back" size={14} />{t('skills')}</button>
    <div class="row head"><div class="grow"><h1><bdi>{pick.name}</bdi>{#if pick.official}<span class="official"><Icon name="shield" size={13} />{t('official')}</span>{/if}</h1><p class="dim mono">{pick.source}</p></div>
      <button class="ibtn" title="skills.sh" aria-label={t('openOnSite')} onclick={() => link(`${home}/${pick!.source}/${pick!.slug}`)}><Icon name="external" size={15} /></button>
      {#if have}<button class="btn" disabled={!!working} onclick={() => { put(`/${have} `); }}>{t('useInChat')}</button><button class="btn flat" disabled={!!working} onclick={() => drop(have)}>{t('remove')}</button>
      {:else}<button class="btn" class:main={!bad} disabled={!got || !!working} onclick={() => install(pick!, got)}>{#if working}<Icon name="loader" size={14} />{/if}{t('install')}</button>{/if}</div>
    <dl>
      {#if pick.installs}<div><dt>{t('installs')}</dt><dd class="mono">{n(pick.installs)}</dd></div>{/if}
      {#each Object.entries(risks ?? {}) as [k, r]}<div><dt>{scanners[k] ?? k}</dt><dd class:good={r === 'safe' || r === 'low'} class:warn={r === 'medium'} class:poor={r === 'high' || r === 'critical'}>{level(r)}</dd></div>{:else}{#if risks}<div><dt>{t('safety')}</dt><dd class="dim">{t('notChecked')}</dd></div>{/if}{/each}
      {#if got}<div><dt>{t('files')}</dt><dd class="mono">{got.files}</dd></div>{/if}
    </dl>
    <p class="note" class:warn={bad || !!got?.programs}><Icon name={bad || got?.programs ? 'warn' : 'shield'} size={15} /><span>{t(bad ? 'skillRisky' : 'skillTrust')}{#if got?.programs}{' '}{t('skillPrograms')}: {got.programs}.{/if}</span></p>
    {#if wrong}<p class="poor">{wrong}</p>{:else if !got}<p class="dim row"><Icon name="loader" size={14} />{t('working')}</p>
    {:else}{#if got.paths.length > 1}<details><summary class="sub">{t('files')} ({got.paths.length})</summary><div class="paths mono sel">{#each got.paths as p}<div>{p}</div>{/each}</div></details>{/if}<div class="md text">{@html md(text)}</div>{/if}
  {:else}
    <div class="row"><div class="grow"><h1>{t('skills')}</h1><p class="sub">{t('skillsIntro')}</p></div>
      <div class="seg" {@attach glide()}><button class:on={!app.shop.mine} onclick={() => (app.shop.mine = false)}>skills.sh</button><button class:on={app.shop.mine} onclick={() => { app.shop.mine = true; learn(); }}>{t('installed')} ({mine.length})</button></div></div>
    {#if !app.shop.mine}
      <!-- svelte-ignore a11y_autofocus -->
      <label class="ask"><Icon name={loading ? 'loader' : 'search'} size={15} /><input dir="auto" autofocus placeholder={t('findSkill')} aria-label={t('findSkill')} bind:value={app.shop.q} /><button type="button" class="dim site" onclick={() => link(home)}>{total && app.shop.q.trim().length < 2 ? `${n(total)} ${t('nSkills')}` : 'skills.sh'}</button></label>
      {#if error}<div class="empty"><p class="poor">{error}</p><button class="btn sm" onclick={() => load()}>{t('retry')}</button></div>
      {:else if list.length}<div class="box">
        {#each list as s (`${s.source}/${s.slug}`)}{@const have = nameOf(s)}<div class="item"><button class="grow open" onclick={() => (app.shop.pick = s)}><b dir="auto">{s.name}</b>{#if s.official}<span class="official"><Icon name="shield" size={12} />{t('official')}</span>{/if}<span class="dim mono cut from">{s.source}</span></button><span class="dim num" title={t('installs')}><Icon name="download" size={12} />{n(s.installs)}</span>{#if have}<span class="good row have"><Icon name="check" size={13} />{t('installed')}</span>{:else}<button class="btn sm" disabled={!!working} aria-label="{t('install')} {s.name}" onclick={() => (app.shop.pick = s)}>{t('install')}</button>{/if}</div>{/each}
      </div>{#if more && app.shop.q.trim().length < 2}<button class="btn flat sm next" disabled={loading} onclick={() => load(true)}>{t('showMore')}</button>{/if}
      {:else if !loading}<p class="dim none">{t('noMatch')}</p>{/if}
    {:else}
      {#if Object.keys(origins).length}<div class="row"><span class="grow"></span><button class="btn sm" disabled={!!working} onclick={check}><Icon name={working === 'check' ? 'loader' : 'refresh'} size={13} />{t('checkUpdate')}</button></div>{/if}
      {#if waiting.length}<p class="dim">{waiting.join(t('comma'))}: {t('engineWaits')}</p>{/if}
      {#if mine.length}<div class="box">{#each mine as s (s.path)}<div class="item"><div class="grow open"><b class="mono">/{s.name}</b><p class="dim two" dir="auto">{s.description}</p></div>
        {#if s.own && newer?.[s.own]}<button class="btn sm main" disabled={!!working} onclick={() => install(newer![s.own])}>{t('updateNow')}</button>{/if}
        {#if origins[s.own]}{@const o = origins[s.own]}<button class="ibtn" title="skills.sh" aria-label="{t('openOnSite')} {s.name}" onclick={() => openSkills('', { name: s.name, slug: o.slug, source: o.source, installs: 0, official: false })}><Icon name="external" size={14} /></button>{/if}
        <button class="btn sm flat" onclick={() => put(`/${s.name} `)}>{t('useThis')}</button>{#if s.own}<button class="ibtn" title={t('remove')} aria-label="{t('remove')} {s.name}" disabled={!!working} onclick={() => drop(s.own)}><Icon name="trash" size={14} /></button>{/if}</div>{/each}</div>
      {:else}<p class="dim none">{t('noSkills')}</p>{/if}
      <h3>{t('skillGet')}</h3><div class="box"><AddFrom kind="skill" ideas={['anthropics/skills', 'obra/superpowers']} /></div>
    {/if}
  {/if}
</div></div>

<style>
  .page { height: 100%; overflow: auto; }
  .in { width: min(820px, 100%); margin-inline: auto; padding: 30px 24px 48px; display: flex; flex-direction: column; gap: 16px; }
  .in > :global(*) { flex: none; }
  h1 { font-size: 18px; display: flex; align-items: center; gap: 10px; }
  .ask { display: flex; align-items: center; gap: 9px; height: 38px; padding-inline: 12px 6px; background: var(--raise); border: 1px solid var(--line2); border-radius: 8px; color: var(--text-3); }
  .ask:focus-within { border-color: var(--text-3); }
  .ask input { flex: 1; min-width: 0; height: 100%; background: none; border: 0; outline: 0; color: var(--text); }
  .site { padding: 4px 8px; border-radius: 5px; font-size: 12.5px; }
  .site:hover { background: var(--raise2); color: var(--text); }
  .box { border: 1px solid var(--line); border-radius: 8px; overflow: hidden; }
  .item { display: flex; align-items: center; gap: 12px; min-height: 52px; padding-inline: 14px 10px; }
  .item + .item { border-top: 1px solid var(--line); }
  .item:hover { background: var(--raise); }
  .open { min-width: 0; padding-block: 8px; text-align: start; }
  .open b { font-weight: 600; }
  .from { display: block; font-size: 12px; text-align: start; }
  :global([dir='rtl']) .from { text-align: right; }
  .official { display: inline-flex; align-items: center; gap: 4px; margin-inline-start: 8px; font-size: 12px; font-weight: 400; color: var(--m-plan); }
  h1 .official { margin: 0; }
  .num { display: inline-flex; align-items: center; gap: 5px; font-variant-numeric: tabular-nums; font-size: 12.5px; }
  .have { gap: 5px; font-size: 12.5px; padding-inline: 8px; }
  .two { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; font-size: 12.5px; }
  :global([dir='rtl']) .two { text-align: right; }
  .next, .back { align-self: flex-start; }
  .back { margin-inline-start: -9px; margin-block: -10px -8px; }
  .none, .empty { text-align: center; padding: 40px; }
  .empty { display: grid; justify-items: center; gap: 12px; }
  dl { margin: 0; display: flex; flex-wrap: wrap; gap: 10px 32px; }
  dt { font-size: 12px; color: var(--text-3); }
  dd { margin: 0; }
  .note { display: flex; gap: 9px; color: var(--text-2); }
  .note :global(svg) { flex: none; margin-top: 2px; }
  .note.warn, dd.warn { color: var(--warn); }
  .paths { padding: 8px 0 0 12px; direction: ltr; text-align: left; font-size: 12px; color: var(--text-2); }
  summary { cursor: pointer; }
  .text { border-top: 1px solid var(--line); padding-top: 16px; }
</style>
