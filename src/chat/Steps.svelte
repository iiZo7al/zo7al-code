<script lang="ts">
  import Icon from '../lib/Icon.svelte';
  import type { Word } from '../lib/i18n';
  import { fold, rise } from '../lib/motion';
  import { app, base, dir, loadChild, run, t } from '../lib/store.svelte';
  import { blend } from '../lib/stream';
  import type { Tool } from '../lib/types';
  import Self from './Steps.svelte';

  type Item = Tool | { type: 'reasoning'; text: string };
  let { list, live = false }: { list: Item[]; live?: boolean } = $props();
  let all = $state(false);
  let open = $state<Record<number, boolean>>({});
  let shown = $state<Record<number, boolean>>({});
  const names: Record<string, [Word, string]> = { read: ['toolRead', 'file'], edit: ['toolEdit', 'pen'], write: ['toolWrite', 'pen'], shell: ['toolShell', 'terminal'], grep: ['toolGrep', 'search'], glob: ['toolGlob', 'search'], webfetch: ['toolFetch', 'globe'], websearch: ['toolSearch', 'globe'], subagent: ['toolAgent', 'bot'], skill: ['toolSkill', 'plug'], question: ['toolQuestion', 'chat'], execute: ['toolCode', 'terminal'] };
  const label = (s: Item) => (s.type === 'reasoning' ? t('thought') : names[s.name] ? t(names[s.name][0]) : s.name);
  const pic = (s: Item) => (s.type === 'reasoning' ? 'clock' : (names[s.name]?.[1] ?? 'wrench'));
  function about(s: Item): string {
    if (s.type === 'reasoning') return '';
    const i = s.state.input || {};
    const p = i.path as string | undefined;
    if (p && ['read', 'edit', 'write'].includes(s.name)) { const d = dir() ?? ''; return p.toLowerCase().startsWith(d.toLowerCase()) ? p.slice(d.length + 1).replaceAll('\\', '/') || base(p) : p; }
    return String(i.command ?? i.pattern ?? i.url ?? i.query ?? i.description ?? i.id ?? '');
  }
  const out = (s: Tool) => s.state.error?.message || (s.state.content || []).map((c) => c.text || '').join('\n').trim();
  const child = (s: Tool) => (s.state.metadata?.sessionID ?? s.state.metadata?.sessionId) as string | undefined;
  async function toggle(i: number, s: Item) {
    shown[i] = !(shown[i] ?? full);
    if (shown[i] && s.type === 'tool' && s.name === 'subagent' && child(s)) await run(() => loadChild(child(s)!));
  }
  const inner = (id: string) => (app.messages[id] || []).filter((m) => m.type === 'assistant').flatMap((m) => blend(m, app.live[m.id])).filter((p) => p.type !== 'text') as Item[];
  // looking around is one line however many files it took; a change or a command always has its own
  const quiet = ['read', 'grep', 'glob', 'webfetch', 'websearch'];
  const rows = $derived.by(() => {
    const r: { at: number; items: Item[] }[] = [];
    list.forEach((s, i) => { const end = r[r.length - 1], was = end?.items[0]; if (s.type === 'tool' && quiet.includes(s.name) && was?.type === 'tool' && was.name === s.name) end.items.push(s); else r.push({ at: i, items: [s] }); });
    return r;
  });
  const KEEP = 5;
  const full = $derived(app.settings.view === 'full');
  const hidden = $derived(all || full || rows.length <= KEEP + 1 ? 0 : rows.length - KEEP);
  const failed = (s: Item) => s.type === 'tool' && s.state.status === 'error';
  const short = (s: Item) => about(s).split('/').pop() ?? '';
</script>

