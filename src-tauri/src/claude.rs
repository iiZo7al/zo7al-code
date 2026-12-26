//! Installs Claude Code from Anthropic's own release server, the way its published installer does, and signs in with its own window.
use crate::util::{e2s, hide, testing, token};
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
type Res<T> = Result<T, String>;

const FROM: &str = "https://downloads.claude.ai/claude-code-releases";
const EXE: &str = if cfg!(windows) { "claude.exe" } else { "claude" };
const HOME: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
static BUSY: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
struct Busy;
impl Busy {
    fn take() -> Res<Self> {
        if BUSY.swap(true, SeqCst) { Err("busy".into()) } else { Ok(Self) }
    }
}
impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.store(false, SeqCst);
    }
}
pub fn cancel() {
    STOP.store(true, SeqCst);
}

/// Tests use a pretend server and home; release builds never do.
fn pretend(name: &str) -> Option<String> {
    if testing() { std::env::var(name).ok() } else { None }
}
fn home() -> Option<PathBuf> {
    pretend("Z7_CLAUDE_HOME").map(PathBuf::from).or_else(crate::util::home)
}
/// Where the installer puts it. That folder is often not on the PATH.
pub fn own() -> Option<PathBuf> {
    home().map(|h| h.join(".local").join("bin").join(EXE)).filter(|p| p.is_file())
}
pub fn find() -> Option<PathBuf> {
    own().or_else(|| {
        if pretend("Z7_CLAUDE_HOME").is_some() {
            return None;
        }
        crate::util::program("claude")
    })
}
fn command(exe: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(exe);
    c.args(args).stdin(Stdio::null());
    if let (Some(_), Some(h)) = (pretend("Z7_CLAUDE_HOME"), home()) {
        c.env(HOME, h);
    }
    c
}
async fn run(mut c: Command, secs: u64) -> Res<std::process::Output> {
    hide(c.stdout(Stdio::piped()).stderr(Stdio::piped()));
    let mut c = tokio::process::Command::from(c);
    c.kill_on_drop(true);
    tokio::time::timeout(Duration::from_secs(secs), c.output()).await.map_err(|_| "timeout")?.map_err(e2s)
}
/// "none", "out" when nobody is signed in, or "in".
pub async fn state() -> &'static str {
    let Ok(Some(exe)) = tauri::async_runtime::spawn_blocking(find).await else { return "none" };
    if run(command(&exe, &["auth", "status"]), 25).await.is_ok_and(|o| o.status.success()) { "in" } else { "out" }
}

fn version_of(text: &str) -> Res<String> {
    let v = text.trim();
    if Regex::new(r"^\d+\.\d+\.\d+(-[\w.]+)?$").unwrap().is_match(v) { Ok(v.to_owned()) } else { Err("claude-region".into()) }
}
fn sum_of(manifest: &Value, platform: &str) -> Res<(String, u64)> {
    let p = &manifest["platforms"][platform];
    let sum = p["checksum"].as_str().filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("claude-region")?;
    Ok((sum.to_lowercase(), p["size"].as_u64().unwrap_or(0)))
}

