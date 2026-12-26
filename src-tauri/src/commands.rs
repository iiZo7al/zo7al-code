use crate::{
    checkpoints::Meta,
    engine::{Core, Say},
    extras, files, git, library::{self, Library},
    modes::Mode,
    remote::{Link, Remote},
    secrets,
    settings::{suggested_mcp, Chat, McpServer, Project, Settings},
    tasks::Task,
    terminal::Terminals,
    util::{e2s, now, Res},
};
use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}};
use tauri::{ipc::{Channel, InvokeResponseBody}, AppHandle, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

type C<'a> = State<'a, Arc<Core>>;
#[derive(Default)]
pub struct Previews(Mutex<HashMap<String, u16>>);

async fn heavy<T: std::marker::Send + 'static>(f: impl FnOnce() -> Res<T> + std::marker::Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(e2s)?
}
/// Git settings inside a project can start programs, so Git waits until the folder is trusted.
fn trusted(core: &Core, dir: &str) -> Res<PathBuf> {
    let b = core.book();
    let p = b.folder(dir)?;
    let project = b.chats.values().find(|c| c.dir == dir).map_or(dir, |c| c.project.as_str());
    if b.project(project).is_some_and(|p| p.trusted) {
        Ok(p)
    } else {
        Err("untrusted".into())
    }
}
fn ask(app: &AppHandle, title: &str, text: &str, yes: &str, no: &str) -> bool {
    if crate::util::testing() {
        return true;
    }
    app.dialog().message(text).title(title).kind(MessageDialogKind::Warning).buttons(MessageDialogButtons::OkCancelCustom(yes.into(), no.into())).blocking_show()
}

#[tauri::command]
pub async fn state(core: C<'_>, remote: State<'_, Remote>) -> Res<Value> {
    let b = core.book();
    let mut keys: Vec<String> = secrets::KEYS.iter().map(|k| k.0.to_owned()).collect();
    keys.extend(b.settings.custom.iter().map(|c| c.id.clone()));
    keys.retain(|k| secrets::get(k).is_some());
    let mut projects = b.projects.clone();
    projects.sort_by_key(|p| std::cmp::Reverse(p.opened));
    let gone: Vec<_> = projects.iter().filter(|p| !std::path::Path::new(&p.path).is_dir()).map(|p| p.path.clone()).collect();
    Ok(json!({ "settings": b.settings, "projects": projects, "gone": gone, "chats": b.chats, "keys": keys, "running": core.running(), "ready": core.ready(), "home": core.home(), "tasks": b.tasks, "plugins": crate::plugins::installed(&core.data, &b.settings.plugins), "remote": remote.link(), "version": env!("CARGO_PKG_VERSION"), "os": std::env::consts::OS }))
}
/// Saves the settings. Returns whether the engine is waiting for work to end before using them.
#[tauri::command]
pub async fn settings_save(core: C<'_>, mut settings: Settings) -> Res<bool> {
    let reload = {
        let mut b = core.book();
        let old = &b.settings;
        settings.bypass_enabled = old.bypass_enabled;
        settings.phone = old.phone.clone();
        if settings.default_mode == Mode::Bypass {
            settings.default_mode = Mode::Ask;
        }
        let part = |s: &Settings| json!([s.custom, s.mcp, s.free_models, s.claude_skills, s.helpers, s.plugins]);
        let changed = part(old) != part(&settings);
        b.settings = settings;
        b.save()?;
        changed
    };
    Ok(reload && core.restart())
}
/// Only a real Windows dialog can open "skip everything", never the page itself.
#[tauri::command]
pub async fn bypass_allow(app: AppHandle, core: C<'_>, on: bool) -> Res<bool> {
    let ar = core.book().settings.lang == "ar";
    let (t, m, y, n) = if ar {
        ("Zo7al Code", "وضع التخطي ينفذ كل شيء بدون ما يسألك: حذف ملفات، أوامر، ونشر.\n\nاستخدمه فقط في مشروع عندك نسخة منه. تفعّله؟", "فعّله", "إلغاء")
    } else {
        ("Zo7al Code", "Bypass mode runs everything without asking: deleting files, commands, publishing.\n\nOnly use it on a project you have a copy of. Turn it on?", "Turn on", "Cancel")
    };
    if on && !heavy({ let app = app.clone(); move || Ok(ask(&app, t, m, y, n)) }).await? {
        return Ok(false);
    }
    let mut b = core.book();
    b.settings.bypass_enabled = on;
    if !on {
        b.chats.values_mut().filter(|c| c.mode == Mode::Bypass).for_each(|c| c.mode = Mode::Ask);
    }
    b.save()?;
    Ok(on)
}
#[tauri::command]
pub async fn key_set(core: C<'_>, id: String, value: String) -> Res<bool> {
    secrets::set(&id, &value)?;
    Ok(core.restart())
}

