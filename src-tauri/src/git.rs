//! Git and GitHub for the panel, and separate copies (worktrees) for tasks that run side by side.
use crate::util::{e2s, hide, Res};
use serde::Serialize;
use std::{path::{Path, PathBuf}, process::Command};

#[derive(Serialize, Default, Debug)]
pub struct Status {
    pub repo: bool,
    pub branch: String,
    pub upstream: bool,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<(String, String)>,
    pub branches: Vec<String>,
    pub remote: String,
    pub commits: bool,
}

fn run(program: &str, dir: &Path, args: &[&str]) -> Res<String> {
    let mut c = Command::new(program);
    c.current_dir(dir).env("GIT_TERMINAL_PROMPT", "0").env("GH_PROMPT_DISABLED", "1");
    if program == "git" {
        c.args(["-c", "core.quotepath=false", "-c", "core.fsmonitor=false"]);
    }
    let o = hide(c.args(args)).output().map_err(|_| format!("no-{program}"))?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim_end().to_owned();
    if o.status.success() {
        Ok(text(&o.stdout))
    } else {
        let e = text(&o.stderr);
        Err(if e.is_empty() { text(&o.stdout) } else { e })
    }
}
pub fn git(dir: &Path, args: &[&str]) -> Res<String> {
    run("git", dir, args)
}

