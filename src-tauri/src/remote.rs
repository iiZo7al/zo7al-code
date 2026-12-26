//! Follow and steer the work from a phone. Off until the person turns it on; turning it off throws the key away.
//!
//! The phone gets a key inside the QR code, in the part of the address that browsers never send. Every message both ways is
//! encrypted and signed with it, so others on the network can neither read nor give orders.
//!
//! Away from home the same sealed messages pass through a relay (Supabase Realtime, broadcast only: nothing is stored and no
//! database is asked). It sees sizes and times, and a channel name made from the key, never the key or the words.
use crate::{engine::{Core, Say}, modes::Mode, secrets, util::{e2s, now, testing, token, Res}};
use futures_util::{SinkExt, StreamExt};
use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::Sha256;
use std::{collections::HashMap, net::Ipv4Addr, sync::{Arc, Mutex}, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, sync::mpsc};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const PAGE: &str = include_str!("remote.html");
/// The key here is the public kind that every app of this sort carries: it opens the relay and nothing else.
const RELAY: &str = "wss://vvzmkfyimoyuynldsnut.supabase.co/realtime/v1/websocket?vsn=1.0.0&apikey=sb_publishable_gQu0GH-pSE62yLveWjsy1Q_ZUoN9j1a";
/// The relay takes 256 KB at a time.
const PIECE: usize = 120_000;
/// The same door every time, so a firewall is asked once and a saved address keeps working.
const PORT: u16 = 47820;

#[derive(Clone, Serialize)]
pub struct Link {
    pub urls: Vec<String>,
    /// Whether it also works away from this network.
    pub far: bool,
}
#[derive(Default)]
pub struct Remote(Mutex<Option<(Link, tauri::async_runtime::JoinHandle<()>)>>);

fn mac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any key length works");
    parts.iter().for_each(|p| m.update(p));
    m.finalize().into_bytes().into()
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn unhex(s: &str) -> Option<Vec<u8>> {
    (s.len() % 2 == 0 && s.is_ascii()).then(|| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect())?
}
/// HMAC-SHA256 in counter mode, then a signature over the result. `way` keeps an answer from passing as an order.
fn stream(key: &str, way: &str, nonce: &str, data: &[u8]) -> Vec<u8> {
    let k = mac(key.as_bytes(), &[b"enc", way.as_bytes()]);
    data.chunks(32).enumerate().flat_map(|(i, c)| { let pad = mac(&k, &[nonce.as_bytes(), &(i as u32).to_be_bytes()]); c.iter().zip(pad).map(|(a, b)| a ^ b).collect::<Vec<_>>() }).collect()
}
fn sign(key: &str, way: &str, nonce: &str, body: &str) -> [u8; 32] {
    mac(&mac(key.as_bytes(), &[b"mac", way.as_bytes()]), &[nonce.as_bytes(), b".", body.as_bytes()])
}
pub fn seal(key: &str, way: &str, v: &Value) -> Value {
    let nonce = token();
    let body = hex(&stream(key, way, &nonce, v.to_string().as_bytes()));
    json!({ "n": nonce, "b": body, "s": hex(&sign(key, way, &nonce, &body)) })
}
pub fn open(key: &str, way: &str, v: &Value) -> Option<(String, Value)> {
    let (n, b, s) = (v["n"].as_str()?, v["b"].as_str()?, unhex(v["s"].as_str()?)?);
    let good = sign(key, way, n, b);
    // compared in full, so timing says nothing about where it differs
    if s.len() != 32 || good.iter().zip(&s).fold(0, |d, (x, y)| d | (x ^ y)) != 0 {
        return None;
    }
    Some((n.into(), serde_json::from_slice(&stream(key, way, n, &unhex(b)?)).ok()?))
}

/// Addresses on home and office networks only.
fn addresses() -> Vec<Ipv4Addr> {
    if testing() {
        return vec![Ipv4Addr::LOCALHOST];
    }
    let mut all: Vec<Ipv4Addr> = if_addrs::get_if_addrs().unwrap_or_default().into_iter().filter_map(|i| match i.ip() { std::net::IpAddr::V4(a) if a.is_private() => Some(a), _ => None }).collect();
    all.sort_by_key(|a| (a.octets()[0] != 192, *a));
    all.dedup();
    all
}

/// What every message needs, whichever way it came.
struct Door {
    core: Arc<Core>,
    key: String,
    port: u16,
    /// Orders already carried out, and when. One copied from the air must not work a second time.
    used: Mutex<HashMap<String, u64>>,
}
const FRESH: u64 = 300_000;