/// The person picks the folder in a Windows dialog, so the page cannot choose one by itself.
#[tauri::command]
pub async fn project_open(app: AppHandle, core: C<'_>) -> Res<Option<Project>> {
    let Some(p) = heavy(move || Ok(app.dialog().file().blocking_pick_folder())).await? else { return Ok(None) };
    let path = crate::util::plain(&p.into_path().map_err(e2s)?);
    // a whole drive or the home folder is not a project
    if path.parent().is_none() || crate::util::home().is_some_and(|h| path == h) {
        return Err("too-wide".into());
    }
    let path = path.to_string_lossy().into_owned();
    let mut b = core.book();
    if let Some(p) = b.projects.iter_mut().find(|p| p.path == path) {
        p.opened = now();
    } else {
        b.projects.push(Project { path: path.clone(), trusted: false, always: vec![], opened: now(), folders: vec![], name: String::new(), instructions: String::new(), actions: vec![] });
    }
    b.save()?;
    Ok(b.project(&path).cloned())
}
#[tauri::command]
pub async fn project_update(core: C<'_>, path: String, trusted: Option<bool>, forget_always: bool) -> Res<()> {
    let mut b = core.book();
    let p = b.projects.iter_mut().find(|p| p.path == path).ok_or("unknown folder")?;
    p.opened = now();
    if forget_always {
        p.always.clear();
    }
    let was = p.trusted;
    p.trusted = trusted.unwrap_or(was);
    let has_skills = [".agents/skills", ".claude/skills", ".opencode/skills"].iter().any(|d| std::path::Path::new(&path).join(d).is_dir());
    let changed = p.trusted != was;
    b.save()?;
    drop(b);
    if changed && has_skills {
        core.restart();
    }
    Ok(())
}
/// Takes the project off the list. Its files stay where they are.
#[tauri::command]
pub async fn project_remove(core: C<'_>, path: String) -> Res<()> {
    if path == core.home() {
        return Err("unknown folder".into());
    }
    let mut b = core.book();
    if b.chats.values().any(|c| c.project == path && c.branch.is_some()) {
        return Err("has-copies".into());
    }
    b.projects.retain(|p| p.path != path);
    b.save()
}
#[tauri::command]
pub async fn project_mcp(core: C<'_>, dir: String) -> Res<Vec<McpServer>> {
    Ok(suggested_mcp(&core.book().folder(&dir)?))
}

