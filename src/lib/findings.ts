// A review the model writes as data, so each finding can open its file and be picked for fixing.
export type Finding = { path: string; line: number; level: 'high' | 'medium' | 'low'; title: string; note: string };
/** The parts of a reply: plain text, and lists of findings between it. */
export function split(text: string): (string | Finding[])[] {
  const out: (string | Finding[])[] = [];
  let from = 0;
  for (const m of text.matchAll(/^```findings[^\S\n]*\n([\s\S]*?)\n?^```[^\S\n]*$/gm)) {
    let list: Finding[];
    try {
      const raw = JSON.parse(m[1]);
      if (!Array.isArray(raw)) continue;
      list = raw.filter((x) => typeof x?.path === 'string' && typeof x.title === 'string').slice(0, 60).map((x) => ({ path: x.path, line: Number(x.line) > 0 ? Math.floor(Number(x.line)) : 0, level: ['high', 'low'].includes(x.level) ? x.level : 'medium', title: x.title, note: typeof x.note === 'string' ? x.note : '' }));
    } catch { continue; }
    if (text.slice(from, m.index).trim()) out.push(text.slice(from, m.index));
    out.push(list);
    from = m.index + m[0].length;
  }
  if (text.slice(from).trim()) out.push(text.slice(from));
  return out;
}