impl Remote {
    pub async fn start(&self, core: Arc<Core>, far: bool) -> Res<Link> {
        self.close();
        let l = match TcpListener::bind(("0.0.0.0", PORT)).await {
            Ok(l) if !testing() => l,
            _ => TcpListener::bind(if testing() { "127.0.0.1:0" } else { "0.0.0.0:0" }).await.map_err(e2s)?,
        };
        let port = l.local_addr().map_err(e2s)?.port();
        let key = secrets::phone(&core.data).unwrap_or_else(|| {
            let k = token();
            // without a password store the pairing lasts until the app closes
            let _ = secrets::set_phone(&core.data, Some(&k));
            k
        });
        let link = Link { urls: addresses().iter().map(|a| format!("http://{a}:{port}/#{key}{}", if far { "~" } else { "" })).collect(), far };
        if link.urls.is_empty() {
            return Err("no-network".into());
        }
        let door = Arc::new(Door { core, key, port, used: Mutex::default() });
        let job = tauri::async_runtime::spawn(async move {
            let near = async {
                while let Ok((s, _)) = l.accept().await {
                    let d = door.clone();
                    tokio::spawn(async move { let _ = tokio::time::timeout(Duration::from_secs(30), one(s, d)).await; });
                }
            };
            let away = async {
                let mut wait = 3;
                while far {
                    let from = std::time::Instant::now();
                    let _ = relay(&door).await;
                    wait = if from.elapsed().as_secs() > 60 { 3 } else { (wait * 2).min(120) };
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                }
            };
            tokio::join!(near, away);
        });
        *self.0.lock().map_err(e2s)? = Some((link.clone(), job));
        Ok(link)
    }
    fn close(&self) {
        if let Some((_, j)) = self.0.lock().ok().and_then(|mut x| x.take()) {
            j.abort();
        }
    }
    /// Closes the door and forgets the key, so no paired phone gets in again.
    pub fn stop(&self, core: &Core) -> Res<()> {
        self.close();
        secrets::set_phone(&core.data, None)
    }
    pub fn link(&self) -> Option<Link> {
        self.0.lock().ok()?.as_ref().map(|x| x.0.clone())
    }
}

/// Opens a message, carries it out and seals the answer. `None` when it was not made with our key.
async fn handle(d: &Door, v: &Value) -> Option<(Value, Value)> {
    let (n, q) = open(&d.key, "up", v)?;
    let fresh = q["t"].as_u64().is_some_and(|t| t.abs_diff(now()) < FRESH);
    if fresh {
        let mut u = d.used.lock().ok()?;
        u.retain(|_, t| t.abs_diff(now()) < FRESH * 3);
        if u.insert(n.clone(), now()).is_some() {
            return None;
        }
    }
    let mut r = if fresh { act(d, &q).await.unwrap_or_else(|e| json!({ "error": e })) } else { json!({ "error": "clock" }) };
    // the answer names its question, so an old one cannot stand in for it
    r["re"] = json!(n);
    r["now"] = json!(now());
    Some((q, seal(&d.key, "down", &r)))
}

struct Watch { id: String, seen: String, until: u64 }

