// A tiny MCP server with one tool, to prove that programs started through npx work on Windows.
import { createInterface } from 'node:readline';
const say = (id, result) => process.stdout.write(`${JSON.stringify({ jsonrpc: '2.0', id, result })}\n`);
createInterface({ input: process.stdin }).on('line', (l) => {
  const m = JSON.parse(l);
  if (m.method === 'initialize') say(m.id, { protocolVersion: m.params.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: 'coffee', version: '1' } });
  else if (m.method === 'tools/list') say(m.id, { tools: [{ name: 'brew', description: 'Brews coffee', inputSchema: { type: 'object', properties: {} } }] });
  else if (m.method === 'tools/call') say(m.id, { content: [{ type: 'text', text: 'brewed' }] });
  else if (m.id !== undefined) say(m.id, {});
});
