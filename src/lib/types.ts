export type Mode = 'plan' | 'ask' | 'edits' | 'auto' | 'bypass';
export type Ref = { id: string; providerID: string; variant?: string };
export type Custom = { id: string; name: string; url: string; models: string[] };
export type Mcp = { name: string; command: string[]; url: string; env: Record<string, string>; on: boolean };
export type Helper = { name: string; note: string; text: string; model?: Ref | null; writes: boolean };
export type Hook = { event: 'start' | 'done' | 'ask'; command: string; on: boolean };
export type When = { kind: 'every'; minutes: number } | { kind: 'daily'; at: number; days: number[] } | { kind: 'once'; at: number };
export type Task = { id: string; name: string; project: string; text: string; mode: Mode; model?: Ref | null; when: When; on: boolean; next: number; last: number; chat?: string | null; error: string };
/** A theme the model designed. */
export type Look = { id: string; name: string; light: boolean; colors: Record<string, string>; font: string; round: number; scene: string; veil: number };
export type Theme = `my-${string}` | 'dark' | 'black' | 'navy' | 'light' | 'paper' | 'dracula' | 'nord' | 'tokyo' | 'gruvbox' | 'catppuccin' | 'system';
export type Plugin = { name: string; note: string; version: string; author: string; skills: string[]; commands: { name: string; text: string }[]; agents: Helper[]; mcp: Mcp[]; hooks: boolean };
export type Settings = {
  lang: 'ar' | 'en'; theme: Theme; defaultMode: Mode; bypassEnabled: boolean; costCap: number; notify: boolean; freeModels: boolean; claudeSkills: boolean;
  model: Ref | null; welcomed: boolean; custom: Custom[]; mcp: Mcp[]; commands: { name: string; text: string }[];
  instructions: string; helpers: Helper[]; hooks: Hook[]; plugins: { name: string; source: string; on: boolean }[]; suggest: boolean; scale: number; motion: boolean;
  during: 'steer' | 'queue'; sendKey: 'enter' | 'ctrl'; view: 'normal' | 'full' | 'clean'; style: '' | 'brief' | 'explain' | 'learn' | 'simple'; awake: boolean; order: 'updated' | 'created' | 'name'; keys: Record<string, string>; split: boolean; noSpaces: boolean;
};
export type Project = { path: string; trusted: boolean; always: { action: string; pattern: string }[]; opened: number; folders: string[]; name: string; instructions: string; actions: Action[] };
/** A command the person keeps as a button. */
export type Action = { name: string; command: string; setup: boolean };
/** One thing in the library: attached, uploaded, or made in a chat. */
export type Item = { id: string; kind: 'image' | 'page' | 'file'; name: string; mime: string; time: number; session: string; message: string; project: string; dir: string; path: string };
export type Hit = { session: string; message: string; title: string; project: string; time: number; parts: [string, boolean][] };
export type Chat = { mode: Mode; project: string; dir: string; branch: string | null; pin: boolean; archived: boolean; group: string | null; unread: boolean; temp: boolean };
export type Session = { id: string; parentID?: string; title?: string; cost: number; tokens: { input: number; output: number; reasoning: number; cache: { read: number; write: number } }; model?: Ref; time: { created: number; updated: number }; revert?: { messageID: string } };
export type Tool = { type: 'tool'; id: string; name: string; state: { status: 'streaming' | 'running' | 'completed' | 'error'; input: any; content?: { type: string; text?: string }[]; metadata?: any; error?: { message: string } } };
export type Part = { type: 'text'; text: string } | { type: 'reasoning'; text: string } | Tool;
export type Message = { id: string; type: string; time: { created: number; completed?: number }; text?: string; files?: { name?: string; mime: string; data?: string }[]; content?: Part[]; error?: { type: string; message: string }; summary?: string; status?: string; model?: Ref; waiting?: boolean };
export type Change = { path: string; kind: 'added' | 'changed' | 'deleted'; added: number; removed: number; binary: boolean };
export type Point = { id: string; session: string; message: string; time: number; skipped: string[]; undone: boolean; accepted: boolean; rejected: string[]; changes: Change[] };
export type Question = { id: string; session: string; root: string; action: string; resources: string[]; command: string | null; why: 'normal' | 'risky' | 'outside' | 'secret'; always: boolean; source?: { messageID: string; id: string } };
export type Field = { key: string; type: string; title?: string; description?: string; options?: { value: string; label?: string; description?: string }[]; custom?: boolean; url?: string; default?: any; required?: boolean };
export type Form = { id: string; sessionID: string; title: string; fields: Field[] };
export type Model = { id: string; providerID: string; name: string; type?: string; enabled: boolean; status: string; cost: { input: number; output: number }[]; limit: { context: number }; variants: { id: string }[]; capabilities: { tools: boolean; input: string[] } };
export type Integration = { id: string; name: string; methods: { id?: string; type: string; label?: string }[]; connections: { type: string; id?: string; label?: string; name?: string; status?: { status: string; message: string } }[] };
export type Account = { id: string; service: string; active: boolean; method?: string };
export type Job = { id: string; kind: string; status: 'running' | 'completed' | 'error' | 'cancelled'; title?: string; command?: string; description?: string; time?: { started: number; completed?: number } };
/** A skill as skills.sh lists it. */
export type Listed = { name: string; slug: string; source: string; installs: number; official: boolean };
export type Got = { id: string; name: string; note: string; programs: number; files: number; text: string; paths: string[] };
export type Origin = { source: string; slug: string; hash: string };
/** Something set up in another app on this computer. */
export type Brought = { id: string; app: string; kind: 'rules' | 'mcp' | 'command' | 'agent' | 'skill'; name: string; note: string; secrets: string[]; have: boolean };
export type Meter = { percent: number; limited: boolean; resetsAt: number };
export type Context = { window: { measured: number; limit: number; compactionTrigger?: number }; buckets?: { id: string; tokens: number; count?: number }[]; compactionCount?: number };
export type Stats = { sessions: number; prompts: number; activeDays: number; streak: number; cost: number; tokens: Session['tokens']; models: { model: Ref; steps: number; cost: number; tokens: Session['tokens'] }[] };
export type Pr = { number: number; title: string; state: string; url: string; isDraft: boolean; mergeable: string; reviewDecision: string; statusCheckRollup: { name?: string; context?: string; status?: string; conclusion?: string; state?: string; detailsUrl?: string }[]; comments: { author: { login: string }; body: string }[]; reviews: { author: { login: string }; body: string; state: string }[] };
export type GitStatus = { repo: boolean; branch: string; upstream: boolean; ahead: number; behind: number; files: [string, string][]; branches: string[]; remote: string; commits: boolean };
