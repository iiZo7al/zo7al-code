import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { openUrl } from '@tauri-apps/plugin-opener';
import { api } from './api';
import { elsewhere, words, type Word } from './i18n';
import { reveal } from './motion';
import { place, type Live } from './stream';
import { maker, service } from './brands';
import { brief, css, drawing, parse, refine, withScene } from './looks';
import type { Account, Chat, Form, Integration, Item, Look, Message, Mode, Model, Plugin, Point, Project, Question, Ref, Session, Settings, Task, Theme, Context, Listed, Pr } from './types';

type Ask = { title: string; text?: string; list?: string[]; yes: string; no?: string; danger?: boolean; input?: string; value?: string; done: (v: string | null) => void };
export type Kind = 'changes' | 'preview' | 'files' | 'terminal' | 'aside' | 'jobs' | 'git';
/** What can be opened beside the chat. */
export const kinds: Record<Kind, [Word, string]> = { changes: ['changes', 'plusminus'], preview: ['browser', 'globe'], files: ['files', 'folder'], terminal: ['terminal', 'terminal'], aside: ['sideChat', 'aside'], jobs: ['jobs', 'jobs'], git: ['git', 'branch'] };
export type Tab = { id: number; kind: Kind; title: string; dir?: string; command?: string; url?: string };
type Queued = { id: number; text: string; files: Attached[]; skills: { id: string }[] };
export const app = $state({
  loaded: false,
  engine: 'starting' as 'starting' | 'ready' | 'stopped' | 'failed',
  settings: null as unknown as Settings,
  projects: [] as Project[],
  gone: [] as string[],
  chats: {} as Record<string, Chat>,
  keys: [] as string[],
  version: '',
  os: /Windows/.test(navigator.userAgent) ? 'windows' : /Mac/.test(navigator.userAgent) ? 'macos' : 'linux',
  sessions: [] as Session[],
  running: [] as string[],
  project: null as string | null,
  chat: null as string | null,
  /** What a chat not sent yet will use. */
  draft: { mode: 'ask' as Mode, separate: false, temp: false },
  messages: {} as Record<string, Message[]>,
  live: {} as Record<string, Live>,
  questions: [] as Question[],
  forms: [] as Form[],
  points: {} as Record<string, Point[]>,
  parents: {} as Record<string, string>,
  models: [] as Model[],
  providers: {} as Record<string, string>,
  integrations: [] as Integration[],
  skills: [] as { id: string; name: string; path: string; description?: string }[],
  plugins: [] as Plugin[],
  /** The theme on screen now, after a preview or the Windows setting is taken into account. */
  theme: '' as string,
  looks: [] as Look[],
  /** What is being designed now, and what was just designed, so it can be taken back. */
  painting: '',
  painted: null as { id: Theme; was: Theme; old: Look | null } | null,
  context: {} as Record<string, Context>,
  servers: [] as string[],
  /** The column beside the chat. It starts empty and holds only what the person opened. */
  panel: { open: false, wide: false, tabs: [] as Tab[], at: 0, point: '', file: '' },
  /** Questions beside each chat, which it never sees. */
  sides: {} as Record<string, { id: number; ask: string; text: string | null }[]>,
  /** Finished background work the person cleared from the list. */
  cleared: [] as string[],
  /** Messages waiting for the work in their chat to end. */
  queue: {} as Record<string, Queued[]>,
  /** Requests that repeat while the app is open. */
  loops: {} as Record<string, { text: string; minutes: number; next: number }>,
  /** Text for the message box, put there by something else on screen. */
  write: '',
  /** Text for the box of the side chat. */
  sideDraft: '',
  finding: false,
  sheet: false,
  contextOpen: false,
  menuAt: null as { x: number; y: number; path: string } | null,
  shop: { q: '', pick: null as Listed | null, mine: false },
  side: true,
  settingsTab: null as string | null,
  /** The service the settings should open at. */
  serviceAt: '',
  accounts: [] as Account[],
  /** Claude Code on this computer, and how far its installation is (0 to 1; -1 while it sets itself up). */
  claude: { state: '' as '' | 'none' | 'out' | 'in', doing: '' as '' | 'install' | 'login', got: 0, size: 0, turn: 0 },
  toasts: [] as { id: number; text: string; bad: boolean }[],
  ask: null as Ask | null,
  /** The folder of general chats, which belong to no project. */
  home: '',
  tasks: [] as Task[],
  phone: null as { urls: string[]; far: boolean } | null,
  view: 'chat' as 'chat' | 'tasks' | 'compare' | 'projects' | 'library' | 'skills',
  /** The project whose page is open. Empty shows them all. */
  shelf: '',
  viewing: null as Item | null,
  /** Choosing from the library for the message being written. */
  choosing: false,
  attached: [] as { uri: string; name: string; mime: string }[],
  /** A message to scroll to once its chat is on screen. */
  jump: '',
  openFile: '',
  /** No model yet, and the engine may still be reading its list. */
  filling: false,
  group: '',
  palette: '' as '' | 'all' | 'chats' | 'files',
  editors: [] as [string, string][],
  goals: {} as Record<string, { text: string; round: number }>,
  ideas: {} as Record<string, string[]>,
  /** Remarks on lines of a comparison, sent with the next message. */
  remarks: [] as { path: string; line: number; code: string; text: string }[],
  /** The message just sent, shown at once while the engine takes it. */
  sent: null as { on: boolean; chat: string | null; text: string; files: Attached[] } | null,
  pick: null as { title: string; many: boolean; from: string; done: (m: Ref[] | null) => void } | null,
});

