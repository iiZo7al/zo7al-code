//! Installing and removing. No window is needed, so the silent switches use exactly this too.
//!
//! The app rides at the end of this exe: [setup][zstd(every file, one after another)][index json][packed u64][index u64]["ZO7ALPAY"].
//! pack.mjs puts it there after the build. The uninstaller left in the folder is the setup part alone.
use crate::{win, APP_EXE, APP_ID, PRODUCT, UNINSTALLER, VERSION};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

const MAGIC: &[u8; 8] = b"ZO7ALPAY";
const REG: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Zo7al Code";

#[derive(Clone, Deserialize)]
struct Item {
    path: String,
    size: u64,
}
#[derive(Clone)]
pub struct Payload {
    offset: u64,
    packed: u64,
    files: Vec<Item>,
}
impl Payload {
    pub fn raw(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
    pub fn read() -> Option<Self> {
        let mut f = File::open(std::env::current_exe().ok()?).ok()?;
        let len = f.metadata().ok()?.len();
        f.seek(SeekFrom::Start(len.checked_sub(24)?)).ok()?;
        let mut t = [0u8; 24];
        f.read_exact(&mut t).ok()?;
        if &t[16..] != MAGIC {
            return None;
        }
        let (packed, index) = (u64::from_le_bytes(t[..8].try_into().ok()?), u64::from_le_bytes(t[8..16].try_into().ok()?));
        let at = len.checked_sub(24 + index)?;
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut json = vec![0; index as usize];
        f.read_exact(&mut json).ok()?;
        let files: Vec<Item> = serde_json::from_slice(&json).ok()?;
        let safe = files.iter().all(|i| Path::new(&i.path).components().all(|c| matches!(c, Component::Normal(_))));
        Some(Self { offset: at.checked_sub(packed)?, packed, files }).filter(|_| safe)
    }
}

#[derive(Clone, Serialize)]
pub struct Fail {
    pub kind: &'static str,
    pub code: i32,
    pub path: String,
    pub msg: String,
}
pub enum Stop {
    Cancelled,
    Failed(Fail),
}
fn fail<'a>(kind: &'static str, path: &'a Path) -> impl Fn(io::Error) -> Stop + 'a {
    move |e| Stop::Failed(Fail { kind: if e.kind() == io::ErrorKind::PermissionDenied { "access" } else { kind }, code: e.raw_os_error().unwrap_or(0), path: path.display().to_string(), msg: e.to_string() })
}

pub struct Job<'a> {
    pub dir: &'a Path,
    pub desk: bool,
    pub start: bool,
    pub update: bool,
    pub cancel: &'a AtomicBool,
    pub step: &'a dyn Fn(&'static str, u64, u64),
}

fn beside(p: &Path, ext: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(ext);
    s.into()
}

pub fn install(pay: &Payload, job: &Job) -> Result<(), Stop> {
    let dir = job.dir;
    (job.step)("folder", 0, 0);
    fs::create_dir_all(dir).map_err(fail("folder", dir))?;
    let probe = dir.join(".zo7al-setup-probe");
    File::create(&probe).map_err(fail("folder", dir))?;
    let _ = fs::remove_file(&probe);
    let (need, free) = (pay.raw() + pay.offset + (16 << 20), win::free_space(dir));
    if free > 0 && free < need {
        return Err(Stop::Failed(Fail { kind: "space", code: 112, path: dir.display().to_string(), msg: format!("{free} bytes free, {need} needed") }));
    }

    // everything is unpacked next to the old files first, so a stop or a full disk leaves the old app working
    let made = unpack(pay, job);
    let targets: Vec<PathBuf> = pay.files.iter().map(|f| dir.join(&f.path)).collect();
    if let Err(e) = made {
        targets.iter().for_each(|t| drop(fs::remove_file(beside(t, ".new"))));
        let _ = fs::remove_dir(dir.join("engine"));
        let _ = fs::remove_dir(dir);
        return Err(e);
    }
    (job.step)("swap", 0, 0);
    win::close(dir, Duration::from_secs(if job.update { 8 } else { 0 }));
    if let Err((path, e)) = swap(&targets) {
        targets.iter().for_each(|t| drop(fs::remove_file(beside(t, ".new"))));
        return Err(fail("files", &path)(e));
    }
    own_copy(dir, pay.offset).map_err(fail("files", dir))?;

    (job.step)("shortcuts", 0, 0);
    // a missing shortcut is no reason to call the install failed
    let _ = win::shortcuts(&dir.join(APP_EXE), job.desk, job.start, job.update);
    (job.step)("windows", 0, 0);
    register(dir, pay.raw() + pay.offset).map_err(fail("windows", dir))?;
    let _ = fs::remove_file(dir.join("uninstall.exe")); // from the earlier plain setup
    Ok(())
}

