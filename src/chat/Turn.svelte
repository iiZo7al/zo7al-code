<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import { md } from '../lib/md';
  import { rise } from '../lib/motion';
  import { app, busy, chat, fork, rewind, second, send, setMode, speak, t, toast } from '../lib/store.svelte';
  import { blend, type Turn } from '../lib/stream';
  import { draw } from '../lib/diagram';
  import { split } from '../lib/findings';
  import type { Mode, Part, Tool } from '../lib/types';
  import Findings from './Findings.svelte';
  import ChangesCard from './ChangesCard.svelte';
  import Steps from './Steps.svelte';

  let { turn, last }: { turn: Turn; last: boolean } = $props();
  const id = $derived(app.chat!);
  const working = $derived(last && busy());
  const point = $derived((app.points[id] || []).find((p) => p.message === turn.key));
  // only what happens while the chat is open moves; what was already in it just appears
  const born = Date.now();
  let worked = $state(false);
  $effect(() => { if (working) worked = true; });
  const words = () => blocks.filter((b) => b.kind === 'text').map((b) => (b as { text: string }).text).join('\n\n');
  type Block = { kind: 'steps'; list: (Tool | { type: 'reasoning'; text: string })[] } | { kind: 'text'; text: string } | { kind: 'error'; text: string } | { kind: 'summary'; text: string };
  // tools and thoughts in a row fold into one line, so the answer is what stands out
  const blocks = $derived.by(() => {
    const out: Block[] = [];
    for (const m of turn.replies) {
      if (m.type === 'compaction') { if (m.summary) out.push({ kind: 'summary', text: m.summary }); continue; }
      for (const p of blend(m, app.live[m.id]) as Part[]) {
        const end = out[out.length - 1];
        if (p.type === 'text') { if (p.text.trim()) out.push({ kind: 'text', text: p.text }); }
        else if (p.type === 'reasoning' && !p.text.trim()) continue;
        else if (end?.kind === 'steps') end.list.push(p);
        else out.push({ kind: 'steps', list: [p] });
      }
      if (m.error && !/abort|interrupt/i.test(m.error.type)) out.push({ kind: 'error', text: m.error.message });
    }
    return out;
  });
  // a finished plan can be put to work with one click
  const planned = $derived(last && !working && !busy() && chat()?.mode === 'plan' && !!turn.user && turn.user.text !== t('secondText') && !app.queue[id]?.length && blocks[blocks.length - 1]?.kind === 'text');
  const proceed = async (m: Mode) => { await setMode(m); if (chat()?.mode === m) send(t('planGo'), []); };
</script>

