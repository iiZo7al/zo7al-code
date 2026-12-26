<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { app, base, run, t } from '../lib/store.svelte';
  import { fold, rise } from '../lib/motion';
  import type { Question, Tool } from '../lib/types';
  let { q }: { q: Question } = $props();
  let note = $state('');
  let input = $state<any>(null);
  let sent = $state(false);
  const titles: Record<string, Word> = { edit: 'askEdit', shell: 'askShell', read: 'askRead', external_directory: 'askOutside', webfetch: 'askFetch', websearch: 'askSearch', execute: 'askCode' };
  const why: Partial<Record<Question['why'], Word>> = { risky: 'whyRisky', outside: 'whyOutside', secret: 'whySecret' };
  onMount(async () => {
    if (!q.source || !['edit', 'execute', 'external_directory'].includes(q.action)) return;
    const m = await api.message(q.session, q.source.messageID).catch(() => null);
    input = (m?.content?.find((c) => c.type === 'tool' && c.id === q.source!.id) as Tool | undefined)?.state.input ?? null;
  });
  async function go(yes: boolean, always = false) {
    sent = true;
    if (await run(() => api.answer(q.id, yes, always, yes ? null : note).then(() => true))) app.questions = app.questions.filter((x) => x.id !== q.id);
    else sent = false;
  }
</script>

<section class="q" in:rise|global={{ y: 18 }} out:fold class:risk={q.why !== 'normal'} aria-label={t('needsYou')}>
  <div class="row"><Icon name={q.why === 'normal' ? 'shield' : 'warn'} /><h3>{titles[q.action] ? t(titles[q.action]) : `${t('askTool')}: ${q.action}`}</h3>{#if q.session !== q.root}<span class="dim">{t('fromAgent')}</span>{/if}</div>
  {#if q.command}<pre class="sel">{q.command}</pre>
  {:else if q.resources.some((r) => r !== '*')}<div class="mono sel res" title={q.resources.join('\n')}>{q.action === 'edit' ? q.resources.map((r) => (r.includes(':') ? r : r || base(r))).join('\n') : q.resources.join('\n')}</div>{/if}
  {#if q.action !== 'shell' && input}
    {#if input.oldString !== undefined}<pre class="sel"><span class="del">{input.oldString}</span><span class="ins">{input.newString}</span></pre>
    {:else if input.content ?? input.code ?? input.command}<pre class="sel" class:ins={!!input.content}>{String(input.content ?? input.code ?? input.command).slice(0, 8000)}</pre>{/if}
  {/if}
  {#if why[q.why]}<p class="warn">{t(why[q.why]!)}</p>{/if}
  <div class="row acts">
    <button class="btn main" disabled={sent} onclick={() => go(true)}>{t('allow')}</button>
    {#if q.always}<button class="btn" disabled={sent} onclick={() => go(true, true)}>{t('always')}</button>{/if}
    <button class="btn flat" disabled={sent} onclick={() => go(false)}>{t('deny')}</button>
    <input class="field grow" dir="auto" placeholder={t('denyWhy')} aria-label={t('denyWhy')} bind:value={note} onkeydown={(e) => { if (e.key === 'Enter' && note.trim()) go(false); }} />
  </div>
</section>

<style>
.q { border: 1px solid var(--line2); border-radius: 8px; padding: 12px; display: flex; flex-direction: column; gap: 10px; background: var(--raise); }
  .risk { border-color: color-mix(in srgb, var(--warn) 55%, transparent); }
  .risk > .row:first-child { color: var(--warn); }
  pre { margin: 0; padding: 8px 11px; background: var(--frame); border: 1px solid var(--line); border-radius: 6px; font: 400 12px/1.6 var(--mono); max-height: 260px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; direction: ltr; text-align: left; }
  .res { white-space: pre-wrap; overflow-wrap: anywhere; text-align: left; color: var(--text-2); }
  .del { display: block; background: var(--bad-bg); }
  .ins { display: block; background: var(--ok-bg); }
  .warn { color: var(--warn); }
  .acts { flex-wrap: wrap; }
  .acts .field { min-width: 190px; background: none; }
</style>
