//! The file list, the small editor, and a tiny web server for previewing plain HTML projects.
use crate::{checkpoints::SKIP, util::{e2s, inside, within, write_whole, Res}};
use serde::Serialize;
use std::{path::{Path, PathBuf}, time::UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Serialize)]
pub struct Node {
    name: String,
    path: String,
    dir: bool,
}
#[derive(Serialize)]
pub struct Doc {
    pub text: String,
    pub stamp: String,
    pub crlf: bool,
}

pub fn list(root: &Path, rel: &str) -> Res<Vec<Node>> {
    let at = within(root, rel)?;
    let mut v: Vec<Node> = std::fs::read_dir(&at)
        .map_err(e2s)?
        .flatten()
        .filter(|e| e.file_name() != ".git")
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Node { path: if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") }, dir: e.path().is_dir(), name }
        })
        .collect();
    v.sort_by_key(|n| (!n.dir, n.name.to_lowercase()));
    v.truncate(2000);
    Ok(v)
}
/// `dirs` adds folders to the answer, written with a slash at the end.
pub fn search(root: &Path, q: &str, dirs: bool) -> Vec<String> {
    let q = q.to_lowercase();
    let mut v: Vec<String> = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !(e.file_type().is_dir() && SKIP.iter().any(|s| e.file_name() == *s)))
        .flatten()
        .filter(|e| e.depth() > 0 && (e.file_type().is_file() || dirs && e.file_type().is_dir()))
        .take(50_000)
        .filter_map(|e| Some(e.path().strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/") + if e.file_type().is_dir() { "/" } else { "" }))
        .filter(|p| p.to_lowercase().contains(&q))
        .collect();
    // a match in the file's own name comes first, then the shortest path
    v.sort_by_key(|p| (!p.trim_end_matches('/').rsplit('/').next().unwrap_or("").to_lowercase().contains(&q), p.len()));
    v.truncate(40);
    v
}
#[derive(Serialize)]
pub struct Line {
    pub path: String,
    pub line: usize,
    pub text: String,
}
/// Lines holding these words, in text files of a normal size.
pub fn grep(root: &Path, q: &str) -> Vec<Line> {
    let q = q.to_lowercase();
    let mut out = vec![];
    if q.is_empty() {
        return out;
    }
    let all = walkdir::WalkDir::new(root).sort_by_file_name().into_iter().filter_entry(|e| e.depth() == 0 || !(e.file_type().is_dir() && SKIP.iter().any(|s| e.file_name() == *s)));
    for e in all.flatten().filter(|e| e.file_type().is_file() && e.metadata().is_ok_and(|m| m.len() < 1024 * 1024)).take(20_000) {
        let Some(text) = std::fs::read(e.path()).ok().filter(|b| !b.contains(&0)).and_then(|b| String::from_utf8(b).ok()) else { continue };
        let Ok(rel) = e.path().strip_prefix(root) else { continue };
        for (i, l) in text.lines().enumerate().filter(|(_, l)| l.to_lowercase().contains(&q)).take(20) {
            out.push(Line { path: rel.to_string_lossy().replace('\\', "/"), line: i + 1, text: l.trim().chars().take(200).collect() });
            if out.len() >= 200 {
                return out;
            }
        }
    }
    out
}
fn stamp(p: &Path) -> String {
    std::fs::metadata(p).ok().and_then(|m| Some(format!("{}-{}", m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos()))).unwrap_or_default()
}
pub fn read(root: &Path, rel: &str) -> Res<Doc> {
    let p = within(root, rel)?;
    if std::fs::metadata(&p).map_err(|_| "gone")?.len() > 3 * 1024 * 1024 {
        return Err("too-big".into());
    }
    let text = String::from_utf8(std::fs::read(&p).map_err(e2s)?).map_err(|_| "binary")?;
    if text.contains('\0') {
        return Err("binary".into());
    }
    Ok(Doc { crlf: text.contains("\r\n"), stamp: stamp(&p), text })
}
/// `seen` is the stamp from reading. A file changed since then is not written over.
pub fn write(root: &Path, rel: &str, text: &str, seen: &str, crlf: bool) -> Res<String> {
    let p = within(root, rel)?;
    if stamp(&p) != seen {
        return Err("changed-on-disk".into());
    }
    let text = text.replace("\r\n", "\n");
    write_whole(&p, if crlf { text.replace('\n', "\r\n") } else { text }.as_bytes()).map_err(e2s)?;
    Ok(stamp(&p))
}

fn kind(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "pdf" => "application/pdf",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "wasm" => "application/wasm",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
fn decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        out.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}
/// Serves a folder to this computer only. Hidden files such as `.env` are never served.
pub async fn serve(root: PathBuf) -> Res<u16> {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(e2s)?;
    let port = l.local_addr().map_err(e2s)?.port();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            let root = root.clone();
            tokio::spawn(async move {
                let (mut buf, mut n) = (vec![0u8; 16384], 0);
                while n < buf.len() && !buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                    match tokio::time::timeout(std::time::Duration::from_secs(5), s.read(&mut buf[n..])).await {
                        Ok(Ok(k)) if k > 0 => n += k,
                        _ => return,
                    }
                }
                let head = String::from_utf8_lossy(&buf[..n]).into_owned();
                // another site must not reach this server through its own name
                let host = head.lines().find_map(|h| h.to_lowercase().strip_prefix("host:").map(|v| v.trim().to_owned())).unwrap_or_default();
                let mut w = head.split_whitespace();
                let (get, path) = (w.next() == Some("GET"), decode(w.next().unwrap_or("/").split(['?', '#']).next().unwrap_or("/")));
                let rel = path.trim_matches('/').to_owned();
                let hidden = rel.split(['/', '\\']).any(|p| p.starts_with('.'));
                let mut file = root.join(&rel);
                if file.is_dir() {
                    file = file.join("index.html");
                }
                let ok = get && !hidden && (host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")) && inside(&root, &file);
                let body = if ok { tokio::fs::read(&file).await.ok() } else { None };
                let (code, body) = body.map_or(("404 Not Found", b"404".to_vec()), |b| ("200 OK", b));
                let _ = s.write_all(format!("HTTP/1.1 {code}\r\ncontent-type: {}\r\ncontent-length: {}\r\ncache-control: no-store\r\nx-content-type-options: nosniff\r\nconnection: close\r\n\r\n", kind(&file), body.len()).as_bytes()).await;
                let _ = s.write_all(&body).await;
                let _ = s.shutdown().await;
            });
        }
    });
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_keeps_line_endings_and_newer_changes() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("a.txt"), "1\r\n2").unwrap();
        let d = read(t.path(), "a.txt").unwrap();
        let s = write(t.path(), "a.txt", "1\n3", &d.stamp, d.crlf).unwrap();
        assert_eq!(std::fs::read(t.path().join("a.txt")).unwrap(), b"1\r\n3");
        std::fs::write(t.path().join("a.txt"), "someone else").unwrap();
        assert_eq!(write(t.path(), "a.txt", "x", &s, false).unwrap_err(), "changed-on-disk");
        assert!(read(t.path(), "../x").is_err());
    }
    #[tokio::test]
    async fn preview_serves_the_project_and_nothing_else() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("موقع");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("index.html"), "<h1>أهلًا").unwrap();
        std::fs::write(root.join("صفحة.html"), "2").unwrap();
        std::fs::write(root.join(".env"), "KEY").unwrap();
        std::fs::write(t.path().join("secret"), "KEY").unwrap();
        let port = serve(root).await.unwrap();
        let get = |p: String, h: Option<&'static str>| async move {
            let mut r = reqwest::Client::builder().no_proxy().build().unwrap().get(format!("http://127.0.0.1:{port}/{p}"));
            if let Some(h) = h { r = r.header("host", h); }
            let r = r.send().await.unwrap();
            (r.status().as_u16(), r.text().await.unwrap())
        };
        assert_eq!(get("".into(), None).await, (200, "<h1>أهلًا".into()));
        assert_eq!(get("صفحة.html".into(), None).await.0, 200);
        for p in [".env", "%2e%2e/secret", "..%5csecret", "x"] {
            assert_eq!(get(p.into(), None).await.0, 404, "{p}");
        }
        assert_eq!(get("".into(), Some("evil.com")).await.0, 404);
    }
}