#[tauri::command]
pub async fn api(core: C<'_>, method: String, path: String, body: Option<Value>) -> Res<Value> {
    core.api(&method, &path, body).await
}
#[tauri::command]
pub async fn chat_create(core: C<'_>, project: String, separate: bool, mode: Mode, model: Option<Value>) -> Res<Value> {
    if !separate || project == core.home() {
        let dir = core.dir_for(&project)?;
        return core.create(&project, &dir, None, mode, model).await;
    }
    let (from, base) = (trusted(&core, &project)?, core.data.clone());
    let c = heavy(move || git::copy(&from, &base)).await?;
    let r = core.create(&project, &c.dir.to_string_lossy(), Some(c.branch.clone()), mode, model).await;
    if r.is_err() {
        let _ = heavy(move || git::remove_copy(&PathBuf::from(project), &c.dir, &c.branch, true)).await;
    }
    r
}
#[tauri::command]
pub async fn chat_fork(core: C<'_>, session: String, before: Option<String>) -> Res<Value> {
    core.fork(&session, before).await
}
#[tauri::command]
pub async fn chat_mode(core: C<'_>, session: String, mode: Mode) -> Res<()> {
    core.set_mode(&session, mode).await
}
#[tauri::command]
pub async fn chat_send(core: C<'_>, message: Say) -> Res<Value> {
    core.send(message).await
}
#[tauri::command]
pub async fn chat_stop(core: C<'_>, session: String) -> Res<()> {
    core.stop(&session).await
}
fn copy_of(core: &Core, session: &str) -> Res<(Chat, bool)> {
    let b = core.book();
    let c = b.chats.get(session).cloned().ok_or("unknown chat")?;
    let shared = b.chats.iter().any(|(s, o)| s != session && o.dir == c.dir);
    Ok((c, shared))
}
/// Deletes a chat. A separate copy with unmerged work stops it unless `force` is set.
#[tauri::command]
pub async fn chat_delete(core: C<'_>, session: String, force: bool) -> Res<()> {
    let (c, shared) = copy_of(&core, &session)?;
    if core.working_in(&c.dir) && core.running().contains(&session) {
        return Err("busy".into());
    }
    if let (Some(branch), false) = (c.branch.clone(), shared) {
        heavy(move || git::remove_copy(&PathBuf::from(c.project), &PathBuf::from(c.dir), &branch, force)).await?;
    }
    core.delete(&session).await
}
#[tauri::command]
pub async fn chat_merge(core: C<'_>, session: String, message: String) -> Res<()> {
    let (c, _) = copy_of(&core, &session)?;
    let branch = c.branch.ok_or("not a copy")?;
    if core.working_in(&c.dir) || core.working_in(&c.project) {
        return Err("busy".into());
    }
    trusted(&core, &c.project)?;
    heavy(move || git::merge(&PathBuf::from(c.project), &PathBuf::from(c.dir), &branch, &message)).await
}
#[tauri::command]
pub async fn permission_answer(core: C<'_>, id: String, yes: bool, always: bool, message: Option<String>) -> Res<()> {
    core.answer(&id, yes, always, message).await
}
#[tauri::command]
pub async fn questions(core: C<'_>) -> Res<()> {
    core.repeat_questions();
    Ok(())
}

#[tauri::command]
pub async fn points(core: C<'_>, session: String) -> Res<Vec<Meta>> {
    let s = core.store(&copy_of(&core, &session)?.0.dir);
    heavy(move || Ok(s.for_session(&session))).await
}
#[tauri::command]
pub async fn point_pair(core: C<'_>, session: String, id: String, path: String) -> Res<(String, String)> {
    let s = core.store(&copy_of(&core, &session)?.0.dir);
    heavy(move || s.pair(&id, &path)).await
}
/// Puts back one file, or everything from this request on. Returns files the person changed since.
#[tauri::command]
pub async fn point_undo(core: C<'_>, session: String, id: String, file: Option<String>, force: bool) -> Res<Vec<String>> {
    let dir = copy_of(&core, &session)?.0.dir;
    if core.working_in(&dir) {
        return Err("busy".into());
    }
    let s = core.store(&dir);
    heavy(move || match file {
        Some(f) => s.restore(&id, Some(&[f]), force),
        None => s.undo_to(&session, &id, force),
    })
    .await
}
#[tauri::command]
pub async fn point_accept(core: C<'_>, session: String, id: String) -> Res<()> {
    let s = core.store(&copy_of(&core, &session)?.0.dir);
    let mut m = s.meta(&id)?;
    m.accepted = true;
    s.save_meta(&m)
}

#[tauri::command]
pub async fn files_list(core: C<'_>, dir: String, path: String) -> Res<Vec<files::Node>> {
    let d = core.book().folder(&dir)?;
    heavy(move || files::list(&d, &path)).await
}
#[tauri::command]
pub async fn files_search(core: C<'_>, dir: String, query: String, dirs: Option<bool>) -> Res<Vec<String>> {
    let d = core.book().folder(&dir)?;
    heavy(move || Ok(files::search(&d, &query, dirs == Some(true)))).await
}
#[tauri::command]
pub async fn files_grep(core: C<'_>, dir: String, query: String) -> Res<Vec<files::Line>> {
    let d = core.book().folder(&dir)?;
    heavy(move || Ok(files::grep(&d, &query))).await
}
/// Whether something on this computer answers at a port yet.
#[tauri::command]
pub async fn port_open(port: u16) -> bool {
    matches!(tokio::time::timeout(std::time::Duration::from_millis(400), tokio::net::TcpStream::connect(("localhost", port))).await, Ok(Ok(_)))
}
/// The programs around the app and their versions, for the check-up page.
#[tauri::command]
pub async fn doctor() -> Res<Vec<(String, Option<String>)>> {
    heavy(|| Ok(extras::doctor())).await
}
#[tauri::command]
pub async fn file_read(core: C<'_>, dir: String, path: String) -> Res<files::Doc> {
    files::read(&core.book().folder(&dir)?, &path)
}
#[tauri::command]
pub async fn file_write(core: C<'_>, dir: String, path: String, text: String, stamp: String, crlf: bool) -> Res<String> {
    files::write(&core.book().folder(&dir)?, &path, &text, &stamp, crlf)
}
#[tauri::command]
pub async fn preview(core: C<'_>, previews: State<'_, Previews>, dir: String) -> Res<String> {
    let d = core.book().folder(&dir)?;
    let known = previews.0.lock().map_err(e2s)?.get(&dir).copied();
    let port = match known {
        Some(p) => p,
        None => files::serve(d).await?,
    };
    previews.0.lock().map_err(e2s)?.insert(dir, port);
    Ok(format!("http://127.0.0.1:{port}/"))
}

