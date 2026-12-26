import { HighlightStyle, LanguageDescription, syntaxHighlighting } from '@codemirror/language';
import { languages } from '@codemirror/language-data';
import { Chunk, MergeView, unifiedMergeView } from '@codemirror/merge';
import { Compartment, EditorState, Text, type Extension } from '@codemirror/state';
import { EditorView, keymap, lineNumbers } from '@codemirror/view';
import { tags as g } from '@lezer/highlight';
import { basicSetup } from 'codemirror';
import { t } from '../lib/store.svelte';

const colours = HighlightStyle.define([
  { tag: [g.keyword, g.modifier, g.operatorKeyword, g.tagName], color: 'var(--s-key)' },
  { tag: [g.string, g.regexp, g.special(g.string)], color: 'var(--s-str)' },
  { tag: [g.number, g.bool, g.null, g.atom, g.unit, g.color], color: 'var(--s-num)' },
  { tag: [g.function(g.variableName), g.function(g.propertyName), g.definition(g.function(g.variableName)), g.propertyName, g.attributeName, g.heading], color: 'var(--s-fn)' },
  { tag: [g.comment, g.meta], color: 'var(--s-com)' },
  { tag: [g.typeName, g.className, g.namespace], color: 'var(--s-type)' },
]);
const look = EditorView.theme({
  '&': { height: '100%', fontSize: '12px', background: 'transparent', color: 'var(--text)', direction: 'ltr' },
  '.cm-scroller': { fontFamily: 'var(--mono)', lineHeight: '1.6' },
  '.cm-content': { caretColor: 'var(--text)', userSelect: 'text' },
  '.cm-gutters': { background: 'transparent', border: '0', color: 'var(--text-3)' },
  '.cm-activeLine, .cm-activeLineGutter': { background: 'var(--line)' },
  '&.cm-focused': { outline: 'none' },
  '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground': { background: 'var(--raise3)' },
  '.cm-cursor': { borderLeftColor: 'var(--text)' },
  '.cm-changedLine, .cm-insertedLine': { background: 'var(--ok-bg) !important' },
  '.cm-deletedChunk': { background: 'var(--bad-bg) !important', paddingLeft: '6px' },
  '.cm-changedText, .cm-deletedChunk .cm-deletedText': { background: 'color-mix(in srgb, currentColor 15%, transparent) !important' },
  '.cm-deletedLine del, .cm-deletedChunk del': { textDecoration: 'none' },
  '.cm-changedLineGutter': { background: 'var(--ok) !important' },
  '.cm-deletedLineGutter': { background: 'var(--bad) !important' },
  '.cm-collapsedLines': { background: 'var(--raise)', color: 'var(--text-3)', padding: '3px 12px' },
  '.cm-panels': { background: 'var(--raise)', color: 'var(--text)', borderColor: 'var(--line)' },
  '.cm-panels input, .cm-panels button': { background: 'var(--raise2)', border: '0', color: 'var(--text)', borderRadius: '6px', backgroundImage: 'none' },
  '.cm-tooltip': { background: 'var(--panel)', border: '1px solid var(--line2)', borderRadius: '6px' },
});
const language = (v: EditorView, lang: Compartment, path: string) => { LanguageDescription.matchFilename(languages, path.split('/').pop() || '')?.load().then((l) => v.dispatch({ effects: lang.reconfigure(l) })).catch(() => {}); };
/** For writing a file. */
export function editor(parent: HTMLElement, o: { path: string; text: string; onchange: () => void; onsave: () => void }): EditorView {
  const lang = new Compartment();
  const view = new EditorView({ parent, state: EditorState.create({ doc: o.text, extensions: [
    keymap.of([{ key: 'Mod-s', run: () => { o.onsave(); return true; } }]), basicSetup, syntaxHighlighting(colours), look, lang.of([]), EditorView.lineWrapping,
    EditorView.updateListener.of((u) => { if (u.docChanged) o.onchange(); }),
  ] }) });
  language(view, lang, o.path);
  return view;
}
/** The old text with every change that is only spaces already made, so the comparison skips them. */
export function sameSpaces(before: string, after: string): string {
  const flat = (x: string) => x.replace(/\s+/g, '');
  // the position past the last line can lie outside the text
  return Chunk.build(Text.of(before.split('\n')), Text.of(after.split('\n'))).slice().reverse().reduce((b, c) => (flat(b.slice(c.fromA, c.toA)) === flat(after.slice(c.fromB, c.toB)) ? b.slice(0, c.fromA) + after.slice(c.fromB, c.toB) + b.slice(c.toA) : b), before);
}
/** A file before and after, in one column or two. */
export function differ(parent: HTMLElement, o: { path: string; before: string; after: string; split: boolean; noSpaces: boolean; onpick: (line: number, text: string) => void }): { destroy(): void } {
  const before = o.noSpaces ? sameSpaces(o.before, o.after) : o.before, lang = new Compartment();
  const ext = (pick: boolean): Extension[] => [
    EditorState.phrases.of({ '$ unchanged lines': t('sameLines') }), basicSetup, syntaxHighlighting(colours), look, lang.of([]), EditorView.lineWrapping, EditorState.readOnly.of(true), EditorView.editable.of(false),
    ...(pick ? [lineNumbers({ domEventHandlers: { mousedown: (v, block) => { const l = v.state.doc.lineAt(block.from); o.onpick(l.number, l.text); return true; } } })] : []),
  ];
  const collapse = { margin: 3, minSize: 6 };
  if (o.split) {
    const m = new MergeView({ parent, a: { doc: before, extensions: ext(false) }, b: { doc: o.after, extensions: ext(true) }, collapseUnchanged: collapse });
    language(m.a, lang, o.path); language(m.b, lang, o.path);
    return m;
  }
  const view = new EditorView({ parent, state: EditorState.create({ doc: o.after, extensions: [...ext(true), unifiedMergeView({ original: before, mergeControls: false, collapseUnchanged: collapse })] }) });
  language(view, lang, o.path);
  return view;
}