/// One stay at the relay: join the channel, answer what comes, and tell watching phones what changed.
async fn relay(d: &Arc<Door>) -> Res<()> {
    let topic = format!("realtime:z7-{}", hex(&mac(d.key.as_bytes(), &[b"topic"])));
    let (ws, _) = tokio::time::timeout(Duration::from_secs(20), connect_async(RELAY)).await.map_err(e2s)?.map_err(e2s)?;
    let (mut tx, mut rx) = ws.split();
    let (out, mut waiting) = mpsc::channel::<Value>(32);
    let mut n = 1u64;
    let mut say = |event: &str, topic: &str, payload: Value| {
        n += 1;
        Message::text(json!({ "topic": topic, "event": event, "payload": payload, "ref": n.to_string(), "join_ref": "1" }).to_string())
    };
    tx.send(say("phx_join", &topic, json!({ "config": { "broadcast": { "ack": false, "self": false }, "presence": { "enabled": false }, "private": false } }))).await.map_err(e2s)?;
    let watch: Arc<Mutex<HashMap<String, Watch>>> = Arc::default();
    let mut parts: HashMap<String, Vec<String>> = HashMap::new();
    let (mut beat, mut look) = (tokio::time::interval(Duration::from_secs(25)), tokio::time::interval(Duration::from_secs(2)));
    look.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut heard = std::time::Instant::now();
    loop {
        tokio::select! {
            _ = beat.tick() => {
                if heard.elapsed().as_secs() > 70 {
                    return Err("silent".into());
                }
                tx.send(say("heartbeat", "phoenix", json!({}))).await.map_err(e2s)?;
            }
            Some(v) = waiting.recv() => {
                let (id, text) = (token(), v.to_string());
                let all: Vec<&[u8]> = text.as_bytes().chunks(PIECE).collect();
                for (k, p) in all.iter().enumerate() {
                    // sealed text is plain ASCII, so it can be cut anywhere
                    let p = json!({ "i": id, "k": k, "of": all.len(), "d": String::from_utf8_lossy(p) });
                    tx.send(say("broadcast", &topic, json!({ "type": "broadcast", "event": "down", "payload": p }))).await.map_err(e2s)?;
                }
            }
            _ = look.tick() => {
                let list: Vec<(String, String, String)> = {
                    let mut w = watch.lock().map_err(e2s)?;
                    w.retain(|_, x| x.until > now());
                    w.iter().map(|(p, x)| (p.clone(), x.id.clone(), x.seen.clone())).collect()
                };
                for (phone, id, seen) in list {
                    let Ok(mut v) = view(d, &id).await else { continue };
                    if v["h"] == seen.as_str() {
                        continue;
                    }
                    if let Some(x) = watch.lock().map_err(e2s)?.get_mut(&phone).filter(|x| x.id == id) {
                        x.seen = v["h"].as_str().unwrap_or("").into();
                    }
                    v["to"] = json!(phone);
                    v["now"] = json!(now());
                    let _ = out.try_send(seal(&d.key, "down", &v));
                }
            }
            m = rx.next() => {
                let m = m.ok_or("closed")?.map_err(e2s)?;
                heard = std::time::Instant::now();
                let Ok(v) = serde_json::from_str::<Value>(m.to_text().unwrap_or("")) else { continue };
                match v["event"].as_str().unwrap_or("") {
                    "phx_close" | "phx_error" => return Err("closed".into()),
                    "phx_reply" if v["payload"]["status"] == "error" => return Err(v["payload"]["response"].to_string()),
                    "broadcast" if v["payload"]["event"] == "up" => {
                        let Some(text) = gather(&mut parts, &v["payload"]["payload"]) else { continue };
                        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
                        let (d, out, watch) = (d.clone(), out.clone(), watch.clone());
                        tokio::spawn(async move {
                            let Some((q, r)) = handle(&d, &v).await else { return };
                            if let (Some(phone), Ok(mut w)) = (q["p"].as_str().filter(|_| q["do"] == "look"), watch.lock()) {
                                if w.len() < 8 || w.contains_key(phone) {
                                    let seen = open(&d.key, "down", &r).and_then(|(_, r)| r["h"].as_str().map(str::to_owned)).unwrap_or_default();
                                    w.insert(phone.into(), Watch { id: q["id"].as_str().unwrap_or("").into(), seen, until: now() + 60_000 });
                                }
                            }
                            let _ = out.send(r).await;
                        });
                    }
                    _ => {}
                }
            }
        }
    }
}
/// Puts a message that came in pieces together again.
fn gather(parts: &mut HashMap<String, Vec<String>>, p: &Value) -> Option<String> {
    let (i, k, of, d) = (p["i"].as_str()?, p["k"].as_u64()? as usize, p["of"].as_u64()? as usize, p["d"].as_str()?);
    if of == 0 || of > 8 || k >= of || i.len() > 80 {
        return None;
    }
    if parts.len() > 16 {
        parts.clear();
    }
    let all = parts.entry(i.into()).or_insert_with(|| vec![String::new(); of]);
    *all.get_mut(k)? = d.into();
    if all.iter().any(String::is_empty) {
        return None;
    }
    parts.remove(i).map(|a| a.concat())
}

