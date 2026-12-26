use std::path::{Component, Path, PathBuf};

pub type Res<T> = Result<T, String>;
pub fn e2s(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Folds `.` and `..` without touching the disk, so a path that does not exist yet can still be checked.
pub fn fold(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// Follows links in the part of the path that exists, so a link inside the project cannot lead outside it.
pub fn real(p: &Path) -> PathBuf {
    let p = fold(p);
    let mut tail = vec![];
    let mut at = p.as_path();
    loop {
        if let Ok(r) = std::fs::canonicalize(at) {
            let mut r = plain(&r);
            for t in tail.iter().rev() {
                r.push(t);
            }
            return r;
        }
        match (at.file_name(), at.parent()) {
            (Some(n), Some(up)) => {
                tail.push(n.to_owned());
                at = up;
            }
            _ => return p,
        }
    }
}

/// `\\?\D:\x` reads as `D:\x` everywhere else.
pub fn plain(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\UNC\") {
        Some(r) => PathBuf::from(format!(r"\\{r}")),
        None => PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s)),
    }
}

/// The same file written in different ways gives the same text. On Linux big and small letters are different files.
fn key(p: &Path) -> String {
    let s = p.to_string_lossy();
    let mut s = if cfg!(windows) { s.replace('/', "\\").to_lowercase() } else if cfg!(target_os = "macos") { s.to_lowercase() } else { s.into_owned() };
    while s.ends_with(std::path::MAIN_SEPARATOR) {
        s.pop();
    }
    s
}

pub fn inside(root: &Path, p: &Path) -> bool {
    let (r, p) = (key(&real(root)), key(&real(p)));
    p == r || p.starts_with(&(r + std::path::MAIN_SEPARATOR_STR))
}

/// The file `rel` in `root`, or an error when it points anywhere else.
pub fn within(root: &Path, rel: &str) -> Res<PathBuf> {
    let p = fold(&root.join(rel));
    if inside(root, &p) {
        Ok(p)
    } else {
        Err("outside".into())
    }
}

pub fn hide(c: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    #[cfg(target_os = "linux")]
    for (k, v) in outside() {
        match v {
            Some(v) => c.env(k, v),
            None => c.env_remove(k),
        };
    }
    c
}
/// An AppImage points its own programs at the libraries it carries. Other programs must not get those, so this says what to give them instead.
pub fn outside() -> Vec<(String, Option<String>)> {
    let Some(at) = std::env::var("APPDIR").ok().filter(|a| cfg!(target_os = "linux") && a.len() > 1) else { return vec![] };
    let mut l: Vec<(String, Option<String>)> = std::env::vars().filter(|(_, v)| v.contains(&at)).map(|(k, v)| {
        let rest = v.split(':').filter(|p| !p.starts_with(&at)).collect::<Vec<_>>().join(":");
        (k, (!rest.is_empty()).then_some(rest))
    }).collect();
    l.extend(["APPDIR", "APPIMAGE", "ARGV0", "OWD", "GDK_BACKEND"].map(|k| (k.to_owned(), None)));
    l
}
/// The person's own folder.
pub fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).filter(|h| !h.is_empty()).map(PathBuf::from)
}
/// Where a program is, or nothing.
pub fn program(name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        let o = hide(std::process::Command::new("where.exe").arg(name)).output().ok().filter(|o| o.status.success())?;
        // the first line can be npm's script for other shells; Windows runs the .exe or .cmd
        return String::from_utf8_lossy(&o.stdout).lines().map(|l| PathBuf::from(l.trim())).find(|p| p.extension().is_some_and(|x| ["exe", "cmd"].contains(&x.to_string_lossy().to_lowercase().as_str())));
    }
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}
/// An app opened from the desktop of a Mac or of Linux does not get the PATH of the person's own terminal, so the terminal's shell is asked for it once.
#[cfg(unix)]
pub fn take_path() {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let mut c = std::process::Command::new(shell);
    c.args(["-ilc", "printf 'Z7PATH%sZ7END' \"$PATH\""]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    let Ok(mut child) = hide(&mut c).spawn() else { return };
    let out = child.stdout.take();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut s = vec![];
        let _ = out.map(|mut o| std::io::Read::read_to_end(&mut o, &mut s));
        let _ = tx.send(String::from_utf8_lossy(&s).into_owned());
    });
    // a start-up file that waits for something must not hold the app
    let said = rx.recv_timeout(std::time::Duration::from_secs(4)).unwrap_or_default();
    let _ = child.kill();
    let _ = child.wait();
    let mut all: Vec<PathBuf> = said.split_once("Z7PATH").and_then(|x| x.1.split_once("Z7END")).map(|x| std::env::split_paths(x.0).collect()).unwrap_or_default();
    all.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    all.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"].map(PathBuf::from));
    all.extend(home().map(|h| h.join(".local/bin")));
    let mut seen = std::collections::HashSet::new();
    all.retain(|p| p.is_absolute() && seen.insert(p.clone()));
    if let Ok(p) = std::env::join_paths(all) {
        std::env::set_var("PATH", p);
    }
}

/// Writes beside the target and swaps it in, so a crash never leaves half a file.
pub fn write_whole(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    // each write has its own name, so two at once cannot mix
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = path.with_extension(format!("{}-{}.z7tmp", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::write(&tmp, data).and_then(|()| std::fs::rename(&tmp, path)).inspect_err(|_| drop(std::fs::remove_file(&tmp)))
}

pub fn token() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("system random");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_stay_inside() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("مشروع خالد");
        std::fs::create_dir(&root).unwrap();
        assert!(within(&root, "src/ملف.txt").is_ok());
        assert!(within(&root, "../x").is_err());
        assert!(within(&root, "a/../../x").is_err());
        assert!(within(&root, if cfg!(windows) { r"C:\Windows\x" } else { "/etc/x" }).is_err());
        std::fs::create_dir(t.path().join("مشروع خالد 2")).unwrap();
        assert!(!inside(&root, &t.path().join("مشروع خالد 2")));
        assert!(inside(&root, Path::new(&root.to_string_lossy().to_uppercase())) != cfg!(target_os = "linux"));
    }
}

/// Automatic tests of a debug build have nobody to press a Windows dialog. Release builds never take this path.
pub fn testing() -> bool {
    cfg!(debug_assertions) && std::env::var_os("ZO7AL_CODE_TEST").is_some()
}
