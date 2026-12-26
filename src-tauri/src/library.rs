//! What the search box and the library are made of: every chat read once, kept in memory, and read again only when it changes.
use crate::{engine::Core, util::{e2s, inside, now, within, write_whole, Res}};
use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::StreamExt;
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::{collections::{BTreeMap, HashMap, HashSet}, path::{Path, PathBuf}, sync::{Arc, LazyLock}, time::UNIX_EPOCH};

const MAX: u64 = 10 * 1024 * 1024;

struct Line {
    message: String,
    time: u64,
    text: String,
    plain: String,
}
struct Bit {
    message: String,
    time: u64,
    at: usize,
    name: String,
    mime: String,
}
#[derive(Default)]
struct Digest {
    lines: Vec<Line>,
    attached: Vec<Bit>,
    /// Pages and drawings the model wrote in a reply.
    pages: Vec<Bit>,
    written: Vec<(String, u64, String)>,
}
struct Known {
    title: String,
    time: u64,
    digest: Arc<Digest>,
}
#[derive(Default)]
pub struct Library(tokio::sync::Mutex<HashMap<String, Known>>);

#[derive(Serialize, Debug)]
pub struct Hit {
    session: String,
    /// Empty when the chat's own title is what matched.
    message: String,
    title: String,
    project: String,
    time: u64,
    /// The words around the match, in pieces: the text and whether it is the match itself.
    parts: Vec<(String, bool)>,
}
#[derive(Serialize, Debug, Clone)]
pub struct Item {
    id: String,
    kind: &'static str,
    name: String,
    mime: String,
    time: u64,
    session: String,
    message: String,
    project: String,
    /// Set for a file on the disk: the folder it is in and its path there.
    dir: String,
    path: String,
}
#[derive(Serialize)]
pub struct Content {
    name: String,
    mime: String,
    data: String,
}

/// Letters that people type in more than one way count as the same one.
fn same(c: char) -> Option<char> {
    match c {
        '\u{64b}'..='\u{652}' | '\u{670}' | '\u{640}' => None,
        'أ' | 'إ' | 'آ' | 'ٱ' => Some('ا'),
        'ة' => Some('ه'),
        'ى' => Some('ي'),
        _ => c.to_lowercase().next(),
    }
}
pub fn plain(s: &str) -> String {
    s.chars().filter_map(same).collect()
}
/// The part of `text` around the first match, with every match marked.
fn around(text: &str, words: &[String]) -> Vec<(String, bool)> {
    let real: Vec<char> = text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).collect();
    let (mut flat, mut from) = (vec![], vec![]);
    for (i, c) in real.iter().enumerate() {
        if let Some(c) = same(*c) {
            flat.push(c);
            from.push(i);
        }
    }
    let mut on = vec![false; real.len()];
    let mut first = usize::MAX;
    for w in words {
        let w: Vec<char> = w.chars().collect();
        for i in 0..(flat.len() + 1).saturating_sub(w.len()) {
            if flat[i..i + w.len()] == w[..] {
                let end = from[i + w.len() - 1];
                on[from[i]..=end].fill(true);
                first = first.min(from[i]);
            }
        }
    }
    let first = if first == usize::MAX { 0 } else { first };
    let mut start = first.saturating_sub(40);
    // begin at a word
    while start > 0 && start < first && real[start - 1] != ' ' {
        start += 1;
    }
    let end = (start + 180).min(real.len());
    let mut out: Vec<(String, bool)> = vec![];
    if start > 0 {
        out.push(("… ".into(), false));
    }
    for i in start..end {
        match out.last_mut() {
            Some((s, m)) if *m == on[i] => s.push(real[i]),
            _ => out.push((real[i].into(), on[i])),
        }
    }
    if end < real.len() {
        out.push((" …".into(), false));
    }
    out
}

static PAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?ms)^[ \t]*```(html|svg)[^\n]*\n(.*?)^[ \t]*```").unwrap());
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>|<h1[^>]*>([^<]+)</h1>").unwrap());