async fn one(mut s: TcpStream, d: Arc<Door>) -> Option<()> {
    let mut buf = Vec::new();
    let mut part = [0u8; 8192];
    let head = loop {
        let n = s.read(&mut part).await.ok().filter(|n| *n > 0)?;
        buf.extend_from_slice(&part[..n]);
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > 16_384 {
            return None;
        }
    };
    let text = String::from_utf8_lossy(&buf[..head]).into_owned();
    let (code, kind, body) = if text.starts_with("GET / ") {
        ("200 OK", "text/html; charset=utf-8", PAGE.to_owned())
    } else if text.starts_with("POST /api ") {
        let len = text.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).filter(|n| *n < 200_000)?;
        let mut b = buf[head + 4..].to_vec();
        while b.len() < len {
            let n = s.read(&mut part).await.ok().filter(|n| *n > 0)?;
            b.extend_from_slice(&part[..n]);
        }
        let v: Value = serde_json::from_slice(&b[..len]).ok()?;
        match handle(&d, &v).await {
            Some((_, r)) => ("200 OK", "application/json", r.to_string()),
            None => ("403 Forbidden", "application/json", "{}".into()),
        }
    } else {
        ("404 Not Found", "text/plain", String::new())
    };
    let head = format!("HTTP/1.1 {code}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\ncache-control: no-store\r\nreferrer-policy: no-referrer\r\nx-frame-options: DENY\r\nx-content-type-options: nosniff\r\nconnection: close\r\n\r\n", body.len());
    s.write_all(head.as_bytes()).await.ok()?;
    s.write_all(body.as_bytes()).await.ok()?;
    s.shutdown().await.ok()
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() > n { s.chars().take(n).chain(['…']).collect() } else { s.into() }
}
/// What a step is about, in one line: the file, the command or the words it looked for.
fn about(i: &Value, dir: &str) -> String {
    let s = ["path", "command", "pattern", "url", "query", "description", "id"].iter().find_map(|k| i[*k].as_str()).unwrap_or("");
    cut(s.strip_prefix(dir).unwrap_or(s).trim_start_matches(['/', '\\']), 160)
}

/// Everything a phone shows at once: the list, what waits for an answer, and the open chat. `h` changes when any of it does.
async fn view(d: &Door, id: &str) -> Res<Value> {
    let core = &d.core;
    let v = core.api("GET", "/api/session?limit=60&order=desc&parentID=null", None).await?;
    let running = core.running();
    let (mut r, dir) = {
        let b = core.book();
        let home = core.home();
        let chats: Vec<Value> = v["data"].as_array().into_iter().flatten().filter_map(|s| {
            let c = b.chats.get(s["id"].as_str()?).filter(|c| !c.archived)?;
            let project = if c.project == home { "" } else { c.project.rsplit(['\\', '/']).next().unwrap_or("") };
            Some(json!({ "id": s["id"], "title": s["title"], "project": project, "mode": c.mode, "at": s["time"]["updated"], "busy": running.iter().any(|r| s["id"] == r.as_str()) }))
        }).collect();
        let mut projects: Vec<_> = b.projects.iter().filter(|p| p.trusted && p.path != home).collect();
        projects.sort_by_key(|p| std::cmp::Reverse(p.opened));
        let projects: Vec<Value> = projects.iter().take(40).map(|p| json!({ "path": p.path, "name": if p.name.is_empty() { p.path.rsplit(['\\', '/']).next().unwrap_or("") } else { &p.name } })).collect();
        let dir = b.chats.get(id).map(|c| c.dir.clone());
        (json!({ "lang": b.settings.lang, "mode": b.settings.default_mode, "chats": chats, "projects": projects, "ask": core.waiting() }), dir)
    };
    if let Some(dir) = dir {
        let v = core.api("GET", &format!("/api/session/{id}/message?limit=40&order=desc"), None).await?;
        let mut left = 40_000usize;
        let mut out: Vec<Value> = v["data"].as_array().into_iter().flatten().filter_map(|m| {
            // newest first, so what does not fit is the oldest
            if left == 0 {
                return None;
            }
            let mut text = |t: &str| {
                let t = cut(t, left.min(12_000));
                left = left.saturating_sub(t.len());
                t
            };
            let parts: Vec<Value> = match m["type"].as_str()? {
                "user" => vec![json!({ "x": text(m["text"].as_str()?) })],
                "assistant" => m["content"].as_array()?.iter().filter_map(|p| match p["type"].as_str()? {
                    "text" => p["text"].as_str().filter(|t| !t.trim().is_empty()).map(|t| json!({ "x": text(t) })),
                    "tool" => Some(json!({ "n": p["name"], "a": about(&p["state"]["input"], &dir), "s": p["state"]["status"] })),
                    _ => None,
                }).chain(m["error"]["message"].as_str().map(|e| json!({ "e": cut(e, 400) }))).collect(),
                _ => return None,
            };
            (!parts.is_empty()).then(|| json!({ "me": m["type"] == "user", "parts": parts, "t": m["time"]["created"] }))
        }).collect();
        out.sort_by_key(|m| m["t"].as_u64());
        r["list"] = json!(out);
        r["forms"] = core.api("GET", &format!("/api/session/{id}/form"), None).await.map(|f| f["data"].clone()).unwrap_or_default();
    }
    r["id"] = json!(id);
    r["h"] = json!(&blake3::hash(r.to_string().as_bytes()).to_hex()[..16]);
    r["near"] = json!(addresses().iter().map(|a| format!("{a}:{}", d.port)).collect::<Vec<_>>());
    Ok(r)
}