pub fn status(dir: &Path) -> Res<Status> {
    match git(dir, &["rev-parse", "--is-inside-work-tree"]) {
        Err(e) if e == "no-git" => return Err(e),
        Err(_) => return Ok(Status::default()),
        Ok(_) => {}
    }
    let mut s = Status { repo: true, ..Default::default() };
    let raw = git(dir, &["status", "--porcelain=v1", "-b", "-z", "--untracked-files=all"])?;
    let mut parts = raw.split('\0');
    if let Some(h) = parts.next().and_then(|h| h.strip_prefix("## ")) {
        let h = h.strip_prefix("No commits yet on ").unwrap_or(h);
        s.upstream = h.contains("...");
        s.branch = h.split("...").next().unwrap_or("").split(" [").next().unwrap_or("").into();
        let num = |k: &str| h.split(k).nth(1).and_then(|r| r.split([',', ']']).next()?.trim().parse().ok()).unwrap_or(0);
        s.ahead = num("ahead ");
        s.behind = num("behind ");
    }
    while let Some(p) = parts.next() {
        if p.len() < 4 {
            continue;
        }
        let code = p[..2].trim().to_owned();
        if code.starts_with(['R', 'C']) {
            parts.next(); // the old name
        }
        s.files.push((code, p[3..].into()));
    }
    s.branches = git(dir, &["branch", "--format=%(refname:short)"]).unwrap_or_default().lines().map(Into::into).collect();
    s.remote = git(dir, &["remote", "get-url", "origin"]).unwrap_or_default();
    s.commits = git(dir, &["rev-parse", "--verify", "HEAD"]).is_ok();
    Ok(s)
}
pub fn commit(dir: &Path, message: &str, files: &[String]) -> Res<()> {
    if message.trim().is_empty() || files.is_empty() {
        return Err("empty".into());
    }
    let mut a = vec!["add", "-A", "--"];
    a.extend(files.iter().map(String::as_str));
    git(dir, &a)?;
    let mut a = vec!["commit", "-m", message, "--"];
    a.extend(files.iter().map(String::as_str));
    git(dir, &a).map(|_| ())
}
pub fn switch(dir: &Path, branch: &str, new: bool) -> Res<()> {
    if branch.starts_with('-') {
        return Err("bad name".into());
    }
    git(dir, if new { vec!["switch", "-c", branch] } else { vec!["switch", branch] }.as_slice()).map(|_| ())
}
pub fn push(dir: &Path) -> Res<()> {
    git(dir, &["push", "-u", "origin", "HEAD"]).map(|_| ())
}
pub fn pull_request(dir: &Path, title: &str, body: &str) -> Res<String> {
    run("gh", dir, &["pr", "create", &format!("--title={title}"), &format!("--body={body}")])
}
pub fn pull(dir: &Path) -> Res<()> {
    git(dir, &["pull", "--ff-only"]).map(|_| ())
}
/// What is about to be saved, as text for the model that writes the message.
pub fn diff(dir: &Path, files: &[String]) -> Res<String> {
    if files.is_empty() {
        return Err("empty".into());
    }
    let mut a = vec!["diff", "--no-ext-diff", "--no-textconv", "--stat", "--patch", "HEAD", "--"];
    a.extend(files.iter().map(String::as_str));
    let known = git(dir, &a).unwrap_or_default();
    let new = status(dir)?.files.into_iter().filter(|(c, f)| c == "??" && files.contains(f)).map(|(_, f)| format!("new file: {f}")).collect::<Vec<_>>().join("\n");
    Ok(format!("{new}\n{known}").chars().take(24_000).collect())
}
fn main_branch(dir: &Path) -> Option<&'static str> {
    ["origin/HEAD", "origin/main", "origin/master", "main", "master"].into_iter().find(|b| git(dir, &["rev-parse", "--verify", "--quiet", b]).is_ok())
}
/// What `git diff` starts from when nothing was committed yet.
const NOTHING: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
/// The two ends of a comparison: "work" is what is not committed, "branch" everything since the main branch, and
/// anything else is one commit. Without a second end, the files on disk are it.
fn ends(dir: &Path, scope: &str) -> Res<(String, Option<String>)> {
    if scope != "work" && scope != "branch" {
        if scope.len() < 7 || !scope.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("unknown".into());
        }
        return Ok((git(dir, &["rev-parse", "--verify", "--quiet", &format!("{scope}^")]).unwrap_or(NOTHING.into()), Some(scope.into())));
    }
    if git(dir, &["rev-parse", "--verify", "HEAD"]).is_err() {
        return Ok((NOTHING.into(), None));
    }
    Ok((if scope == "work" { "HEAD".into() } else { git(dir, &["merge-base", main_branch(dir).ok_or("empty")?, "HEAD"])? }, None))
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Changed {
    pub path: String,
    pub kind: &'static str,
    pub added: u32,
    pub removed: u32,
    pub binary: bool,
}
pub fn changes(dir: &Path, scope: &str) -> Res<Vec<Changed>> {
    let (from, to) = ends(dir, scope)?;
    let ask = |what: &str| {
        let mut a = vec!["diff", "--no-ext-diff", "--no-textconv", "--no-renames", "--relative", "-z", what, &from];
        a.extend(to.as_deref());
        a.push("--");
        git(dir, &a)
    };
    let names = ask("--name-status")?;
    let mut kinds = std::collections::HashMap::new();
    let mut parts = names.split('\0');
    while let (Some(k), Some(p)) = (parts.next(), parts.next()) {
        kinds.insert(p.to_owned(), match k { "A" => "added", "D" => "deleted", _ => "changed" });
    }
    let mut v: Vec<Changed> = ask("--numstat")?.split('\0').filter_map(|l| {
        let mut w = l.splitn(3, '\t');
        let (a, r, p) = (w.next()?, w.next()?, w.next()?);
        Some(Changed { path: p.into(), kind: kinds.get(p).copied().unwrap_or("changed"), added: a.parse().unwrap_or(0), removed: r.parse().unwrap_or(0), binary: a == "-" })
    }).collect();
    if to.is_none() {
        for p in git(dir, &["ls-files", "--others", "--exclude-standard", "-z"])?.split('\0').filter(|p| !p.is_empty()).take(300) {
            let small = std::fs::metadata(dir.join(p)).is_ok_and(|m| m.len() < 3 * 1024 * 1024);
            let text = small.then(|| std::fs::read(dir.join(p)).ok()).flatten().and_then(|b| String::from_utf8(b).ok()).filter(|t| !t.contains('\0'));
            v.push(Changed { path: p.into(), kind: "added", added: text.as_ref().map_or(0, |t| t.lines().count() as u32), removed: 0, binary: text.is_none() });
        }
    }
    v.sort_by(|a, b| a.path.cmp(&b.path));
    v.dedup_by(|a, b| a.path == b.path);
    Ok(v)
}
/// One file at both ends.
pub fn pair(dir: &Path, scope: &str, path: &str) -> Res<(String, String)> {
    let now = crate::util::within(dir, path)?;
    let (from, to) = ends(dir, scope)?;
    let at = |r: &str| -> Res<String> {
        let mut c = Command::new("git");
        c.current_dir(dir).args(["show", "--no-textconv", &format!("{r}:./{path}")]);
        let o = hide(&mut c).output().map_err(|_| "no-git")?;
        // a file that was not there yet is empty
        if o.status.success() { String::from_utf8(o.stdout).map_err(|_| "binary".into()) } else { Ok(String::new()) }
    };
    let after = match &to {
        Some(r) => at(r)?,
        None if now.is_file() => crate::files::read(dir, path)?.text,
        None => String::new(),
    };
    Ok((at(&from)?.replace("\r\n", "\n"), after.replace("\r\n", "\n")))
}
/// The last commits, newest first: id, title and time.
pub fn commits(dir: &Path) -> Res<Vec<(String, String, u64)>> {
    Ok(git(dir, &["log", "-40", "--format=%h%x1f%s%x1f%ct"]).unwrap_or_default().lines().filter_map(|l| { let mut w = l.split('\x1f'); Some((w.next()?.into(), w.next()?.into(), w.next()?.parse().ok()?)) }).collect())
}
/// The commits of this branch that the main one does not have.
pub fn branch_log(dir: &Path) -> Res<String> {
    let base = main_branch(dir).ok_or("empty")?;
    let range = format!("{base}..HEAD");
    Ok(format!("{}\n{}", git(dir, &["log", "--format=%s%n%b", &range])?, git(dir, &["diff", "--no-ext-diff", "--no-textconv", "--stat", "--patch", &format!("{base}...HEAD")])?).chars().take(24_000).collect())
}
/// This branch's pull request, its checks and its reviews, as GitHub's own tool prints them.
pub fn pr_status(dir: &Path) -> Res<String> {
    match run("gh", dir, &["pr", "view", "--json", "number,title,state,url,isDraft,mergeable,reviewDecision,statusCheckRollup,comments,reviews"]) {
        Err(e) if e.contains("no pull requests") => Ok(String::new()),
        r => r,
    }
}
/// The end of the log of the last failed run on this branch.
pub fn failed_log(dir: &Path) -> Res<String> {
    let branch = status(dir)?.branch;
    let id = run("gh", dir, &["run", "list", &format!("--branch={branch}"), "--status=failure", "--limit=1", "--json=databaseId", "--jq=.[0].databaseId"])?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("no-failed-run".into());
    }
    let log = run("gh", dir, &["run", "view", &id, "--log-failed"])?;
    let n = log.chars().count();
    Ok(log.chars().skip(n.saturating_sub(12_000)).collect())
}
/// Starts Git in a folder that has none, with a first commit so side-by-side tasks work.
pub fn init(dir: &Path) -> Res<()> {
    git(dir, &["init", "-b", "main"]).map(|_| ())
}