#[tauri::command]
pub async fn git_status(core: C<'_>, dir: String) -> Res<git::Status> {
    let d = trusted(&core, &dir)?;
    heavy(move || git::status(&d)).await
}
/// Every Git action the panel offers.
#[tauri::command]
pub async fn git_do(core: C<'_>, dir: String, action: String, text: Option<String>, body: Option<String>, files: Option<Vec<String>>) -> Res<String> {
    let d = trusted(&core, &dir)?;
    if matches!(action.as_str(), "switch" | "branch" | "pull") && core.working_in(&dir) {
        return Err("busy".into());
    }
    let (t, b) = (text.unwrap_or_default(), body.unwrap_or_default());
    heavy(move || match action.as_str() {
        "init" => git::init(&d).map(|_| String::new()),
        "commit" => git::commit(&d, &t, &files.unwrap_or_default()).map(|_| String::new()),
        "switch" => git::switch(&d, &t, false).map(|_| String::new()),
        "branch" => git::switch(&d, &t, true).map(|_| String::new()),
        "push" => git::push(&d).map(|_| String::new()),
        "pull" => git::pull(&d).map(|_| String::new()),
        "diff" => git::diff(&d, &files.unwrap_or_default()),
        "branch-log" => git::branch_log(&d),
        "pr-status" => git::pr_status(&d),
        "failed-log" => git::failed_log(&d),
        "pr" => git::pull_request(&d, &t, &b),
        _ => Err("unknown".into()),
    })
    .await
}

#[tauri::command]
pub async fn term_open(core: C<'_>, terms: State<'_, Terminals>, dir: String, cols: u16, rows: u16, out: Channel<InvokeResponseBody>) -> Res<String> {
    terms.open(&core.book().folder(&dir)?, cols, rows, out)
}
#[tauri::command]
pub async fn term_write(terms: State<'_, Terminals>, id: String, data: String) -> Res<()> {
    terms.write(&id, &data)
}
#[tauri::command]
pub async fn term_resize(terms: State<'_, Terminals>, id: String, cols: u16, rows: u16) -> Res<()> {
    terms.resize(&id, cols, rows)
}
#[tauri::command]
pub async fn term_close(terms: State<'_, Terminals>, id: String) -> Res<()> {
    terms.close(&id);
    Ok(())
}

/// Finds what is on this computer already: Ollama's models and Claude Code.
#[tauri::command]
pub async fn detect() -> Res<Value> {
    let http = reqwest::Client::builder().no_proxy().timeout(std::time::Duration::from_millis(1200)).build().map_err(e2s)?;
    let ollama = async {
        let v: Value = http.get("http://127.0.0.1:11434/api/tags").send().await.ok()?.json().await.ok()?;
        Some(v["models"].as_array()?.iter().filter_map(|m| m["name"].as_str().map(str::to_owned)).collect::<Vec<_>>())
    };
    let (ollama, claude) = tokio::join!(ollama, crate::claude::state());
    Ok(json!({ "ollama": ollama, "claude": claude, "editors": heavy(|| Ok(extras::editors())).await? }))
}

