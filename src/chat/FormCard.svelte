<script lang="ts">
  import { api } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, link, run, t } from '../lib/store.svelte';
  import type { Form } from '../lib/types';
  let { f }: { f: Form } = $props();
  let v = $state<Record<string, any>>({});
  let other = $state<Record<string, string>>({});
  $effect.pre(() => { for (const x of f.fields) if (!(x.key in v)) v[x.key] = x.default ?? (x.type === 'multiselect' ? [] : x.type === 'boolean' ? false : ''); });
  const gone = () => (app.forms = app.forms.filter((x) => x.id !== f.id));
  async function send() {
    const a: Record<string, any> = {};
    for (const x of f.fields) {
      if (x.type === 'external') continue;
      const o = other[x.key]?.trim();
      let value = x.type === 'multiselect' ? [...v[x.key], ...(o ? [o] : [])] : o || v[x.key];
      if (x.type === 'number' || x.type === 'integer') value = value === '' ? undefined : Number(value);
      if (value !== '' && value !== undefined) a[x.key] = value;
    }
    if (await run(() => api.answerForm($state.snapshot(f) as Form, a).then(() => true))) gone();
  }
  const pick = (k: string, o: string, many: boolean) => { other[k] = many ? (other[k] ?? '') : ''; v[k] = many ? (v[k].includes(o) ? v[k].filter((x: string) => x !== o) : [...v[k], o]) : o; };
</script>

<section class="q" aria-label={f.title}>
  {#each f.fields as x}
    <div class="col">
      <div><h3 dir="auto">{x.title || f.title}</h3>{#if x.description}<p class="sub" dir="auto">{x.description}</p>{/if}</div>
      {#if x.type === 'external'}<button class="btn" onclick={() => link(x.url || '')}><Icon name="external" />{t('openLink')}</button>
      {:else if x.options}
        <div class="opts">
          {#each x.options as o}
            {@const on = x.type === 'multiselect' ? v[x.key]?.includes(o.value) : v[x.key] === o.value && !other[x.key]}
            <button class="opt" class:on aria-pressed={on} onclick={() => pick(x.key, o.value, x.type === 'multiselect')}><b dir="auto">{o.label ?? o.value}</b>{#if o.description}<span class="sub" dir="auto">{o.description}</span>{/if}</button>
          {/each}
        </div>
        {#if x.custom}<input class="field" dir="auto" placeholder={t('otherAnswer')} aria-label={t('otherAnswer')} bind:value={other[x.key]} />{/if}
      {:else if x.type === 'boolean'}<button class="switch" class:on={v[x.key]} role="switch" aria-checked={v[x.key]} aria-label={x.title} onclick={() => (v[x.key] = !v[x.key])}></button>
      {:else}<input class="field" dir="auto" aria-label={x.title || f.title} type={x.type === 'string' ? 'text' : 'number'} bind:value={v[x.key]} />{/if}
    </div>
  {/each}
  <div class="row"><button class="btn main" onclick={send}>{t('answer')}</button><button class="btn flat" onclick={async () => { await run(() => api.cancelForm($state.snapshot(f) as Form)); gone(); }}>{t('skip')}</button></div>
</section>

<style>
.q { border: 1px solid var(--line2); background: var(--raise); border-radius: 8px; padding: 14px; display: flex; flex-direction: column; gap: 14px; }
  .opts { display: grid; gap: 5px; }
  .opt { text-align: start; padding: 7px 11px; border-radius: 6px; border: 1px solid var(--line2); display: flex; flex-direction: column; }
  .opt b { font-weight: 600; }
  .opt:hover { background: var(--raise2); }
  .opt.on { border-color: var(--text-2); background: var(--raise2); }
</style>