/// The few things a phone may do. It cannot change settings, keys or files itself, nor turn on "skip everything".
async fn act(d: &Door, q: &Value) -> Res<Value> {
    let core = &d.core;
    let id = q["id"].as_str().unwrap_or("");
    let known = |id: &str| core.book().chats.contains_key(id);
    let mode = || serde_json::from_value::<Mode>(q["mode"].clone()).ok().filter(|m| *m != Mode::Bypass).ok_or("mode");
    let text = || q["text"].as_str().map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned).ok_or("empty");
    let say = |session: &str, text: String| core.send(Say { session: session.into(), text, files: vec![], skills: vec![], no_undo: false });
    match q["do"].as_str().unwrap_or("") {
        "look" => view(d, id).await.map(|v| if v["h"] == q["h"] { json!({ "same": true, "h": v["h"] }) } else { v }),
        "answer" => core.answer(id, q["yes"] == true, false, None).await.map(|_| json!({})),
        "send" if known(id) => say(id, text()?).await.map(|_| json!({})),
        "stop" if known(id) => core.stop(id).await.map(|_| json!({})),
        "mode" if known(id) => core.set_mode(id, mode()?).await.map(|_| json!({})),
        "new" => {
            let (mode, text) = (mode()?, text()?);
            let project = q["project"].as_str().filter(|p| !p.is_empty()).map_or_else(|| core.home(), str::to_owned);
            if project != core.home() && !core.book().project(&project).is_some_and(|p| p.trusted) {
                return Err("untrusted".into());
            }
            let model = core.book().settings.model.clone();
            let dir = core.dir_for(&project)?;
            let v = core.create(&project, &dir, None, mode, model).await?;
            let id = v["id"].as_str().ok_or("no session")?;
            say(id, text).await?;
            Ok(json!({ "id": id }))
        }
        "form" if known(id) => {
            let form = q["form"].as_str().filter(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).ok_or("unknown")?;
            let (how, path, body) = if q["answer"].is_object() { ("POST", format!("/api/session/{id}/form/{form}/reply"), Some(json!({ "answer": q["answer"] }))) } else { ("DELETE", format!("/api/session/{id}/form/{form}"), None) };
            core.api(how, &path, body).await.map(|_| json!({}))
        }
        _ => Err("unknown".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_right_key_and_direction_open_a_message() {
        let v = json!({ "do": "state", "نص": "سلام ".repeat(40) });
        let s = seal("k1", "up", &v);
        assert!(!s.to_string().contains("state"));
        assert_eq!(open("k1", "up", &s).unwrap().1, v);
        assert!(open("k2", "up", &s).is_none() && open("k1", "down", &s).is_none());
        let mut bad = s.clone();
        bad["b"] = json!(format!("00{}", &s["b"].as_str().unwrap()[2..]));
        assert!(open("k1", "up", &bad).is_none());
        let text = "أ".repeat(5) + &s.to_string();
        let mut parts = HashMap::new();
        let cuts = [&text[..10], &text[10..]];
        assert!(gather(&mut parts, &json!({ "i": "a", "k": 1, "of": 2, "d": cuts[1] })).is_none());
        assert_eq!(gather(&mut parts, &json!({ "i": "a", "k": 0, "of": 2, "d": cuts[0] })), Some(text.clone()));
        assert!(parts.is_empty() && gather(&mut parts, &json!({ "i": "a", "k": 0, "of": 99, "d": "x" })).is_none());
        // the page's own code is checked against this value in tests/ui
        assert_eq!(hex(&sign("k", "up", "n", "00")), hex(&mac(&mac(b"k", &[b"macup"]), &[b"n.00"])));
    }
}