/// Returns whether the engine has to finish its work before it can use Claude Code.
#[tauri::command]
pub async fn claude_install(core: C<'_>, progress: Channel<(u64, u64)>) -> Res<bool> {
    crate::claude::install(&core.data, |got, all| drop(progress.send((got, all)))).await?;
    Ok(core.restart())
}
#[tauri::command]
pub async fn claude_cancel() -> Res<()> {
    crate::claude::cancel();
    Ok(())
}
#[tauri::command]
pub async fn claude_login() -> Res<bool> {
    crate::claude::login().await
}
#[tauri::command]
pub async fn accounts(core: C<'_>) -> Res<Vec<Value>> {
    core.accounts().await
}
#[tauri::command]
pub async fn account_use(core: C<'_>, id: String) -> Res<()> {
    core.use_account(&id).await
}

/// Null when there is nothing newer; an error when no update address is set yet.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Res<Option<String>> {
    use tauri_plugin_updater::UpdaterExt;
    if !app.config().plugins.0.contains_key("updater") {
        return Err("no-channel".into());
    }
    Ok(app.updater().map_err(e2s)?.check().await.map_err(e2s)?.map(|u| u.version))
}
#[tauri::command]
pub async fn update_install(app: AppHandle, core: C<'_>, progress: Channel<u64>) -> Res<()> {
    use tauri_plugin_updater::UpdaterExt;
    if core.busy() {
        return Err("busy".into());
    }
    let u = app.updater().map_err(e2s)?.check().await.map_err(e2s)?.ok_or("none")?;
    let mut got = 0u64;
    let data = u
        .download(
            |n, all| {
                got += n as u64;
                let _ = progress.send(all.filter(|a| *a > 0).map_or(0, |a| got * 100 / a));
            },
            || {},
        )
        .await
        .map_err(e2s)?;
    core.shut();
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    u.install(data).map_err(e2s)
}

