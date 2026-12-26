// Joins what is typed live with what the engine has stored, without showing anything twice.
import type { Message, Part } from './types';
export type Live = { text: Record<number, string>; reasoning: Record<number, string> };

/** Live text only counts when it was followed from its first letter. */
export function blend(m: Message, live?: Live): Part[] {
  const parts: Part[] = (m.content || []).map((p) => ({ ...p }));
  if (!live) return parts;
  for (const kind of ['reasoning', 'text'] as const) {
    const stored = parts.filter((p) => p.type === kind) as { type: typeof kind; text: string }[];
    for (const [k, text] of Object.entries(live[kind])) {
      const at = stored[Number(k)];
      if (at) { if (text.length > at.text.length) at.text = text; }
      else if (text) parts.push({ type: kind, text });
    }
  }
  return parts;
}

/** Puts a message in place by time, replacing an older copy of itself. */
export function place(list: Message[], m: Message): Message[] {
  const at = list.findIndex((x) => x.id === m.id);
  if (at >= 0) { const next = list.slice(); next[at] = m; return next; }
  return [...list, m].sort((a, b) => a.time.created - b.time.created);
}

export type Turn = { key: string; user?: Message; replies: Message[] };
/** One request and everything that answered it. */
export function turns(list: Message[]): Turn[] {
  const out: Turn[] = [];
  for (const m of list) {
    if (m.type === 'user') out.push({ key: m.id, user: m, replies: [] });
    else if (['assistant', 'compaction', 'shell'].includes(m.type)) {
      if (!out.length) out.push({ key: m.id, replies: [] });
      out[out.length - 1].replies.push(m);
    }
  }
  return out;
}