export const windows = () => app.os === 'windows';
export const t = (k: Word) => ((!windows() && elsewhere[k]) || words[k])[app.settings?.lang === 'en' ? 1 : 0];
export const chat = () => (app.chat ? app.chats[app.chat] : undefined);
/** The folder the open chat works in. */
export const dir = () => chat()?.dir ?? app.project;
export const project = () => app.projects.find((p) => p.path === app.project);
export const session = () => app.sessions.find((s) => s.id === app.chat);
export const mode = (): Mode => chat()?.mode ?? app.draft.mode;
export const model = (): Ref | null => session()?.model ?? app.settings?.model ?? null;
export const busy = (id = app.chat) => !!id && app.running.includes(id);
export const isHome = (p: string | null | undefined) => !!p && p === app.home;
export const label = (p: string) => (isHome(p) ? t('general1') : app.projects.find((x) => x.path === p)?.name || base(p));
export const modelName = (m?: Ref | null) => app.models.find((x) => x.id === m?.id && x.providerID === m?.providerID)?.name ?? m?.id ?? '';
/** The logo of a model: its maker's, else that of the service it comes through. */
export const logoOf = (m?: Ref | null) => (m ? maker(m.id) || maker(modelName(m)) || service(`${m.providerID} ${app.providers[m.providerID] ?? ''}`) : '');
export const pickModels = (title: string, many = false, from = '') => new Promise<Ref[] | null>((done) => (app.pick = { title, many, from, done: (v) => { app.pick = null; done(v); } }));
export const base = (p: string) => p.split(/[\\/]/).filter(Boolean).pop() ?? p;

