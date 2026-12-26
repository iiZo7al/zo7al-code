//! Smaller jobs: adding skills from GitHub, pages the model wrote, saving a file where the person chooses, opening other apps.
use crate::util::{e2s, hide, program, token, write_whole, Res};
use regex::Regex;
use serde::Serialize;
use std::{path::{Path, PathBuf}, process::Command, sync::LazyLock};

#[derive(Serialize, Debug)]
pub struct Skill {
    pub name: String,
    pub note: String,
    /// Files that are programs. The person should know a skill brings some.
    pub programs: usize,
    pub files: usize,
}
static SOURCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:https://github\.com/)?([\w.-]+)/([\w.-]+?)(?:\.git)?(?:/tree/([\w.-]+)(?:/([\w./-]+))?)?/?$").unwrap());

pub fn plain_name(n: &str) -> bool {
    !n.is_empty() && n.len() < 65 && n.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
}
pub fn field(text: &str, key: &str) -> String {
    text.lines().skip(1).take_while(|l| l.trim() != "---").find_map(|l| l.strip_prefix(key)).map(|v| v.trim().trim_matches(['"', '\'']).to_owned()).unwrap_or_default()
}
pub fn skill_folders(root: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(root).max_depth(6).into_iter().filter_entry(|e| e.file_name() != ".git").flatten().filter(|e| e.file_name() == "SKILL.md" && e.file_type().is_file()).filter_map(|e| Some(e.path().parent()?.to_path_buf())).collect()
}
pub fn describe(dir: &Path) -> Option<Skill> {
    let text = std::fs::read_to_string(dir.join("SKILL.md")).ok()?;
    let name = dir.file_name()?.to_string_lossy().into_owned();
    let all: Vec<_> = walkdir::WalkDir::new(dir).into_iter().flatten().filter(|e| e.file_type().is_file()).collect();
    let programs = all.iter().filter(|e| e.path().extension().is_some_and(|x| ["py", "js", "mjs", "ts", "sh", "ps1", "bat", "cmd", "exe", "dll", "rb", "vbs"].contains(&x.to_string_lossy().to_lowercase().as_str()))).count();
    plain_name(&name).then(|| Skill { name, note: field(&text, "description:").chars().take(300).collect(), programs, files: all.len() })
}
/// Downloads a public repository into a waiting folder. Returns its id and the folder the address points at.
pub fn download(data: &Path, source: &str) -> Res<(String, PathBuf)> {
    let id = token()[..12].to_owned();
    let to = data.join("incoming").join(&id);
    std::fs::create_dir_all(to.parent().ok_or("path")?).map_err(e2s)?;
    // the window tests have no network: a debug build may read a folder of theirs instead
    #[cfg(debug_assertions)]
    if let (Some(p), true) = (source.strip_prefix("test:"), std::env::var_os("ZO7AL_CODE_TEST").is_some()) {
        copy_dir(Path::new(p), &to)?;
        return Ok((id, to));
    }
    let m = SOURCE.captures(source.trim()).ok_or("bad-source")?;
    let url = format!("https://github.com/{}/{}", &m[1], &m[2]);
    let mut c = Command::new("git");
    c.args(["-c", "core.symlinks=false", "-c", "core.longpaths=true", "-c", "protocol.allow=never", "-c", "protocol.https.allow=always", "clone", "--depth", "1", "--no-tags", "--single-branch"]);
    if let Some(b) = m.get(3) {
        c.args(["--branch", b.as_str()]);
    }
    let o = hide(c.arg("--").arg(&url).arg(&to).env("GIT_TERMINAL_PROMPT", "0")).output().map_err(|_| "no-git")?;
    let start = m.get(4).map_or(to.clone(), |p| to.join(p.as_str()));
    if !o.status.success() || !start.is_dir() || !crate::util::inside(&to, &start) {
        let _ = std::fs::remove_dir_all(&to);
        return Err("bad-source".into());
    }
    Ok((id, start))
}
/// The folder inside the repository that an address points at.
pub fn inner_of(source: &str) -> String {
    SOURCE.captures(source.trim()).and_then(|m| Some(m.get(4)?.as_str().to_owned())).unwrap_or_default()
}
/// Shows the skills in a repository. Nothing is used until `skill_add`.
pub fn skill_look(data: &Path, source: &str) -> Res<(String, Vec<Skill>)> {
    let (id, start) = download(data, source)?;
    let to = data.join("incoming").join(&id);
    // a repository that is itself one skill carries the repository's name
    if start == to && to.join("SKILL.md").is_file() {
        let inner = data.join("incoming").join(format!("{id}-one")).join(source.trim().trim_end_matches('/').trim_end_matches(".git").rsplit('/').next().unwrap_or("skill"));
        std::fs::create_dir_all(inner.parent().ok_or("path")?).map_err(e2s)?;
        std::fs::rename(&to, &inner).map_err(e2s)?;
        let id = format!("{id}-one");
        return Ok((id, describe(&inner).into_iter().collect()));
    }
    let found: Vec<Skill> = skill_folders(&start).iter().filter_map(|d| describe(d)).collect();
    if found.is_empty() {
        let _ = std::fs::remove_dir_all(&to);
        return Err("no-skills".into());
    }
    Ok((id, found))
}
pub fn copy_dir(from: &Path, to: &Path) -> Res<()> {
    for e in walkdir::WalkDir::new(from).into_iter().filter_entry(|e| e.file_name() != ".git").flatten() {
        let t = to.join(e.path().strip_prefix(from).map_err(e2s)?);
        if e.file_type().is_dir() {
            std::fs::create_dir_all(&t).map_err(e2s)?;
        } else if e.file_type().is_file() {
            std::fs::copy(e.path(), &t).map_err(e2s)?;
        }
    }
    Ok(())
}
pub fn skill_add(data: &Path, id: &str, names: &[String]) -> Res<()> {
    if !plain_name(id) {
        return Err("bad name".into());
    }
    let from = data.join("incoming").join(id);
    for d in skill_folders(&from) {
        let Some(n) = d.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| names.contains(n) && plain_name(n)) else { continue };
        let to = data.join("skills").join(&n);
        let _ = std::fs::remove_dir_all(&to);
        copy_dir(&d, &to)?;
        // where it came from, so a newer copy can be found later
        let o = std::fs::read(from.join("origin.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
        keep_origin(data, &n, o);
    }
    let _ = std::fs::remove_dir_all(&from);
    Ok(())
}
pub fn origins(data: &Path) -> std::collections::BTreeMap<String, crate::shop::Origin> {
    std::fs::read(data.join("skills/origins.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn keep_origin(data: &Path, name: &str, o: Option<crate::shop::Origin>) {
    let mut all = origins(data);
    let had = all.remove(name).is_some();
    if had || o.is_some() {
        all.extend(o.map(|o| (name.to_owned(), o)));
        let _ = write_whole(&data.join("skills/origins.json"), &serde_json::to_vec(&all).unwrap_or_default());
    }
}
pub fn skill_remove(data: &Path, name: &str) -> Res<()> {
    if !plain_name(name) {
        return Err("bad name".into());
    }
    std::fs::remove_dir_all(data.join("skills").join(name)).map_err(e2s)?;
    keep_origin(data, name, None);
    Ok(())
}
/// A page the model wrote in the chat, kept apart from every project.
pub fn page(data: &Path, text: &str, svg: bool) -> Res<(PathBuf, String)> {
    let root = data.join("pages");
    let id = blake3::hash(text.as_bytes()).to_hex()[..16].to_owned();
    let name = format!("{id}/index.html");
    let html = if svg { format!("<!doctype html><meta charset=utf-8><style>body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#fff}}svg{{max-width:96vw;max-height:96vh}}</style>{text}") } else { text.to_owned() };
    write_whole(&root.join(&name), html.as_bytes()).map_err(e2s)?;
    Ok((root, format!("{id}/")))
}
/// What shows a folder.
const FILES: &str = if cfg!(windows) { "explorer.exe" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
pub const EDITORS: &[(&str, &str)] = &[("code", "VS Code"), ("cursor", "Cursor"), ("zed", "Zed")];
pub fn editors() -> Vec<(String, String)> {
    EDITORS.iter().filter(|e| program(e.0).is_some()).map(|e| (e.0.into(), e.1.into())).collect()
}
pub fn open_in(dir: &Path, what: &str) -> Res<()> {
    let mut c = if what == "explorer" {
        Command::new(FILES)
    } else {
        let e = EDITORS.iter().find(|e| e.0 == what).ok_or("unknown")?;
        Command::new(program(e.0).ok_or("not-found")?)
    };
    hide(c.arg(dir)).spawn().map(|_| ()).map_err(e2s)
}
/// Shows one file in its folder, or opens it in an editor. It is never run.
pub fn path_open(file: &Path, what: &str) -> Res<()> {
    if !file.exists() {
        return Err("gone".into());
    }
    if what != "explorer" {
        return open_in(file, what);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new(FILES).raw_arg(format!("/select,\"{}\"", file.display())).spawn().map(|_| ()).map_err(e2s)
    }
    #[cfg(not(windows))]
    tauri_plugin_opener::reveal_item_in_dir(file).or_else(|_| open_in(file.parent().unwrap_or(file), what))
}
/// Which helper programs are here, and which version.
pub fn doctor() -> Vec<(String, Option<String>)> {
    let ask = |p: &'static str| std::thread::spawn(move || {
        let o = crate::util::hide(Command::new(p).arg("--version")).output().ok().filter(|o| o.status.success())?;
        String::from_utf8_lossy(&o.stdout).lines().next().map(|l| l.trim().chars().take(80).collect())
    });
    let all = ["git", "node", "gh", "uv"].map(|p| (p.to_owned(), ask(p)));
    all.into_iter().map(|(n, h)| (n, h.join().ok().flatten())).collect()
}
/// Commands a project already names, to offer as buttons.
pub fn scripts(dir: &Path) -> Vec<(String, String)> {
    let has = |f: &str| dir.join(f).is_file();
    let v: serde_json::Value = std::fs::read(dir.join("package.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let with = if has("bun.lock") || has("bun.lockb") { "bun" } else if has("pnpm-lock.yaml") { "pnpm" } else if has("yarn.lock") { "yarn" } else { "npm" };
    let mut l: Vec<(String, String)> = vec![];
    if v.is_object() {
        l.push(("install".into(), format!("{with} install")));
    }
    // a name with anything unusual in it is left out, since it would become part of a command
    l.extend(v["scripts"].as_object().into_iter().flatten().filter(|(n, _)| n.chars().all(|c| c.is_ascii_alphanumeric() || "-_:.".contains(c))).map(|(n, _)| (n.clone(), format!("{with} run {n}"))));
    if has("Cargo.toml") {
        l.extend([("cargo run", "cargo run"), ("cargo test", "cargo test")].map(|(a, b)| (a.into(), b.into())));
    }
    if has("requirements.txt") {
        l.push(("pip".into(), "pip install -r requirements.txt".into()));
    }
    l.truncate(24);
    l
}
/// Asks the computer to stay awake while a request runs. It lasts only as long as the work does.
#[cfg(windows)]
pub fn stay_awake() {
    use windows::Win32::System::Power::{SetThreadExecutionState, ES_SYSTEM_REQUIRED};
    unsafe { SetThreadExecutionState(ES_SYSTEM_REQUIRED) };
}
/// Called every 30 seconds while a request runs, so each ask lasts a little longer than that.
#[cfg(unix)]
pub fn stay_awake() {
    let mut c = if cfg!(target_os = "macos") { let mut c = Command::new("caffeinate"); c.args(["-i", "-t", "40"]); c } else { let mut c = Command::new("systemd-inhibit"); c.args(["--what=idle:sleep", "--who=Zo7al Code", "--why=A request is running", "sleep", "40"]); c };
    if let Ok(mut c) = hide(c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())).spawn() {
        std::thread::spawn(move || c.wait());
    }
}
/// Only Windows has a key that starts voice typing for every program.
#[cfg(not(windows))]
pub fn dictate() -> Res<()> {
    Err("dictation".into())
}
/// Windows' own voice typing. It writes into whatever box has the cursor.
#[cfg(windows)]
pub fn dictate() -> Res<()> {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let key = |k: VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() } } };
    let all = [key(VK_LWIN, false), key(VK_H, false), key(VK_H, true), key(VK_LWIN, true)];
    let n = unsafe { SendInput(&all, size_of::<INPUT>() as i32) };
    if n as usize == all.len() { Ok(()) } else { Err("dictation".into()) }
}
/// Runs a command the person wrote in Settings. Returns what it printed when it failed.
pub async fn hook(command: &str, dir: &Path, event: &str) -> Option<String> {
    let mut c = Command::new(if cfg!(windows) { "powershell.exe" } else { "/bin/sh" });
    c.args(if cfg!(windows) { &["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"][..] } else { &["-c"] }).arg(command);
    hide(&mut c);
    let mut c = tokio::process::Command::from(c);
    c.current_dir(dir).env("ZO7AL_EVENT", event).stdin(std::process::Stdio::null()).kill_on_drop(true);
    match tokio::time::timeout(std::time::Duration::from_secs(120), c.output()).await {
        Ok(Ok(o)) if o.status.success() => None,
        Ok(Ok(o)) => Some(String::from_utf8_lossy(if o.stderr.is_empty() { &o.stdout } else { &o.stderr }).chars().take(400).collect()),
        Ok(Err(e)) => Some(e.to_string()),
        Err(_) => Some("timeout".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_github_addresses_are_taken() {
        for s in ["anthropics/skills", "https://github.com/anthropics/skills", "https://github.com/a/b.git", "https://github.com/a/b/tree/main/skills/pdf"] {
            assert!(SOURCE.is_match(s), "{s}");
        }
        for s in ["--upload-pack=x/y", "file:///c/x", "https://evil.com/a/b", "a", "ext::sh -c x"] {
            assert!(!SOURCE.is_match(s) || !s.contains(':') && !s.starts_with('-'), "{s}");
        }
        assert_eq!(&SOURCE.captures("https://github.com/a/b/tree/main/skills/pdf").unwrap()[4], "skills/pdf");
    }
    #[test]
    fn a_skill_is_copied_only_when_chosen() {
        let t = tempfile::tempdir().unwrap();
        for n in ["one", "two"] {
            let d = t.path().join("incoming/abc/skills").join(n);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("SKILL.md"), format!("---\nname: {n}\ndescription: \"does {n}\"\n---\n")).unwrap();
            std::fs::write(d.join("run.py"), "").unwrap();
        }
        let s = describe(&t.path().join("incoming/abc/skills/one")).unwrap();
        assert_eq!((s.note.as_str(), s.programs, s.files), ("does one", 1, 2));
        skill_add(t.path(), "abc", &["two".into()]).unwrap();
        assert!(t.path().join("skills/two/SKILL.md").is_file() && !t.path().join("skills/one").exists() && !t.path().join("incoming/abc").exists());
        assert!(skill_remove(t.path(), "../x").is_err());
        skill_remove(t.path(), "two").unwrap();
    }
}
