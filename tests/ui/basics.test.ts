import { createHash, createHmac, randomBytes } from 'node:crypto';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { words } from '../../src/lib/i18n';
import { blend, place, turns } from '../../src/lib/stream';
import { contrast, css, parse, refine, veilFor } from '../../src/lib/looks';
import { logos, maker, service } from '../../src/lib/brands';
import type { Message } from '../../src/lib/types';

const all = (d: string): string[] => readdirSync(d).flatMap((f) => (statSync(join(d, f)).isDirectory() ? all(join(d, f)) : [join(d, f)]));
const code = all('src').filter((f) => /\.(svelte|ts)$/.test(f) && !f.includes('i18n')).map((f) => [f, readFileSync(f, 'utf8')]);
const msg = (id: string, type: string, created: number, content: Message['content'] = []): Message => ({ id, type, time: { created }, content });

describe('words', () => {
  it('has every string in both languages', () => {
    for (const [k, [ar, en]] of Object.entries(words)) {
      expect(ar.trim(), k).not.toBe('');
      expect(en.trim(), k).not.toBe('');
      if (!['git', 'myCommands', 'dracula', 'nord', 'tokyo', 'gruvbox', 'catppuccin', 'comma'].includes(k)) expect(/[\u0600-\u06ff]/.test(ar), k).toBe(true);
      expect(/[\u0600-\u06ff]/.test(en), k).toBe(false);
    }
  });
  it('has no text written straight into the screens', () => {
    for (const [f, s] of code) if (f.endsWith('.svelte')) expect(s.replaceAll('>العربية<', '').match(/[\u0600-\u06ff]+/g), f).toBeNull();
  });
  it('uses every string it holds', () => {
    const text = code.map((c) => c[1]).join('\n');
    const built = /^(paper|system|dracula|nord|tokyo|gruvbox|catppuccin|plan|ask|edits|auto|bypass)(Note)?$/;
    const left = Object.keys(words).filter((k) => !built.test(k) && !new RegExp(`['"]${k}['"]`).test(text) && !['general', 'services', 'permissions', 'skills', 'mcp', 'plugins', 'agents', 'phone', 'usage', 'shortcuts', 'about'].includes(k));
    expect(left).toEqual([]);
  });
});
describe('phone page', () => {
  it('speaks the same cipher as the app', () => {
    const html = readFileSync('src-tauri/src/remote.html', 'utf8'), script = /<script>([\s\S]*)<\/script>/.exec(html)![1];
    const p = new Function('document', `${script}; return { sha, mac, hex, seal, open_, sign, enc };`)({ getElementById: () => null });
    for (const n of [0, 1, 55, 56, 63, 64, 65, 200]) {
      const b = randomBytes(n);
      expect(p.hex(p.sha(new Uint8Array(b))), String(n)).toBe(createHash('sha256').update(b).digest('hex'));
      expect(p.hex(p.mac(new Uint8Array(b), p.enc('سلام')))).toBe(createHmac('sha256', b).update('سلام').digest('hex'));
    }
    const m = (k: Buffer | string, d: string) => createHmac('sha256', k).update(d).digest();
    expect(p.sign('k', 'up', 'n', '00')).toBe(m(m('k', 'macup'), 'n.00').toString('hex'));
    const s = p.seal('key', 'up', { a: 'سلام'.repeat(30) });
    expect(p.open_('key', 'up', s).a).toBe('سلام'.repeat(30));
    expect(() => p.open_('other', 'up', s)).toThrow();
  });
});
describe('live text', () => {
  it('shows live letters once, and keeps the longer copy', () => {
    const m = msg('a', 'assistant', 1, [{ type: 'text', text: 'مر' }]);
    expect(blend(m, { text: { 0: 'مرحبا' }, reasoning: {} })).toEqual([{ type: 'text', text: 'مرحبا' }]);
    expect(blend(m, { text: { 0: 'م' }, reasoning: {} })).toEqual([{ type: 'text', text: 'مر' }]);
    expect(blend(m, { text: { 0: 'مرحبا', 1: 'ثاني' }, reasoning: {} })).toHaveLength(2);
    expect(m.content).toEqual([{ type: 'text', text: 'مر' }]);
  });
  it('orders messages by time and replaces old copies', () => {
    const l = place([msg('a', 'user', 1), msg('c', 'assistant', 3)], msg('b', 'assistant', 2));
    expect(l.map((m) => m.id)).toEqual(['a', 'b', 'c']);
    expect(place(l, { ...msg('b', 'assistant', 2), summary: 'x' })[1].summary).toBe('x');
  });
  it('groups replies under their request', () => {
    const g = turns([msg('a', 'user', 1), msg('b', 'assistant', 2), msg('i', 'idle', 3), msg('c', 'assistant', 4), msg('d', 'user', 5)]);
    expect(g.map((t) => [t.key, t.replies.length])).toEqual([['a', 2], ['d', 0]]);
  });
});
describe('designed themes', () => {
  const pairs = [['text', 'panel', 7], ['text', 'raise2', 7], ['text2', 'raise2', 4.5], ['text3', 'raise2', 4.5], ['com', 'frame', 4.5], ['ok', 'panel', 4.5], ['bubbleText', 'bubble', 4.5], ['accent', 'panel', 3]] as const;
  it('can be read whatever the model answers', () => {
    let n = 7; const any = () => `#${Array.from({ length: 6 }, () => '0123456789abcdef'[(n = (n * 1103515245 + 12345) % 2147483648) % 16]).join('')}`;
    for (let i = 0; i < 300; i++) {
      const colors = Object.fromEntries(['frame', 'panel', 'raise', 'raise2', 'raise3', 'text', 'text2', 'text3', 'accent', 'ok', 'warn', 'bad', 'key', 'str', 'num', 'fn', 'com', 'type', 'bubble', 'bubbleText'].map((k) => [k, any()]));
      const l = refine({ mode: i % 2 ? 'light' : 'dark', colors }, 'my-a');
      for (const [a, b, least] of pairs) expect(contrast(l.colors[a], l.colors[b]), `${a} on ${b} ${JSON.stringify(colors)}`).toBeGreaterThanOrEqual(least);
      expect(veilFor(any(), l.colors)).toBeLessThanOrEqual(1);
    }
  });
  it('writes nothing but colours into the page', () => {
    const l = refine({ name: 'x', font: '}body{', round: 1e9, colors: { panel: 'red;}*{display:none', text: '#fff' } }, 'my-a');
    expect(css(l)).not.toMatch(/display|body\{/); expect(l.round).toBe(22); expect(l.font).toBe('sans');
    expect(css({ ...l, id: "my-a'] , *" })).toBe(''); expect(css({ ...l, colors: { ...l.colors, panel: 'url(x)' } })).not.toContain('url');
  });
  it('finds the theme inside a chatty answer', () => {
    expect(parse('هذا هو:\n```json\n{"colors":{"panel":"#112233"}}\n```\n<svg><style>a{b:c}</style></svg>').colors.panel).toBe('#112233');
    expect(() => parse('ما أقدر')).toThrow(); expect(() => parse('{"colors":{}}')).toThrow();
  });
});

describe('company logos', () => {
  it('knows who made a model from its id', () => {
    const say = { 'gpt-5.5': 'openai', 'gpt-5.1-codex-max': 'codex', 'o4-mini': 'openai', 'openai/gpt-oss-120b': 'openai', 'claude-opus-5-6': 'claude', 'gemini-3-pro': 'gemini', 'gemma-3-27b': 'gemma', 'deepseek-r1-distill-llama-70b': 'deepseek', 'grok-code-fast-1': 'grok', 'devstral-2': 'mistral', 'llama3.3:70b': 'meta', 'meta-llama/llama-4-scout': 'meta', 'qwen3-coder': 'qwen', 'kimi-k2': 'kimi', 'glm-4.7': 'zai', 'minimax-m2.1': 'minimax', 'phi4': 'microsoft', 'nvidia/nemotron-3': 'nvidia', 'big-pickle': '', fake: '' };
    for (const [id, who] of Object.entries(say)) expect(maker(id), id).toBe(who);
  });
  it('and the service it comes through', () => {
    const say = { 'openai OpenAI': 'openai', 'anthropic Anthropic': 'anthropic', 'google Google': 'google', 'github-copilot GitHub Copilot': 'githubcopilot', 'xai xAI': 'xai', 'groq Groq': 'groq', 'custom-ollama Ollama': 'ollama', 'opencode OpenCode Zen': 'opencode', 'mistral Mistral': 'mistral', 'deepseek DeepSeek': 'deepseek', 'custom-x My box': '' };
    for (const [id, who] of Object.entries(say)) expect(service(id), id).toBe(who);
  });
  it('has a safe drawing for each', () => {
    const src = readFileSync('src/lib/brands.ts', 'utf8') + readFileSync('src/lib/services.ts', 'utf8');
    for (const m of src.matchAll(/\/, '([a-z]+)'\]|logo: '([a-z]+)'/g)) expect(logos[m[1] ?? m[2]], m[1] ?? m[2]).toBeTruthy();
    // only drawings: nothing that runs or loads; and shared names inside inlined ones would clash
    for (const [k, l] of Object.entries(logos)) { const s = l.svg ?? decodeURIComponent(l.src!); expect(s, k).not.toMatch(/<script|<image|foreignObject|\son\w+=|href=/i); if (l.svg) expect(s, k).not.toMatch(/\sid=|url\(/); }
  });
});