/// Pins, hides or groups a chat in the list.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn chat_flag(core: C<'_>, session: String, pin: Option<bool>, archived: Option<bool>, group: Option<String>, unread: Option<bool>, temp: Option<bool>) -> Res<()> {
    let mut b = core.book();
    let c = b.chats.get_mut(&session).ok_or("unknown chat")?;
    c.pin = pin.unwrap_or(c.pin);
    c.archived = archived.unwrap_or(c.archived);
    c.unread = unread.unwrap_or(c.unread);
    c.temp = temp.unwrap_or(c.temp);
    if group.is_some() {
        c.group = group.filter(|g| !g.is_empty());
    }
    b.save()
}
#[tauri::command]
pub async fn task_save(core: C<'_>, task: Task) -> Res<Task> {
    core.task_save(task)
}
#[tauri::command]
pub async fn task_remove(core: C<'_>, id: String) -> Res<()> {
    let mut b = core.book();
    b.tasks.retain(|t| t.id != id);
    b.save()
}
#[tauri::command]
pub async fn task_run(core: C<'_>, id: String) -> Res<String> {
    core.task_run(&id).await
}
/// Opening the computer to the network takes a real Windows dialog, not only a click in the page.
#[tauri::command]
pub async fn remote_start(app: AppHandle, core: C<'_>, remote: State<'_, Remote>, far: bool) -> Res<Option<Link>> {
    let ar = core.book().settings.lang == "ar";
    let (m, y, n) = match (ar, far) {
        (true, false) => ("أي أحد معه رمز الربط يقدر يقرأ محادثاتك ويوافق على الأوامر ويرسل طلبات، ما دام التطبيق مفتوح.\n\nشغّله على شبكة بيتك فقط، ولا ترسل الرمز لأحد. إذا سألك جدار الحماية اسمح للشبكات الخاصة فقط.", "شغّله", "إلغاء"),
        (false, false) => ("Anyone with the pairing code can read your chats, approve commands and send requests while the app is open.\n\nUse it on your home network only and never share the code. If the firewall asks, allow private networks only.", "Turn on", "Cancel"),
        (true, true) => ("أي أحد معه رمز الربط يقدر يقرأ محادثاتك ويوافق على الأوامر ويرسل طلبات من أي مكان، ما دام التطبيق مفتوح.\n\nلا ترسل الرمز لأحد. الرسائل تمر على خادم وسيط وهي مشفّرة، فما يقدر يقراها. إذا ضاع جوالك افصله من نفس الصفحة.", "شغّله", "إلغاء"),
        (false, true) => ("Anyone with the pairing code can read your chats, approve commands and send requests from anywhere while the app is open.\n\nNever share the code. Messages pass through a relay server, encrypted, so it cannot read them. If you lose the phone, turn this off on the same page.", "Turn on", "Cancel"),
    };
    if !heavy({ let app = app.clone(); move || Ok(ask(&app, "Zo7al Code", m, y, n)) }).await? {
        return Ok(None);
    }
    let link = remote.start(core.inner().clone(), far).await?;
    let mut b = core.book();
    b.settings.phone = if far { "far" } else { "near" }.into();
    b.save()?;
    Ok(Some(link))
}
#[tauri::command]
pub async fn remote_stop(core: C<'_>, remote: State<'_, Remote>) -> Res<()> {
    {
        let mut b = core.book();
        b.settings.phone.clear();
        b.save()?;
    }
    remote.stop(&core)
}
#[tauri::command]
pub async fn skill_look(core: C<'_>, source: String) -> Res<(String, Vec<extras::Skill>)> {
    let d = core.data.clone();
    heavy(move || extras::skill_look(&d, &source)).await
}
#[tauri::command]
pub async fn skill_add(core: C<'_>, id: String, names: Vec<String>) -> Res<bool> {
    let d = core.data.clone();
    heavy(move || extras::skill_add(&d, &id, &names)).await?;
    Ok(core.restart())
}
#[tauri::command]
pub async fn shop_top(page: u32) -> Res<crate::shop::Page> {
    crate::shop::top(page).await
}
#[tauri::command]
pub async fn shop_search(q: String) -> Res<crate::shop::Page> {
    crate::shop::search(&q).await
}
#[tauri::command]
pub async fn shop_audit(source: String, slug: String) -> Res<std::collections::BTreeMap<String, String>> {
    crate::shop::audit(&source, &slug).await
}
#[tauri::command]
pub async fn shop_get(core: C<'_>, source: String, slug: String) -> Res<crate::shop::Got> {
    crate::shop::fetch(&core.data, &source, &slug).await
}
#[tauri::command]
pub async fn shop_newer(core: C<'_>) -> Res<Vec<(String, crate::shop::Origin)>> {
    crate::shop::newer(&core.data).await
}
/// The skills added here, with where each came from.
#[tauri::command]
pub async fn skill_origins(core: C<'_>) -> Res<std::collections::BTreeMap<String, crate::shop::Origin>> {
    Ok(extras::origins(&core.data))
}
#[tauri::command]
pub async fn bring_look(core: C<'_>) -> Res<Vec<crate::bring::Found>> {
    let (s, d) = (core.book().settings.clone(), core.data.clone());
    heavy(move || Ok(crate::bring::home().map(|h| crate::bring::look(&h, &s, &d)).unwrap_or_default())).await
}
#[tauri::command]
pub async fn bring_add(core: C<'_>, ids: Vec<String>) -> Res<(usize, bool)> {
    let (mut s, d) = (core.book().settings.clone(), core.data.clone());
    let (s, n) = heavy(move || { let n = crate::bring::add(&crate::bring::home().ok_or("gone")?, &mut s, &d, &ids)?; Ok((s, n)) }).await?;
    {
        let mut b = core.book();
        // only what this touches, so a setting changed meanwhile stays
        let t = &mut b.settings;
        (t.instructions, t.mcp, t.commands, t.helpers) = (s.instructions, s.mcp, s.commands, s.helpers);
        b.save()?;
    }
    Ok((n, core.restart()))
}
#[tauri::command]
pub async fn git_changes(core: C<'_>, dir: String, scope: String) -> Res<Vec<git::Changed>> {
    let d = trusted(&core, &dir)?;
    heavy(move || git::changes(&d, &scope)).await
}
#[tauri::command]
pub async fn git_pair(core: C<'_>, dir: String, scope: String, path: String) -> Res<(String, String)> {
    let d = trusted(&core, &dir)?;
    heavy(move || git::pair(&d, &scope, &path)).await
}
#[tauri::command]
pub async fn git_commits(core: C<'_>, dir: String) -> Res<Vec<(String, String, u64)>> {
    let d = trusted(&core, &dir)?;
    heavy(move || git::commits(&d)).await
}
#[tauri::command]
pub async fn path_open(core: C<'_>, dir: String, path: String, what: String) -> Res<()> {
    let d = core.book().folder(&dir)?;
    extras::path_open(&crate::util::within(&d, &path)?, &what)
}
#[tauri::command]
pub async fn project_scripts(core: C<'_>, dir: String) -> Res<Vec<(String, String)>> {
    Ok(extras::scripts(&core.book().folder(&dir)?))
}
#[tauri::command]
pub async fn project_actions(core: C<'_>, path: String, actions: Vec<crate::settings::Action>) -> Res<()> {
    let mut b = core.book();
    b.projects.iter_mut().find(|p| p.path == path).ok_or("unknown folder")?.actions = actions.into_iter().filter(|a| !a.name.trim().is_empty() && !a.command.trim().is_empty()).take(30).collect();
    b.save()
}
/// Forgets one "always allow" choice.
#[tauri::command]
pub async fn always_remove(core: C<'_>, path: String, action: String, pattern: String) -> Res<()> {
    let mut b = core.book();
    b.projects.iter_mut().find(|p| p.path == path).ok_or("unknown folder")?.always.retain(|a| a.action != action || a.pattern != pattern);
    b.save()
}
#[tauri::command]
pub async fn skill_remove(core: C<'_>, name: String) -> Res<bool> {
    let d = core.data.clone();
    heavy(move || extras::skill_remove(&d, &name)).await?;
    Ok(core.restart())
}
#[tauri::command]
pub async fn plugin_look(core: C<'_>, source: String) -> Res<(String, Vec<crate::plugins::Plugin>)> {
    let d = core.data.clone();
    heavy(move || crate::plugins::look(&d, &source)).await
}
#[tauri::command]
pub async fn plugin_add(core: C<'_>, id: String, source: String, names: Vec<String>) -> Res<bool> {
    let (d, from) = (core.data.clone(), source.clone());
    let done = heavy(move || crate::plugins::add(&d, &id, &extras::inner_of(&from), &names)).await?;
    {
        let mut b = core.book();
        b.settings.plugins.retain(|p| !done.contains(&p.name));
        b.settings.plugins.extend(done.into_iter().map(|name| crate::settings::Installed { name, source: source.clone(), on: true }));
        b.save()?;
    }
    Ok(core.restart())
}
#[tauri::command]
pub async fn plugin_remove(core: C<'_>, name: String) -> Res<bool> {
    let (d, n) = (core.data.clone(), name.clone());
    heavy(move || crate::plugins::remove(&d, &n)).await?;
    {
        let mut b = core.book();
        b.settings.plugins.retain(|p| p.name != name);
        b.save()?;
    }
    Ok(core.restart())
}
#[tauri::command]
pub async fn project_edit(core: C<'_>, path: String, name: String, instructions: String) -> Res<()> {
    let mut b = core.book();
    let p = b.projects.iter_mut().find(|p| p.path == path).ok_or("unknown folder")?;
    p.name = name.trim().chars().take(80).collect();
    p.instructions = instructions.chars().take(20_000).collect();
    b.save()
}
/// Makes an empty folder for a new project. It starts trusted, because nothing in it came from someone else.
#[tauri::command]
pub async fn project_new(core: C<'_>, name: String) -> Res<Project> {
    let name: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
    let name = name.trim().trim_end_matches('.').trim();
    if name.is_empty() {
        return Err("empty".into());
    }
    let dir = if crate::util::testing() { core.data.join("made") } else { crate::util::home().ok_or("no home")?.join("Zo7al Projects") }.join(name);
    if dir.exists() {
        return Err("name-taken".into());
    }
    std::fs::create_dir_all(&dir).map_err(e2s)?;
    let p = Project { path: crate::util::plain(&dir).to_string_lossy().into_owned(), trusted: true, always: vec![], opened: now(), folders: vec![], name: String::new(), instructions: String::new(), actions: vec![] };
    let mut b = core.book();
    b.projects.push(p.clone());
    b.save()?;
    Ok(p)
}
/// Themes the model designed. They are only data; the window checks every colour before using it.
#[tauri::command]
pub async fn looks_load(core: C<'_>) -> Res<Vec<Value>> {
    Ok(std::fs::read(core.data.join("looks.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default())
}
#[tauri::command]
pub async fn looks_save(core: C<'_>, looks: Vec<Value>) -> Res<()> {
    let b = serde_json::to_vec(&looks).map_err(e2s)?;
    if b.len() > 4 * 1024 * 1024 {
        return Err("too-big".into());
    }
    crate::util::write_whole(&core.data.join("looks.json"), &b).map_err(e2s)
}
#[tauri::command]
pub async fn chats_search(core: C<'_>, lib: State<'_, Library>, q: String) -> Res<Vec<library::Hit>> {
    lib.search(&core, &q).await
}
#[tauri::command]
pub async fn library_list(core: C<'_>, lib: State<'_, Library>) -> Res<Vec<library::Item>> {
    lib.items(&core).await
}
#[tauri::command]
pub async fn library_content(core: C<'_>, id: String) -> Res<library::Content> {
    library::content(&core, &id).await
}
#[tauri::command]
pub async fn library_add(core: C<'_>, name: String, data: String) -> Res<()> {
    library::add(&core, &name, &data)
}
#[tauri::command]
pub async fn library_remove(core: C<'_>, id: String) -> Res<()> {
    library::remove(&core, &id)
}
async fn served(previews: &Previews, root: PathBuf) -> Res<u16> {
    let k = root.to_string_lossy().into_owned();
    let known = previews.0.lock().map_err(e2s)?.get(&k).copied();
    let port = match known {
        Some(p) => p,
        None => files::serve(root).await?,
    };
    previews.0.lock().map_err(e2s)?.insert(k, port);
    Ok(port)
}
/// Opens a page the model wrote in the chat, away from the app and from every project.
#[tauri::command]
pub async fn page_open(core: C<'_>, previews: State<'_, Previews>, text: String, svg: bool) -> Res<String> {
    let (root, path) = extras::page(&core.data, &text, svg)?;
    Ok(format!("http://127.0.0.1:{}/{path}", served(&previews, root).await?))
}
/// Saves text where the person says in a Windows dialog.
#[tauri::command]
pub async fn save_file(app: AppHandle, name: String, text: String) -> Res<bool> {
    let name: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
    let Some(p) = heavy(move || Ok(app.dialog().file().set_file_name(name).blocking_save_file())).await? else { return Ok(false) };
    std::fs::write(p.into_path().map_err(e2s)?, text).map_err(e2s)?;
    Ok(true)
}
#[tauri::command]
pub async fn open_in(core: C<'_>, dir: String, what: String) -> Res<()> {
    let d = core.book().folder(&dir)?;
    extras::open_in(&d, &what)
}
#[tauri::command]
pub async fn dictate() -> Res<()> {
    extras::dictate()
}
/// Another folder this project's chats may read. The person picks it in a Windows dialog.
#[tauri::command]
pub async fn folder_add(app: AppHandle, core: C<'_>, project: String) -> Res<bool> {
    let Some(p) = heavy(move || Ok(app.dialog().file().blocking_pick_folder())).await? else { return Ok(false) };
    let path = crate::util::plain(&p.into_path().map_err(e2s)?);
    if path.parent().is_none() || crate::util::home().is_some_and(|h| path == h) {
        return Err("too-wide".into());
    }
    let path = path.to_string_lossy().into_owned();
    let mut b = core.book();
    let pr = b.projects.iter_mut().find(|x| x.path == project).ok_or("unknown folder")?;
    if !pr.folders.contains(&path) {
        pr.folders.push(path);
    }
    b.save()?;
    Ok(true)
}
#[tauri::command]
pub async fn folder_remove(core: C<'_>, project: String, path: String) -> Res<()> {
    let mut b = core.book();
    b.projects.iter_mut().find(|x| x.path == project).ok_or("unknown folder")?.folders.retain(|f| *f != path);
    b.save()
}
/// Adds one line to the project's notes, which every chat in it reads.
#[tauri::command]
pub async fn remember(core: C<'_>, dir: String, text: String) -> Res<()> {
    use std::io::Write;
    let d = trusted(&core, &dir)?;
    let name = if !d.join("AGENTS.md").exists() && d.join("CLAUDE.md").is_file() { "CLAUDE.md" } else { "AGENTS.md" };
    let f = crate::util::within(&d, name)?;
    let gap = if std::fs::read(&f).is_ok_and(|t| !t.is_empty() && !t.ends_with(b"\n")) { "\n" } else { "" };
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    std::fs::OpenOptions::new().create(true).append(true).open(f).and_then(|mut f| write!(f, "{gap}- {line}\n")).map_err(e2s)
}