/// Downloads, checks and installs. `told` hears the bytes so far and the whole size; both are 0 while it sets itself up.
pub async fn install(data: &Path, told: impl Fn(u64, u64)) -> Res<()> {
    let _one = Busy::take()?;
    STOP.store(false, SeqCst);
    let base = pretend("Z7_CLAUDE_FROM").unwrap_or_else(|| FROM.to_owned());
    let arm = if cfg!(windows) { std::env::var("PROCESSOR_ARCHITECTURE").is_ok_and(|a| a == "ARM64") } else { cfg!(target_arch = "aarch64") };
    let platform = &format!("{}-{}", if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }, if arm { "arm64" } else { "x64" });
    let net = |_| "claude-net".to_owned();
    let http = reqwest::Client::builder().connect_timeout(Duration::from_secs(20)).read_timeout(Duration::from_secs(60)).build().map_err(e2s)?;
    let get = |p: String| { let h = &http; async move { h.get(p).send().await.map_err(net)?.error_for_status().map_err(|_| "claude-region".to_owned()) } };
    let version = version_of(&get(format!("{base}/latest")).await?.text().await.map_err(net)?)?;
    let manifest: Value = get(format!("{base}/{version}/manifest.json")).await?.json().await.map_err(net)?;
    let (sum, size) = sum_of(&manifest, platform)?;
    let dir = data.join("incoming").join(format!("claude-{}", token()));
    std::fs::create_dir_all(&dir).map_err(e2s)?;
    let done = async {
        let exe = dir.join(EXE);
        let mut r = get(format!("{base}/{version}/{platform}/{EXE}")).await?;
        let (mut f, mut hash, mut got, mut said) = (tokio::fs::File::create(&exe).await.map_err(e2s)?, Sha256::new(), 0u64, 0u64);
        told(0, size.max(1));
        while let Some(b) = r.chunk().await.map_err(net)? {
            if STOP.load(SeqCst) {
                return Err("cancelled".into());
            }
            hash.update(&b);
            f.write_all(&b).await.map_err(e2s)?;
            got += b.len() as u64;
            if got - said > 1 << 20 {
                said = got;
                told(got, size.max(got));
            }
        }
        f.flush().await.map_err(e2s)?;
        drop(f);
        if hash.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() != sum {
            return Err("claude-checksum".into());
        }
        #[cfg(unix)]
        std::fs::set_permissions(&exe, std::os::unix::fs::PermissionsExt::from_mode(0o755)).map_err(e2s)?;
        told(0, 0);
        let o = run(command(&exe, &["install", "latest"]), 600).await?;
        if !o.status.success() {
            let all = [o.stderr, o.stdout].concat();
            let text = String::from_utf8_lossy(&all);
            return Err(text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("claude-install").chars().take(300).collect());
        }
        if own().is_none() { Err("claude-install".to_owned()) } else { Ok(()) }
    }
    .await;
    // Windows lets go of a program a moment after it ends
    for _ in 0..10 {
        if std::fs::remove_dir_all(&dir).is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    done
}

/// Claude Code's own sign-in, in a window of its own. The app sees only whether it worked.
pub async fn login() -> Res<bool> {
    let _one = Busy::take()?;
    let exe = tauri::async_runtime::spawn_blocking(find).await.map_err(e2s)?.ok_or("claude-gone")?;
    let mut c = Command::new(&exe);
    c.args(["auth", "login"]);
    if let (Some(_), Some(h)) = (pretend("Z7_CLAUDE_HOME"), home()) {
        c.env(HOME, h);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // a new console, or none at all in tests
        c.creation_flags(if testing() { 0x0800_0000 } else { 0x10 });
    }
    #[cfg(unix)]
    hide(c.stdin(Stdio::null()));
    let mut child = tokio::process::Command::from(c).spawn().map_err(e2s)?;
    let _ = tokio::time::timeout(Duration::from_secs(15 * 60), child.wait()).await;
    Ok(state().await == "in")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_real_version_and_checksum_are_used() {
        assert_eq!(version_of("2.1.358\n").unwrap(), "2.1.358");
        for v in ["<html>", "", "2.1/../x", "2.1.3 & calc", "latest"] {
            assert!(version_of(v).is_err(), "{v}");
        }
        let m = |s: &str| serde_json::json!({ "platforms": { "win32-x64": { "checksum": s, "size": 5 } } });
        assert_eq!(sum_of(&m(&"AB".repeat(32)), "win32-x64").unwrap(), ("ab".repeat(32), 5));
        assert!(sum_of(&m("short"), "win32-x64").is_err() && sum_of(&m(&"zz".repeat(32)), "win32-x64").is_err() && sum_of(&m(&"ab".repeat(32)), "win32-arm64").is_err());
    }
}
