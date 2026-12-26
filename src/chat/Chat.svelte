<script lang="ts">
  import { picture } from '../lib/looks';
  import type { Word } from '../lib/i18n';
  import { tick } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { pop, still } from '../lib/motion';
  import Mark from '../lib/Mark.svelte';
  import { app, busy, chat, isHome, pickProject, put, openTab, rootOf, run, say, session, t, toast } from '../lib/store.svelte';
  import { turns } from '../lib/stream';
  import Composer from './Composer.svelte';
  import Find from './Find.svelte';
  import FormCard from './FormCard.svelte';
  import Question from './Question.svelte';
  import Turn from './Turn.svelte';

  let box = $state<HTMLElement>();
  let near = $state(true);
  let composer = $state<ReturnType<typeof Composer>>();
  const list = $derived(app.chat ? turns(app.messages[app.chat] || []) : []);
  // gone as soon as the real message is in the list
  const sent = $derived(app.sent?.on && app.sent.chat === app.chat && list.filter((x) => x.user).pop()?.user?.text !== app.sent.text ? app.sent : null);
  const questions = $derived(app.questions.filter((q) => q.root === app.chat));
  const forms = $derived(app.forms.filter((f) => rootOf(f.sessionID) === app.chat));
  const down = () => box && (box.scrollTop = box.scrollHeight);
  $effect(() => {
    app.chat; near = true;
    tick().then(() => { down(); if (!still()) box?.firstElementChild?.animate({ opacity: [0, 1] }, { duration: 260, easing: 'ease-out' }); });
  });
  $effect(() => {
    if (!box) return;
    // follow new text only while the reader is at the end
    const o = new ResizeObserver(() => near && down());
    o.observe(box.firstElementChild!); o.observe(box);
    return () => o.disconnect();
  });
  // a search result opens its chat at the message it found
  $effect(() => {
    const m = app.jump, turn = m && list.find((x) => x.key === m || x.replies.some((r) => r.id === m));
    if (!turn) return;
    app.jump = '';
    setTimeout(() => {
      const el = box?.querySelector<HTMLElement>(`[data-${turn.key === m ? 'turn' : 'answer'}="${turn.key}"]`);
      if (!el) return;
      near = false;
      el.scrollIntoView({ block: 'start' });
      el.classList.add('found');
      setTimeout(() => el.classList.remove('found'), 2200);
    }, 60);
  });
  // words picked in the chat can be quoted in the next message, or asked about on the side
  let picked = $state<{ x: number; y: number; text: string } | null>(null);
  function lift() {
    const s = getSelection(), text = s?.toString().trim() ?? '';
    if (!s || !text || !s.rangeCount || !(s.anchorNode?.parentElement?.closest('.md, .text'))) { picked = null; return; }
    const r = s.getRangeAt(0).getBoundingClientRect(), w = box!.getBoundingClientRect();
    picked = { x: Math.min(Math.max(r.left + r.width / 2 - w.left, 110), w.width - 110), y: Math.max(r.top - w.top - 40, 6) + box!.offsetTop, text: text.slice(0, 6000) };
  }
  const quoted = () => picked!.text.split('\n').map((l) => `> ${l}`).join('\n');
  function use(aside: boolean) { const q = quoted(); picked = null; getSelection()?.removeAllRanges(); if (aside) { app.sideDraft = `${q}\n\n`; openTab('aside'); } else put(`${q}\n\n`); }
  const scene = $derived(app.looks.find((l) => l.id === app.theme && l.scene));
  async function merge() {
    const id = app.chat!;
    if (await run(() => api.merge(id, session()?.title || 'Zo7al Code').then(() => true))) toast(t('merged'));
  }
  const ideas = $derived<Word[]>(isHome(app.project) ? ['talk1', 'talk2', 'talk3'] : ['idea1', 'idea2', 'idea3']);
</script>

