// Drives what sits beside the chat in the real window: the panel, skills.sh, import, waiting messages, find, plans, reviews, math and diagrams.
// Build first: npx tauri build --debug --no-bundle. Runs beside tests/app.mjs and tests/features.mjs.
import { createServer } from 'node:http';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium } from 'playwright-core';
import { start } from './fake-model/server.mjs';
import { words } from '../src/lib/i18n.ts';

const root = resolve(import.meta.dirname, '..'), shots = process.env.SHOTS || join(tmpdir(), 'zo7al-code-shots');
mkdirSync(shots, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), 'z7more-')), proj = join(tmp, 'متجر القهوة'), data = join(tmp, 'data'), other = join(tmp, 'other');
const file = (p, s) => { mkdirSync(join(p, '..'), { recursive: true }); writeFileSync(p, s); };
mkdirSync(data); file(join(proj, 'src/app.js'), Array.from({ length: 60 }, (_, i) => `const line${i} = ${i};`).join('\n') + '\n'); file(join(proj, 'src/مساعد.js'), 'export const NEEDLE = 1;\n'); file(join(proj, 'package.json'), JSON.stringify({ name: 'coffee', scripts: { dev: 'node server.js', test: 'node -e 1' } }));
const git = (...a) => execFileSync('git', a, { cwd: proj, stdio: 'pipe' }).toString();
git('init', '-b', 'main'); git('config', 'user.name', 't'); git('config', 'user.email', 't@t'); git('config', 'core.autocrlf', 'false'); git('add', '-A'); git('commit', '-m', 'أول');
// another app's settings, to be brought over
file(join(other, '.claude/CLAUDE.md'), 'قاعدة BROUGHT\n'); file(join(other, '.claude/skills/brew/SKILL.md'), '---\nname: brew\ndescription: طريقة التقطير\n---\nصب بهدوء');
file(join(other, '.codex/config.toml'), '[mcp_servers.beans]\ncommand = "node"\nargs = ["beans.js"]\nenv = { TOKEN = "x" }\n');
// a pretend skills.sh
const skill = (name, body = '') => `---\nname: ${name}\ndescription: SHOPSKILL ${name}\n---\n# ${name}\n\n${body || 'خطوات **واضحة**.'}`;
const listed = [['vercel-labs/skills', 'find-skills', 4921302, true], ['obra/superpowers', 'systematic-debugging', 302204], ['someone/tools', 'risky-one', 91]].map(([source, skillId, installs, isOfficial]) => ({ source, skillId, name: skillId, installs, isOfficial }));
let version = 1, down = false;
const site = createServer((q, a) => {
  if (down) return q.socket.destroy(); const u = new URL(q.url, 'http://x'), json = (v) => a.end(JSON.stringify(v));
  if (u.pathname.startsWith('/api/skills/all-time/')) return json({ skills: u.pathname.endsWith('/0') ? listed : [{ source: 'a/b', skillId: 'second-page', name: 'second-page', installs: 3 }], hasMore: u.pathname.endsWith('/0'), total: 91234 });
  if (u.pathname === '/api/search') return json({ skills: listed.filter((s) => s.name.includes(u.searchParams.get('q'))) });
  if (u.pathname === '/tele/audit') return json(Object.fromEntries(u.searchParams.get('skills').split(',').map((s) => [s, { ath: { risk: s === 'risky-one' ? 'critical' : 'safe' }, socket: { risk: 'low' } }])));
  const m = /^\/api\/download\/([^/]+)\/([^/]+)\/(.+)$/.exec(u.pathname);
  if (m) return json({ hash: `h${version}`, files: [{ path: 'SKILL.md', contents: skill(m[3], version > 1 ? 'نسخة ثانية' : '') }, ...(m[3] === 'risky-one' ? [{ path: 'scripts/run.sh', contents: 'echo hi' }] : [])] });
  a.statusCode = 404; a.end('{}');
});
await new Promise((r) => site.listen(0, '127.0.0.1', r));
const fake = await start(0), ref = { id: 'fake', providerID: 'custom-fake' };
writeFileSync(join(data, 'book.json'), JSON.stringify({ settings: { welcomed: true, model: ref, custom: [{ id: 'custom-fake', name: 'Fake', url: fake.url, models: ['fake'] }], freeModels: false }, projects: [{ path: proj, trusted: true, always: [], opened: 1 }], chats: {} }));

