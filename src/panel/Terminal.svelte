<script lang="ts">
  import { FitAddon } from '@xterm/addon-fit';
  import { Terminal } from '@xterm/xterm';
  import { Channel, invoke } from '../lib/api';
  import { held } from '../lib/keys';
  import { app, base, foundServer, say, t, toast, type Tab } from '../lib/store.svelte';
  let { tab, shown }: { tab: Tab; shown: boolean } = $props();
  let term: Terminal | undefined;
  const css = (k: string) => getComputedStyle(document.documentElement).getPropertyValue(k).trim();
  const colours = () => ({ background: css('--panel'), foreground: css('--text'), cursor: css('--text'), selectionBackground: css('--raise3') });
  function attach(node: HTMLElement) {
    const x = new Terminal({ fontFamily: "'Cascadia Mono', Consolas, monospace", fontSize: 13, theme: colours(), cursorBlink: true, scrollback: 5000, minimumContrastRatio: 4.5 });
    const fit = new FitAddon(), out = new Channel<ArrayBuffer>(), read = new TextDecoder(), command = tab.command;
    let id = '', ended = false, off = false;
    term = x;
    tab.title ||= base(tab.dir!);
    x.loadAddon(fit);
    x.open(node);
    fit.fit();
    // the app's own shortcuts work from inside it too
    x.attachCustomKeyEventHandler((e) => !(held(e) && (e.code === 'Backquote' || (e.shiftKey && !/^Key[CV]$/.test(e.code)))));
    out.onmessage = (b) => {
      const u = new Uint8Array(b);
      if (!u.length) { ended = true; x.write(`\r\n[${t('termClosed')}]`); return; }
      x.write(u);
      read.decode(u, { stream: true }).replace(/\x1b\[[\d;]*m/g, '').match(/https?:\/\/(?:localhost|127\.0\.0\.1):\d+/g)?.forEach(foundServer);
    };
    invoke<string>('term_open', { dir: tab.dir, cols: x.cols, rows: x.rows, out }).then((n) => {
      if (off) { invoke('term_close', { id: n }); return; }
      id = n;
      if (command) invoke('term_write', { id, data: `${command}\r` }).catch(() => {});
    }).catch((e) => toast(say(e), true));
    x.onData((data) => { if (id && !ended) invoke('term_write', { id, data }).catch(() => {}); });
    x.onResize(({ cols, rows }) => { if (id && !ended) invoke('term_resize', { id, cols, rows }).catch(() => {}); });
    const o = new ResizeObserver(() => { if (node.offsetWidth) fit.fit(); });
    o.observe(node);
    return () => { off = true; o.disconnect(); if (id) invoke('term_close', { id }); x.dispose(); term = undefined; };
  }
  $effect(() => { if (shown) setTimeout(() => term?.focus()); });
  $effect(() => { app.theme; if (term) term.options.theme = colours(); });
</script>

<div class="term" {@attach attach}></div>

<style>
  .term { height: 100%; padding: 8px 4px 6px 10px; direction: ltr; }
</style>
