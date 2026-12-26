use super::*;
use std::{fs, io::{BufRead, BufReader}, sync::mpsc};

#[test]
fn the_window_cannot_reach_dangerous_calls() {
    for (m, p) in [("POST", "/api/shell"), ("POST", "/api/pty"), ("POST", "/api/session/ses_a/shell"), ("POST", "/api/session/ses_a/permission/per_1/reply"), ("GET", "/api/credential"), ("POST", "/api/session/ses_a/prompt"), ("PATCH", "/api/experimental/config"), ("GET", "/api/fs/read/x"), ("PUT", "/api/experimental/mcp/x"), ("POST", "/api/pair"), ("GET", "/api/session/../credential"), ("POST", "/api/session"), ("DELETE", "/api/session/ses_a"), ("POST", "/api/session/ses_a/fork")] {
        assert!(!allowed(m, p, None), "{m} {p}");
    }
    assert!(!allowed("PATCH", "/api/session/ses_a", Some(&json!({ "permissions": [] }))));
    assert!(allowed("PATCH", "/api/session/ses_a", Some(&json!({ "title": "x" }))));
    assert!(allowed("GET", "/api/session/ses_a/message?limit=50", None));
}

struct Rig { core: Arc<Core>, project: PathBuf, events: mpsc::Receiver<(String, Value)>, fake: std::process::Child, _t: tempfile::TempDir }
impl Drop for Rig {
    fn drop(&mut self) {
        self.core.shut();
        let _ = self.fake.kill();
        std::thread::sleep(Duration::from_millis(300));
    }
}
async fn rig() -> Rig {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut fake = std::process::Command::new("node").arg(root.join("tests/fake-model/server.mjs")).arg("0").stdout(Stdio::piped()).spawn().unwrap();
    let mut url = String::new();
    BufReader::new(fake.stdout.take().unwrap()).read_line(&mut url).unwrap();
    let t = tempfile::tempdir().unwrap();
    let project = t.path().join("مشروع تجريبي");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("a.txt"), "أصلي").unwrap();
    fs::create_dir_all(project.join(".agents/skills/mine")).unwrap();
    fs::write(project.join(".agents/skills/mine/SKILL.md"), "---\nname: mine\ndescription: MY-SKILL-55\n---\nنص").unwrap();
    let (tx, events) = mpsc::channel();
    let tx = Mutex::new(tx);
    let core = Core::new(t.path().join("data"), root.join("engine/node_modules/@opencode").join(crate::ENGINE), Box::new(move |k, v| { let _ = tx.lock().unwrap().send((k.into(), v)); }));
    {
        let mut b = core.book();
        b.settings.custom.push(crate::settings::Custom { id: "custom-fake".into(), name: "Fake".into(), url: url.trim().into(), models: vec!["fake".into()] });
        b.settings.model = Some(json!({ "providerID": "custom-fake", "id": "fake" }));
        b.projects.push(crate::settings::Project { path: project.to_string_lossy().into(), trusted: true, always: vec![], opened: 0, folders: vec![], name: String::new(), instructions: String::new(), actions: vec![] });
    }
    core.boot().await.unwrap();
    Rig { core, project, events, fake, _t: t }
}
impl Rig {
    async fn chat(&self, mode: Mode) -> String {
        let p = self.project.to_string_lossy().into_owned();
        self.core.create(&p, &p, None, mode, None).await.unwrap()["id"].as_str().unwrap().into()
    }
    async fn say(&self, session: &str, text: String) -> Res<Value> {
        self.core.send(Say { session: session.into(), text, files: vec![], skills: vec![], no_undo: false }).await
    }
    async fn wait(&self, kind: &str, f: impl Fn(&Value) -> bool) -> Value {
        let end = tokio::time::Instant::now() + Duration::from_secs(20);
        let mut log = vec![];
        while tokio::time::Instant::now() < end {
            while let Ok((k, v)) = self.events.try_recv() {
                if k == kind && f(&v) { return v; }
                if v["type"].as_str().is_none_or(|t| t.contains("fail")) { log.push(format!("{k} {v}")); }
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        panic!("no {kind}: {log:#?}");
    }
}
fn write(p: &Path, text: &str) -> String { format!("CALL write {}", json!({ "path": p, "content": text })) }
fn sh(c: &str) -> String { format!("CALL shell {}", json!({ "command": c })) }

/// The real engine with a pretend model, from request to undo.
#[tokio::test(flavor = "multi_thread")]
async fn whole_journey() {
    let r = rig().await;
    let done = |v: &Value| v["state"] == "done";
    // ask first: no changes nothing, yes writes, undo brings it back
    let s = r.chat(Mode::Ask).await;
    let a = r.project.join("a.txt");
    r.say(&s, write(&a, "جديد")).await.unwrap();
    let q = r.wait("permission", |_| true).await;
    assert_eq!((q["action"].as_str(), q["why"].as_str()), (Some("edit"), Some("normal")));
    assert_eq!(fs::read_to_string(&a).unwrap(), "أصلي");
    r.core.answer(q["id"].as_str().unwrap(), true, false, None).await.unwrap();
    let t = r.wait("turn", done).await;
    assert_eq!(t["point"]["changes"][0]["path"], "a.txt", "{t}");
    assert_eq!(fs::read_to_string(&a).unwrap(), "جديد");
    let store = r.core.store(&r.project.to_string_lossy());
    assert!(store.restore(t["point"]["id"].as_str().unwrap(), None, false).unwrap().is_empty());
    assert_eq!(fs::read_to_string(&a).unwrap(), "أصلي");

    // only the trusted project's skill is offered, not the engine's own or the ones in the home folder; no home MCP programs
    let url = r.core.book().settings.custom[0].url.clone();
    let seen = reqwest::get(format!("{url}/seen")).await.unwrap().text().await.unwrap();
    assert!(seen.contains("MY-SKILL-55"), "the project's skill is missing");
    assert_eq!(seen.split("<skill>").count() - 1, seen.split("MY-SKILL-55").count() - 1, "other skills leaked in");
    let mcp = r.core.api("GET", &format!("/api/mcp?location[directory]={}", r.project.to_string_lossy()), None).await.unwrap();
    assert_eq!(mcp["data"], json!([]), "{mcp}");

    // auto: free inside, asks outside, and commands never see keys or the password
    let s = r.chat(Mode::Auto).await;
    r.say(&s, sh("set > seen.txt")).await.unwrap();
    r.wait("turn", done).await;
    let seen = fs::read_to_string(r.project.join("seen.txt")).unwrap();
    assert!(seen.len() > 200 && !seen.contains("OPENCODE_PASSWORD") && !seen.contains("API_KEY"), "leak");
    r.say(&s, sh("echo x > ../out.txt")).await.unwrap();
    let q = r.wait("permission", |_| true).await;
    assert_eq!(q["why"], "outside");
    r.core.answer(q["id"].as_str().unwrap(), false, false, None).await.unwrap();
    r.wait("turn", done).await;
    assert!(!r.project.parent().unwrap().join("out.txt").exists());

    // a subagent follows the chat it works for
    let s = r.chat(Mode::Ask).await;
    let f = r.project.join("sub.txt");
    r.say(&s, format!("CALL subagent {}", json!({ "agent": "general", "description": "x", "prompt": write(&f, "x") }))).await.unwrap();
    let q = r.wait("permission", |v| v["action"] == "edit").await;
    assert_eq!(q["root"], json!(s));
    assert_ne!(q["session"], json!(s));
    // one folder, one writer
    let other = r.chat(Mode::Ask).await;
    assert_eq!(r.say(&other, "SAY hi".into()).await.unwrap_err(), "folder-busy");
    // changing the mode mid-work counts at once
    r.core.answer(q["id"].as_str().unwrap(), false, false, None).await.unwrap();
    r.wait("turn", done).await;
    assert!(!f.exists());

    // plan changes nothing; bypass stays shut until settings open it
    let s = r.chat(Mode::Plan).await;
    r.say(&s, write(&f, "x")).await.unwrap();
    r.wait("turn", done).await;
    assert!(!f.exists());
    assert_eq!(r.core.set_mode(&s, Mode::Bypass).await.unwrap_err(), "bypass-off");
    r.core.set_mode(&s, Mode::Edits).await.unwrap();
    r.say(&s, write(&f, "x")).await.unwrap();
    r.wait("turn", done).await;
    assert!(f.exists());

    // stop
    r.say(&s, "SLOW".into()).await.unwrap();
    r.wait("event", |v| v["type"] == "session.text.delta").await;
    r.core.stop(&s).await.unwrap();
    r.wait("turn", done).await;
    assert!(!r.core.busy());

    // the engine dies: it comes back, and the chats are still there
    r.say(&s, "SLOW".into()).await.unwrap();
    r.wait("event", |v| v["type"] == "session.text.delta").await;
    let port = r.core.conn().unwrap().base.rsplit(':').next().unwrap().to_owned();
    #[cfg(unix)]
    {
        let ss = std::process::Command::new("ss").args(["-ltnpH", &format!("sport = :{port}")]).output().unwrap();
        let ss = String::from_utf8_lossy(&ss.stdout).into_owned();
        std::process::Command::new("kill").args(["-9", ss.split("pid=").nth(1).unwrap().split(',').next().unwrap()]).output().unwrap();
    }
    #[cfg(windows)]
    let ns = std::process::Command::new("netstat").arg("-ano").output().unwrap();
    #[cfg(windows)]
    let line = String::from_utf8_lossy(&ns.stdout).lines().find(|l| l.contains(&format!("127.0.0.1:{port} ")) && l.contains("LISTENING")).unwrap().to_owned();
    #[cfg(windows)]
    std::process::Command::new("taskkill").args(["/F", "/PID", line.split_whitespace().last().unwrap()]).output().unwrap();
    r.wait("engine", |v| v["state"] == "stopped").await;
    r.wait("engine", |v| v["state"] == "ready").await;
    assert!(!r.core.busy());
    assert!(r.core.api("GET", &format!("/api/session/{s}/message"), None).await.unwrap()["data"].as_array().unwrap().len() > 2);
}

/// ChatGPT and Codex are two sign-ins of one provider; a person can hold both and choose.
#[tokio::test(flavor = "multi_thread")]
async fn two_accounts_of_one_service() {
    let r = rig().await;
    for m in ["chatgpt-token-sharing", "chatgpt-browser"] {
        let v = json!({ "integrationID": "openai", "label": m, "activate": true, "value": { "type": "oauth", "methodID": m, "refresh": "SECRET-R", "access": "SECRET-A", "expires": 4102444800000u64 } });
        r.core.call("POST", "/api/credential", Some(&v)).await.unwrap();
    }
    let a = r.core.accounts().await.unwrap();
    assert!(!json!(a).to_string().contains("SECRET"));
    let of = |a: &[Value], m: &str| a.iter().find(|x| x["method"] == m && x["service"] == "openai").cloned().unwrap();
    assert!(of(&a, "chatgpt-browser")["active"] == true && of(&a, "chatgpt-token-sharing")["active"] == false, "{a:?}");
    r.core.use_account(of(&a, "chatgpt-token-sharing")["id"].as_str().unwrap()).await.unwrap();
    let a = r.core.accounts().await.unwrap();
    assert!(of(&a, "chatgpt-token-sharing")["active"] == true && of(&a, "chatgpt-browser")["active"] == false, "{a:?}");
    assert!(r.core.use_account("../session").await.is_err());
}