fn unpack(pay: &Payload, job: &Job) -> Result<(), Stop> {
    let me = std::env::current_exe().map_err(fail("files", job.dir))?;
    let mut src = File::open(&me).map_err(fail("files", &me))?;
    src.seek(SeekFrom::Start(pay.offset)).map_err(fail("files", &me))?;
    let mut dec = zstd::stream::read::Decoder::new(src.take(pay.packed)).map_err(fail("files", &me))?;
    let (total, mut done, mut last) = (pay.raw(), 0u64, Instant::now());
    let mut buf = vec![0u8; 512 << 10];
    for f in &pay.files {
        let new = beside(&job.dir.join(&f.path), ".new");
        fs::create_dir_all(new.parent().unwrap()).map_err(fail("files", &new))?;
        let mut out = File::create(&new).map_err(fail("files", &new))?;
        let mut left = f.size;
        while left > 0 {
            if job.cancel.load(Ordering::SeqCst) {
                return Err(Stop::Cancelled);
            }
            let n = buf.len().min(left as usize);
            dec.read_exact(&mut buf[..n]).map_err(fail("files", &new))?;
            out.write_all(&buf[..n]).map_err(fail("files", &new))?;
            left -= n as u64;
            done += n as u64;
            if last.elapsed() > Duration::from_millis(33) {
                (job.step)("files", done, total);
                last = Instant::now();
            }
        }
        out.sync_all().map_err(fail("files", &new))?;
    }
    // reading to the very end is what checks the archive's own checksum
    if dec.read(&mut buf).map_err(fail("files", &me))? != 0 {
        return Err(fail("files", &me)(io::Error::other("the setup file is damaged")));
    }
    (job.step)("files", total, total);
    Ok(())
}

/// All new files take their places, or the old ones all come back.
fn swap(targets: &[PathBuf]) -> Result<(), (PathBuf, io::Error)> {
    let mut moved: Vec<&PathBuf> = vec![];
    let res = targets.iter().try_for_each(|t| {
        let old = beside(t, ".old");
        let _ = fs::remove_file(&old);
        if t.exists() {
            fs::rename(t, &old).map_err(|e| (t.clone(), e))?;
        }
        moved.push(t);
        fs::rename(beside(t, ".new"), t).map_err(|e| (t.clone(), e))
    });
    for t in moved {
        let old = beside(t, ".old");
        if res.is_ok() {
            // the engine that just closed can hold its file for a moment
            for _ in 0..40 {
                if !old.exists() || fs::remove_file(&old).is_ok() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(150));
            }
        } else if old.exists() {
            let _ = fs::remove_file(t);
            let _ = fs::rename(old, t);
        } else {
            let _ = fs::remove_file(t);
        }
    }
    res
}

fn own_copy(dir: &Path, len: u64) -> io::Result<()> {
    let target = dir.join(UNINSTALLER);
    let tmp = beside(&target, ".new");
    io::copy(&mut File::open(std::env::current_exe()?)?.take(len), &mut File::create(&tmp)?)?;
    let _ = fs::remove_file(&target);
    fs::rename(tmp, target)
}

