//! A copy of the project before every request, so "undo everything" works with or without Git
//! and also covers files changed by commands.
use crate::util::{e2s, now, within, write_whole, Res};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

/// Rebuilt by tools and far too big to copy on every request.
pub const SKIP: &[&str] = &[".git", "node_modules", "target", "dist", "build", "out", ".next", ".nuxt", ".svelte-kit", ".turbo", ".cache", ".venv", "venv", "__pycache__", ".gradle", ".idea", ".vs", "vendor", "Pods", ".dart_tool"];
const MAX_FILE: u64 = 20 * 1024 * 1024;
const MAX_FILES: usize = 60_000;
const MAX_TOTAL: u64 = 3 * 1024 * 1024 * 1024;
const KEEP: usize = 60;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Entry {
    hash: String,
    size: u64,
    mtime: u128,
}
type Files = BTreeMap<String, Entry>;

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Checkpoint {
    pub id: String,
    before: Files,
    /// Missing while the request is still running.
    after: Option<Files>,
    /// Too big or unreadable, so they cannot be brought back.
    #[serde(skip)]
    pub skipped: Vec<String>,
}

/// The small part shown in the chat, kept apart so listing stays fast in big projects.
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Meta {
    pub id: String,
    pub session: String,
    pub message: String,
    pub time: u64,
    pub skipped: Vec<String>,
    pub undone: bool,
    pub changes: Vec<Change>,
    /// Files the person put back one by one.
    pub rejected: Vec<String>,
    pub accepted: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub kind: String,
    pub added: usize,
    pub removed: usize,
    pub binary: bool,
}

pub struct Store {
    dir: PathBuf,
    project: PathBuf,
}

