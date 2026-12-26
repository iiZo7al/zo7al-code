// A pretend OpenAI-compatible model. A message like  CALL write {"path":"a.txt"}  makes it call that tool; SLOW streams for a while.
import { createServer } from 'node:http';
import { pathToFileURL } from 'node:url';
const drops = Array.from({ length: 40 }, (_, i) => `<path d="M${(i * 397) % 1600} ${(i * 211) % 900}l-8 34" style="animation-delay:-${(i % 9) / 3}s"/>`).join('');
const rain = `<svg viewBox="0 0 1600 1000"><style>.r path{animation:f 3s linear infinite}@keyframes f{from{transform:translateY(-60px)}to{transform:translateY(60px)}}</style><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="#1a1330"/><stop offset="1" stop-color="#33245c"/></linearGradient></defs><rect width="1600" height="1000" fill="url(#g)"/><circle cx="1330" cy="190" r="80" fill="#bfa8f0"/><path d="M0 1000V760l180-120 210 130 250-190 230 170 260-150 220 140 250-110v370z" fill="#150e28"/><g class="r" stroke="#a892e0" stroke-width="2" opacity=".5">${drops}</g></svg>`;
// text that is far too dim on purpose: the app must correct it
const look = (o) => JSON.stringify({ edit: false, name: 'ليلة ممطرة', mode: 'dark', font: 'sans', round: 16, scene: 'new', colors: { frame: '#130d24', panel: '#1a1330', raise: '#221a3c', raise2: '#2e244f', raise3: '#403268', text: '#5a5070', text2: '#4a4060', text3: '#3a3050', accent: '#a78bfa', ok: '#6fcf97', warn: '#e6b866', bad: '#ff8a8a', key: '#d6a8ff', str: '#8fe0b0', num: '#f0b98a', fn: '#8ab8ff', com: '#4a4060', type: '#7fd8e0', bubble: '#5b3fa0', bubbleText: '#6b4fb0' }, ...o });
const design = (ask) => (/خرابيط/.test(ask) ? 'ما أقدر' : /سكربت/.test(ask) ? `\`\`\`json\n${look({ name: 'خطر' })}\n\`\`\`\n<svg viewBox="0 0 9 9"><script>parent.hacked=1</script></svg>` : /أفتح/.test(ask) ? look({ edit: true, scene: 'keep', round: 4, colors: { panel: '#2a2148', accent: '#ffb37a' } }) : `\`\`\`json\n${look({})}\n\`\`\`\n\`\`\`svg\n${rain}\n\`\`\``);
export function start(port = 0) {
  const seen = []; let checks = 0;
  const srv = createServer(async (req, res) => {
    let raw = ''; for await (const c of req) raw += c;
    if (req.url.endsWith('/models')) return res.end(JSON.stringify({ data: [{ id: 'fake', object: 'model' }] }));
    if (req.url.endsWith('/seen')) return res.end(JSON.stringify(seen));
    const body = JSON.parse(raw || '{}'); seen.push(body);
    const text = (m) => (typeof m.content === 'string' ? m.content : (m.content || []).map((p) => p.text || '').join('\n'));
    const msgs = body.messages || []; const lastUser = msgs.findLastIndex((m) => m.role === 'user' && /\b(CALL|SLOW|SAY)\b/.test(text(m)));
    const ask = lastUser < 0 ? '' : text(msgs[lastUser]); const results = msgs.slice(lastUser + 1).filter((m) => m.role === 'tool');
    const calls = [...ask.matchAll(/CALL (\w+) (\{.*\})/g)];
    res.writeHead(200, { 'content-type': 'text/event-stream' });
    const send = (delta, finish = null, usage) => res.write(`data: ${JSON.stringify({ id: 'f', object: 'chat.completion.chunk', model: 'fake', choices: [{ index: 0, delta, finish_reason: finish }], ...(usage && { usage }) })}\n\n`);
    const usage = { prompt_tokens: 100, completion_tokens: 20, total_tokens: 120 };
    if (body.tools?.length && results.length < calls.length) {
      const [, name, args] = calls[results.length];
      send({ role: 'assistant', tool_calls: [{ index: 0, id: `call_${Date.now()}`, type: 'function', function: { name, arguments: args } }] }); send({}, 'tool_calls', usage);
    } else {
      const last = text(msgs.findLast((m) => m.role === 'user') || {});
      const said = /^THEME DESIGN/.test(last) ? [design(last.split("The person's words:").pop())] : /GOAL CHECK/.test(last) ? [(checks++ ? 'DONE\nكل الاختبارات نجحت' : 'CONTINUE\nباقي اختبار')] : /NEXT IDEAS/.test(last) ? ['أضف اختبار\nاشرح التغيير\nارفعه على GitHub'] : /COMMIT MESSAGE/.test(last) ? ['أضف ملف الملاحظات'] : /side question/.test(last) ? ['جواب جانبي'] : /REPORT/.test(ask) ? ['لقيت السبب: السعر ينجمع كنص بدل رقم، فيطلع `"1015"` بدل `25`.\n\n', '### وش غيّرت\n\n- `src/cart.js`: صار يحول السعر إلى رقم قبل الجمع.\n- `src/price.js`: دالة جديدة تنسق السعر بالريال.\n- `tests/cart.test.js`: اختبار يتأكد من المجموع.\n\n', '```js\nexport const total = (items) =>\n  items.reduce((sum, item) => sum + Number(item.price), 0);\n```\n\n', 'شغّل `npm test` عشان تتأكد بنفسك.'] : /RICH/.test(last) ? ['القهوة بـ $5 و $10 للكيلو. المساحة $a^2 + b^2$ والمجموع:\n\n$$\\sum_{i=1}^{n} \\frac{x_i}{n}$$\n\n', '```mermaid\nflowchart LR\n  A[طلب] --> B{جاهز؟}\n  B -->|نعم| C[تسليم]\n  B -->|لا| A\n```\n\n', 'القهوة جاهزة للتسليم.'] : /FINDINGS/.test(last) ? ['راجعت التعديلات.\n\n', '```findings\n[{"path":"src/app.js","line":31,"level":"high","title":"قسمة على صفر","note":"إذا كانت السلة فاضية يطلع NaN."},{"path":"new.txt","line":1,"level":"low","title":"ملف بدون استخدام","note":"ما أحد يقراه."}]\n```\n'] : /PAGE/.test(last) ? ['هذي الصفحة:\n\n```html\n<h1 id="made">صفحة خالد</h1>\n```\n'] : null;
      const words = said ? said : ask.includes('SLOW') ? Array.from({ length: 200 }, (_, i) => `كلمة${i} `) : ['تم ', 'يا ', 'خالد'];
      for (const w of words) { if (res.destroyed) return; send({ role: 'assistant', content: w }); await new Promise((r) => setTimeout(r, ask.includes('SLOW') ? 50 : 5)); }
      send({}, 'stop', usage);
    }
    res.end('data: [DONE]\n\n');
  });
  return new Promise((ok) => srv.listen(port, '127.0.0.1', () => ok({ url: `http://127.0.0.1:${srv.address().port}/v1`, seen, close: () => { srv.closeAllConnections(); srv.close(); } })));
}
if (import.meta.url === pathToFileURL(process.argv[1] || '').href) start(Number(process.argv[2] ?? 47900)).then((s) => console.log(s.url));
