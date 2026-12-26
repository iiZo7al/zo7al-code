import DOMPurify from 'dompurify';
import hljs from 'highlight.js/lib/common';
import katex from 'katex';
import { Marked, type TokenizerAndRendererExtension } from 'marked';

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!);
export function paint(code: string, lang?: string): string {
  if (code.length > 60_000) return esc(code);
  try { return lang && hljs.getLanguage(lang) ? hljs.highlight(code, { language: lang }).value : esc(code); } catch { return esc(code); }
}
/** A formula as MathML, which the window draws by itself. A formula with a mistake shows its own text. */
function formula(tex: string, displayMode: boolean) {
  try { return katex.renderToString(tex, { displayMode, output: 'mathml', throwOnError: false, maxExpand: 200, strict: false }).replace(/<annotation[\s\S]*?<\/annotation>/g, ''); } catch { return esc(tex); }
}
// a price or a variable of a shell also starts with a dollar sign
const looksLikeMath = (s: string) => !/[\u0600-\u06ff]/.test(s) && (/[\\^_={}+*/<>()|-]/.test(s) || /^[A-Za-z]\w?$/.test(s));
const math: TokenizerAndRendererExtension[] = [
  { name: 'mathBlock', level: 'block', start: (s) => { const i = s.search(/\n(?:\$\$|\\\[)/); return i < 0 ? undefined : i + 1; }, tokenizer(s) { const m = /^\$\$([\s\S]+?)\$\$(?:\n|$)/.exec(s) ?? /^\\\[([\s\S]+?)\\\](?:\n|$)/.exec(s); if (m) return { type: 'mathBlock', raw: m[0], text: m[1].trim() }; }, renderer: (k) => `<div class="math">${formula(k.text, true)}</div>` },
  { name: 'math', level: 'inline', start: (s) => s.search(/\$|\\[([]/), tokenizer(s) {
    const m = /^\$\$([^\n]+?)\$\$/.exec(s) ?? /^\\\(([^\n]+?)\\\)/.exec(s) ?? /^\\\[([^\n]+?)\\\]/.exec(s);
    if (m) return { type: 'math', raw: m[0], text: m[1] };
    const one = /^\$([^\s$](?:[^$\n]*[^\s$\\])?)\$(?![\p{L}\d])/u.exec(s);
    if (one && looksLikeMath(one[1])) return { type: 'math', raw: one[0], text: one[1] };
  }, renderer: (k) => formula(k.text, false) },
];
const marked = new Marked({
  extensions: math,
  gfm: true,
  breaks: true,
  renderer: {
    code: ({ text, lang }) => { const l = (lang || '').split(/\s/)[0]; return `<div class="code"${/^mermaid$/i.test(l) ? ' data-diagram' : ''}><div class="code-top"><span>${esc(l)}</span>${/^(html|svg)$/i.test(l) ? `<button type="button" class="show" data-show="${l.toLowerCase()}"></button>` : ''}<button type="button" class="copy" data-copy></button></div><pre dir="ltr"><code>${paint(text, l)}</code></pre></div>`; },
    // a picture from the web could tell someone else what is in this chat
    image: ({ text, href }) => `<a href="${esc(href)}">${esc(text || href)}</a>`,
    html: ({ text }) => esc(text),
  },
});
// only plain words and sizes, so they are not held to the rule for addresses
const mathAttrs = ['display', 'displaystyle', 'scriptlevel', 'mathvariant', 'stretchy', 'fence', 'separator', 'accent', 'accentunder', 'lspace', 'rspace', 'minsize', 'maxsize', 'linethickness', 'columnalign', 'columnspacing', 'rowspacing', 'width', 'height', 'depth', 'voffset', 'notation'];
/** Text from a model or a file is never trusted as page code. */
export function md(text: string, label = ''): string {
  const box = DOMPurify.sanitize(marked.parse(text) as string, { ALLOWED_TAGS: ['p', 'br', 'strong', 'em', 'del', 'code', 'pre', 'span', 'div', 'button', 'a', 'ul', 'ol', 'li', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'blockquote', 'hr', 'table', 'thead', 'tbody', 'tr', 'th', 'td', 'input', 'math', 'semantics', 'mrow', 'mi', 'mo', 'mn', 'ms', 'mtext', 'mspace', 'msup', 'msub', 'msubsup', 'mfrac', 'msqrt', 'mroot', 'mover', 'munder', 'munderover', 'mtable', 'mtr', 'mtd', 'mstyle', 'mpadded', 'mphantom', 'menclose', 'merror'], ADD_URI_SAFE_ATTR: mathAttrs, ALLOWED_ATTR: [...mathAttrs, 'data-diagram', 'class', 'href', 'dir', 'type', 'data-copy', 'data-show', 'checked', 'disabled', 'start', 'align'], ALLOWED_URI_REGEXP: /^https?:/i, RETURN_DOM_FRAGMENT: true })!;
  // a line's direction comes from its words, not from a file name it happens to start with
  box.querySelectorAll('code').forEach((e) => e.setAttribute('dir', 'ltr'));
  box.querySelectorAll('p,li,h1,h2,h3,h4,h5,h6,blockquote,td,th').forEach((e) => e.setAttribute('dir', 'auto'));
  box.querySelectorAll('[data-show]').forEach((e) => (e.textContent = label));
  const d = document.createElement('div');
  d.append(box);
  return d.innerHTML;
}