{#snippet one(s: Item, i: number, now: boolean)}
  <button class="one" class:poor={failed(s)} aria-expanded={shown[i] ?? full} onclick={() => toggle(i, s)}>
    {#if now}<i class="spin"></i>{:else}<Icon name={pic(s)} size={14} />{/if}<span class="what">{label(s)}</span><span class="mono cut about">{about(s)}</span>{#if failed(s)}<span class="s">{t('failed')}</span>{/if}<span class="chev" class:open={shown[i] ?? full}><Icon name="chevdown" size={12} /></span>
  </button>
  {#if shown[i] ?? full}
    <div class="more" transition:fold>
      {#if s.type === 'reasoning'}<div class="thought sel" dir="auto">{s.text}</div>
      {:else}
        {#if s.name === 'shell'}<pre class="out sel cmd">{s.state.input?.command}</pre>{/if}
        {#if s.name === 'edit'}<pre class="out sel"><span class="del">{s.state.input?.oldString}</span>
<span class="ins">{s.state.input?.newString}</span></pre>{/if}
        {#if child(s) && inner(child(s)!).length}<div class="nest"><Self list={inner(child(s)!)} /></div>{/if}
        <pre class="out sel" class:poor={failed(s)}>{out(s).slice(0, 20000) || t('noOutput')}</pre>
      {/if}
    </div>
  {/if}
{/snippet}
<div class="steps">
  {#if hidden}<button class="one" onclick={() => (all = true)}><Icon name="list" size={14} /><span class="what">+{hidden} {t('steps')}</span></button>{/if}
  {#each rows.slice(hidden) as r, n (r.at)}
    {@const now = live && n === rows.length - hidden - 1}
    <div in:rise={{ on: live, y: 4 }}>
      {#if r.items.length === 1}{@render one(r.items[0], r.at, now)}
      {:else}
        <button class="one" aria-expanded={open[r.at] ?? full} onclick={() => (open[r.at] = !(open[r.at] ?? full))}>
          {#if now}<i class="spin"></i>{:else}<Icon name={pic(r.items[0])} size={14} />{/if}<span class="what">{label(r.items[0])}</span><span class="n">{r.items.length}</span><span class="mono cut about">{r.items.map(short).join('  ')}</span><span class="chev" class:open={open[r.at] ?? full}><Icon name="chevdown" size={12} /></span>
        </button>
        {#if open[r.at] ?? full}<div class="nest" transition:fold>{#each r.items as s, k}{@render one(s, r.at + k, false)}{/each}</div>{/if}
      {/if}
    </div>
  {/each}
</div>

<style>
  .steps { display: flex; flex-direction: column; }
  .one { max-width: 100%; height: 26px; display: flex; align-items: center; gap: 8px; color: var(--text-3); text-align: start; }
  .one:hover { color: var(--text); }
  .one.poor { color: var(--bad); }
  .what { flex: none; color: var(--text-2); }
  .one:hover .what { color: var(--text); }
  .poor .what { color: inherit; }
  .n { flex: none; font-size: 11.5px; padding-inline: 5px; border-radius: 4px; background: var(--raise2); color: var(--text-2); font-variant-numeric: tabular-nums; }
  .about { min-width: 0; white-space: pre; }
  .s { font-size: 12px; flex: none; }
  .chev { display: inline-flex; opacity: 0; transition: rotate 0.16s var(--e-out), opacity 0.12s; }
  .one:hover .chev, .chev.open, .one:focus-visible .chev { opacity: 1; }
  .chev.open { rotate: 180deg; }
  .more, .nest { margin-inline-start: 6px; padding-inline-start: 15px; border-inline-start: 1px solid var(--line2); }
  .out { margin: 3px 0 6px; padding: 8px 11px; background: var(--frame); border: 1px solid var(--line); border-radius: 6px; font: 400 12px/1.6 var(--mono); max-height: 280px; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; direction: ltr; text-align: left; }
  .cmd { color: var(--text); }
  .del { display: block; background: var(--bad-bg); }
  .ins { display: block; background: var(--ok-bg); }
  .thought { padding: 2px 0 8px; color: var(--text-2); white-space: pre-wrap; line-height: 1.65; max-height: 320px; overflow: auto; }
  .spin { width: 12px; height: 12px; margin: 1px; flex: none; border: 1.5px solid var(--raise3); border-top-color: var(--text); border-radius: 50%; animation: spin 0.9s linear infinite; }
</style>