{#if turn.user}
  <div class="you" data-turn={turn.key} class:waiting={turn.user.waiting} in:rise|global={{ on: turn.key === 'sent' || (born - turn.user.time.created < 3000 && turn.user.text !== app.sent?.text), y: 34 }}>
    <div class="bubble">
      {#if turn.user.files?.length}<div class="files">{#each turn.user.files as f}{#if f.mime.startsWith('image/') && f.data}<img src="data:{f.mime};base64,{f.data}" alt={f.name ?? ''} />{:else}<span class="chip cut"><Icon name="file" size={13} />{f.name}</span>{/if}{/each}</div>{/if}
      <div class="sel text" dir="auto">{turn.user.text}</div>
    </div>
    <div class="tools">
      {#if turn.user.waiting}<span class="dim">{t('waiting')}</span>
      {:else if !busy() && turn.key !== 'sent'}
        <button class="ibtn" title={t('rewindHere')} aria-label={t('rewindHere')} onclick={() => rewind(id, turn.key)}><Icon name="undo" size={14} /></button>
        <button class="ibtn" title={t('forkHere')} aria-label={t('forkHere')} onclick={() => fork(id, turn.key)}><Icon name="branch" size={14} /></button>
      {/if}
    </div>
  </div>
{/if}
{#if blocks.length || working || point?.changes.length}
  <div class="reply" data-answer={turn.key}>
    {#each blocks as b, i}
      {#if b.kind === 'steps'}{#if app.settings.view !== 'clean' || (working && i === blocks.length - 1)}<Steps list={b.list} live={working && i === blocks.length - 1} />{/if}
      {:else if b.kind === 'text'}{#each split(b.text) as part}{#if typeof part === 'string'}<div class="md" in:rise={{ on: working, y: 6 }} {@attach draw(part, !(working && i === blocks.length - 1), app.theme)}>{@html md(part, t('showPage'))}</div>{:else}<Findings list={part} />{/if}{/each}
      {:else if b.kind === 'summary'}<details><summary class="sub">{t('summary')}</summary><div class="md">{@html md(b.text)}</div></details>
      {:else}<div class="error sel" dir="auto"><Icon name="warn" />{b.text}</div>{/if}
    {/each}
    {#if working && blocks[blocks.length - 1]?.kind !== 'steps'}<div class="now" data-mode={chat()?.mode} in:rise={{ y: 6 }}><i></i>{t(blocks.length ? 'working' : 'thinking')}</div>{/if}
    {#if point && (point.changes.length || point.skipped.length) && !working}<ChangesCard {point} fresh={worked} />{/if}
    {#if planned}<div class="plan" in:rise={{ on: worked }}><Icon name="map" size={15} /><span class="grow">{t('planReady')}</span><button class="btn sm flat" onclick={() => proceed('ask')}>{t('planAsk')}</button><button class="btn sm main" onclick={() => proceed('edits')}>{t('planDo')}</button></div>{/if}
    {#if !working && blocks.some((b) => b.kind === 'text')}
      <div class="tools under">
        <button class="ibtn" title={t('copy')} aria-label={t('copy')} onclick={() => { navigator.clipboard.writeText(words()); toast(t('copied')); }}><Icon name="copy" size={14} /></button>
        <button class="ibtn" title={t('readAloud')} aria-label={t('readAloud')} onclick={() => speak(words())}><Icon name="speaker" size={14} /></button>
        {#if last}<button class="ibtn" title={t('secondTitle')} aria-label={t('secondTitle')} onclick={() => second(id)}><Icon name="users" size={14} /></button>{/if}
      </div>
    {/if}
  </div>
{/if}

<style>
.you { display: flex; flex-direction: column; align-items: flex-end; }
  .bubble { max-width: 82%; background: var(--bubble); color: var(--bubble-text); border-radius: var(--bubble-round); padding: 8px 13px; }
  .text { white-space: pre-wrap; overflow-wrap: anywhere; font-size: 14px; line-height: 1.6; }
  .waiting .bubble { opacity: 0.6; }
  .tools { position: relative; height: 28px; display: flex; align-items: center; opacity: 0; transition: opacity 0.12s; }
  .under { margin-block: -6px -12px; margin-inline-start: -7px; }
  .reply:hover .under, .you:hover .tools, .tools:focus-within, .waiting .tools { opacity: 1; }
  .files { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 6px; }
  .files img { max-width: 220px; max-height: 160px; border-radius: 6px; }
  .chip { display: inline-flex; align-items: center; gap: 6px; background: var(--raise3); border-radius: 5px; padding: 2px 8px; font-size: 12.5px; max-width: 240px; }
  .reply { display: flex; flex-direction: column; gap: 12px; margin-top: -26px; }
  .error { display: flex; gap: 9px; background: var(--bad-bg); color: var(--bad); padding: 9px 12px; border-radius: 8px; overflow-wrap: anywhere; }
  .plan { display: flex; align-items: center; gap: 8px; padding: 6px; padding-inline-start: 12px; border: 1px solid var(--line2); border-radius: 8px; }
  .plan > :global(svg) { color: var(--m-plan); flex: none; }
  .now { display: flex; align-items: center; gap: 9px; color: var(--text-2); }
  .now i { width: 12px; height: 12px; margin-inline: 1px; border: 1.5px solid var(--raise3); border-top-color: var(--text); border-radius: 50%; animation: spin 0.9s linear infinite; }
  summary { cursor: pointer; }
</style>
