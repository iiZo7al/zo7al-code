// Whose model it is, and that company's own logo. The logos belong to their companies and only say what a model or service is.
const files = import.meta.glob<string>('../logos/*.svg', { query: '?raw', import: 'default', eager: true });
/** One-colour logos follow the text colour, so they are drawn in the page; the others are pictures. */
export const logos: Record<string, { svg?: string; src?: string }> = Object.fromEntries(Object.entries(files).map(([k, s]) => [k.replace(/^.*\/|\.svg$/g, ''), s.includes('currentColor') ? { svg: s.replace(/<title>.*?<\/title>/, '') } : { src: `data:image/svg+xml,${encodeURIComponent(s)}` }]));

// the first match wins, so a DeepSeek model distilled into Llama stays DeepSeek's
const makers: [RegExp, string][] = [
  [/deepseek/, 'deepseek'], [/claude/, 'claude'], [/codex/, 'codex'], [/\bgpt|chatgpt|\bo[1-9]\b|openai/, 'openai'], [/gemini/, 'gemini'], [/gemma/, 'gemma'], [/\bgrok/, 'grok'],
  [/mistral|mixtral|codestral|devstral|magistral|ministral|pixtral/, 'mistral'], [/nemotron|nvidia/, 'nvidia'], [/qwen|qwq|qvq/, 'qwen'], [/llama(?!cpp)\b|llama[-\d]|\bmuse\b/, 'meta'], [/kimi|moonshot/, 'kimi'], [/\bglm|zhipu|z\.ai/, 'zai'],
  [/minimax/, 'minimax'], [/command-?[ra]|cohere/, 'cohere'], [/\bphi-?\d|\bmai-/, 'microsoft'], [/\bmimo/, 'xiaomimimo'], [/\bstep-?\d|stepfun/, 'stepfun'], [/mercury/, 'inception'], [/hunyuan|\bhy\d/, 'hunyuan'],
  [/ernie/, 'baidu'], [/granite/, 'ibm'], [/trinity|arcee/, 'arcee'], [/longcat/, 'longcat'], [/sonar/, 'perplexity'], [/doubao|\bseed-/, 'bytedance'], [/\bnova-/, 'nova'],
];
const services: [RegExp, string][] = [
  [/ollama/, 'ollama'], [/claude-agent|claude code/, 'claudecode'], [/anthropic|claude/, 'anthropic'], [/openrouter/, 'openrouter'], [/copilot/, 'githubcopilot'], [/opencode/, 'opencode'], [/azure/, 'azure'], [/vertex/, 'vertexai'], [/bedrock/, 'bedrock'],
  [/openai|chatgpt/, 'openai'], [/google|gemini/, 'google'], [/\bxai\b|x\.ai|\bgrok/, 'xai'], [/groq/, 'groq'], [/cerebras/, 'cerebras'], [/together/, 'together'], [/fireworks/, 'fireworks'], [/hugging ?face/, 'huggingface'], [/deepinfra/, 'deepinfra'],
  [/cloudflare/, 'cloudflare'], [/vercel/, 'vercel'], [/lm ?studio/, 'lmstudio'], [/alibaba|dashscope/, 'alibaba'],
];
const find = (list: [RegExp, string][], s: string) => list.find(([r]) => r.test(s))?.[1] ?? '';
/** The company that made a model, or '' when its name does not say. */
export const maker = (model: string) => find(makers, model.toLowerCase().replace(/_/g, '-'));
/** The service a model is used through. */
export const service = (name: string) => find(services, name.toLowerCase()) || maker(name);