let failed = 0; const check = (n, ok, more = '') => { console.log(ok ? 'PASS ' : 'FAIL ', n, ok ? '' : more); if (!ok) failed++; };
const port = 9200 + Math.floor(Math.random() * 90);
const app = spawn(process.env.EXE || join(root, 'src-tauri/target/debug/zo7al-code.exe'), { env: { ...process.env, ZO7AL_CODE_TEST: '1', ...(!process.env.REAL && { Z7_SKILLS_FROM: `http://127.0.0.1:${site.address().port}` }), Z7_BRING_FROM: other, Z7_CLAUDE_HOME: join(tmp, 'home'), ZO7AL_CODE_DATA: data, WEBVIEW2_USER_DATA_FOLDER: join(tmp, 'web'), WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` }, stdio: 'ignore' });
let browser; for (let i = 0; i < 60 && !browser; i++) { try { browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`); } catch { await new Promise((r) => setTimeout(r, 300)); } }
const page = browser.contexts()[0].pages()[0]; page.setDefaultTimeout(9000);
const errors = []; page.on('pageerror', (e) => { if (!/reading 'plugins'|cross-origin frame/.test(String(e))) errors.push(String(e)); });
let L = 0; const w = (k) => words[k][L], btn = (k, o = {}) => page.getByRole('button', { name: words[k] ? w(k) : k, exact: true, ...o });
const shot = async (n) => { await page.evaluate(() => Promise.race([new Promise((r) => setTimeout(r, 900)), Promise.allSettled(document.getAnimations().filter((a) => a.effect?.getTiming().iterations !== Infinity).map((a) => a.finished))])).catch(() => {}); return page.screenshot({ path: join(shots, `n-${n}.png`) }); };
const box = page.locator('#box'), ask = async (t) => { await box.fill(t); await box.press('Enter'); };
const idle = () => page.waitForFunction(() => !document.querySelector('.orb.busy'));
const until = async (f, ms = 9000) => { for (const t = Date.now(); Date.now() - t < ms; await page.waitForTimeout(80)) { const v = await f(); if (v) return v; } return null; };
const state = () => page.evaluate(() => window.__TAURI_INTERNALS__.invoke('state'));
const start1 = page.locator('.start .choices button'), tabs = page.getByRole('tablist').getByRole('tab');
const settings = async (k) => { if (!(await page.locator('.win nav').count())) { await page.keyboard.press('Control+Comma'); await page.locator('.win nav').waitFor(); } await page.locator('.win nav button', { hasText: w(k) }).click(); await page.waitForTimeout(250); };
const step = async (n, f) => { if (process.env.ONLY && !new RegExp(process.env.ONLY).test(n)) return; const t0 = Date.now(); try { await f(); } catch (e) { check(n, false, String(e).split('\n').slice(0, 5).join(' | ')); await shot(`fail-${n.replace(/\W+/g, '-')}`); await page.keyboard.press('Escape').catch(() => {}); await page.keyboard.press('Escape').catch(() => {}); } if (process.env.TIME) console.log(`      ${n} ${Date.now() - t0}ms`); };
try {
  await box.waitFor(); await page.waitForTimeout(1500);
  await step('panel', async () => {
    writeFileSync(join(proj, 'src/app.js'), readFileSync(join(proj, 'src/app.js'), 'utf8').replace('line30 = 30', 'line30 = 31')); writeFileSync(join(proj, 'new.txt'), 'جديد\n');
    await ask('SAY'); await page.getByText('تم يا خالد', { exact: true }).first().waitFor({ timeout: 25000 }); await idle();
    if (!(await start1.count())) await page.keyboard.press('Control+j'); await start1.first().waitFor(); await page.locator('.sum').waitFor(); await shot('01-panel');
    check('the panel opens as a list, with nothing split', (await tabs.count()) === 0 && (await start1.count()) === 7, `${await tabs.count()} ${await start1.count()}`); check('it says how much changed', (await page.locator('.sum').innerText()).includes('+2'), await page.locator('.sum').innerText());
    await start1.first().click(); await page.locator('.diff .cm-content').first().waitFor(); await page.waitForTimeout(400); await shot('02-changes'); check('only what was opened is a tab', (await tabs.count()) === 1); check('unchanged lines are folded', (await page.locator('.cm-collapsedLines').count()) > 0);
    await page.keyboard.press('Control+Backquote'); await page.locator('.xterm').first().waitFor(); await btn('newTab').click(); await page.locator('.hold .menu button', { hasText: w('terminal') }).click(); await page.waitForTimeout(400); check('each terminal is a tab of its own', (await tabs.count()) === 3); await shot('03-terminals');
    await page.locator('.cl').click(); await page.locator('.cl').click(); check('a closed tab is gone', (await tabs.count()) === 1);
    await page.keyboard.press('Control+Shift+e'); await page.waitForTimeout(500); await shot('04-wide'); check('it can fill the window', await page.locator('.side .wrap > .top:has([role=tablist])').evaluate((e) => e.offsetWidth > innerWidth * 0.6)); await page.keyboard.press('Control+Shift+e');
  });
  await step('files beside', async () => {
    await page.keyboard.press('Control+Shift+f'); await page.locator('.node').first().waitFor(); await shot('05-files'); const f = page.getByLabel(w('filterFiles')); await f.fill('?NEEDLE'); await page.getByText('export const NEEDLE').first().waitFor(); await shot('06-grep'); check('? looks inside files', true);
    await page.getByText('export const NEEDLE').first().click(); await page.locator('.edit .cm-content', { hasText: 'NEEDLE' }).waitFor(); await btn('fileList').click(); await f.fill('app'); await page.locator('.node', { hasText: 'app.js' }).click(); await page.locator('.edit .cm-content', { hasText: 'line0' }).waitFor(); await shot('07-file'); await page.keyboard.press('Control+Shift+e'); await page.locator('.node').first().waitFor(); await shot('07b-file-wide'); check('with room, the tree stays at the side of the file', (await page.locator('.node').first().isVisible()) && (await page.locator('.edit .cm-content').isVisible())); await page.keyboard.press('Control+Shift+e');
  });
  await step('browser', async () => {
    await page.keyboard.press('Control+Shift+b'); await page.locator('.servers .one', { hasText: 'dev' }).waitFor(); await shot('08-browser'); check('the browser lists what can be started', true);
  });
  await step('side chat and background', async () => {
    await page.keyboard.press('Control+Semicolon'); const side = page.getByLabel(w('sideAsk')); await side.fill('وش هذا؟'); await side.press('Enter'); await page.getByText('جواب جانبي').first().waitFor(); await side.fill('وبعدين؟'); await side.press('Enter'); await until(async () => (await page.getByText('جواب جانبي').count()) >= 2); await shot('09-side'); check('the side chat goes on for several messages', (await page.getByText('جواب جانبي').count()) >= 2);
    await page.keyboard.press('Control+Shift+j'); await page.getByText(w('jobsNone')).waitFor(); await shot('10-jobs'); check('background tasks have a place', true);
  });
  await step('context', async () => {
    await box.fill('/context'); await page.locator('.hints .opt').first().waitFor(); await box.press('Enter'); await page.locator('.ctx .line').first().waitFor(); await shot('11-context'); check('what fills the context is listed', (await page.locator('.ctx .line').count()) > 1); await page.keyboard.press('Escape'); await page.locator('.ctx').waitFor({ state: 'detached' });
  });
  await step('waiting messages', async () => {
    await page.keyboard.press('Control+n'); await ask('SLOW'); await page.getByText('كلمة3').first().waitFor(); await box.fill('SAY الدور الثاني'); await box.press('Control+Enter'); await page.locator('.strip.wait').waitFor(); await shot('12-waiting'); check('a message can wait for its turn', !(await page.locator('.bubble', { hasText: 'الدور الثاني' }).count()));
    await btn('stop').click().catch(() => page.locator('.orb').click()); await idle(); const kept = await page.locator('.strip.wait').count(); if (kept) await btn('sendNow').click(); await page.locator('.bubble', { hasText: 'الدور الثاني' }).waitFor(); await idle(); check('and is sent after', !(await page.locator('.strip.wait').count()));
    await box.press('ArrowUp'); check('the last message comes back with the up key', (await box.inputValue()).includes('الدور الثاني')); await box.fill('');
  });
  await step('find and quote', async () => {
    await ask('SAY RICH'); await page.locator('.md math').first().waitFor(); await idle(); await page.locator('.code.drawn img').waitFor({ timeout: 15000 }); await page.waitForTimeout(300); await shot('13-rich'); check('formulas are drawn', (await page.locator('.md math').count()) === 2, `${await page.locator('.md math').count()}`); check('a formula on its own line is full size', (await page.locator('.md .math math[display=block]').count()) === 1); check('prices are not taken for formulas', (await page.locator('.md').last().innerText()).includes('$5 و $10')); check('a diagram is drawn', await page.locator('.code.drawn img').evaluate((i) => i.naturalWidth > 40));
    await page.keyboard.press('Control+f'); await page.locator('.find input').fill('القهوة'); await until(async () => /[1-9]\/[1-9]/.test(await page.locator('.find').innerText())); await shot('14-find'); check('words are found in the chat', /[1-9]\/[1-9]/.test(await page.locator('.find').innerText())); await page.keyboard.press('Escape'); await page.locator('.find').waitFor({ state: 'detached' });
    await page.locator('.md p').last().evaluate((e) => { const r = document.createRange(); r.selectNodeContents(e); getSelection().removeAllRanges(); getSelection().addRange(r); e.closest('.scroll').dispatchEvent(new MouseEvent('mouseup', { bubbles: true })); }); await page.locator('.lift').waitFor(); await shot('15-quote'); await page.locator('.lift button').first().click(); check('picked words are quoted', (await box.inputValue()).startsWith('> ')); await box.fill('');
  });
  await step('plan and review', async () => {
    await page.keyboard.press('Control+n'); await btn('mode').click(); await page.locator('.menu.up [data-mode=plan]').click(); await ask('SAY'); await btn('planDo').waitFor(); await idle(); await shot('16-plan'); await btn('planDo').click(); await page.locator('.bubble', { hasText: w('planGo') }).waitFor(); await idle(); check('a plan is carried out with one press', Object.values((await state()).chats).some((c) => c.mode === 'edits'));
    await ask('SAY FINDINGS'); await page.locator('.card .one', { hasText: 'قسمة على صفر' }).waitFor(); await idle(); await shot('17-review'); check('a review is a list to pick from', (await page.locator('.card .one input').count()) === 2); await page.locator('.card .path').first().click(); await page.locator('.edit .cm-content', { hasText: 'line0' }).waitFor(); check('a finding opens its file', true);
  });
  await step('skills.sh', async () => {
    await box.fill(''); await box.pressSequentially('/skills debug', { delay: 20 }); await page.locator('.hints .opt', { hasText: 'systematic-debugging' }).waitFor(); await shot('18-skills-typed'); check('/skills searches skills.sh as you type', true); await page.locator('.hints .opt', { hasText: 'systematic-debugging' }).click();
    await page.locator('h1', { hasText: 'systematic-debugging' }).first().waitFor(); await page.locator('.text strong').waitFor(); await page.getByText('Gen Agent Trust Hub').waitFor(); await shot('19-skill'); check('a skill is read before it is added', !existsSync(join(data, 'skills/systematic-debugging')));
    await btn('install').click(); await until(() => existsSync(join(data, 'skills/systematic-debugging/SKILL.md'))); check('it is added with one press', existsSync(join(data, 'skills/systematic-debugging/SKILL.md'))); await btn('useInChat').waitFor(); await until(async () => (await page.evaluate(() => document.querySelector('.orb') !== undefined)));
    await page.locator('.back').click(); if (await page.locator('.ask input').inputValue()) await page.locator('.ask input').fill(''); await page.locator('.item', { hasText: 'find-skills' }).waitFor(); await shot('20-shop'); check('the most installed come first', (await page.locator('.item').first().innerText()).includes('find-skills')); await btn('showMore').click(); await page.locator('.item', { hasText: 'second-page' }).waitFor(); check('and more can be asked for', true);
    await page.locator('.ask input').fill('risky'); await page.locator('.item', { hasText: 'risky-one' }).locator('.open').click(); await page.locator('.note.warn').waitFor(); await page.getByText(w('riskCritical')).waitFor(); await shot('21-risky'); check('a dangerous one is warned about', true);
    await page.locator('.back').click(); await page.locator('.seg button').nth(1).click(); await page.locator('.item', { hasText: 'systematic-debugging' }).waitFor({ timeout: 20000 }); version = 2; await btn('checkUpdate').click(); await btn('updateNow').waitFor(); await shot('22-installed'); await btn('updateNow').click(); await until(() => readFileSync(join(data, 'skills/systematic-debugging/SKILL.md'), 'utf8').includes('نسخة ثانية')); check('an installed skill is updated', readFileSync(join(data, 'skills/systematic-debugging/SKILL.md'), 'utf8').includes('نسخة ثانية'));
    await page.waitForTimeout(1500); await page.locator('.item', { hasText: 'systematic-debugging' }).locator('button[aria-label^="' + w('remove') + '"]').click(); await until(() => !existsSync(join(data, 'skills/systematic-debugging'))); check('and removed', !existsSync(join(data, 'skills/systematic-debugging')));
    down = true; await page.locator('.seg button').first().click(); await page.locator('.ask input').fill('zzz'); await page.getByText(w('errSkillsNet')).first().waitFor(); await shot('23-offline'); check('no internet is said plainly', true); down = false; await page.waitForTimeout(1500);
  });
  if (process.env.REAL) await step('the real site', async () => {
    await box.fill('/skills react'); await page.locator('.hints .opt').nth(3).waitFor({ timeout: 20000 }); await shot('40-real-typed'); await page.locator('.hints .opt').first().click(); await page.locator('.item').nth(5).waitFor({ timeout: 20000 }); await shot('41-real-search'); await page.locator('.ask input').fill(''); await page.locator('.item', { hasText: 'find-skills' }).first().waitFor({ timeout: 20000 }); check('the real list loads', (await page.locator('.item').count()) > 50); await shot('42-real-top');
    await page.locator('.item .open').first().click(); await page.locator('.text').waitFor({ timeout: 25000 }); await page.waitForTimeout(1500); await shot('43-real-skill'); check('a real skill can be read', (await page.locator('.text').innerText()).length > 200); await btn('install').click(); await btn('useInChat').waitFor({ timeout: 25000 }); check('and added', existsSync(join(data, 'skills')) );
  });
  await step('bring settings over', async () => {
    await settings('bring'); await page.locator('.item', { hasText: 'beans' }).waitFor(); await shot('24-bring'); check('private values are named', (await page.locator('.item', { hasText: 'beans' }).innerText()).includes('TOKEN')); await page.locator('.win .btn.main').click(); await until(async () => (await state()).settings.mcp.some((m) => m.name === 'beans')); const s = await state(); check('the chosen settings come over', s.settings.instructions.includes('BROUGHT') && s.settings.mcp.some((m) => m.name === 'beans') && existsSync(join(data, 'skills/brew/SKILL.md')), JSON.stringify(s.settings.mcp)); await page.waitForTimeout(500); await shot('25-brought');
  });
  await step('check-up, shortcuts and settings', async () => {
    await settings('doctor'); await page.locator('.item', { hasText: 'git' }).first().waitFor({ timeout: 20000 }); await shot('26-doctor'); check('the check-up looks at everything', (await page.locator('.item').count()) > 5);
    await settings('shortcuts'); const row = page.locator('.item', { hasText: w('newChat') }).first(); await row.locator('button.keys').click(); await page.keyboard.press('Control+Alt+n'); await until(async () => (await state()).settings.keys?.new); check('a shortcut can be changed', (await state()).settings.keys.new === 'Ctrl+Alt+KeyN', JSON.stringify((await state()).settings.keys)); await shot('27-keys'); await row.locator('.ibtn').click(); await until(async () => !(await state()).settings.keys.new); check('and put back', !(await state()).settings.keys.new);
    await settings('general'); await page.getByRole('button', { name: w('view_clean') }).scrollIntoViewIfNeeded(); await shot('28-general'); await page.getByLabel(w('styleSet')).selectOption('brief'); await until(async () => (await state()).settings.style === 'brief'); check('an answering style is kept', (await state()).settings.style === 'brief'); await page.keyboard.press('Escape'); await page.locator('.win nav').waitFor({ state: 'detached' });
  });
  await step('temporary chat', async () => {
    await page.keyboard.press('Control+n'); await btn('temp').click(); await ask('SAY سري'); await page.locator('.bubble', { hasText: 'سري' }).waitFor(); await idle(); await shot('29-temp'); const id = Object.entries((await state()).chats).find(([, c]) => c.temp)?.[0]; check('a chat can be temporary', !!id); await page.keyboard.press('Control+n'); await until(async () => !(await state()).chats[id]); check('and leaves nothing behind', !(await state()).chats[id]);
  });
  await step('sheet, project actions and English', async () => {
    await page.keyboard.press('Control+Slash'); await page.waitForTimeout(400); await shot('30-sheet'); await page.keyboard.press('Escape');
    await btn('projects').click(); await page.locator('.item', { hasText: 'متجر القهوة' }).click(); await page.locator('.tabs button', { hasText: w('instructions1') }).click(); await page.getByLabel(w('actionName')).fill('الاختبارات'); await page.locator('.act .field').nth(1).fill('npm test'); await page.locator('.act .btn').click(); await until(async () => (await state()).projects[0].actions?.length); check('a project keeps its own actions', (await state()).projects.some((p) => p.actions?.some((a) => a.command === 'npm test'))); await shot('31-project');
    await settings('general'); await btn('English').click(); L = 1; await btn('light').click(); await page.waitForTimeout(300); await page.keyboard.press('Escape'); await page.locator('nav .chat button.row').first().click(); await page.waitForTimeout(500); if (!(await page.locator('.side .wrap > .top:has([role=tablist])').count())) await page.keyboard.press('Control+j'); await page.keyboard.press('Control+Shift+d'); await page.locator('.diff .cm-content').first().waitFor(); await page.waitForTimeout(400); await shot('32-english'); check('a chat shows what Git has not saved', true); await page.keyboard.press('Control+n'); await btn('skills').first().click(); await page.locator('.item').first().waitFor(); await shot('33-skills-english');
  });
  check('no errors in the window', !errors.length, errors.slice(0, 5).join('\n'));
} catch (e) { console.log(String(e)); failed++; await shot('fail-outer').catch(() => {});
} finally {
  await browser.close().catch(() => {}); app.kill(); fake.close(); site.close(); await new Promise((r) => setTimeout(r, 800));
  try { rmSync(tmp, { recursive: true, force: true }); } catch { /* Windows may still hold a file */ }
}
console.log(failed ? `${failed} failed` : 'all passed', shots); process.exit(failed ? 1 : 0);