pub struct Copy {
    pub dir: PathBuf,
    pub branch: String,
}
/// A separate copy of the project, starting from its last commit.
pub fn copy(project: &Path, base: &Path) -> Res<Copy> {
    if !status(project)?.commits {
        return Err("needs-commit".into());
    }
    let id = &crate::util::token()[..8];
    let branch = format!("zo7al/{id}");
    let name: String = project.file_name().map_or("project".into(), |n| n.to_string_lossy().into_owned());
    let dir = base.join("copies").join(id).join(name);
    std::fs::create_dir_all(dir.parent().ok_or("path")?).map_err(e2s)?;
    git(project, &["worktree", "add", "-b", &branch, &dir.to_string_lossy()])?;
    // files Git does not keep, such as .env, follow only when the project lists them
    if project.join(".worktreeinclude").is_file() {
        for f in git(project, &["ls-files", "--others", "--ignored", "--exclude-from=.worktreeinclude", "-z"]).unwrap_or_default().split('\0').filter(|f| !f.is_empty()).take(500) {
            if let (Ok(a), Ok(b)) = (crate::util::within(project, f), crate::util::within(&dir, f)) {
                let _ = b.parent().map(std::fs::create_dir_all);
                let _ = std::fs::copy(a, b);
            }
        }
    }
    Ok(Copy { dir, branch })
}
/// Brings a copy's work into the project. A conflict changes nothing.
pub fn merge(project: &Path, dir: &Path, branch: &str, message: &str) -> Res<()> {
    if !status(dir)?.files.is_empty() {
        git(dir, &["add", "-A"])?;
        git(dir, &["commit", "-m", message])?;
    }
    if git(project, &["merge", "--no-ff", "-m", message, branch]).is_err() {
        let busy = git(project, &["rev-parse", "--verify", "MERGE_HEAD"]).is_ok();
        if busy {
            git(project, &["merge", "--abort"])?;
        }
        return Err(if busy { "conflict" } else { "merge-blocked" }.into());
    }
    Ok(())
}
/// Removes a copy. Work that was not merged stops it unless `force` is set.
pub fn remove_copy(project: &Path, dir: &Path, branch: &str, force: bool) -> Res<()> {
    if !branch.starts_with("zo7al/") {
        return Err("bad name".into());
    }
    let merged = git(project, &["merge-base", "--is-ancestor", branch, "HEAD"]).is_ok();
    if !force && (!merged || (dir.exists() && !status(dir)?.files.is_empty())) {
        return Err("unmerged".into());
    }
    if dir.exists() {
        git(project, &["worktree", "remove", "--force", &dir.to_string_lossy()])?;
    }
    let _ = git(project, &["worktree", "prune"]);
    git(project, &["branch", "-D", branch]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn copies_merge_back_and_conflicts_change_nothing() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("مشروع خالد");
        fs::create_dir(&p).unwrap();
        assert!(!status(&p).unwrap().repo);
        init(&p).unwrap();
        for (k, v) in [("user.name", "t"), ("user.email", "t@t"), ("core.autocrlf", "false")] {
            git(&p, &["config", k, v]).unwrap();
        }
        fs::write(p.join("ملف.txt"), "1\n").unwrap();
        fs::write(p.join("other.txt"), "1\n").unwrap();
        assert_eq!(copy(&p, t.path()).err().unwrap(), "needs-commit");
        assert_eq!(status(&p).unwrap().files.len(), 2);
        commit(&p, "أول", &["ملف.txt".into()]).unwrap();
        let s = status(&p).unwrap();
        assert_eq!((s.branch.as_str(), s.files.len(), s.files[0].1.as_str()), ("main", 1, "other.txt"));
        commit(&p, "b", &["other.txt".into()]).unwrap();

        let (a, b) = (copy(&p, t.path()).unwrap(), copy(&p, t.path()).unwrap());
        fs::write(a.dir.join("ملف.txt"), "من أ\n").unwrap();
        fs::write(b.dir.join("ملف.txt"), "من ب\n").unwrap();
        assert_eq!(remove_copy(&p, &a.dir, &a.branch, false).unwrap_err(), "unmerged");
        merge(&p, &a.dir, &a.branch, "أ").unwrap();
        assert_eq!(fs::read_to_string(p.join("ملف.txt")).unwrap(), "من أ\n");
        assert_eq!(merge(&p, &b.dir, &b.branch, "ب").unwrap_err(), "conflict");
        assert_eq!(fs::read_to_string(p.join("ملف.txt")).unwrap(), "من أ\n");
        assert!(status(&p).unwrap().files.is_empty());
        remove_copy(&p, &a.dir, &a.branch, false).unwrap();
        assert_eq!(remove_copy(&p, &b.dir, &b.branch, false).unwrap_err(), "unmerged");
        remove_copy(&p, &b.dir, &b.branch, true).unwrap();
        assert!(!a.dir.exists() && !b.dir.exists());
    }
    #[test]
    fn compares_what_is_new_with_the_branch_and_with_one_commit() {
        let t = tempfile::tempdir().unwrap();
        let d = &t.path().join("مشروع قهوة");
        std::fs::create_dir(d).unwrap();
        let put = |f: &str, x: &str| std::fs::write(d.join(f), x).unwrap();
        init(d).unwrap();
        for (k, v) in [("user.name", "t"), ("user.email", "t@t"), ("core.autocrlf", "false")] { git(d, &["config", k, v]).unwrap(); }
        put("ملف.txt", "1\n2\n");
        assert_eq!(changes(d, "work").unwrap().len(), 1, "before the first commit");
        commit(d, "أول", &["ملف.txt".into()]).unwrap();
        switch(d, "x", true).unwrap();
        put("b.txt", "b\n");
        commit(d, "ثاني", &["b.txt".into()]).unwrap();
        put("ملف.txt", "1\r\n3\r\n");
        put("جديد.txt", "a\nb\n");
        let names = |s: &str| changes(d, s).unwrap().into_iter().map(|c| (c.path, c.kind)).collect::<Vec<_>>();
        assert_eq!(names("work"), [("جديد.txt".into(), "added"), ("ملف.txt".into(), "changed")]);
        assert_eq!(names("branch").len(), 3);
        let log = commits(d).unwrap();
        assert_eq!((log.len(), log[0].1.as_str()), (2, "ثاني"));
        assert_eq!(names(&log[0].0), [("b.txt".into(), "added")]);
        assert_eq!(names(&log[1].0), [("ملف.txt".into(), "added")]);
        assert_eq!(pair(d, "work", "ملف.txt").unwrap(), ("1\n2\n".into(), "1\n3\n".into()));
        assert_eq!(pair(d, &log[0].0, "b.txt").unwrap(), (String::new(), "b\n".into()));
        assert!(pair(d, "work", "../x").is_err() && changes(d, "--output=x").is_err() && changes(d, "HEAD").is_err());
    }
}
