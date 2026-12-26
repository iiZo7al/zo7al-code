<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { fade, sheet } from '../lib/motion';
  import { app, attach, openAt, openChat, openPath, run, say, showPage, t } from '../lib/store.svelte';
  const i = $derived(app.viewing!);
  const close = () => (app.viewing = null);
  let uri = $state(''), text = $state<string | null>(null), wrong = $state(''), frame = $state(''), mime = $state('');
  // one thing at a time; what is slow to arrive must not cover the one opened after it
  $effect(() => {
    const id = i.id, page = i.kind === 'page'; let off = false;
    uri = ''; text = null; wrong = ''; frame = '';
    api.libraryContent(id).then(async (c) => {
      if (off) return;
      mime = c.mime;
      if (c.mime.startsWith('image/')) { uri = `data:${c.mime};base64,${c.data}`; return; }
      let s = '';
      try { s = new TextDecoder('utf-8', { fatal: true }).decode(Uint8Array.from(atob(c.data), (x) => x.charCodeAt(0))); } catch { wrong = t('notText'); return; }
      text = s;
      if (page && id.startsWith('page:')) { const u = await api.page(s, false); if (!off) frame = u; }
    }).catch((e) => { if (!off) wrong = say(e); });
    return () => { off = true; };
  });
  async function use() { const x = i; if (await run(() => attach(x))) { close(); app.view = 'chat'; } }
  async function inProject() { const x = i; close(); await openChat(x.session); openPath(x.path); }
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') { e.stopPropagation(); close(); } }} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="veil" transition:fade|global onclick={(e) => { if (e.target === e.currentTarget) close(); }}>
  <div class="sheet" transition:sheet|global role="dialog" aria-modal="true" aria-label={i.name || t('library')}>
    <div class="row head"><b class="cut grow" dir="auto">{i.name || t(i.kind === 'image' ? 'untitledImage' : i.kind === 'page' ? 'untitledPage' : 'untitledFile')}</b><button class="ibtn" aria-label={t('close')} onclick={close}><Icon name="x" /></button></div>
    <div class="what" class:words={text !== null && !frame}>
      {#if wrong}<p class="dim">{wrong}</p>
      {:else if uri}<img src={uri} alt={i.name} />
      {:else if frame}<iframe src={frame} title={i.name} sandbox="allow-scripts allow-forms allow-modals" referrerpolicy="no-referrer"></iframe>
      {:else if text !== null}<pre class="sel" dir="auto">{text.slice(0, 200_000)}</pre>
      {:else}<p class="dim">{t('working')}</p>{/if}
    </div>
    <div class="row end">
      {#if i.session}<button class="btn flat" onclick={() => { const x = i; close(); openAt(x.session, x.message); }}><Icon name="chat" size={14} />{t('goToChat')}</button>{/if}
      {#if i.dir}<button class="btn flat" onclick={inProject}><Icon name="folder" size={14} />{t('openInProject')}</button>{/if}
      {#if i.id.startsWith('page:')}<button class="btn flat" disabled={text === null && !uri} onclick={async () => { const x = i, s = text ?? new TextDecoder().decode(Uint8Array.from(atob(uri.split(',')[1]), (c) => c.charCodeAt(0))), svg = mime === 'image/svg+xml'; close(); await openChat(x.session); await showPage(s, svg); }}><Icon name="panel" size={14} />{t('openBeside')}</button>{/if}
      <button class="btn main" disabled={!uri && text === null} onclick={use}>{t('useInChat')}</button>
    </div>
  </div>
</div>

<style>
  .sheet { width: min(860px, 100%); max-height: 100%; background: var(--panel); border: 1px solid var(--line2); border-radius: 10px; box-shadow: var(--shadow); display: flex; flex-direction: column; overflow: hidden; }
  .head { padding: 8px 8px 8px 14px; padding-inline: 14px 8px; border-bottom: 1px solid var(--line); }
  .head b { font-weight: 600; }
  .what { height: 60vh; min-height: 0; display: grid; place-items: center; overflow: auto; background: var(--frame); }
  .what.words { place-items: stretch; }
  img { max-width: 100%; max-height: 60vh; object-fit: contain; }
  iframe { width: 100%; height: 100%; border: 0; background: #fff; }
  pre { margin: 0; padding: 14px 16px; font: 400 12px/1.6 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; }
  .end { justify-content: flex-end; padding: 10px 12px; border-top: 1px solid var(--line); }
</style>