impl Store {
    pub fn new(data: &Path, project: &Path) -> Self {
        let id = blake3::hash(project.to_string_lossy().to_lowercase().as_bytes()).to_hex();
        Self { dir: data.join("checkpoints").join(&id[..24]), project: project.into() }
    }
    fn blob(&self, h: &str) -> PathBuf {
        self.dir.join("files").join(&h[..2]).join(h)
    }
    fn list(&self) -> Vec<PathBuf> {
        let mut v: Vec<_> = fs::read_dir(self.dir.join("points")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        v.sort();
        v
    }
    pub fn load(&self, id: &str) -> Res<Checkpoint> {
        serde_json::from_slice(&fs::read(self.file(id, "json")?).map_err(e2s)?).map_err(e2s)
    }
    fn save(&self, c: &Checkpoint) -> Res<()> {
        write_whole(&self.file(&c.id, "json")?, &serde_json::to_vec(c).map_err(e2s)?).map_err(e2s)
    }

    /// Reads the project. A file with the same size and time as last time is not read again.
    fn scan(&self, known: &Files, keep: bool) -> Res<(Files, Vec<String>)> {
        let (mut files, mut skipped, mut fresh, mut total) = (Files::new(), vec![], vec![], 0u64);
        let walk = walkdir::WalkDir::new(&self.project).follow_links(false).into_iter().filter_entry(|e| e.depth() == 0 || !(e.file_type().is_dir() && SKIP.iter().any(|s| e.file_name() == *s)));
        for e in walk.flatten().filter(|e| e.file_type().is_file()) {
            let Some(rel) = e.path().strip_prefix(&self.project).ok().map(|p| p.to_string_lossy().replace('\\', "/")) else { continue };
            let Ok(m) = e.metadata() else { continue };
            if m.len() > MAX_FILE {
                skipped.push(rel);
                continue;
            }
            total += m.len();
            if files.len() + fresh.len() >= MAX_FILES || total > MAX_TOTAL {
                return Err("too-big".into());
            }
            let mtime = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
            if let Some(k) = known.get(&rel).filter(|k| k.size == m.len() && k.mtime == mtime && (!keep || self.blob(&k.hash).exists())) {
                files.insert(rel, k.clone());
                continue;
            }
            fresh.push((rel, mtime));
        }
        // reading, hashing and saving is spread over the processor's cores
        let each = fresh.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 12)).max(1);
        let parts: Vec<Res<Vec<_>>> = std::thread::scope(|t| {
            let all: Vec<_> = fresh.chunks(each).map(|c| t.spawn(move || c.iter().map(|(rel, mtime)| Ok((rel.clone(), self.take(rel, *mtime, keep)?))).collect())).collect();
            all.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("scan".into()))).collect()
        });
        for (rel, e) in parts.into_iter().collect::<Res<Vec<_>>>()?.into_iter().flatten() {
            match e {
                Some(e) => drop(files.insert(rel, e)),
                None => skipped.push(rel),
            }
        }
        Ok((files, skipped))
    }

    /// Keeps a copy of one file. None when it cannot be read.
    fn take(&self, rel: &str, mtime: u128, keep: bool) -> Res<Option<Entry>> {
        let Ok(data) = fs::read(self.project.join(rel)) else { return Ok(None) };
        let hash = blake3::hash(&data).to_hex().to_string();
        if keep && !self.blob(&hash).exists() {
            // another thread may have just saved the same content
            write_whole(&self.blob(&hash), &data).or_else(|e| if self.blob(&hash).exists() { Ok(()) } else { Err(e2s(e)) })?;
        }
        Ok(Some(Entry { hash, size: data.len() as u64, mtime }))
    }

    pub fn begin(&self, session: &str) -> Res<Checkpoint> {
        let last = self.list().pop().and_then(|p| serde_json::from_slice::<Checkpoint>(&fs::read(p).ok()?).ok());
        let known = last.map(|c| c.after.unwrap_or(c.before)).unwrap_or_default();
        let (before, skipped) = self.scan(&known, true)?;
        let c = Checkpoint { id: format!("{:015}-{}", now(), &crate::util::token()[..6]), before, after: None, skipped: skipped.clone() };
        self.save(&c)?;
        self.save_meta(&Meta { id: c.id.clone(), session: session.into(), time: now(), skipped, ..Default::default() })?;
        Ok(c)
    }
    pub fn tag(&self, id: &str, message: &str) -> Res<()> {
        let mut m = self.meta(id)?;
        m.message = message.into();
        self.save_meta(&m)
    }
    pub fn finish(&self, id: &str) -> Res<()> {
        let mut c = self.load(id)?;
        c.after = Some(self.scan(&c.before, true)?.0);
        self.save(&c)?;
        let mut m = self.meta(id)?;
        m.changes = self.changes(&c)?;
        self.save_meta(&m)?;
        self.prune();
        Ok(())
    }
    pub fn drop_point(&self, id: &str) {
        for p in ["json", "meta"].iter().filter_map(|x| self.file(id, x).ok()) {
            let _ = fs::remove_file(p);
        }
    }
    pub fn for_session(&self, session: &str) -> Vec<Meta> {
        self.list().iter().filter_map(|p| serde_json::from_slice::<Meta>(&fs::read(p.with_extension("meta")).ok()?).ok()).filter(|c| c.session == session).collect()
    }
    pub fn meta(&self, id: &str) -> Res<Meta> {
        serde_json::from_slice(&fs::read(self.file(id, "meta")?).map_err(e2s)?).map_err(e2s)
    }
    pub fn save_meta(&self, m: &Meta) -> Res<()> {
        write_whole(&self.file(&m.id, "meta")?, &serde_json::to_vec(m).map_err(e2s)?).map_err(e2s)
    }
    fn file(&self, id: &str, ext: &str) -> Res<PathBuf> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err("bad id".into());
        }
        Ok(self.dir.join("points").join(format!("{id}.{ext}")))
    }

    fn text(&self, e: Option<&Entry>) -> Option<Vec<u8>> {
        e.map_or(Some(vec![]), |e| fs::read(self.blob(&e.hash)).ok())
    }
    fn end(&self, c: &Checkpoint) -> Res<Files> {
        c.after.clone().map_or_else(|| self.scan(&c.before, true).map(|r| r.0), Ok)
    }
    pub fn changes(&self, c: &Checkpoint) -> Res<Vec<Change>> {
        let after = self.end(c)?;
        let names: HashSet<_> = c.before.keys().chain(after.keys()).collect();
        let mut out: Vec<_> = names
            .into_iter()
            .filter_map(|p| {
                let (a, b) = (c.before.get(p), after.get(p));
                if a.map(|x| &x.hash) == b.map(|x| &x.hash) {
                    return None;
                }
                let kind = if a.is_none() { "added" } else if b.is_none() { "deleted" } else { "changed" };
                let (x, y) = (self.text(a)?, self.text(b)?);
                let binary = x.contains(&0) || y.contains(&0);
                let (added, removed) = if binary { (0, 0) } else { count(&String::from_utf8_lossy(&x), &String::from_utf8_lossy(&y)) };
                Some(Change { path: p.clone(), kind: kind.into(), added, removed, binary })
            })
            .collect();
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }
    /// The file before and after the request, for the side-by-side view.
    pub fn pair(&self, id: &str, path: &str) -> Res<(String, String)> {
        let c = self.load(id)?;
        let after = self.end(&c)?;
        let s = |e| self.text(e).map(|b| String::from_utf8_lossy(&b).into_owned()).ok_or("missing copy");
        Ok((s(c.before.get(path))?, s(after.get(path))?))
    }

    /// Puts files back. Returns the ones the person changed since, untouched, unless `force` is set.
    pub fn restore(&self, id: &str, only: Option<&[String]>, force: bool) -> Res<Vec<String>> {
        let c = self.load(id)?;
        let after = self.end(&c)?;
        let current = self.scan(&after, false)?.0;
        let todo: Vec<_> = self.changes(&c)?.into_iter().map(|x| x.path).filter(|p| only.is_none_or(|o| o.contains(p))).collect();
        let h = |f: &Files, p: &str| f.get(p).map(|e| e.hash.clone());
        let clash: Vec<_> = todo.iter().filter(|p| h(&current, p) != h(&after, p) && h(&current, p) != h(&c.before, p)).cloned().collect();
        if !clash.is_empty() && !force {
            return Ok(clash);
        }
        // read every copy first, so a missing one stops the undo before anything is touched
        let mut plan = vec![];
        for p in &todo {
            let to = within(&self.project, p)?;
            plan.push((to, match c.before.get(p) { Some(e) => Some(fs::read(self.blob(&e.hash)).map_err(|_| "missing copy")?), None => None }));
        }
        for (to, data) in plan {
            match data {
                Some(d) => write_whole(&to, &d).map_err(|e| format!("{}: {e}", to.display()))?,
                None if to.exists() => {
                    fs::remove_file(&to).map_err(|e| format!("{}: {e}", to.display()))?;
                    let mut up = to.parent();
                    while let Some(d) = up.filter(|d| *d != self.project && fs::remove_dir(d).is_ok()) {
                        up = d.parent();
                    }
                }
                None => {}
            }
        }
        let mut m = self.meta(id)?;
        match only {
            None => m.undone = true,
            Some(o) => m.rejected.extend(o.iter().filter(|p| !m.rejected.contains(p)).cloned().collect::<Vec<_>>()),
        }
        self.save_meta(&m)?;
        Ok(vec![])
    }

    /// Goes back to just before `id`, through every later request of the chat, newest first.
    pub fn undo_to(&self, session: &str, id: &str, force: bool) -> Res<Vec<String>> {
        for m in self.for_session(session).iter().rev().take_while(|m| m.id.as_str() >= id).filter(|m| !m.undone) {
            let clash = self.restore(&m.id, None, force)?;
            if !clash.is_empty() {
                return Ok(clash);
            }
        }
        Ok(vec![])
    }

    fn prune(&self) {
        let all = self.list();
        if all.len() <= KEEP {
            return;
        }
        for p in &all[..all.len() - KEEP] {
            let _ = fs::remove_file(p);
            let _ = fs::remove_file(p.with_extension("meta"));
        }
        let mut live = HashSet::new();
        for p in self.list() {
            // an unreadable point might still need its files, so nothing is cleaned
            let Some(c) = fs::read(p).ok().and_then(|d| serde_json::from_slice::<Checkpoint>(&d).ok()) else { return };
            live.extend(c.before.into_values().chain(c.after.unwrap_or_default().into_values()).map(|e| e.hash));
        }
        for e in walkdir::WalkDir::new(self.dir.join("files")).into_iter().flatten().filter(|e| e.file_type().is_file()) {
            if !live.contains(e.file_name().to_string_lossy().as_ref()) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
}

/// Added and removed lines. Big files fall back to counting lines that appear on one side only.
fn count(a: &str, b: &str) -> (usize, usize) {
    let (a, b): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    if a.len() * b.len() > 4_000_000 {
        let (x, y): (HashSet<_>, HashSet<_>) = (a.iter().collect(), b.iter().collect());
        return (b.iter().filter(|l| !x.contains(l)).count(), a.iter().filter(|l| !y.contains(l)).count());
    }
    let mut row = vec![0usize; b.len() + 1];
    for x in a {
        let mut diag = 0;
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = if x == y { diag + 1 } else { up.max(row[j]) };
            diag = up;
        }
    }
    (b.len() - row[b.len()], a.len() - row[b.len()])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (tempfile::TempDir, PathBuf, Store) {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("مشروع تجريبي");
        fs::create_dir_all(p.join("src")).unwrap();
        fs::write(p.join("src/ملف.txt"), "سطر 1\nسطر 2\n").unwrap();
        fs::write(p.join("gone.bin"), [0u8, 159, 1]).unwrap();
        fs::write(p.join("same.txt"), "x").unwrap();
        let s = Store::new(&t.path().join("data"), &p);
        (t, p, s)
    }
    #[test]
    fn many_files_with_the_same_content_are_all_kept() {
        let (_t, p, s) = setup();
        for i in 0..600 {
            fs::write(p.join(format!("{i}.txt")), format!("{}", i % 3)).unwrap();
        }
        let c = s.begin("ses").unwrap();
        assert_eq!((c.before.len(), c.skipped.len()), (603, 0));
        for i in 0..600 {
            fs::remove_file(p.join(format!("{i}.txt"))).unwrap();
        }
        s.finish(&c.id).unwrap();
        s.restore(&c.id, None, false).unwrap();
        assert!((0..600).all(|i| fs::read_to_string(p.join(format!("{i}.txt"))).unwrap() == format!("{}", i % 3)));
    }
    /// Run by hand: cargo test --release big_project -- --ignored --nocapture
    #[test]
    #[ignore]
    fn big_project_speed() {
        let (_t, p, s) = setup();
        for i in 0..20_000 {
            let d = p.join(format!("d{}", i / 200));
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(format!("{i}.ts")), format!("export const n{i} = {i};\n").repeat(60)).unwrap();
        }
        for n in ["first", "second"] {
            let t = std::time::Instant::now();
            let c = s.begin("ses").unwrap();
            let begin = t.elapsed();
            fs::write(p.join("d1/200.ts"), n).unwrap();
            let t = std::time::Instant::now();
            s.finish(&c.id).unwrap();
            let changes = s.changes(&s.load(&c.id).unwrap()).unwrap().len();
            println!("{n}: before {begin:?}, after {:?}, {changes} change", t.elapsed());
            assert_eq!(changes, 1);
        }
    }
    #[test]
    fn undo_brings_back_exactly_what_was_there() {
        let (_t, p, s) = setup();
        let c = s.begin("ses").unwrap();
        fs::write(p.join("src/ملف.txt"), "سطر 1\nجديد\nثالث\n").unwrap();
        fs::remove_file(p.join("gone.bin")).unwrap();
        fs::create_dir_all(p.join("new/deep")).unwrap();
        fs::write(p.join("new/deep/a.txt"), "a").unwrap();
        s.finish(&c.id).unwrap();
        let ch = s.changes(&s.load(&c.id).unwrap()).unwrap();
        assert_eq!(ch.iter().map(|c| (c.path.as_str(), c.kind.as_str())).collect::<Vec<_>>(), [("gone.bin", "deleted"), ("new/deep/a.txt", "added"), ("src/ملف.txt", "changed")]);
        assert_eq!((ch[2].added, ch[2].removed), (2, 1));
        assert!(s.restore(&c.id, None, false).unwrap().is_empty());
        assert_eq!(fs::read(p.join("src/ملف.txt")).unwrap(), "سطر 1\nسطر 2\n".as_bytes());
        assert_eq!(fs::read(p.join("gone.bin")).unwrap(), [0u8, 159, 1]);
        assert!(!p.join("new").exists() && p.join("same.txt").exists());
    }
    #[test]
    fn a_file_edited_by_hand_later_is_not_lost() {
        let (_t, p, s) = setup();
        let c = s.begin("ses").unwrap();
        fs::write(p.join("same.txt"), "ai").unwrap();
        s.finish(&c.id).unwrap();
        fs::write(p.join("same.txt"), "mine, longer").unwrap();
        assert_eq!(s.restore(&c.id, None, false).unwrap(), ["same.txt"]);
        assert_eq!(fs::read_to_string(p.join("same.txt")).unwrap(), "mine, longer");
        assert!(s.restore(&c.id, None, true).unwrap().is_empty());
        assert_eq!(fs::read_to_string(p.join("same.txt")).unwrap(), "x");
    }
    #[test]
    fn one_file_can_be_rejected() {
        let (_t, p, s) = setup();
        let c = s.begin("ses").unwrap();
        fs::write(p.join("same.txt"), "ai").unwrap();
        fs::write(p.join("b.txt"), "ai").unwrap();
        s.finish(&c.id).unwrap();
        s.restore(&c.id, Some(&["same.txt".into()]), false).unwrap();
        assert_eq!(fs::read_to_string(p.join("same.txt")).unwrap(), "x");
        assert!(p.join("b.txt").exists());
    }
    #[test]
    fn going_back_covers_every_later_request() {
        let (_t, p, s) = setup();
        let mut ids = vec![];
        for v in ["one", "two!", "three"] {
            let c = s.begin("ses").unwrap();
            fs::write(p.join("same.txt"), v).unwrap();
            s.finish(&c.id).unwrap();
            ids.push(c.id);
        }
        assert!(s.undo_to("ses", &ids[1], false).unwrap().is_empty());
        assert_eq!(fs::read_to_string(p.join("same.txt")).unwrap(), "one");
        assert_eq!(s.for_session("ses").iter().map(|m| m.undone).collect::<Vec<_>>(), [false, true, true]);
        assert!(s.for_session("other").is_empty());
    }
    #[test]
    fn heavy_folders_and_huge_files_are_left_alone() {
        let (_t, p, s) = setup();
        fs::create_dir_all(p.join("node_modules/x")).unwrap();
        fs::write(p.join("node_modules/x/i.js"), "1").unwrap();
        fs::File::create(p.join("big.dat")).unwrap().set_len(MAX_FILE + 1).unwrap();
        let c = s.begin("ses").unwrap();
        assert_eq!(c.skipped, ["big.dat"]);
        assert!(!c.before.keys().any(|k| k.contains("node_modules")));
    }
    #[test]
    fn old_points_are_cleaned_and_new_ones_still_work() {
        let (_t, p, s) = setup();
        let mut last = String::new();
        for i in 0..KEEP + 5 {
            let c = s.begin("ses").unwrap();
            fs::write(p.join("same.txt"), format!("v{i} {}", "x".repeat(i))).unwrap();
            s.finish(&c.id).unwrap();
            last = c.id;
        }
        assert_eq!(s.list().len(), KEEP);
        assert!(s.restore(&last, None, false).unwrap().is_empty());
        assert!(fs::read_to_string(p.join("same.txt")).unwrap().starts_with(&format!("v{} ", KEEP + 3)));
    }
}
