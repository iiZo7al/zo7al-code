//! Starts the bundled engine, talks to it, and stands between it and the computer.
use crate::{
    checkpoints::Store,
    modes::{decide, Always, Mode, Request, Verdict, Why},
    secrets,
    settings::{engine_config, memory, Book, Chat},
    util::{e2s, token, write_whole, Res},
};
use futures_util::StreamExt;
use regex::Regex;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{atomic::Ordering::Relaxed, Arc, LazyLock, Mutex, MutexGuard},
    time::Duration,
};

pub type Emit = Box<dyn Fn(&str, Value) + Send + Sync>;

#[derive(Clone)]
struct Conn {
    base: String,
    pass: String,
    run: u64,
}
/// One request being worked on, with everything its subagents do.
struct Turn {
    dir: String,
    point: Option<String>,
    start_cost: HashMap<String, f64>,
    cost: HashMap<String, f64>,
    capped: bool,
    stopped: bool,
}
struct Pending {
    /// Everything the window was told, for a phone or a window opened later.
    shown: Value,
    session: String,
    root: String,
    action: String,
    save: Vec<String>,
}
#[derive(Default)]
struct Live {
    roots: HashMap<String, String>,
    turns: HashMap<String, Turn>,
    pending: HashMap<String, Pending>,
    seen: HashSet<String>,
}
pub struct Core {
    me: std::sync::Weak<Core>,
    pub data: PathBuf,
    exe: PathBuf,
    pub book: Mutex<Book>,
    conn: Mutex<Option<Conn>>,
    live: Mutex<Live>,
    start: tokio::sync::Mutex<()>,
    kill: tokio::sync::Notify,
    /// Settings changed during work; the engine restarts when the work ends.
    stale: std::sync::atomic::AtomicBool,
    http: reqwest::Client,
    pub emit: Emit,
}

#[derive(Deserialize)]
pub struct Say {
    pub session: String,
    pub text: String,
    #[serde(default)]
    pub files: Vec<Value>,
    #[serde(default)]
    pub skills: Vec<Value>,
    /// The person agreed to go on without an undo copy.
    #[serde(default)]
    pub no_undo: bool,
}

/// What the window may ask the engine for. Anything able to run code, loosen rules or read keys is missing on purpose.
static ALLOWED: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    let s = "ses_[A-Za-z0-9]+";
    [
        ("GET", format!(r"session(/active|/{s}(/message(/msg_[A-Za-z0-9]+)?|/inbox|/form|/permission)?)?")),
        ("GET", format!(r"experimental/session/{s}/context/usage")),
        ("GET", r"(experimental/session/stats|experimental/job|websearch/provider)".into()),
        ("POST", format!(r"session/{s}/(generate|background)")),
        ("POST", r"experimental/(generate/text|job/[\w-]+/cancel)".into()),
        ("GET", r"(agent|model|model/default|provider|integration|mcp|skill|experimental/usage/limits)".into()),
        ("GET", r"integration/[\w.-]+/connect/oauth/[\w-]+".into()),
        ("POST", format!(r"session/{s}/(model|compact|form/[\w-]+/reply|revert/stage|revert/commit)")),
        ("POST", r"integration/[\w.-]+/connect/(oauth|external)(/[\w-]+/complete)?".into()),
        ("POST", r"experimental/mcp/[^/?]+/(connect|disconnect)".into()),
        ("PATCH", format!("session/{s}")),
        ("DELETE", format!(r"session/{s}/(revert|inbox/[\w-]+|form/[\w-]+)")),
        ("DELETE", r"(credential/[\w-]+|integration/[\w.-]+/connect/oauth/[\w-]+)".into()),
    ]
    .into_iter()
    .map(|(m, p)| (m, Regex::new(&format!("^/api/{p}$")).unwrap()))
    .collect()
});
pub fn allowed(method: &str, path: &str, body: Option<&Value>) -> bool {
    let bare = path.split('?').next().unwrap_or("");
    !path.contains("..") && ALLOWED.iter().any(|(m, r)| *m == method && r.is_match(bare)) && body.is_none_or(|b| b.get("permissions").is_none() && b.get("agent").is_none())
}