<div class="wrap">
  {#if scene}<div class="scene" style:--veil={app.chat || sent ? Math.max(scene.veil, 0.7) : scene.veil} aria-hidden="true"><img src={picture(scene.scene, still())} alt="" /></div>{/if}
  {#if chat()?.branch}
    <div class="copybar"><Icon name="branch" size={14} /><span class="grow">{t('copyBar')}</span><button class="btn sm" disabled={busy()} onclick={merge}>{t('mergeCopy')}</button></div>
  {/if}
  {#if !app.project}
    <div class="empty"><Mark size={36} /><h1>{t('welcomeFolder')}</h1><p class="sub">{t('welcomeFolderText')}</p><button class="btn main" onclick={pickProject}><Icon name="folder" />{t('openFolder')}</button></div>
  {:else}
    {#if !app.chat && !sent}
      <div class="empty">
        <Mark size={36} />
        <h1>{t(isHome(app.project) ? 'helloGeneral' : 'hello')}</h1>
        <p class="sub">{t(isHome(app.project) ? 'helloGeneralNote' : 'helloNote')}</p>
        <div class="ideas">{#each ideas as k}<button onclick={() => composer?.put(t(k))}><span class="grow">{t(k)}</span><Icon name="right" size={14} /></button>{/each}</div>
      </div>
    {:else}
      {#if app.finding}<Find box={box?.firstElementChild as HTMLElement} watch={[app.messages[app.chat!], app.settings.view]} />{/if}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="scroll" bind:this={box} onmouseup={() => setTimeout(lift)} onscroll={() => { picked = null; if (box) near = box.scrollHeight - box.scrollTop - box.clientHeight < 60; }}>
        <div class="column">
          {#each list as turn, i (turn.key)}<Turn {turn} last={i === list.length - 1} />{/each}
          {#if sent}<Turn turn={{ key: 'sent', user: { id: 'sent', type: 'user', time: { created: Date.now() }, text: sent.text, files: sent.files.map((f) => ({ name: f.name, mime: f.mime, data: f.uri.split(',')[1] })) }, replies: [] }} last={false} />{/if}
          {#each questions as q (q.id)}<Question {q} />{/each}
          {#each forms as f (f.id)}<FormCard {f} />{/each}
        </div>
      </div>
    {/if}
    {#if picked}<div class="lift" style:left="{picked.x}px" style:top="{picked.y}px" transition:pop><button class="btn sm flat" onclick={() => use(false)}><Icon name="quote" size={13} />{t('quote')}</button><button class="btn sm flat" onclick={() => use(true)}><Icon name="aside" size={13} />{t('askAside')}</button></div>{/if}
    <div class="foot">{#if !near && (app.chat || sent)}<button class="ibtn jump" transition:pop={{ from: 10 }} aria-label={t('next')} onclick={() => { near = true; box?.scrollTo({ top: box.scrollHeight, behavior: still() ? 'auto' : 'smooth' }); }}><Icon name="chevdown" /></button>{/if}<Composer bind:this={composer} /></div>
  {/if}
</div>

<style>
.wrap { height: 100%; display: flex; flex-direction: column; position: relative; isolation: isolate; }
  .scene { position: absolute; inset: 0; z-index: -1; overflow: hidden; }
  .scene img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .scene::after { content: ''; position: absolute; inset: 0; background: var(--panel); opacity: var(--veil); transition: opacity 0.3s; }
  .scroll { flex: 1; overflow: auto; }
  .column { width: min(780px, 100%); margin-inline: auto; padding: 22px 24px 24px; display: flex; flex-direction: column; gap: 20px; }
  .empty { flex: 1; width: min(780px, 100%); margin-inline: auto; display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-end; gap: 6px; padding: 24px 24px 20px; }
  .empty h1 { font-size: 22px; margin-top: 10px; }
  .empty .sub { max-width: 60ch; }
  .empty .btn { margin-top: 10px; }
  .ideas { align-self: stretch; margin-top: 16px; border-top: 1px solid var(--line); }
  .ideas button { width: 100%; height: 36px; display: flex; align-items: center; padding-inline: 4px; border-bottom: 1px solid var(--line); color: var(--text-2); text-align: start; transition: color 0.12s, padding 0.16s var(--e-out); }
  .ideas button:hover { color: var(--text); padding-inline: 10px; background: var(--raise); }
  .foot { position: relative; flex: none; }
  .lift { position: absolute; z-index: 15; translate: -50% 0; display: flex; padding: 3px; background: var(--raise); border: 1px solid var(--line2); border-radius: 8px; box-shadow: var(--shadow); white-space: nowrap; }
  .jump { position: absolute; bottom: calc(100% + 6px); inset-inline-start: 50%; translate: 50% 0; background: var(--raise2); border: 1px solid var(--line2); }
  :global([dir='ltr']) .jump { translate: -50% 0; }
  .copybar { display: flex; align-items: center; gap: 9px; padding: 5px 14px; border-bottom: 1px solid var(--line); font-size: 12.5px; color: var(--text-2); }
</style>