let n = 0;
export function toast(text: string, bad = false) {
  const id = ++n;
  app.toasts.push({ id, text, bad });
  setTimeout(() => (app.toasts = app.toasts.filter((x) => x.id !== id)), bad ? 8000 : 3500);
}
const known: Record<string, Word> = {
  busy: 'errBusy', 'folder-busy': 'errFolderBusy', 'engine-off': 'errEngineOff', 'folder-gone': 'folderGone', 'too-wide': 'tooWide', 'has-copies': 'hasCopies', conflict: 'conflict', 'merge-blocked': 'mergeBlocked',
  'needs-commit': 'needsCommit', untrusted: 'untrusted', 'no-git': 'noGit', 'no-gh': 'errNoGh', 'no-channel': 'noChannel', 'changed-on-disk': 'changedOnDisk', binary: 'notText', 'too-big': 'fileBig', 'engine-failed': 'engineFailed',
  'bad-source': 'errSource', 'no-skills': 'errNoSkills', 'no-plugins': 'errNoPlugins', 'no-network': 'errNoNetwork', 'no-failed-run': 'errNoRun', dictation: 'errDictate', empty: 'errEmpty', 'claude-region': 'errClaudeRegion', 'claude-checksum': 'errClaudeSum', 'claude-install': 'errClaudeInstall', 'claude-gone': 'claudeCodeMissing', 'claude-net': 'errClaudeNet', 'bad-theme': 'errTheme', 'name-taken': 'errNameTaken', gone: 'errGone', 'skills-net': 'errSkillsNet', outside: 'errOutside', 'bad-look': 'errLook', unknown: 'errGone',
};
export const say = (e: unknown) => { const s = String(e instanceof Error ? e.message : e); return known[s] ? t(known[s]) : s; };
/** Runs something and shows what went wrong, if anything. */
export async function run<T>(f: () => Promise<T>): Promise<T | undefined> {
  try { return await f(); } catch (e) { toast(say(e), true); }
}
export const confirm = (a: Omit<Ask, 'done'>) => new Promise<string | null>((done) => (app.ask = { ...a, done: (v) => { app.ask = null; done(v); } }));
export const link = (url: string) => { if (/^https:\/\//.test(url) || /^http:\/\/(localhost|127\.0\.0\.1)(:|\/|$)/.test(url)) run(() => openUrl(url)); };

export async function reload() {
  const s = await api.state();
  Object.assign(app, { settings: s.settings, projects: s.projects, gone: s.gone, chats: s.chats, keys: s.keys, running: s.running, version: s.version, os: s.os, home: s.home, tasks: s.tasks, phone: s.remote, plugins: s.plugins });
  if (s.ready) app.engine = 'ready';
  look();
}
const bright = matchMedia('(prefers-color-scheme: light)');
bright.addEventListener('change', () => { if (app.settings?.theme === 'system') look(); });
/** Puts the settings on screen. `peek` shows a theme without choosing it. */
export function look(peek?: Theme) {
  const h = document.documentElement;
  h.lang = app.settings.lang;
  h.dir = app.settings.lang === 'ar' ? 'rtl' : 'ltr';
  h.dataset.motion = app.settings.motion ? 'on' : 'off';
  const pick = peek ?? app.settings.theme, want = pick.startsWith('my-') && !app.looks.some((l) => l.id === pick) ? 'dark' : pick, theme = want === 'system' ? (bright.matches ? 'light' : 'dark') : want;
  const put = () => { h.dataset.theme = theme; app.theme = theme; };
  if (app.loaded && !peek && h.dataset.theme !== theme) reveal(put); else put();
  getCurrentWebview().setZoom((app.settings.scale || 100) / 100).catch(() => {});
}
function dress() {
  let s = document.querySelector<HTMLStyleElement>('#looks');
  if (!s) { s = document.createElement('style'); s.id = 'looks'; document.head.append(s); }
  s.textContent = app.looks.map(css).join('\n');
}
export async function keepLooks(list: Look[]) {
  app.looks = list.slice(0, 24);
  dress();
  await run(() => api.saveLooks($state.snapshot(app.looks) as Look[]));
}
let brush = 0;
export const stopPainting = () => { brush++; app.painting = ''; };
/** Designs a theme from the person's words, or adjusts the one on screen, and puts it on. */
export async function paint(words: string): Promise<boolean> {
  const ref = model(), mine = ++brush, was = app.settings.theme, now = app.looks.find((l) => l.id === was) ?? null;
  if (!ref) return false;
  app.painting = words;
  app.painted = null;
  try {
    const ask = brief(words, now && ($state.snapshot(now) as Look), now ? now.light : getComputedStyle(document.documentElement).colorScheme === 'light', app.settings.lang);
    let raw: any, answer = '';
    for (let i = 0; !raw; i++) {
      answer = await api.write1(ask, $state.snapshot(ref));
      if (mine !== brush) return true;
      try { raw = parse(answer); } catch { if (i) throw 'bad-theme'; }
    }
    const edit = !!(raw.edit && now), id = edit ? now!.id : `my-${Date.now().toString(36)}`;
    let l = refine(raw, id, now ?? undefined);
    if (!l.name) l.name = edit ? now!.name : words.slice(0, 40);
    const svg = raw.scene === 'new' ? drawing(answer) : raw.scene === 'keep' && now ? now.scene : '';
    if (svg) l = await withScene(l, svg);
    if (mine !== brush) return true;
    await keepLooks(edit ? app.looks.map((x) => (x.id === id ? l : x)) : [l, ...app.looks]);
    await saveSettings({ theme: id as Theme });
    app.painted = { id: id as Theme, was, old: edit ? now && ($state.snapshot(now) as Look) : null };
    if (raw.scene === 'new' && !svg) toast(t('sceneFailed'), true);
    return true;
  } catch (e) { if (mine === brush) toast(say(e), true); return mine !== brush; } finally { if (mine === brush) app.painting = ''; }
}
export async function unpaint() {
  const p = app.painted;
  if (!p) return;
  app.painted = null;
  if (p.old) await keepLooks(app.looks.map((l) => (l.id === p.id ? p.old! : l)));
  await saveSettings({ theme: p.was });
}
export async function dropLook(id: string) {
  if (app.settings.theme === id) await saveSettings({ theme: 'dark' });
  if (app.painted?.id === id || app.painted?.was === id) app.painted = null;
  await keepLooks(app.looks.filter((l) => l.id !== id));
}
export async function saveSettings(change: Partial<Settings>) {
  Object.assign(app.settings, change);
  look();
  const wait = await run(() => api.saveSettings($state.snapshot(app.settings) as Settings));
  if (wait) toast(t('engineWaits'));
}
export async function refreshSessions() {
  app.sessions = (await api.sessions()).filter((s) => app.chats[s.id]);
}
let again = 0, asks = 0;
export async function refreshModels() {
  const d = app.project, turn = ++asks;
  if (!d || app.engine !== 'ready') return;
  const [m, i, p, k, a] = await Promise.all([api.models(d), api.integrations(d), api.providers(d), api.skills(d).catch(() => []), api.accounts().catch(() => app.accounts)]);
  // an older question answered late must not cover a newer answer
  if (turn !== asks) return;
  app.accounts = a;
  app.models = m.filter((x) => x.enabled && x.status !== 'deprecated' && x.capabilities.tools);
  // a slow engine answers with nothing at first, and what it says later can be missed
  app.filling = !m.length && again < 20;
  if (m.length) again = 0;
  else if (app.filling) { again++; clearTimeout(catalog); catalog = setTimeout(() => refreshModels().catch(() => {}), 1500); }
  app.integrations = i;
  app.providers = Object.fromEntries(p.map((x) => [x.id, x.name]));
  // the engine lists its own skills and the ones in the home folder too; only the allowed ones are offered
  const mine = (path: string) => app.projects.some((x) => x.trusted && path.toLowerCase().startsWith(x.path.toLowerCase())) || app.settings.claudeSkills || !/^([a-z]:\\users\\[^\\]+|\/(home|Users)\/[^/]+|\/root)[\\/]\.(agents|claude)[\\/]/i.test(path);
  app.skills = k.filter((x) => !x.path.startsWith('skill:') && mine(x.path));
}

export async function openProject(path: string) {
  leave(null);
  app.project = path;
  app.view = 'chat';
  app.chat = null;
  app.draft.separate = false;
  run(() => api.updateProject(path, null));
  await run(refreshModels);
}
export async function pickProject() {
  const p = await run(api.openProject);
  if (!p) return false;
  await reload();
  await openProject(p.path);
  if (!p.trusted) askTrust(p.path);
  return true;
}
export async function removeProject(path: string) {
  if ((await confirm({ title: `${t('removeProject')}: ${label(path)}`, text: t('removeProjectNote'), yes: t('remove') })) === null) return false;
  if (!(await run(() => api.removeProject(path).then(() => true)))) return false;
  if (app.project === path) { app.project = app.home; app.chat = null; }
  await reload();
  return true;
}
export function showProject(path: string) { app.shelf = path; app.view = 'projects'; }
/** Opens a chat at one of its messages. */
export async function openAt(id: string, message: string) { app.jump = message; await openChat(id); }
/** Puts something from the library in the message being written. */
export async function attach(i: Item) {
  const c = await api.libraryContent(i.id);
  app.attached.push({ uri: `data:${c.mime};base64,${c.data}`, name: i.name || c.name || 'file', mime: c.mime });
  toast(t('attachedToMessage'));
  return true;
}
export async function askTrust(path: string) {
  if (await confirm({ title: t('trustTitle'), text: `${path}\n\n${t('trustNote')}`, yes: t('trust'), no: t('notNow') }) === null) return;
  await run(() => api.updateProject(path, true));
  await reload();
}

export async function openChat(id: string) {
  const c = app.chats[id];
  if (!c) return;
  leave(id);
  const moved = app.project !== c.project;
  app.project = c.project;
  app.chat = id;
  app.view = 'chat';
  app.finding = false;
  app.panel.point = '';
  app.panel.file = '';
  if (c.unread) flag(id, { unread: false });
  await Promise.all([run(() => load(id)), moved ? run(refreshModels) : null]);
}
export async function load(id: string) {
  const [m, p, f] = await Promise.all([api.messages(id), api.points(id), api.forms(id)]);
  const waiting = (app.messages[id] || []).filter((x) => x.waiting && !m.some((y) => y.id === x.id));
  const cut = app.sessions.find((s) => s.id === id)?.revert?.messageID;
  const list = m.slice().sort((a, b) => a.time.created - b.time.created || (a.id < b.id ? -1 : 1));
  const at = cut ? list.findIndex((x) => x.id === cut) : -1;
  app.messages[id] = [...(at >= 0 ? list.slice(0, at) : list), ...waiting];
  app.points[id] = p;
  app.forms = [...app.forms.filter((x) => x.sessionID !== id), ...f];
  api.context(id).then((c) => (app.context[id] = c)).catch(() => {});
}
export const loadChild = async (id: string) => { app.messages[id] = (await api.messages(id)).sort((a, b) => a.time.created - b.time.created); };

const timers: Record<string, ReturnType<typeof setTimeout> | undefined> = {};
/** Reads one message again, at most a few times a second. */
function pull(sid: string, mid: string) {
  if (timers[mid] || !app.messages[sid]) return;
  timers[mid] = setTimeout(async () => {
    delete timers[mid];
    try { const m = await api.message(sid, mid); if (app.messages[sid]) app.messages[sid] = place(app.messages[sid], m); } catch { /* the next event or the end of the turn reads it again */ }
  }, 100);
}
// the engine fills its list of models a moment after it starts
let catalog: ReturnType<typeof setTimeout> | undefined;
function onEvent(e: { type: string; data: any }) {
  const d = e.data || {}, sid = d.sessionID as string, mid = d.assistantMessageID as string;
  const m = /^session\.(text|reasoning)\.(started|delta)$/.exec(e.type);
  if (m) {
    const kind = m[1] as 'text' | 'reasoning';
    if (m[2] === 'started') { (app.live[mid] ??= { text: {}, reasoning: {} })[kind][d.ordinal] = ''; pull(sid, mid); }
    else if (app.live[mid]?.[kind][d.ordinal] !== undefined) app.live[mid][kind][d.ordinal] += d.delta;
    else pull(sid, mid);
    return;
  }
  if (/^(model|provider|integration|credential|skill)\.(updated|switched)$/.test(e.type)) { clearTimeout(catalog); catalog = setTimeout(() => refreshModels().catch(() => {}), 250); }
  else if (e.type === 'session.renamed') { const s = app.sessions.find((x) => x.id === sid); if (s && d.title) s.title = d.title; }
  else if (e.type === 'session.created' && d.parentID) app.parents[sid] = d.parentID;
  else if (e.type === 'form.created') { if (!app.forms.some((f) => f.id === d.form.id)) app.forms.push(d.form); }
  else if (/^form\.(replied|cancelled)$/.test(e.type)) app.forms = app.forms.filter((f) => f.id !== d.id);
  else if (e.type === 'permission.replied') app.questions = app.questions.filter((q) => q.id !== (d.requestID ?? d.id));
  else if (e.type === 'session.usage.updated') { const s = app.sessions.find((x) => x.id === sid); if (s) { s.cost = d.cost; s.tokens = d.tokens; } }
  else if (mid) {
    pull(sid, mid);
    const out = JSON.stringify(d.content ?? '').match(/https?:\/\/(?:localhost|127\.0\.0\.1):\d+/g);
    out?.forEach(foundServer);
  }
}
export function foundServer(url: string) { if (!app.servers.includes(url)) app.servers.push(url); }
/** The chat a question belongs to, even when a subagent asks it. */
export function rootOf(id: string) { let at = id; for (let i = 0; i < 12 && app.parents[at]; i++) at = app.parents[at]; return at; }

export async function boot() {
  app.looks = await api.looks().catch(() => []);
  dress();
  await Promise.all([
    listen<any>('event', (e) => onEvent(e.payload)),
    listen<Question>('permission', (e) => { if (!app.questions.some((q) => q.id === e.payload.id)) app.questions.push(e.payload); }),
    listen<any>('notice', (e) => toast(e.payload.code === 'hook' ? `${t('errHook')}\n${e.payload.detail}` : t(e.payload.code === 'cost-cap' ? 'errCap' : 'errGate'), true)),
    listen<any>('task', async (e) => { if (!e.payload.ok) toast(`${t('errTask')}: ${e.payload.name}`, true); await run(async () => { await reload(); await refreshSessions(); }); }),
    listen<any>('engine', async (e) => {
      app.engine = e.payload.state;
      if (app.engine === 'stopped') { app.questions = []; app.forms = []; }
      again = 0;
      if (app.engine === 'ready') await run(async () => { sweep(); await refreshSessions(); await refreshModels(); if (app.chat) await load(app.chat); });
    }),
    listen<any>('turn', async (e) => {
      const { session: id, state } = e.payload;
      app.running = app.running.filter((x) => x !== id);
      if (state === 'started') { app.running.push(id); delete app.ideas[id]; return; }
      app.questions = app.questions.filter((q) => q.root !== id);
      app.forms = app.forms.filter((f) => rootOf(f.sessionID) !== id);
      (app.messages[id] || []).forEach((m) => delete app.live[m.id]);
      await run(async () => { await refreshSessions(); if (app.messages[id]) { app.messages[id] = app.messages[id].filter((m) => !m.waiting); await load(id); } });
      if ((id !== app.chat || app.view !== 'chat' || document.hidden) && app.chats[id] && !app.chats[id].temp) flag(id, { unread: true });
      after(id, e.payload.stopped);
    }),
  ]);
  await reload();
  app.draft.mode = app.settings.defaultMode;
  const first = app.projects.find((p) => !app.gone.includes(p.path) && !isHome(p.path)) ?? app.projects.find((p) => isHome(p.path));
  if (first) app.project = first.path;
  if (app.engine === 'ready') await run(async () => { sweep(); await refreshSessions(); await refreshModels(); await api.questions(); });
  app.loaded = true;
  addEventListener('focus', () => { if (app.chat && app.view === 'chat' && chat()?.unread) flag(app.chat, { unread: false }); });
  setInterval(tick, 5000);
  api.detect().then((d) => { app.editors = d.editors; app.claude.state ||= d.claude; }).catch(() => {});
}

export function newChat() {
  leave(null);
  app.chat = null;
  app.sent = null;
  app.view = 'chat';
  app.finding = false;
  app.draft = { mode: app.settings.defaultMode, separate: false, temp: false };
}
export async function setMode(m: Mode) {
  if (!app.chat) { app.draft.mode = m; return; }
  const id = app.chat;
  if (await run(() => api.mode(id, m).then(() => true))) app.chats[id].mode = m;
}
export async function setModel(m: Ref) {
  const id = app.chat;
  if (id) { if (!(await run(() => api.setModel(id, m).then(() => true)))) return; const s = session(); if (s) s.model = m; }
  saveSettings({ model: m });
}

type Attached = { uri: string; name: string; mime: string };
async function start(project: string, separate: boolean, m: Mode, ref: Ref | null, title: string) {
  const s = await api.create(project, separate, m, ref);
  await reload();
  app.sessions.unshift(s);
  app.messages[s.id] = [];
  app.points[s.id] = [];
  if (separate) for (const a of app.projects.find((p) => p.path === project)?.actions.filter((a) => a.setup) ?? []) openTab('terminal', { fresh: true, title: a.name, command: a.command, dir: app.chats[s.id].dir });
  if (title) { app.sessions[0].title = title; api.rename(s.id, title).catch(() => {}); }
  return s.id;
}
const short = (text: string) => text.replace(/\s+/g, ' ').trim().slice(0, 70);
/** Sends to one chat. Returns false when the person chose not to go on. */
async function sendTo(id: string, text: string, files: Attached[] = [], skills: { id: string }[] = []): Promise<boolean> {
  const during = busy(id);
  const body = { session: id, text, files: files.map((f) => ({ uri: f.uri, name: f.name })), skills };
  if (!during) app.running.push(id);
  try {
    let sent;
    try { sent = await api.send(body); } catch (e) {
      if (String(e) !== 'too-big') throw e;
      if (await confirm({ title: t('tooBigUndo'), text: t('tooBigUndoNote'), yes: t('goOn'), danger: true }) === null) { app.running = app.running.filter((x) => x !== id); return false; }
      sent = await api.send({ ...body, no_undo: true });
    }
    if (app.messages[id] && !app.messages[id].some((m) => m.id === sent.id)) app.messages[id].push({ id: sent.id, type: 'user', time: { created: Date.now() }, text, files: files.map((f) => ({ name: f.name, mime: f.mime, data: f.uri.split(',')[1] })), waiting: during });
    return true;
  } catch (e) {
    await reload().catch(() => {});
    throw e;
  }
}
/** Sends a request. Returns false when nothing was sent, so the text can stay in the box. */
export async function send(text: string, files: Attached[], skills: { id: string }[] = [], wait = false): Promise<boolean> {
  if (!app.project) return false;
  const notes = app.remarks.map((r) => `${r.path}:${r.line}\n> ${r.code.trim()}\n${r.text}`).join('\n\n');
  const full = [text, notes].filter(Boolean).join('\n\n');
  if (app.chat && wait) { slot(app.queue, app.chat).push({ id: ++n, text: full, files, skills }); app.remarks = []; return true; }
  app.sent = { on: true, chat: app.chat, text: full, files };
  const mine = app.sent;
  try {
    const temp = !app.chat && app.draft.temp;
    const id = app.chat ?? (await start(app.project, app.draft.separate && !temp, app.draft.mode, model(), short(text || notes)));
    if (temp) await flag(id, { temp: true });
    // whoever moved to another chat meanwhile stays there
    if (app.sent === mine && app.chat === mine.chat) app.chat = id;
    mine.chat = id;
    const ok = await sendTo(id, full, files, skills);
    if (ok) app.remarks = [];
    return ok;
  } catch (e) { toast(say(e), true); return false; } finally { mine.on = false; }
}

/** The same request to several models at once, each with its own copy of the project. */
export async function compare(text: string, files: Attached[], models: Ref[]) {
  if (!app.project) return false;
  const group = crypto.randomUUID(), m = mode();
  let n = 0;
  for (const ref of models) {
    const ok = await run(async () => { const id = await start(app.project!, !isHome(app.project), m, ref, short(text)); await api.flag(id, { group }); await sendTo(id, text, files); return true; });
    if (!ok) break;
    n++;
  }
  if (!n) return false;
  await run(reload);
  app.chat = null; app.group = group; app.view = 'compare';
  return true;
}
/** Another model reads the whole chat in a copy of it, and only reads. */
export async function second(id: string) {
  const pick = await pickModels(t('secondTitle'));
  if (!pick) return;
  await run(async () => {
    const s = await api.fork(id, null);
    await api.mode(s.id, 'plan');
    await api.setModel(s.id, pick[0]);
    await api.rename(s.id, `${t('secondTitle')}: ${app.sessions.find((x) => x.id === id)?.title ?? ''}`);
    await reload(); await refreshSessions(); await openChat(s.id);
    await sendTo(s.id, t('secondText'));
  });
}
/** The list under a name. Read back after it is made, as only the kept one redraws the page (`??=` hands out the plain list). */
function slot<T>(all: Record<string, T[]>, key: string) { if (!all[key]) all[key] = []; return all[key]; }
export async function sideAsk(question: string) {
  const id = app.chat, key = sideKey(), was = (app.sides[key] ?? []).filter((x) => x.text).slice(-6), mine = ++n;
  openTab('aside');
  slot(app.sides, key).push({ id: mine, ask: question, text: null });
  const before = was.map((x) => `Q: ${x.ask}\nA: ${x.text}`).join('\n\n');
  const prompt = `Answer this side question briefly, in the language it is written in.${id ? ' Do not continue the task.' : ''}${before ? `\n\nEarlier side questions:\n${before}` : ''}\n\n${question}`;
  const text = await run(() => (id ? api.aside(id, prompt) : api.write1(prompt, model())));
  const at = (app.sides[key] ?? []).findIndex((x) => x.id === mine);
  if (at >= 0) { if (text) app.sides[key][at].text = text; else app.sides[key].splice(at, 1); }
}
export const sideKey = () => app.chat ?? `new ${app.project ?? ''}`;

const ROUNDS = 25;
export async function goal(text: string) {
  const sent = app.chat ? await run(() => sendTo(app.chat!, `${t('goalStart')}\n${text}`)) : await send(`${t('goalStart')}\n${text}`, []);
  if (sent && app.chat) app.goals[app.chat] = { text, round: 1 };
}
/** What follows a finished request: the next round of a goal, or ideas for what to ask next. */
async function after(id: string, stopped: boolean) {
  if (!stopped && (await nextQueued(id))) return;
  const g = app.goals[id];
  if (g && stopped) { delete app.goals[id]; return; }
  if (g) {
    const r = await api.aside(id, `GOAL CHECK\nGoal: ${g.text}\nUsing only evidence in this conversation, has the goal been fully reached and checked? First line: exactly DONE, BLOCKED or CONTINUE. Second line: one short sentence in the language of the goal saying what proves it or what is left.`).catch(() => '');
    if (app.goals[id] !== g && app.goals[id]?.text !== g.text) return;
    const [first, ...rest] = r.trim().split('\n'), left = rest.join(' ').trim();
    if (/^\W*CONTINUE/i.test(first) && g.round < ROUNDS && !busy(id)) {
      app.goals[id] = { text: g.text, round: g.round + 1 };
      if (!(await run(() => sendTo(id, `${t('goalNext')}\n${g.text}${left ? `\n\n${left}` : ''}`)))) delete app.goals[id];
      return;
    }
    delete app.goals[id];
    toast(`${t(/^\W*DONE/i.test(first) ? 'goalDone' : 'goalStopped')}${left ? `\n${left}` : ''}`, !/^\W*DONE/i.test(first));
    return;
  }
  if (!app.settings.suggest || stopped || id !== app.chat || busy(id)) return;
  const r = await api.aside(id, 'NEXT IDEAS\nWrite the three most useful next requests this person could send, in their language. One per line, under 9 words each, no numbers and nothing else.').catch(() => '');
  const list = r.split('\n').map((l) => l.replace(/^[\s\-*\d.)]+/, '').trim()).filter((l) => l && l.length < 90).slice(0, 3);
  if (list.length && !busy(id)) app.ideas[id] = list;
}

/** The whole chat as a text file the person can keep or send. */
export async function exportChat(id: string) {
  await run(async () => {
    const list = (await api.messages(id)).sort((a, b) => a.time.created - b.time.created);
    const title = app.sessions.find((s) => s.id === id)?.title || 'chat';
    const body = list.map((m) => m.type === 'user' ? `## ${t('you')}\n\n${m.text ?? ''}` : (m.content || []).map((p) => p.type === 'text' ? p.text : p.type === 'tool' ? `> \`${p.name}\` ${String(p.state.input?.command ?? p.state.input?.path ?? '').split('\n')[0]}` : '').filter(Boolean).join('\n\n')).filter((x) => x.trim()).join('\n\n');
    if (await api.save(`${title}.md`, `# ${title}\n\n${body}\n`)) toast(t('saved'));
  });
}
export async function flag(id: string, change: { pin?: boolean; archived?: boolean; unread?: boolean; temp?: boolean }) {
  if (!(await run(() => api.flag(id, change).then(() => true)))) return;
  Object.assign(app.chats[id], change);
  if (change.archived && app.chat === id) app.chat = null;
}
let speaking = '';
/** Reads a reply with the voices Windows has. */
export function speak(text: string) {
  const s = window.speechSynthesis, was = speaking;
  s.cancel(); speaking = '';
  if (was === text) return;
  const plain = text.replace(/```[\s\S]*?```/g, ' ').replace(/[*_`#>|]/g, ''), lang = /[\u0600-\u06ff]/.test(plain) ? 'ar' : 'en';
  const voice = s.getVoices().find((v) => v.lang.toLowerCase().startsWith(lang));
  if (!voice) { toast(t('noVoice'), true); return; }
  const u = new SpeechSynthesisUtterance(plain);
  u.voice = voice; u.lang = voice.lang; u.onend = () => (speaking = '');
  speaking = text; s.speak(u);
}
export async function showPage(text: string, svg: boolean) {
  const url = await run(() => api.page(text, svg));
  if (url) openTab('preview', { url });
}
export const stop = () => app.chat && (delete app.goals[app.chat], delete app.loops[app.chat], true) && run(() => api.stop(app.chat!));

/** Puts files back. When the person edited one since, asks before touching it. */
export async function undo(id: string, point: string, file: string | null): Promise<boolean> {
  if (!file && (app.points[id] || []).some((p) => p.id > point && !p.undone && p.changes.length) && await confirm({ title: t('undoAll'), text: t('undoLater'), yes: t('undoAll') }) === null) return false;
  const clash = await run(() => api.undo(id, point, file));
  if (!clash) return false;
  if (clash.length) {
    if (await confirm({ title: t('clashTitle'), text: t('clashNote'), list: clash, yes: t('undoAnyway'), danger: true }) === null) return false;
    if (!(await run(() => api.undo(id, point, file, true)))) return false;
  }
  app.points[id] = await api.points(id);
  toast(t('undoDone'));
  return true;
}
export async function rewind(id: string, message: string) {
  const p = (app.points[id] || []).find((x) => x.message === message);
  if (await confirm({ title: t('rewindHere'), text: t('rewindNote'), yes: t('rewindHere'), danger: true }) === null) return;
  if (p && !p.undone && !(await undo(id, p.id, null))) return;
  await run(async () => { await api.rewind(id, message); await api.rewindKeep(id); await refreshSessions(); await load(id); });
}
export async function fork(id: string, before: string | null) {
  const s = await run(() => api.fork(id, before));
  if (!s) return;
  await reload();
  await run(() => api.rename(s.id, `${app.sessions.find((x) => x.id === id)?.title ?? ''} (${t('forked')})`));
  await run(refreshSessions);
  await openChat(s.id);
}
export async function removeChat(id: string) {
  if (await confirm({ title: t('deleteChat'), text: t('deleteNote'), yes: t('delete'), danger: true }) === null) return;
  try { await api.remove(id, false); } catch (e) {
    if (String(e) !== 'unmerged') { toast(say(e), true); return; }
    if (await confirm({ title: t('unmergedTitle'), text: t('unmergedNote'), yes: t('deleteAnyway'), danger: true }) === null) return;
    if (!(await run(() => api.remove(id, true).then(() => true)))) return;
  }
  if (app.chat === id) app.chat = null;
  await reload();
  await run(refreshSessions);
}

/** Opens something beside the chat: the tab that already shows it, or a new one. */
export function openTab(kind: Kind, o: { fresh?: boolean; title?: string; command?: string; dir?: string; url?: string } = {}) {
  const p = app.panel, was = !o.fresh && !o.command && (p.tabs.find((x) => x.id === p.at && x.kind === kind) ?? p.tabs.filter((x) => x.kind === kind).pop());
  if (was) { p.at = was.id; if (o.url) was.url = o.url; }
  else { const id = ++n; p.tabs.push({ id, kind, title: o.title ?? '', command: o.command, url: o.url, dir: o.dir ?? dir() ?? undefined }); p.at = id; }
  p.open = true;
  app.view = 'chat';
}
export function closeTab(id: number) {
  const p = app.panel, i = p.tabs.findIndex((x) => x.id === id);
  p.tabs.splice(i, 1);
  if (p.at === id) p.at = (p.tabs[i] ?? p.tabs[i - 1])?.id ?? 0;
}
/** The path of a file inside the open folder, however it was written. */
export function inside(path: string) {
  const d = (dir() ?? '').replaceAll('\\', '/').toLowerCase(), p = path.trim().replaceAll('\\', '/');
  return d && p.toLowerCase().startsWith(`${d}/`) ? p.slice(d.length + 1) : p.replace(/^\.\//, '');
}
export function openPath(path: string) { openTab('files'); app.openFile = inside(path); }
export function menuFor(e: MouseEvent, path: string) { e.preventDefault(); e.stopPropagation(); app.menuAt = { x: e.clientX, y: e.clientY, path: inside(path) }; }

/** A temporary chat goes away when the person leaves it, once it is done working. */
function leave(to: string | null) { const id = app.chat; if (id && id !== to && app.chats[id]?.temp) dropTemp(id); }
let swept = false;
/** Temporary chats left from a time the app was closed on them. The engine must be up to delete them. */
function sweep() { if (swept) return; swept = true; for (const id in app.chats) if (app.chats[id].temp && id !== app.chat) dropTemp(id); }
/** Puts text in the message box, after what is already there. */
export function put(text: string) { app.view = 'chat'; app.write = text; }
async function dropTemp(id: string) {
  if (busy(id)) await api.stop(id).catch(() => {});
  for (let i = 0; i < 20 && busy(id); i++) await new Promise((r) => setTimeout(r, 250));
  await api.remove(id, true).catch(() => {});
  delete app.chats[id];
  app.sessions = app.sessions.filter((s) => s.id !== id);
}
export async function nextQueued(id: string): Promise<boolean> {
  const q = app.queue[id]?.shift();
  if (!q) return false;
  if (await run(() => sendTo(id, q.text, q.files, q.skills))) return true;
  slot(app.queue, id).unshift(q);
  return false;
}
/** Sends one waiting message now, into the work that is running. */
export async function sendQueued(id: string, item: number) {
  const list = app.queue[id] ?? [], at = list.findIndex((x) => x.id === item);
  if (at < 0) return;
  const [q] = list.splice(at, 1);
  if (!(await run(() => sendTo(id, q.text, q.files, q.skills)))) slot(app.queue, id).splice(at, 0, q);
}
export async function loop(text: string, minutes: number) {
  const ok = app.chat ? (busy() ? true : await run(() => sendTo(app.chat!, text))) : await send(text, []);
  if (ok && app.chat) app.loops[app.chat] = { text, minutes, next: Date.now() + minutes * 60_000 };
}
function tick() {
  const now = Date.now();
  for (const [id, l] of Object.entries(app.loops)) {
    if (!app.chats[id]) { delete app.loops[id]; continue; }
    if (now < l.next || busy(id) || app.engine !== 'ready') continue;
    l.next = now + l.minutes * 60_000;
    run(() => sendTo(id, l.text));
  }
  for (const w of Object.values(watched)) if (now > w.next) { w.next = now + 60_000; lookAt(w); }
}
type Watch = { dir: string; chat: string | null; fix: boolean; next: number; told: string };
export const watched = $state<Record<string, Watch>>({});
/** Looks at a pull request every minute, and says so (or has it fixed) when its checks fail. */
export function watchPr(dir: string, fix: boolean) { watched[dir] = { dir, chat: app.chat, fix, next: 0, told: '' }; }
async function lookAt(w: Watch) {
  const r = await api.gitDo(w.dir, 'pr-status').catch(() => '');
  if (!r || !watched[w.dir]) return;
  const pr = JSON.parse(r) as Pr, checks = pr.statusCheckRollup ?? [];
  if (pr.state !== 'OPEN') { delete watched[w.dir]; toast(`${t('prEnded')} #${pr.number}`); return; }
  const open = checks.some((c) => !c.conclusion && !/SUCCESS|FAIL|ERROR/i.test(c.state || '')), bad = checks.filter((c) => /FAIL|ERROR|TIMED/i.test(c.conclusion || c.state || ''));
  const now = open || !checks.length ? '' : bad.length ? `bad ${bad.map((c) => c.detailsUrl ?? c.name).join(' ')}` : 'good';
  if (!now || now === w.told) return;
  if (now === 'good') { w.told = now; toast(`${t('checksGood')} #${pr.number}`); return; }
  if (w.fix && w.chat && app.chats[w.chat]) {
    if (busy(w.chat)) return;
    const log = await api.gitDo(w.dir, 'failed-log').catch(() => '');
    if (log && await run(() => sendTo(w.chat!, `${t('fixChecks')}\n\n\`\`\`\n${log.slice(-6000)}\n\`\`\``))) w.told = now;
  } else { w.told = now; toast(`${t('checksBad')} #${pr.number}`, true); }
}

/** The chats of a project as the sidebar lists them. */
export function chatsOf(p: string, old = false) {
  const by = app.settings.order, time = (s: Session) => (by === 'created' ? s.time.created : (s.time.updated ?? s.time.created));
  return app.sessions.filter((s) => app.chats[s.id]?.project === p && !!app.chats[s.id].archived === old)
    .sort((a, b) => Number(app.chats[b.id].pin) - Number(app.chats[a.id].pin) || (by === 'name' ? (a.title ?? '').localeCompare(b.title ?? '', app.settings.lang) : time(b) - time(a)));
}
export const places = () => [...app.projects].sort((a, b) => Number(isHome(b.path)) - Number(isHome(a.path)));
export const waits = (id: string) => app.questions.some((x) => x.root === id) || app.forms.some((f) => rootOf(f.sessionID) === id);
const row = () => places().flatMap((p) => chatsOf(p.path)).map((s) => s.id);
export function stepChat(by: number) { const l = row(); if (l.length) openChat(l[(l.indexOf(app.chat ?? '') + by + l.length + (app.chat ? 0 : by < 0 ? 1 : 0)) % l.length]); }
export const openNth = (i: number) => { const id = row()[i]; if (id) openChat(id); };
/** The next chat that waits for an answer, else one that finished unseen. */
export function nextWaiting() {
  const l = row(), at = l.indexOf(app.chat ?? '') + 1, turn = [...l.slice(at), ...l.slice(0, at)], id = turn.find((x) => x !== app.chat && waits(x)) ?? turn.find((x) => app.chats[x].unread);
  if (id) openChat(id); else toast(t('noneWaiting'));
}
export async function renameChat(id: string) {
  const v = await confirm({ title: t('rename'), input: '', value: app.sessions.find((s) => s.id === id)?.title ?? '', yes: t('save') });
  if (v?.trim()) await run(async () => { await api.rename(id, v.trim()); await refreshSessions(); });
}
export function openSkills(q = '', pick: Listed | null = null, mine = false) { app.shop = { q, pick, mine }; app.settingsTab = null; app.view = 'skills'; }
/** Whether a skill was added in the app, so it can be removed here. */
export const ownSkill = (path: string) => { const at = app.home.toLowerCase().replaceAll('/', '\\').replace(/chats$/, 'skills\\'), p = path.toLowerCase().replaceAll('/', '\\'); return p.startsWith(at) && p.slice(at.length).split('\\').length === 2 ? path.split(/[\\/]/).at(-2)! : ''; };