fn register(dir: &Path, bytes: u64) -> io::Result<()> {
    let hk = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hk.delete_subkey_all(REG);
    let (k, _) = hk.create_subkey(REG)?;
    let d = dir.display().to_string();
    for (n, v) in [
        ("DisplayName", PRODUCT.to_string()),
        ("DisplayVersion", VERSION.into()),
        ("Publisher", "Zo7al".into()),
        ("InstallLocation", d.clone()),
        ("DisplayIcon", format!("{d}\\{APP_EXE},0")),
        ("UninstallString", format!("\"{d}\\{UNINSTALLER}\" --uninstall")),
        ("QuietUninstallString", format!("\"{d}\\{UNINSTALLER}\" --uninstall /S")),
    ] {
        k.set_value(n, &v)?;
    }
    k.set_value("EstimatedSize", &((bytes / 1024) as u32))?;
    k.set_value("NoModify", &1u32)?;
    k.set_value("NoRepair", &1u32)
}
pub fn installed_dir() -> Option<PathBuf> {
    let v: String = RegKey::predef(HKEY_CURRENT_USER).open_subkey(REG).ok()?.get_value("InstallLocation").ok()?;
    Some(clean(&v)).filter(|p| p.join(APP_EXE).exists())
}
pub fn clean(s: &str) -> PathBuf {
    let s = s.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    // "C:" alone means the folder this program was started from
    PathBuf::from(if s.ends_with(':') { format!("{s}\\") } else { s.to_string() })
}
fn local() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map_or_else(|| PathBuf::from("C:\\"), PathBuf::from)
}
pub fn default_dir() -> PathBuf {
    local().join("Programs").join(PRODUCT)
}
pub fn data_dir() -> Option<PathBuf> {
    Some(local().join(APP_ID)).filter(|p| p.exists())
}
pub fn size_of(p: &Path) -> u64 {
    fs::read_dir(p).map_or(0, |r| r.flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => size_of(&e.path()),
        Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
        _ => 0,
    }).sum())
}

/// Removes our own files only. The folder goes too when that leaves it empty, so one picked by hand keeps what else is in it.
pub fn uninstall(dir: &Path, keep: bool) -> Result<(), Fail> {
    win::close(dir, Duration::ZERO);
    win::remove_shortcuts(dir);
    for f in [APP_EXE, "engine/engine.exe", "LICENSES.txt", UNINSTALLER, "uninstall.exe"] {
        for ext in ["", ".old", ".new"] {
            let p = beside(&dir.join(f), ext);
            if p.exists() {
                // a program that just closed can hold its file for a moment
                let mut tries = 0;
                while let Err(e) = fs::remove_file(&p) {
                    tries += 1;
                    if tries > 20 {
                        return Err(Fail { kind: "files", code: e.raw_os_error().unwrap_or(0), path: p.display().to_string(), msg: e.to_string() });
                    }
                    std::thread::sleep(Duration::from_millis(150));
                }
            }
        }
    }
    let _ = fs::remove_dir(dir.join("engine"));
    let _ = fs::remove_dir(dir);
    let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(REG);
    if !keep {
        if let Some(d) = data_dir() {
            // the browser part of the app lets go of its files a moment after the app ends
            let mut tries = 0;
            while let Err(e) = fs::remove_dir_all(&d) {
                tries += 1;
                if tries > 30 {
                    return Err(Fail { kind: "files", code: e.raw_os_error().unwrap_or(0), path: d.display().to_string(), msg: e.to_string() });
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        win::remove_keys();
    }
    Ok(())
}

pub fn has_webview() -> bool {
    const ID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    [(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft"), (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft"), (HKEY_CURRENT_USER, r"Software\Microsoft")]
        .iter()
        .any(|(root, p)| RegKey::predef(*root).open_subkey(format!(r"{p}\EdgeUpdate\Clients\{ID}")).and_then(|k| k.get_value::<String, _>("pv")).is_ok_and(|v| !v.is_empty() && v != "0.0.0.0"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("z7swap-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn a_failed_swap_brings_every_old_file_back() {
        let d = tmp("back");
        let t = [d.join("a"), d.join("b")];
        fs::write(&t[0], "old a").unwrap();
        fs::write(&t[1], "old b").unwrap();
        fs::write(beside(&t[0], ".new"), "new a").unwrap(); // b has no new file, so its turn fails
        assert!(swap(&t).is_err());
        assert_eq!(fs::read_to_string(&t[0]).unwrap(), "old a");
        assert_eq!(fs::read_to_string(&t[1]).unwrap(), "old b");
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_swap_leaves_only_the_new_files() {
        let d = tmp("new");
        let t = [d.join("a")];
        fs::write(&t[0], "old").unwrap();
        fs::write(beside(&t[0], ".new"), "new").unwrap();
        assert!(swap(&t).is_ok());
        assert_eq!(fs::read_to_string(&t[0]).unwrap(), "new");
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn typed_paths_are_cleaned() {
        assert_eq!(clean(" \"C:\\A B\\\" "), PathBuf::from("C:\\A B"));
        assert_eq!(clean("D:\\"), PathBuf::from("D:\\"));
    }
}
