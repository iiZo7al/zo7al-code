// The services a person can connect, and how a model finds its way back to its own.
import type { Word } from './i18n';
import { api } from './api';
import { service } from './brands';
import { app, refreshModels, run, say, t, toast } from './store.svelte';
export type Row = { name: string; logo: string; note: Word; key?: string; get?: string; oauth?: [string, string]; external?: [string, string]; more?: boolean };
export const rows: Row[] = [
  { name: 'ChatGPT', logo: 'openai', note: 'chatgptNote', oauth: ['openai', 'chatgpt-token-sharing'] },
  { name: 'Codex', logo: 'codex', note: 'codexNote', oauth: ['openai', 'chatgpt-browser'] },
  { name: 'Claude', logo: 'claude', note: 'claudeNote', key: 'anthropic', get: 'https://console.anthropic.com/settings/keys' },
  { name: 'Claude Code', logo: 'claudecode', note: 'claudeCodeNote', external: ['claude-agent', 'claude-login'] },
  { name: 'Gemini', logo: 'gemini', note: 'geminiNote', key: 'google', get: 'https://aistudio.google.com/apikey' },
  { name: 'DeepSeek', logo: 'deepseek', note: 'deepseekNote', key: 'deepseek', get: 'https://platform.deepseek.com/api_keys' },
  { name: 'Google AI', logo: 'google', note: 'geminiPlanNote', oauth: ['google-ai-plan', 'google'], more: true },
  { name: 'GitHub Copilot', logo: 'githubcopilot', note: 'copilotNote', oauth: ['github-copilot', 'device'], more: true },
  { name: 'OpenAI', logo: 'openai', note: 'deepseekNote', key: 'openai', get: 'https://platform.openai.com/api-keys', more: true },
  { name: 'OpenRouter', logo: 'openrouter', note: 'deepseekNote', key: 'openrouter', get: 'https://openrouter.ai/settings/keys', more: true },
  { name: 'xAI', logo: 'xai', note: 'deepseekNote', key: 'xai', get: 'https://console.x.ai', more: true },
  { name: 'Groq', logo: 'groq', note: 'deepseekNote', key: 'groq', get: 'https://console.groq.com/keys', more: true },
  { name: 'Mistral', logo: 'mistral', note: 'deepseekNote', key: 'mistral', get: 'https://console.mistral.ai/api-keys', more: true },
];
export const provider = (r: Row) => r.key ?? r.oauth?.[0] ?? r.external![0];
/** The account a service is signed in with. ChatGPT and Codex are two ways into one provider, told apart by how the person signed in. */
export const account = (r: Row) => { const m = r.oauth?.[1] ?? r.external?.[1]; return m ? app.accounts.find((a) => a.service === provider(r) && (a.method === m || (m === 'chatgpt-browser' && a.method === 'chatgpt-headless'))) : undefined; };
/** What the engine says is wrong with a connected service. */
export const trouble = (r: Row) => { const a = account(r); return a && app.integrations.find((i) => i.id === a.service)?.connections.find((c) => c.id === a.id)?.status?.message; };
/** Signed in, but another way into the same provider is the one in use. */
export const idle = (r: Row) => { const a = account(r); return !!a && !a.active; };
export const on = (r: Row) => (r.key ? app.keys.includes(r.key) : !!account(r));
const used = (id: string) => rows.find((r) => provider(r) === id && !!account(r)?.active);
export const serviceName = (id: string) => (id === 'opencode' ? t('freeModels') : used(id)?.name ?? app.providers[id] ?? id);
export const serviceLogo = (id: string) => used(id)?.logo ?? service(`${id} ${app.providers[id] ?? ''}`);
/** Opens the settings at the service with this name or id. */
export function showService(at: string) {
  const mine = rows.filter((r) => provider(r) === at);
  app.serviceAt = (mine.find((r) => account(r)?.active) ?? mine.find(on) ?? mine[0])?.name ?? at;
  app.settingsTab = 'services';
}

const ready = async () => { for (let i = 0; i < 200 && app.engine !== 'ready'; i++) await new Promise((f) => setTimeout(f, 250)); };
/** An engine that has just started does not know its services for some seconds. */
async function soon(f: () => Promise<unknown>) { for (let i = 0; ; i++) { try { return await f(); } catch (e) { if (i > 30) throw e; await new Promise((r) => setTimeout(r, 700)); } } }
export async function installClaude() {
  if (app.claude.doing) return;
  Object.assign(app.claude, { doing: 'install', got: 0, size: 0, turn: app.claude.turn + 1 });
  try {
    const wait = await api.installClaude((got, size) => Object.assign(app.claude, { got, size }));
    app.claude.state = 'out';
    toast(t(wait ? 'engineWaits' : 'claudeInstalled'));
  } catch (e) { if (e !== 'cancelled') toast(say(e), true); } finally { app.claude.doing = ''; }
}
/** Its own sign-in window, then the connection, so one press is enough. */
export async function loginClaude(place: string) {
  if (app.claude.doing) return;
  app.claude.doing = 'login'; app.claude.turn++;
  try {
    if (app.claude.state !== 'in' && !(await api.loginClaude())) { toast(t('claudeLoginFailed'), true); return; }
    app.claude.state = 'in';
    await ready();
    const r = rows.find((x) => x.external)!;
    if (!account(r)) await soon(() => api.connectExternal(place, ...r.external!));
    await refreshModels();
    toast(`${r.name}: ${t('connected')}`);
  } catch (e) { toast(say(e), true); } finally { app.claude.doing = ''; }
}
export const useAccount = (r: Row) => run(async () => { await api.useAccount(account(r)!.id); await refreshModels(); });