fn said(m: &Value) -> String {
    if m["type"] == "user" {
        return m["text"].as_str().unwrap_or("").into();
    }
    m["content"].as_array().into_iter().flatten().filter(|p| p["type"] == "text").filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n\n")
}
fn digest(messages: &[Value]) -> Digest {
    let mut d = Digest::default();
    for m in messages {
        let (id, time) = (m["id"].as_str().unwrap_or("").to_owned(), m["time"]["created"].as_u64().unwrap_or(0));
        if !["user", "assistant"].contains(&m["type"].as_str().unwrap_or("")) {
            continue;
        }
        let text = said(m);
        for (at, f) in m["files"].as_array().into_iter().flatten().enumerate() {
            d.attached.push(Bit { message: id.clone(), time, at, name: f["name"].as_str().unwrap_or("").into(), mime: f["mime"].as_str().unwrap_or("").into() });
        }
        if m["type"] == "assistant" {
            for (at, c) in PAGE.captures_iter(&text).enumerate() {
                let title = TITLE.captures(&c[2]).and_then(|t| t.get(1).or(t.get(2))).map(|t| t.as_str().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
                d.pages.push(Bit { message: id.clone(), time, at, name: title.chars().take(80).collect(), mime: if &c[1] == "svg" { "image/svg+xml" } else { "text/html" }.into() });
            }
            for p in m["content"].as_array().into_iter().flatten().filter(|p| p["type"] == "tool" && p["name"] == "write" && p["state"]["status"] == "completed") {
                if let Some(path) = p["state"]["input"]["path"].as_str() {
                    d.written.push((path.into(), time, id.clone()));
                }
            }
        }
        if !text.trim().is_empty() {
            d.lines.push(Line { message: id, time, plain: plain(&text), text });
        }
    }
    d
}
/// Every page of a list the engine gives in pages.
async fn all(core: &Core, path: &str) -> Res<Vec<Value>> {
    let (mut out, mut at) = (vec![], format!("{path}{}limit=200&order=desc", if path.contains('?') { "&" } else { "?" }));
    for _ in 0..50 {
        let mut v = core.call("GET", &at, None).await?;
        let next = v["cursor"]["next"].as_str().map(crate::engine::enc);
        let Value::Array(list) = v["data"].take() else { break };
        let done = list.len() < 200;
        out.extend(list);
        match next {
            Some(n) if !done => at = format!("{path}{}limit=200&cursor={n}", if path.contains('?') { "&" } else { "?" }),
            _ => break,
        }
    }
    Ok(out)
}
fn mime(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        "html" | "htm" => "text/html",
        "pdf" => "application/pdf",
        _ => "text/plain",
    }
}
fn kind(mime: &str) -> &'static str {
    match mime {
        "text/html" => "page",
        m if m.starts_with("image/") => "image",
        _ => "file",
    }
}
fn changed(p: &Path) -> u64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64)
}

