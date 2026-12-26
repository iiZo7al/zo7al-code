<script lang="ts">
  import { flip } from 'svelte/animate';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { fold, glide, moved } from '../lib/motion';
  import Logo from '../lib/Logo.svelte';
  import { app, isHome, label, logoOf, model, openChat, pickModels, modelName, refreshSessions, reload, run, t, toast } from '../lib/store.svelte';
  import type { Mode, Ref, Task, When } from '../lib/types';
  const blank = () => ({ id: '', name: '', text: '', project: app.project ?? app.home, mode: 'ask' as Mode, model: model() as Ref | null, kind: 'daily' as When['kind'], time: '09:00', days: [] as number[], minutes: 60, once: '' });
  let f = $state<ReturnType<typeof blank> | null>(null);
  const days = [...Array(7).keys()].map((d) => new Date(2023, 0, 1 + d));
  const lang = $derived(app.settings.lang === 'ar' ? 'ar-u-nu-latn' : 'en');
  const day = (d: Date, w: 'short' | 'long' = 'short') => d.toLocaleDateString(lang, { weekday: w });
  const clock = (m: number) => new Date(2023, 0, 1, Math.floor(m / 60), m % 60).toLocaleTimeString(lang, { hour: 'numeric', minute: '2-digit' });
  const date = (n: number) => new Date(n).toLocaleString(lang, { weekday: 'long', day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' });
  const says = (w: When) => w.kind === 'every' ? `${t('every')} ${w.minutes >= 60 && w.minutes % 60 === 0 ? `${w.minutes / 60} ${t('hours')}` : `${w.minutes} ${t('minutes')}`}` : w.kind === 'once' ? date(w.at) : `${w.days.length ? w.days.map((d) => day(days[d])).join(' ') : t('everyDay')} ${clock(w.at)}`;
  const local = (n: number) => { const d = new Date(n); return new Date(n - d.getTimezoneOffset() * 60000).toISOString().slice(0, 16); };
  function edit(x: Task) {
    const w = x.when;
    f = { ...blank(), id: x.id, name: x.name, text: x.text, project: x.project, mode: x.mode, model: x.model ?? null, kind: w.kind, ...(w.kind === 'daily' ? { time: `${String(Math.floor(w.at / 60)).padStart(2, '0')}:${String(w.at % 60).padStart(2, '0')}`, days: [...w.days] } : w.kind === 'every' ? { minutes: w.minutes } : { once: local(w.at) }) };
  }
  async function save() {
    if (!f) return;
    const [h, m] = f.time.split(':').map(Number);
    const when: When = f.kind === 'every' ? { kind: 'every', minutes: Math.max(5, f.minutes || 60) } : f.kind === 'once' ? { kind: 'once', at: new Date(f.once).getTime() } : { kind: 'daily', at: h * 60 + m, days: [...f.days].sort() };
    if (when.kind === 'once' && !(when.at > Date.now())) { toast(t('timePast'), true); return; }
    if (await run(() => api.saveTask({ id: f!.id, name: f!.name, text: f!.text, project: f!.project, mode: f!.mode, model: $state.snapshot(f!.model), when, on: true }))) { f = null; await run(reload); }
  }
  const put = (x: Task, on: boolean) => run(async () => { await api.saveTask({ ...$state.snapshot(x), on }); await reload(); });
  async function now(x: Task) { const id = await run(() => api.runTask(x.id)); if (id) await run(async () => { await reload(); await refreshSessions(); await openChat(id); }); }
</script>

<div class="page">
  <div class="in">
    <div class="row"><div class="grow"><h1>{t('tasks')}</h1><p class="sub">{t('tasksNote')}</p></div>{#if !f}<button class="btn main" onclick={() => (f = blank())}><Icon name="plus" />{t('newTask')}</button>{/if}</div>
    {#if f}
      <form class="form" transition:fold onsubmit={(e) => { e.preventDefault(); save(); }}>
        <!-- svelte-ignore a11y_autofocus -->
        <input class="field" dir="auto" autofocus required placeholder={t('taskName')} aria-label={t('taskName')} bind:value={f.name} />
        <textarea class="field" dir="auto" rows="4" required placeholder={t('taskText')} aria-label={t('taskText')} bind:value={f.text}></textarea>
        <div class="row wrap">
          <div class="seg" {@attach glide()}>{#each [['daily', 'atTime'], ['every', 'everySome'], ['once', 'onceOnly']] as const as [k, w]}<button type="button" class:on={f.kind === k} onclick={() => (f!.kind = k)}>{t(w)}</button>{/each}</div>
          {#if f.kind === 'daily'}
            <input class="field short" type="time" required aria-label={t('atTime')} bind:value={f.time} />
            <div class="days">{#each days as d, i}<button type="button" aria-pressed={f.days.includes(i)} title={day(d, 'long')} onclick={() => (f!.days = f!.days.includes(i) ? f!.days.filter((x) => x !== i) : [...f!.days, i])}>{day(d)}</button>{/each}</div>
          {:else if f.kind === 'every'}<input class="field short" type="number" min="5" required aria-label={t('minutes')} bind:value={f.minutes} /><span class="dim">{t('minutes')}</span>
          {:else}<input class="field date" type="datetime-local" required aria-label={t('onceOnly')} bind:value={f.once} />{/if}
        </div>
        <div class="row wrap">
          <select class="field sel1" aria-label={t('projects')} bind:value={f.project}>{#each app.projects as p}<option value={p.path}>{label(p.path)}</option>{/each}</select>
          <select class="field sel1" aria-label={t('mode')} bind:value={f.mode}>{#each ['plan', 'ask', 'edits', 'auto'] as m}<option value={m}>{t(m as Word)}</option>{/each}</select>
          <button type="button" class="btn" onclick={async () => { const m = await pickModels(t('pickModel')); if (m && f) f.model = m[0]; }}>{#if f.model}<Logo id={logoOf(f.model)} name={modelName(f.model)} size={15} />{/if}{modelName(f.model) || t('pickModel')}</button>
        </div>
        {#if f.mode === 'ask' || f.mode === 'edits'}<p class="dim">{t('taskAskNote')}</p>{/if}
        <div class="row"><button class="btn main" disabled={!f.name.trim() || !f.text.trim() || !f.model}>{t('save')}</button><button type="button" class="btn flat" onclick={() => (f = null)}>{t('cancel')}</button></div>
      </form>
    {/if}
    {#each [...app.tasks].sort((a, b) => Number(b.on) - Number(a.on) || a.next - b.next) as x (x.id)}
      <div class="task" class:off={!x.on} animate:flip={moved} out:fold>
        <button class="grow name" onclick={() => edit(x)}><b dir="auto">{x.name}</b><p class="dim">{says(x.when)}{isHome(x.project) ? '' : ` (${label(x.project)})`}</p>{#if x.on && x.next}<p class="dim">{t('nextRun')}: {date(x.next)}</p>{/if}{#if x.error}<p class="poor">{x.error}</p>{/if}</button>
        {#if x.chat && app.chats[x.chat]}<button class="btn sm flat" onclick={() => openChat(x.chat!)}>{t('lastRun')}</button>{/if}
        <button class="ibtn" title={t('runNow')} aria-label={t('runNow')} onclick={() => now(x)}><Icon name="play" size={14} /></button>
        <button class="switch" class:on={x.on} role="switch" aria-checked={x.on} aria-label={x.name} onclick={() => put(x, !x.on)}></button>
        <button class="ibtn" aria-label={t('delete')} onclick={() => run(async () => { await api.removeTask(x.id); await reload(); })}><Icon name="trash" size={14} /></button>
      </div>
    {:else}{#if !f}<p class="dim none">{t('noTasks')}</p>{/if}{/each}
  </div>
</div>

<style>
  .page { height: 100%; overflow: auto; }
  .in { width: min(780px, 100%); margin-inline: auto; padding: 30px 24px; display: flex; flex-direction: column; gap: 14px; }
  h1 { font-size: 18px; }
  .form { border: 1px solid var(--line2); border-radius: 8px; padding: 14px; display: flex; flex-direction: column; gap: 12px; }
  .wrap { flex-wrap: wrap; }
  .short { width: 120px; }
  .date { width: 220px; }
  .sel1 { width: auto; min-width: 150px; }
  .days { display: flex; gap: 4px; }
  .days button { height: 30px; padding-inline: 9px; border-radius: 6px; font-size: 12.5px; color: var(--text-2); background: var(--raise); }
  .days button[aria-pressed='true'] { background: var(--solid); color: var(--on-solid); }
  .task { display: flex; align-items: center; gap: 8px; padding: 9px 14px; border: 1px solid var(--line); border-radius: 8px; }
  .task.off .name { opacity: 0.6; }
  .name { text-align: start; }
  .name b { font-weight: 600; }
  .none { text-align: center; padding: 40px; }
</style>
