<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { md } from '../lib/md';
  import Logo from '../lib/Logo.svelte';
  import { app, busy, flag, load, logoOf, modelName, openChat, run, t, toast } from '../lib/store.svelte';
  import { blend } from '../lib/stream';
  const list = $derived(app.sessions.filter((s) => app.chats[s.id]?.group === app.group).slice().reverse());
  const ask = $derived(app.messages[list[0]?.id]?.find((m) => m.type === 'user')?.text ?? '');
  $effect(() => { list.map((s) => s.id).forEach((id) => { if (!app.messages[id]?.length) run(() => load(id)); }); });
  const answer = (id: string) => (app.messages[id] || []).filter((m) => m.type === 'assistant').flatMap((m) => blend(m, app.live[m.id])).filter((p) => p.type === 'text').map((p) => (p as { text: string }).text).join('\n\n');
  const wrong = (id: string) => (app.messages[id] || []).find((m) => m.error)?.error?.message ?? '';
  const waits = (id: string) => app.questions.some((q) => q.root === id);
  const changes = (id: string) => (app.points[id] || []).flatMap((p) => p.changes);
  /** Keeps one answer: its work joins the project and the others leave the list. */
  async function keep(id: string) {
    if (app.chats[id].branch && changes(id).length && !(await run(() => api.merge(id, app.sessions.find((s) => s.id === id)?.title || 'Zo7al Code').then(() => true)))) return;
    for (const s of list) if (s.id !== id) await flag(s.id, { archived: true });
    toast(t(app.chats[id].branch ? 'merged' : 'done'));
    await openChat(id);
  }
</script>

<div class="wrap">
  <div class="head"><h2 class="cut" dir="auto">{ask || t('compare')}</h2></div>
  <div class="cols" style:--n={list.length}>
    {#each list as s (s.id)}
      {@const c = changes(s.id)}
      <section>
        <div class="row top"><Logo id={logoOf(s.model)} name={modelName(s.model)} /><b class="cut grow" dir="ltr">{modelName(s.model)}</b>{#if s.cost > 0}<span class="dim">${s.cost.toFixed(4)}</span>{/if}{#if busy(s.id)}<i aria-label={t('working')}></i>{/if}</div>
        <div class="body">
          {#if waits(s.id)}<button class="btn main sm" onclick={() => openChat(s.id)}>{t('needsYou')}</button>{/if}
          {#if answer(s.id)}<div class="md">{@html md(answer(s.id), t('showPage'))}</div>{:else if wrong(s.id)}<p class="poor sel">{wrong(s.id)}</p>{:else}<p class="dim">{t(busy(s.id) ? 'working' : 'noOutput')}</p>{/if}
        </div>
        {#if c.length}<div class="files">{#each c.slice(0, 5) as f}<div class="row"><span class="mono cut grow">{f.path}</span><span class="mono good">+{f.added}</span><span class="mono poor">-{f.removed}</span></div>{/each}</div>{/if}
        <div class="row foot"><button class="btn sm" onclick={() => openChat(s.id)}>{t('openIt')}</button><button class="btn sm main grow" disabled={busy(s.id)} onclick={() => keep(s.id)}><Icon name="check" size={14} />{t('keepThis')}</button></div>
      </section>
    {/each}
  </div>
</div>

<style>
  h2 { font-size: 14px; }
  .wrap { height: 100%; display: flex; flex-direction: column; }
  .head { padding: 10px 16px; }
  .cols { flex: 1; min-height: 0; display: grid; grid-template-columns: repeat(var(--n), minmax(270px, 1fr)); overflow-x: auto; border-top: 1px solid var(--line); }
  section { display: flex; flex-direction: column; min-height: 0; }
  section + section { border-inline-start: 1px solid var(--line); }
  .top { height: 38px; padding-inline: 16px; }
  .body { flex: 1; overflow: auto; padding: 4px 16px 16px; }
  .files { padding: 8px 16px; border-top: 1px solid var(--line); direction: ltr; }
  .foot { padding: 12px 16px; border-top: 1px solid var(--line); }
  i { width: 14px; height: 14px; border: 1.5px solid var(--raise3); border-top-color: var(--text); border-radius: 50%; animation: spin 0.9s linear infinite; }
</style>