impl Library {
    async fn read(&self, core: &Core) -> Res<tokio::sync::MutexGuard<'_, HashMap<String, Known>>> {
        let mut known = self.0.lock().await;
        let list = all(core, "/api/session?parentID=null").await?;
        let (mine, working): (HashSet<String>, _) = (core.book().chats.keys().cloned().collect(), core.running());
        known.retain(|id, _| mine.contains(id));
        let mut old = vec![];
        for s in &list {
            let Some(id) = s["id"].as_str().filter(|i| mine.contains(*i)) else { continue };
            let (title, time) = (s["title"].as_str().unwrap_or("").to_owned(), s["time"]["updated"].as_u64().or(s["time"]["created"].as_u64()).unwrap_or(0));
            match known.get_mut(id) {
                Some(k) if k.time == time && !working.iter().any(|w| w == id) => k.title = title,
                _ => old.push((id.to_owned(), title, time)),
            }
        }
        let fresh: Vec<_> = futures_util::stream::iter(old.into_iter().map(|(id, title, time)| async move {
            let m = all(core, &format!("/api/session/{id}/message")).await;
            (id, title, time, m)
        }))
        .buffer_unordered(6)
        .collect()
        .await;
        for (id, title, time, m) in fresh {
            // one chat that cannot be read must not hide the others; it is tried again next time
            if let Ok(m) = m {
                known.insert(id, Known { title, time, digest: Arc::new(digest(&m)) });
            }
        }
        Ok(known)
    }
    pub async fn search(&self, core: &Core, q: &str) -> Res<Vec<Hit>> {
        let words: Vec<String> = plain(q).split_whitespace().map(str::to_owned).collect();
        if words.is_empty() {
            return Ok(vec![]);
        }
        let known = self.read(core).await?;
        let chats = core.book().chats.clone();
        let has = |s: &str| words.iter().all(|w| s.contains(w.as_str()));
        let (mut titles, mut lines) = (vec![], vec![]);
        for (id, k) in known.iter() {
            let Some(c) = chats.get(id) else { continue };
            let hit = |message: &str, time, text: &str| Hit { session: id.clone(), message: message.into(), title: k.title.clone(), project: c.project.clone(), time, parts: around(text, &words) };
            if has(&plain(&k.title)) {
                titles.push(hit("", k.time, &k.title));
            }
            let mut found: Vec<&Line> = k.digest.lines.iter().filter(|l| has(&l.plain)).collect();
            found.sort_by_key(|l| std::cmp::Reverse(l.time));
            lines.extend(found.into_iter().take(3).map(|l| hit(&l.message, l.time, &l.text)));
        }
        for l in [&mut titles, &mut lines] {
            l.sort_by_key(|h| std::cmp::Reverse(h.time));
        }
        titles.truncate(20);
        titles.extend(lines);
        titles.truncate(60);
        Ok(titles)
    }
    pub async fn items(&self, core: &Core) -> Res<Vec<Item>> {
        let known = self.read(core).await?;
        let chats = core.book().chats.clone();
        let mut out = vec![];
        let mut disk: BTreeMap<String, Item> = BTreeMap::new();
        let mut keep = |i: Item, whole: &Path| {
            let key = whole.to_string_lossy().to_lowercase();
            if whole.is_file() && disk.get(&key).is_none_or(|o| o.time < i.time) {
                disk.insert(key, i);
            }
        };
        for (id, k) in known.iter() {
            let Some(c) = chats.get(id) else { continue };
            let item = |from: &str, b: &Bit| Item { id: format!("{from}:{id}:{}:{}", b.message, b.at), kind: if from == "page" { "page" } else { kind(&b.mime) }, name: b.name.clone(), mime: b.mime.clone(), time: b.time, session: id.clone(), message: b.message.clone(), project: c.project.clone(), dir: String::new(), path: String::new() };
            out.extend(k.digest.attached.iter().map(|b| item("chat", b)));
            out.extend(k.digest.pages.iter().map(|b| item("page", b)));
            let dir = Path::new(&c.dir);
            if !dir.is_dir() {
                continue;
            }
            let mut file = |rel: String, time: u64, message: &str| {
                let name = rel.rsplit('/').next().unwrap_or("").to_owned();
                let m = mime(&name);
                keep(Item { id: format!("disk:{id}:{rel}"), kind: kind(m), name, mime: m.into(), time, session: id.clone(), message: message.into(), project: c.project.clone(), dir: c.dir.clone(), path: rel.clone() }, &dir.join(&rel));
            };
            for (path, time, message) in &k.digest.written {
                let whole = dir.join(path);
                if let (true, Ok(rel)) = (inside(dir, &whole), whole.strip_prefix(dir)) {
                    file(rel.to_string_lossy().replace('\\', "/"), *time, message);
                }
            }
            // what a command made, such as a picture or a report
            for p in core.store(&c.dir).for_session(id).iter().filter(|p| !p.undone) {
                for x in p.changes.iter().filter(|x| x.kind == "added" && !p.rejected.contains(&x.path)) {
                    file(x.path.clone(), p.time, &p.message);
                }
            }
        }
        out.extend(disk.into_values());
        for e in std::fs::read_dir(core.data.join("library")).into_iter().flatten().flatten().filter(|e| e.path().is_file()) {
            let name = e.file_name().to_string_lossy().into_owned();
            let m = mime(&name);
            out.push(Item { id: format!("mine:{name}"), kind: kind(m), mime: m.into(), time: changed(&e.path()), name, session: String::new(), message: String::new(), project: String::new(), dir: String::new(), path: String::new() });
        }
        out.sort_by_key(|i| std::cmp::Reverse(i.time));
        out.truncate(2000);
        Ok(out)
    }
}
fn mine(core: &Core, name: &str) -> Res<PathBuf> {
    if name.contains(['/', '\\', ':']) {
        return Err("bad name".into());
    }
    within(&core.data.join("library"), name)
}
fn from_disk(p: &Path, name: &str) -> Res<Content> {
    if std::fs::metadata(p).map_err(|_| "gone")?.len() > MAX {
        return Err("too-big".into());
    }
    Ok(Content { name: name.into(), mime: mime(name).into(), data: STANDARD.encode(std::fs::read(p).map_err(e2s)?) })
}
/// What is in one thing of the library.
pub async fn content(core: &Core, id: &str) -> Res<Content> {
    let (from, rest) = id.split_once(':').ok_or("bad name")?;
    if from == "mine" {
        return from_disk(&mine(core, rest)?, rest);
    }
    let (session, rest) = rest.split_once(':').ok_or("bad name")?;
    let chat = core.book().chats.get(session).cloned().ok_or("unknown chat")?;
    if from == "disk" {
        return from_disk(&within(Path::new(&chat.dir), rest)?, rest.rsplit('/').next().unwrap_or(rest));
    }
    let (message, at) = rest.split_once(':').and_then(|(m, n)| Some((m, n.parse::<usize>().ok()?))).filter(|(m, _)| m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).ok_or("bad name")?;
    let m = core.call("GET", &format!("/api/session/{session}/message/{message}"), None).await?["data"].take();
    if from == "page" {
        let text = said(&m);
        let c = PAGE.captures_iter(&text).nth(at).ok_or("gone")?;
        return Ok(Content { name: if &c[1] == "svg" { "page.svg" } else { "page.html" }.into(), mime: if &c[1] == "svg" { "image/svg+xml" } else { "text/html" }.into(), data: STANDARD.encode(&c[2]) });
    }
    let f = &m["files"][at];
    let data = f["data"].as_str().ok_or("gone")?;
    Ok(Content { name: f["name"].as_str().unwrap_or("").into(), mime: f["mime"].as_str().unwrap_or("text/plain").into(), data: data.into() })
}
/// Keeps a file of the person's own, to use in any chat.
pub fn add(core: &Core, name: &str, data: &str) -> Res<()> {
    let bytes = STANDARD.decode(data).map_err(e2s)?;
    if bytes.len() as u64 > MAX {
        return Err("too-big".into());
    }
    let clean: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
    let clean = clean.trim().trim_end_matches('.');
    let (stem, ext) = clean.rsplit_once('.').map_or((clean, String::new()), |(s, e)| (s, format!(".{e}")));
    let stem = if stem.trim().is_empty() { "file" } else { stem };
    let dir = core.data.join("library");
    let to = std::iter::once(format!("{stem}{ext}")).chain((2..1000).map(|n| format!("{stem} ({n}){ext}"))).map(|n| dir.join(n)).find(|p| !p.exists()).unwrap_or_else(|| dir.join(format!("{}{ext}", now())));
    write_whole(&to, &bytes).map_err(e2s)
}
pub fn remove(core: &Core, id: &str) -> Res<()> {
    std::fs::remove_file(mine(core, id.strip_prefix("mine:").ok_or("bad name")?)?).map_err(e2s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_match_is_found_however_it_was_typed() {
        let text = "اليوم رتّبنا صفحة الطلبات الرئيسيّة في المتجر";
        let words = vec![plain("الرئيسيه"), plain("رتبنا")];
        assert!(words.iter().all(|w| plain(text).contains(w.as_str())));
        let marked: Vec<String> = around(text, &words).into_iter().filter(|p| p.1).map(|p| p.0).collect();
        assert_eq!(marked, ["رتّبنا", "الرئيسيّة"]);
        let long = format!("{} Needle {}", "word ".repeat(80), "tail ".repeat(80));
        let p = around(&long, &["needle".into()]);
        assert!(p[0].0.starts_with('…') && p.iter().any(|x| x.1 && x.0 == "Needle") && p.last().unwrap().0.ends_with('…'));
        // everything but the marks is the text as it was
        assert_eq!(around(text, &words).into_iter().map(|p| p.0).collect::<String>(), text);
    }
    #[test]
    fn a_chat_gives_its_words_files_and_pages() {
        let d = digest(&[
            json!({ "id": "msg_1", "type": "user", "text": "شوف", "time": { "created": 5 }, "files": [{ "name": "a.png", "mime": "image/png" }] }),
            json!({ "id": "msg_2", "type": "assistant", "time": { "created": 6 }, "content": [{ "type": "reasoning", "text": "سر" }, { "type": "text", "text": "تفضل\n```html\n<title>قائمة  القهوة</title>\n```\n```svg\n<svg/>\n```" }, { "type": "tool", "name": "write", "state": { "status": "completed", "input": { "path": "x.txt" } } }, { "type": "tool", "name": "write", "state": { "status": "error", "input": { "path": "no.txt" } } }] }),
            json!({ "id": "msg_3", "type": "system", "text": "داخلي" }),
        ]);
        assert_eq!((d.lines.len(), d.attached.len(), d.pages.len(), d.written.len()), (2, 1, 2, 1));
        assert_eq!((d.pages[0].name.as_str(), d.pages[1].at), ("قائمة القهوة", 1));
        assert!(!d.lines[1].text.contains("سر"));
    }
}