static SECRETISH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)key|passw|token|secret|credential|^opencode_|^xdg_|^z7_").unwrap());
/// What a command may see: the normal environment without any key, or the engine's own password.
fn clean_env() -> Map<String, Value> {
    std::env::vars().filter(|(k, _)| !SECRETISH.is_match(k) && !k.is_empty()).map(|(k, v)| (k, json!(v))).collect()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Core {
    pub fn new(data: PathBuf, exe: PathBuf, emit: Emit) -> Arc<Self> {
        let _ = std::fs::create_dir_all(data.join("skills"));
        let _ = std::fs::create_dir_all(data.join("chats"));
        // looked at and never added
        let _ = std::fs::remove_dir_all(data.join("incoming"));
        let mut book = Book::open(&data);
        let home = data.join("chats").to_string_lossy().into_owned();
        if book.project(&home).is_none() {
            book.projects.push(crate::settings::Project { path: home, trusted: true, always: vec![], opened: 0, folders: vec![], name: String::new(), instructions: String::new(), actions: vec![] });
        }
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            book: Mutex::new(book),
            data,
            exe,
            conn: Mutex::new(None),
            live: Mutex::default(),
            start: tokio::sync::Mutex::new(()),
            kill: tokio::sync::Notify::new(),
            stale: false.into(),
            http: reqwest::Client::builder().no_proxy().connect_timeout(Duration::from_secs(5)).build().expect("http client"),
            emit,
        })
    }
    pub fn book(&self) -> MutexGuard<'_, Book> {
        lock(&self.book)
    }
    fn conn(&self) -> Res<Conn> {
        lock(&self.conn).clone().ok_or_else(|| "engine-off".into())
    }
    pub fn ready(&self) -> bool {
        lock(&self.conn).is_some()
    }
    pub fn busy(&self) -> bool {
        !lock(&self.live).turns.is_empty()
    }
    pub fn running(&self) -> Vec<String> {
        lock(&self.live).turns.keys().cloned().collect()
    }

    /// Starts the engine, or restarts it so new keys and settings take effect.
    pub async fn boot(self: &Arc<Self>) -> Res<()> {
        let _one = self.start.lock().await;
        if lock(&self.conn).take().is_some() {
            self.kill.notify_waiters();
            tokio::time::sleep(Duration::from_millis(400)).await;
        }
        (self.emit)("engine", json!({ "state": "starting" }));
        let dir = self.data.join("engine");
        let (settings, names, trusted) = {
            let b = self.book();
            let mut n: Vec<String> = secrets::KEYS.iter().map(|k| k.0.to_owned()).collect();
            n.extend(b.settings.custom.iter().map(|c| c.id.clone()));
            (b.settings.clone(), n, b.projects.iter().filter(|p| p.trusted).map(|p| p.path.clone()).collect::<Vec<_>>())
        };
        let envs: Vec<String> = names.iter().map(|n| secrets::env_name(n)).collect();
        write_whole(&dir.join("config/opencode/opencode.json"), &serde_json::to_vec_pretty(&engine_config(&settings, &self.data, &envs, &trusted)).map_err(e2s)?).map_err(e2s)?;
        let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(e2s)?.port();
        let conn = Conn { base: format!("http://127.0.0.1:{port}"), pass: token(), run: crate::util::now() };

        let mut c = tokio::process::Command::new(&self.exe);
        c.args(["serve", "--hostname", "127.0.0.1", "--port", &port.to_string()]).current_dir(&dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
        // keys already on the computer are not used unless the person adds them here
        for (k, _) in std::env::vars().filter(|(k, _)| envs.contains(k) || k.to_uppercase().starts_with("OPENCODE_")) {
            c.env_remove(k);
        }
        for (n, k) in names.iter().zip(&envs) {
            if let Some(v) = secrets::get(n) {
                c.env(k, v);
            }
        }
        for (k, d) in [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_STATE_HOME", "state"), ("XDG_CACHE_HOME", "cache")] {
            c.env(k, dir.join(d));
        }
        c.env("OPENCODE_PASSWORD", &conn.pass).env("OPENCODE_CONFIG_PROJECT_DISABLE", "1").env("OPENCODE_DISABLE_AUTOUPDATE", "1");
        if let Some(p) = crate::claude::own() {
            c.env("OPENCODE_CLAUDE_PATH", p);
        }
        if !settings.claude_skills {
            c.env("OPENCODE_DISABLE_CLAUDE_CODE", "1");
        }
        if !settings.free_models {
            c.env("OPENCODE_DISABLE_FREE_MODELS", "1");
        }
        #[cfg(windows)]
        c.creation_flags(0x0800_0000);
        #[cfg(unix)]
        {
            c.process_group(0);
            for (k, v) in crate::util::outside() {
                match v { Some(v) => c.env(k, v), None => c.env_remove(k) };
            }
        }
        let mut child = c.spawn().map_err(|e| format!("engine-missing: {e}"))?;
        tie_to_us(&child);

        let deadline = tokio::time::Instant::now() + Duration::from_secs(45);
        loop {
            if child.try_wait().map_err(e2s)?.is_some() || tokio::time::Instant::now() > deadline {
                (self.emit)("engine", json!({ "state": "failed" }));
                return Err("engine-failed".into());
            }
            if self.http.get(format!("{}/api/session/active", conn.base)).basic_auth("opencode", Some(&conn.pass)).send().await.is_ok_and(|r| r.status().is_success()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        *lock(&self.conn) = Some(conn.clone());
        let me = self.clone();
        let own = conn.clone();
        tokio::spawn(async move {
            let died = tokio::select! { _ = child.wait() => true, _ = me.kill.notified() => { let _ = child.kill().await; false } };
            me.stop_all().await;
            if died && lock(&me.conn).as_ref().is_some_and(|c| c.run == own.run) {
                *lock(&me.conn) = None;
                (me.emit)("engine", json!({ "state": "stopped" }));
                tokio::time::sleep(Duration::from_secs(1)).await;
                me.reboot();
            }
        });
        let me = self.clone();
        tokio::spawn(async move { me.listen(conn).await });
        Ok(())
    }
    /// Separate from `boot`, because an async function cannot start itself.
    fn reboot(self: Arc<Self>) {
        tauri::async_runtime::spawn(async move {
            if !self.ready() {
                let _ = self.boot().await;
            }
        });
    }
    /// Restarts now, or as soon as nothing is running. Returns whether it has to wait.
    pub fn restart(self: &Arc<Self>) -> bool {
        self.stale.store(true, Relaxed);
        self.freshen();
        self.stale.load(Relaxed)
    }
    fn freshen(self: &Arc<Self>) {
        if !self.busy() && self.stale.swap(false, Relaxed) {
            let me = self.clone();
            tauri::async_runtime::spawn(async move {
                let _ = me.boot().await;
            });
        }
    }
    pub fn shut(&self) {
        lock(&self.conn).take();
        self.kill.notify_waiters();
    }

    /// Which accounts are signed in, and how. The engine's answer holds their secrets, so only this much leaves here.
    pub async fn accounts(&self) -> Res<Vec<Value>> {
        let v = self.call("GET", "/api/credential", None).await?;
        Ok(v["data"].as_array().into_iter().flatten().map(|c| json!({ "id": c["id"], "service": c["integrationID"], "active": c["active"], "method": c["value"]["methodID"] })).collect())
    }
    pub async fn use_account(&self, id: &str) -> Res<()> {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
            return Err("unknown account".into());
        }
        self.call("POST", &format!("/api/credential/{id}/activate"), None).await.map(drop)
    }

    pub(crate) async fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Res<Value> {
        let c = self.conn()?;
        let m = reqwest::Method::from_bytes(method.as_bytes()).map_err(e2s)?;
        let mut r = self.http.request(m, format!("{}{path}", c.base)).basic_auth("opencode", Some(&c.pass)).timeout(Duration::from_secs(if path.contains("/generate") { 180 } else { 60 }));
        if let Some(b) = body {
            r = r.json(b);
        }
        let r = r.send().await.map_err(|_| "engine-off")?;
        let ok = r.status().is_success();
        let v: Value = serde_json::from_str(&r.text().await.map_err(e2s)?).unwrap_or(Value::Null);
        if ok {
            Ok(v)
        } else {
            Err(v["message"].as_str().unwrap_or("engine error").into())
        }
    }
    pub async fn api(&self, method: &str, path: &str, body: Option<Value>) -> Res<Value> {
        if !allowed(method, path, body.as_ref()) {
            return Err("not allowed".into());
        }
        let mut r = self.call(method, path, body.as_ref()).await;
        // outside a chat the engine reads its settings on first use, and until then knows no model
        for _ in 0..6 {
            if !path.contains("/experimental/generate/") || !r.as_ref().is_err_and(|e| e.starts_with("Model not found") || e.starts_with("Provider not found")) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(700)).await;
            r = self.call(method, path, body.as_ref()).await;
        }
        r
    }

    async fn listen(self: Arc<Self>, conn: Conn) {
        let current = || lock(&self.conn).as_ref().is_some_and(|c| c.run == conn.run);
        while current() {
            if let Ok(r) = self.http.get(format!("{}/api/event", conn.base)).basic_auth("opencode", Some(&conn.pass)).header("accept", "text/event-stream").send().await {
                // events are not repeated, so everything is read again after a gap
                (self.emit)("engine", json!({ "state": "ready" }));
                let me = self.clone();
                tokio::spawn(async move { me.catch_up().await });
                let (mut body, mut buf) = (r.bytes_stream(), Vec::<u8>::new());
                while let Some(Ok(chunk)) = body.next().await {
                    buf.extend_from_slice(&chunk);
                    while let Some(i) = buf.windows(2).position(|w| w == b"\n\n") {
                        let one: Vec<u8> = buf.drain(..i + 2).collect();
                        let text = String::from_utf8_lossy(&one);
                        let data: String = text.lines().filter_map(|l| l.strip_prefix("data:")).collect::<Vec<_>>().join("\n");
                        if let Ok(v) = serde_json::from_str::<Value>(&data) {
                            self.event(v);
                        }
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }
    async fn catch_up(self: Arc<Self>) {
        let dirs: HashSet<String> = lock(&self.live).turns.values().map(|t| t.dir.clone()).collect();
        for d in dirs {
            if let Ok(v) = self.call("GET", &format!("/api/permission/request?location[directory]={}", enc(&d)), None).await {
                for r in v["data"].as_array().into_iter().flatten() {
                    self.clone().asked(r.clone());
                }
            }
        }
        for r in self.running() {
            self.clone().settle(r);
        }
    }
    fn event(self: &Arc<Self>, v: Value) {
        let d = &v["data"];
        let sid = d["sessionID"].as_str().unwrap_or("").to_owned();
        match v["type"].as_str().unwrap_or("") {
            "session.created" => {
                if let Some(p) = d["parentID"].as_str() {
                    let mut l = lock(&self.live);
                    let root = l.roots.get(p).cloned().unwrap_or_else(|| p.into());
                    l.roots.insert(sid, root);
                }
            }
            "permission.asked" => self.clone().asked(d.clone()),
            "permission.replied" => {
                if let Some(id) = d["requestID"].as_str().or(d["id"].as_str()) {
                    lock(&self.live).pending.remove(id);
                }
            }
            "session.usage.updated" => self.spent(&sid, d["cost"].as_f64().unwrap_or(0.0)),
            "session.execution.succeeded" | "session.execution.failed" | "session.execution.interrupted" => {
                let root = lock(&self.live).roots.get(&sid).cloned().unwrap_or(sid);
                self.clone().settle(root);
            }
            _ => {}
        }
        (self.emit)("event", v);
    }

    /// The chat a subagent works for.
    async fn root(&self, session: &str) -> Res<String> {
        if let Some(r) = lock(&self.live).roots.get(session) {
            return Ok(r.clone());
        }
        let mut at = session.to_owned();
        for _ in 0..12 {
            let v = self.call("GET", &format!("/api/session/{at}"), None).await?;
            match v["data"]["parentID"].as_str() {
                Some(p) => at = p.into(),
                None => break,
            }
        }
        lock(&self.live).roots.insert(session.into(), at.clone());
        Ok(at)
    }
    async fn command_of(&self, session: &str, source: &Value) -> Option<String> {
        let (m, id) = (source["messageID"].as_str()?, source["id"].as_str()?);
        for _ in 0..10 {
            if let Ok(v) = self.call("GET", &format!("/api/session/{session}/message/{m}"), None).await {
                let found = v["data"]["content"].as_array().into_iter().flatten().find(|c| c["type"] == "tool" && c["id"] == id);
                if let Some(c) = found.and_then(|t| t["state"]["input"]["command"].as_str()) {
                    return Some(c.into());
                }
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        None
    }
    fn asked(self: Arc<Self>, r: Value) {
        let Some(id) = r["id"].as_str().map(str::to_owned) else { return };
        if !lock(&self.live).seen.insert(id.clone()) {
            return;
        }
        tauri::async_runtime::spawn(async move {
            if let Err(e) = self.gate(&id, &r).await {
                // an unanswered question is safer than a wrong yes; reading again shows it to the person
                lock(&self.live).seen.remove(&id);
                (self.emit)("notice", json!({ "code": "gate", "detail": e }));
            }
        });
    }
    async fn gate(&self, id: &str, r: &Value) -> Res<()> {
        let session = r["sessionID"].as_str().ok_or("no session")?.to_owned();
        let action = r["action"].as_str().unwrap_or("").to_owned();
        let list = |k: &str| r[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_owned)).collect::<Vec<_>>();
        let (resources, save) = (list("resources"), list("save"));
        let root = self.root(&session).await?;
        let command = if action == "shell" { self.command_of(&session, &r["source"]).await } else { None };
        let (chat, always, folders, bypass_on) = {
            let b = self.book();
            let chat = b.chats.get(&root).cloned();
            let (always, folders) = chat.as_ref().and_then(|c| b.project(&c.project)).map(|p| (p.always.clone(), p.folders.clone())).unwrap_or_default();
            (chat, always, folders, b.settings.bypass_enabled)
        };
        let verdict = match chat {
            Some(c) => {
                let mode = if c.mode == Mode::Bypass && !bypass_on { Mode::Ask } else { c.mode };
                decide(mode, &Request { action: &action, resources: &resources, command: command.as_deref() }, Path::new(&c.dir), &always, &folders)
            }
            None => Verdict::Ask(Why::Risky),
        };
        match verdict {
            Verdict::Allow => self.reply(&session, id, &action, true, None).await,
            Verdict::Deny => self.reply(&session, id, &action, false, Some("Plan mode is on, so nothing may change. Put this step in the plan instead.")).await,
            Verdict::Ask(why) => {
                let shown = json!({ "id": id, "session": session, "root": root, "action": action, "resources": resources, "command": command, "source": r["source"], "why": why, "always": why == Why::Normal && !save.is_empty(), "metadata": r["metadata"], "message": r["message"] });
                lock(&self.live).pending.insert(id.into(), Pending { shown: shown.clone(), session: session.clone(), root: root.clone(), action: action.clone(), save: save.clone() });
                (self.emit)("permission", shown);
                self.hooks("ask", &root);
                Ok(())
            }
        }
    }
    async fn reply(&self, session: &str, id: &str, action: &str, yes: bool, message: Option<&str>) -> Res<()> {
        if yes && matches!(action, "shell" | "execute") {
            // must come first: without it the command could read the keys and the engine password
            self.call("PUT", &format!("/api/session/{session}/environment"), Some(&json!({ "variables": clean_env() }))).await?;
        }
        let mut b = json!({ "decision": if yes { "once" } else { "reject" } });
        if let Some(m) = message {
            b["message"] = json!(m);
        }
        self.call("POST", &format!("/api/session/{session}/permission/{id}/reply"), Some(&b)).await.map(|_| ())
    }
    pub async fn answer(&self, id: &str, yes: bool, always: bool, message: Option<String>) -> Res<()> {
        let p = lock(&self.live).pending.remove(id).ok_or("gone")?;
        if yes && always {
            let mut b = self.book();
            if let Some(path) = b.chats.get(&p.root).map(|c| c.project.clone()) {
                if let Some(pr) = b.projects.iter_mut().find(|x| x.path == path) {
                    for s in &p.save {
                        let a = Always { action: p.action.clone(), pattern: s.clone() };
                        if !pr.always.contains(&a) {
                            pr.always.push(a);
                        }
                    }
                }
                b.save()?;
            }
        }
        let r = self.reply(&p.session, id, &p.action, yes, message.as_deref().filter(|m| !m.trim().is_empty())).await;
        if r.is_err() {
            lock(&self.live).pending.insert(id.into(), p);
        }
        r
    }

    fn spent(self: &Arc<Self>, sid: &str, cost: f64) {
        let cap = self.book().settings.cost_cap;
        let mut l = lock(&self.live);
        let root = l.roots.get(sid).cloned().unwrap_or_else(|| sid.into());
        let Some(t) = l.turns.get_mut(&root) else { return };
        t.cost.insert(sid.into(), cost);
        let spent: f64 = t.cost.iter().map(|(s, c)| c - t.start_cost.get(s).unwrap_or(&0.0)).sum();
        if cap > 0.0 && spent >= cap && !t.capped {
            t.capped = true;
            drop(l);
            (self.emit)("notice", json!({ "code": "cost-cap", "session": root, "spent": spent }));
            let me = self.clone();
            tauri::async_runtime::spawn(async move { me.stop(&root).await });
        }
    }

    pub async fn create(&self, project: &str, dir: &str, branch: Option<String>, mode: Mode, model: Option<Value>) -> Res<Value> {
        if self.book().project(project).is_none() {
            return Err("unknown folder".into());
        }
        let mut b = json!({ "agent": agent(mode), "location": { "directory": dir } });
        if let Some(m) = model {
            b["model"] = m;
        }
        let v = self.call("POST", "/api/session", Some(&b)).await?;
        let id = v["data"]["id"].as_str().ok_or("no session")?.to_owned();
        let mut book = self.book();
        let mode = if mode == Mode::Bypass && !book.settings.bypass_enabled { Mode::Ask } else { mode };
        book.chats.insert(id, Chat { mode, project: project.into(), dir: dir.into(), branch, ..Default::default() });
        book.save()?;
        Ok(v["data"].clone())
    }
    /// A copy made with "fork" keeps the folder and mode of the chat it came from.
    pub async fn fork(&self, session: &str, before: Option<String>) -> Res<Value> {
        let chat = self.book().chats.get(session).cloned().ok_or("unknown chat")?;
        let v = self.call("POST", &format!("/api/session/{session}/fork"), Some(&before.map_or(json!({}), |b| json!({ "before": b })))).await?;
        let id = v["data"]["id"].as_str().ok_or("no session")?.to_owned();
        let mut b = self.book();
        b.chats.insert(id, chat);
        b.save()?;
        Ok(v["data"].clone())
    }
    /// Where general chats live. Each has a folder of its own, so they can all work at once.
    pub fn home(&self) -> String {
        self.data.join("chats").to_string_lossy().into_owned()
    }
    /// The folder a new chat works in: the project itself, or a new one for a general chat.
    pub fn dir_for(&self, project: &str) -> Res<String> {
        if project != self.home() {
            return Ok(project.into());
        }
        let d = self.data.join("chats").join(&token()[..10]);
        std::fs::create_dir_all(&d).map_err(e2s)?;
        Ok(d.to_string_lossy().into_owned())
    }
    /// Questions waiting for an answer.
    pub fn waiting(&self) -> Vec<Value> {
        lock(&self.live).pending.values().map(|p| p.shown.clone()).collect()
    }
    /// Runs the person's own commands for this moment. Only in folders they trust.
    fn hooks(&self, event: &str, session: &str) {
        let (list, dir) = {
            let b = self.book();
            let Some(c) = b.chats.get(session) else { return };
            if !b.project(&c.project).is_some_and(|p| p.trusted) {
                return;
            }
            (b.settings.hooks.iter().filter(|h| h.on && h.event == event).map(|h| h.command.clone()).collect::<Vec<_>>(), PathBuf::from(&c.dir))
        };
        for h in list {
            let (dir, event, me) = (dir.clone(), event.to_owned(), self.me.clone());
            tauri::async_runtime::spawn(async move {
                if let (Some(e), Some(me)) = (crate::extras::hook(&h, &dir, &event).await, me.upgrade()) {
                    (me.emit)("notice", json!({ "code": "hook", "detail": format!("{h}\n{e}") }));
                }
            });
        }
    }
    pub async fn delete(&self, session: &str) -> Res<()> {
        if lock(&self.live).turns.contains_key(session) {
            return Err("busy".into());
        }
        self.call("DELETE", &format!("/api/session/{session}"), None).await?;
        let mut b = self.book();
        let gone = b.chats.remove(session);
        b.save()?;
        drop(b);
        // an empty folder of a general chat goes with it; one with files in it stays
        if let Some(c) = gone.filter(|c| c.project == self.home() && c.dir != c.project) {
            let _ = std::fs::remove_dir(&c.dir);
        }
        Ok(())
    }
    /// Whether any chat is working in this folder.
    pub fn working_in(&self, dir: &str) -> bool {
        lock(&self.live).turns.values().any(|t| t.dir == dir)
    }
    /// Questions still waiting, for a window that was reopened.
    pub fn repeat_questions(self: &Arc<Self>) {
        let ids: Vec<String> = lock(&self.live).pending.keys().cloned().collect();
        ids.iter().for_each(|i| {
            lock(&self.live).seen.remove(i);
        });
        let me = self.clone();
        tauri::async_runtime::spawn(async move { me.catch_up().await });
    }
    pub async fn set_mode(&self, session: &str, mode: Mode) -> Res<()> {
        let old = {
            let b = self.book();
            if mode == Mode::Bypass && !b.settings.bypass_enabled {
                return Err("bypass-off".into());
            }
            b.chats.get(session).ok_or("unknown chat")?.mode
        };
        if agent(old) != agent(mode) {
            self.call("POST", &format!("/api/session/{session}/agent"), Some(&json!({ "agent": agent(mode) }))).await?;
        }
        let mut b = self.book();
        if let Some(c) = b.chats.get_mut(session) {
            c.mode = mode;
        }
        b.save()
    }

    pub async fn send(self: &Arc<Self>, s: Say) -> Res<Value> {
        let (chat, trusted) = {
            let b = self.book();
            let c = b.chats.get(&s.session).cloned().ok_or("unknown chat")?;
            let t = b.project(&c.project).is_some_and(|p| p.trusted);
            (c, t)
        };
        let path = format!("/api/session/{}", s.session);
        let body = json!({ "text": s.text, "files": s.files, "skills": s.skills });
        // a message during work steers it; it belongs to the same undo point
        if lock(&self.live).turns.contains_key(&s.session) {
            let mut b = body;
            b["delivery"] = json!("steer");
            return Ok(self.call("POST", &format!("{path}/prompt"), Some(&b)).await?["data"].clone());
        }
        {
            let mut l = lock(&self.live);
            if l.turns.values().any(|t| t.dir == chat.dir) {
                return Err("folder-busy".into());
            }
            l.turns.insert(s.session.clone(), Turn { dir: chat.dir.clone(), point: None, start_cost: HashMap::new(), cost: HashMap::new(), capped: false, stopped: false });
        }
        let r = self.begin(&s, &chat, trusted, &path, body).await;
        if r.is_err() {
            if let Some(p) = lock(&self.live).turns.remove(&s.session).and_then(|t| t.point) {
                self.store(&chat.dir).drop_point(&p);
            }
        }
        r
    }
    async fn begin(self: &Arc<Self>, s: &Say, chat: &Chat, trusted: bool, path: &str, body: Value) -> Res<Value> {
        let dir = PathBuf::from(&chat.dir);
        if !dir.is_dir() {
            return Err("folder-gone".into());
        }
        let info = self.call("GET", path, None).await?;
        let kids = self.call("GET", &format!("/api/session?parentID={}&limit=100", s.session), None).await.unwrap_or_default();
        let mut costs: HashMap<String, f64> = kids["data"].as_array().into_iter().flatten().filter_map(|k| Some((k["id"].as_str()?.into(), k["cost"].as_f64()?))).collect();
        costs.insert(s.session.clone(), info["data"]["cost"].as_f64().unwrap_or(0.0));
        self.call("PUT", &format!("{path}/environment"), Some(&json!({ "variables": clean_env() }))).await?;
        let (style, own, rules) = {
            let b = self.book();
            (crate::settings::style(&b.settings.style).map(str::to_owned), b.settings.instructions.trim().to_owned(), b.project(&chat.project).map(|p| p.instructions.trim().to_owned()))
        };
        for (key, text) in [("project-memory", trusted.then(|| memory(&dir)).flatten()), ("personal", Some(own)), ("style", style), ("project-rules", rules)] {
            let at = format!("/api/experimental/session/{}/instructions/entries/{key}", s.session);
            // one that was cleared must stop reaching the chat too
            let _ = match text.filter(|t| !t.is_empty()) {
                Some(t) => self.call("PUT", &at, Some(&json!({ "value": t }))).await,
                None => self.call("DELETE", &at, None).await,
            };
        }
        let point = if s.no_undo {
            None
        } else {
            let (store, id) = (self.store(&chat.dir), s.session.clone());
            Some(tokio::task::spawn_blocking(move || store.begin(&id)).await.map_err(e2s)??)
        };
        if let Some(t) = lock(&self.live).turns.get_mut(&s.session) {
            t.point = point.as_ref().map(|p| p.id.clone());
            t.start_cost = costs;
        }
        let sent = self.call("POST", &format!("{path}/prompt"), Some(&body)).await?["data"].clone();
        if let (Some(p), Some(m)) = (&point, sent["id"].as_str()) {
            let _ = self.store(&chat.dir).tag(&p.id, m);
        }
        (self.emit)("turn", json!({ "session": s.session, "state": "started", "skipped": point.map(|p| p.skipped).unwrap_or_default() }));
        self.hooks("start", &s.session);
        // covers an end that arrived before this point
        let (me, id) = (self.clone(), s.session.clone());
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(3)).await;
            me.settle(id);
        });
        Ok(sent)
    }
    pub async fn stop(&self, session: &str) -> Res<()> {
        if let Some(t) = lock(&self.live).turns.get_mut(session) {
            t.stopped = true;
        }
        let mut all: Vec<String> = lock(&self.live).roots.iter().filter(|(_, r)| *r == session).map(|(s, _)| s.clone()).collect();
        all.push(session.into());
        let mut last = Ok(());
        for s in all {
            let r = self.call("POST", &format!("/api/session/{s}/interrupt"), None).await.map(|_| ());
            if s == session {
                last = r;
            }
        }
        last
    }
    /// Closes the turn once neither the chat nor any of its subagents is working.
    fn settle(self: Arc<Self>, root: String) {
        if !lock(&self.live).turns.contains_key(&root) {
            return;
        }
        tauri::async_runtime::spawn(async move {
            let mut idle = 0;
            while idle < 2 {
                tokio::time::sleep(Duration::from_millis(250)).await;
                let Ok(v) = self.call("GET", "/api/session/active", None).await else { return };
                let l = lock(&self.live);
                let Some(t) = l.turns.get(&root) else { return };
                if t.start_cost.is_empty() {
                    return; // still preparing
                }
                let on = v["data"].as_object().into_iter().flatten().any(|(s, _)| *s == root || l.roots.get(s) == Some(&root));
                if on {
                    return; // its own end will bring us back
                }
                idle += 1;
            }
            self.finish(&root).await;
            self.freshen();
        });
    }
    async fn finish(&self, root: &str) {
        let Some(t) = lock(&self.live).turns.remove(root) else { return };
        let store = self.store(&t.dir);
        let stopped = t.stopped;
        let changes = tokio::task::spawn_blocking(move || {
            let p = t.point?;
            store.finish(&p).ok()?;
            Some(json!(store.meta(&p).ok()?))
        })
        .await
        .ok()
        .flatten();
        (self.emit)("turn", json!({ "session": root, "state": "done", "point": changes, "stopped": stopped }));
        self.hooks("done", root);
    }
    async fn stop_all(&self) {
        {
            let mut l = lock(&self.live);
            l.pending.clear();
            l.seen.clear();
        }
        for r in self.running() {
            self.finish(&r).await;
        }
    }
    pub fn store(&self, dir: &str) -> Store {
        Store::new(&self.data, Path::new(dir))
    }
}

fn agent(m: Mode) -> &'static str {
    if m == Mode::Plan { "z7-plan" } else { "z7-work" }
}
pub fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// If this app is killed, Windows closes the engine and everything it started.
#[cfg(windows)]
fn tie_to_us(child: &tokio::process::Child) {
    use windows::Win32::{Foundation::HANDLE, System::JobObjects::*};
    static JOB: LazyLock<Option<usize>> = LazyLock::new(|| unsafe {
        let j = CreateJobObjectW(None, None).ok()?;
        let mut i = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        i.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(j, JobObjectExtendedLimitInformation, &i as *const _ as _, size_of_val(&i) as u32).ok()?;
        Some(j.0 as usize)
    });
    if let (Some(j), Some(h)) = (*JOB, child.raw_handle()) {
        unsafe {
            let _ = AssignProcessToJobObject(HANDLE(j as _), HANDLE(h as _));
        }
    }
}
/// The engine leads a group of its own. A small watcher ends the whole group once this app or the engine is gone, however that happened.
#[cfg(unix)]
fn tie_to_us(child: &tokio::process::Child) {
    let (Some(id), me) = (child.id(), std::process::id()) else { return };
    let mut c = std::process::Command::new("/bin/sh");
    c.args(["-c", &format!("while kill -0 {me} 2>/dev/null && kill -0 {id} 2>/dev/null; do sleep 1; done; kill -TERM -{id} 2>/dev/null; sleep 2; kill -KILL -{id} 2>/dev/null")]);
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    if let Ok(mut w) = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        std::thread::spawn(move || w.wait());
    }
}

#[cfg(test)]
mod tests;
