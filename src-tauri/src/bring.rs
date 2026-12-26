//! Brings over what the person set up in other coding apps on this computer: instructions, MCP servers,
//! commands, skills and helpers. The other app's files are only read. Values of keys never reach the window.
use crate::{extras::{copy_dir, field, plain_name, skill_folders}, plugins::{body, texts}, settings::{mcp_from, Helper, McpServer, Settings, Template}, util::Res};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct Found {
    pub id: String,
    pub app: &'static str,
    pub kind: &'static str,
    pub name: String,
    pub note: String,
    /// Names of the keys an MCP server carries, never their values.
    pub secrets: Vec<String>,
    /// Something with this name is here already.
    pub have: bool,
}
enum What {
    Rules(String),
    Mcp(McpServer),
    Command(Template),
    Skill(PathBuf),
    Agent(Helper),
}
pub fn home() -> Option<PathBuf> {
    if crate::util::testing() {
        return std::env::var_os("Z7_BRING_FROM").map(PathBuf::from);
    }
    crate::util::home()
}
fn read(p: &Path) -> Option<String> {
    std::fs::metadata(p).ok().filter(|m| m.is_file() && m.len() < 8 * 1024 * 1024)?;
    std::fs::read_to_string(p).ok().map(|t| t.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}
fn json_of(p: &Path) -> Value {
    read(p).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
/// The other apps call the same things by other names.
fn servers(list: &Value) -> Vec<McpServer> {
    let mut all = serde_json::Map::new();
    for (name, s) in list.as_object().into_iter().flatten() {
        let mut s = s.clone();
        for (from, to) in [("serverUrl", "url"), ("httpUrl", "url"), ("http_headers", "headers"), ("environment", "env")] {
            if s[to].is_null() && !s[from].is_null() {
                s[to] = s[from].clone();
            }
        }
        // OpenCode writes the command and its words as one list
        if let Some(c) = s["command"].as_array().cloned() {
            s["args"] = json!(c.get(1..).unwrap_or_default());
            s["command"] = c.first().cloned().unwrap_or_default();
        }
        all.insert(name.clone(), s);
    }
    mcp_from(&json!({ "mcpServers": all })).into_iter().filter(|m| plain_name(&m.name) && (!m.url.is_empty() || !m.command.is_empty())).map(|mut m| { m.on = list[&m.name]["enabled"] != false && list[&m.name]["disabled"] != true; m }).collect()
}
fn scan(home: &Path) -> Vec<(&'static str, What)> {
    let mut out = vec![];
    let toml = |p: PathBuf| read(&p).and_then(|t| toml::from_str::<Value>(&t).ok()).unwrap_or_default();
    let (claude, codex, gemini, cursor, open) = (home.join(".claude"), home.join(".codex"), home.join(".gemini"), home.join(".cursor"), home.join(".config/opencode"));
    for (app, p) in [("Claude Code", claude.join("CLAUDE.md")), ("Codex", codex.join("AGENTS.md")), ("Gemini", gemini.join("GEMINI.md")), ("OpenCode", open.join("AGENTS.md"))] {
        if let Some(t) = read(&p).map(|t| t.trim().chars().take(20_000).collect::<String>()).filter(|t| !t.is_empty()) {
            out.push((app, What::Rules(t)));
        }
    }
    for (app, v) in [
        ("Claude Code", json_of(&home.join(".claude.json"))["mcpServers"].clone()),
        ("Claude", json_of(&home.join("AppData/Roaming/Claude/claude_desktop_config.json"))["mcpServers"].clone()),
        ("Codex", toml(codex.join("config.toml"))["mcp_servers"].clone()),
        ("Gemini", json_of(&gemini.join("settings.json"))["mcpServers"].clone()),
        ("Antigravity", json_of(&gemini.join("antigravity/mcp_config.json"))["mcpServers"].clone()),
        ("Antigravity", json_of(&gemini.join("config/mcp_config.json"))["mcpServers"].clone()),
        ("Cursor", json_of(&cursor.join("mcp.json"))["mcpServers"].clone()),
        ("OpenCode", json_of(&open.join("opencode.json"))["mcp"].clone()),
    ] {
        out.extend(servers(&v).into_iter().map(|m| (app, What::Mcp(m))));
    }
    for (app, d) in [("Claude Code", claude.join("commands")), ("Codex", codex.join("prompts")), ("Cursor", cursor.join("commands")), ("OpenCode", open.join("commands"))] {
        out.extend(texts(&[d]).into_iter().map(|(name, t)| Template { name, text: body(&t) }).filter(|c| !c.text.is_empty()).map(|c| (app, What::Command(c))));
    }
    for (app, d) in [("Claude Code", claude.join("agents")), ("Cursor", cursor.join("agents"))] {
        out.extend(texts(&[d]).into_iter().map(|(name, t)| {
            let tools = field(&t, "tools:");
            Helper { name: name.to_lowercase(), note: field(&t, "description:").chars().take(600).collect(), text: body(&t), model: None, writes: tools.is_empty() || ["Edit", "Write", "Bash", "*"].iter().any(|x| tools.contains(x)) }
        }).filter(|h| !h.text.is_empty()).map(|h| (app, What::Agent(h))));
    }
    for (app, d) in [("Claude Code", claude.join("skills")), ("Codex", codex.join("skills")), ("Cursor", cursor.join("skills")), ("Gemini", gemini.join("skills")), ("Agents", home.join(".agents/skills"))] {
        // an app's own built-in skills live in a hidden folder
        out.extend(skill_folders(&d).into_iter().filter(|p| !p.strip_prefix(&d).is_ok_and(|r| r.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')))).filter(|p| p.file_name().is_some_and(|n| plain_name(&n.to_string_lossy()))).map(|p| (app, What::Skill(p))));
    }
    out
}
fn card(app: &'static str, w: &What, s: &Settings, data: &Path) -> Found {
    let cut = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(220).collect::<String>();
    let (kind, name, note, secrets, have) = match w {
        What::Rules(t) => ("rules", String::new(), cut(t), vec![], s.instructions.contains(t.as_str())),
        What::Mcp(m) => ("mcp", m.name.clone(), cut(&if m.url.is_empty() { m.command.join(" ") } else { m.url.clone() }), m.env.keys().cloned().collect(), s.mcp.iter().any(|x| x.name == m.name)),
        What::Command(c) => ("command", c.name.clone(), cut(&c.text), vec![], s.commands.iter().any(|x| x.name == c.name)),
        What::Agent(h) => ("agent", h.name.clone(), cut(&h.note), vec![], s.helpers.iter().any(|x| x.name == h.name)),
        What::Skill(p) => {
            let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let have = data.join("skills").join(&name).exists();
            ("skill", name, cut(&field(&read(&p.join("SKILL.md")).unwrap_or_default(), "description:")), vec![], have)
        }
    };
    Found { id: format!("{app}/{kind}/{name}"), app, kind, name, note, secrets, have }
}
/// The same thing set up in two apps is offered once.
fn unique(home: &Path, s: &Settings, data: &Path) -> Vec<(Found, What)> {
    let mut seen = std::collections::HashSet::new();
    scan(home).into_iter().map(|(app, w)| (card(app, &w, s, data), w)).filter(|(f, _)| seen.insert(if f.kind == "rules" { f.id.clone() } else { format!("{}/{}", f.kind, f.name) })).collect()
}
pub fn look(home: &Path, s: &Settings, data: &Path) -> Vec<Found> {
    unique(home, s, data).into_iter().map(|x| x.0).collect()
}
pub fn add(home: &Path, s: &mut Settings, data: &Path, ids: &[String]) -> Res<usize> {
    let mut n = 0;
    for (f, w) in unique(home, s, data).into_iter().filter(|(f, _)| ids.contains(&f.id) && !f.have) {
        match w {
            What::Rules(t) => s.instructions = format!("{}\n\n{t}", s.instructions.trim()).trim().chars().take(40_000).collect(),
            What::Mcp(m) => s.mcp.push(m),
            What::Command(c) => s.commands.push(c),
            What::Agent(h) => s.helpers.push(h),
            What::Skill(p) => copy_dir(&p, &data.join("skills").join(&f.name))?,
        }
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brings_everything_once_and_shows_no_key() {
        let (h, d) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let put = |p: &str, t: &str| { let f = h.path().join(p); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, t).unwrap(); };
        put(".claude/CLAUDE.md", "رد بالعربي");
        put(".claude.json", r#"{"mcpServers":{"docs":{"type":"http","url":"https://d.example/mcp"},"bad name!":{"command":"x"}}}"#);
        put(".codex/config.toml", "model = \"x\"\n[mcp_servers.shop]\ncommand = \"npx\"\nargs = [\"-y\", \"shop\"]\nenabled = false\n[mcp_servers.shop.env]\nSHOP_KEY = \"s3cret\"\n[mcp_servers.docs]\nurl = \"https://other\"\n");
        put(".claude/commands/ship.md", "---\ndescription: d\n---\nارفع $ARGUMENTS");
        put(".claude/agents/Tester.md", "---\nname: tester\ndescription: يختبر\ntools: Read\n---\nاختبر");
        put(".claude/skills/brew/SKILL.md", "---\nname: brew\ndescription: قهوة\n---\nx");
        put(".codex/skills/.system/hidden/SKILL.md", "---\nname: hidden\n---\nx");
        let mut s = Settings::default();
        let l = look(h.path(), &s, d.path());
        let mut names: Vec<_> = l.iter().map(|f| f.id.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Claude Code/agent/tester", "Claude Code/command/ship", "Claude Code/mcp/docs", "Claude Code/rules/", "Claude Code/skill/brew", "Codex/mcp/shop"]);
        assert!(!serde_json::to_string(&l).unwrap().contains("s3cret"));
        let ids: Vec<String> = l.iter().map(|f| f.id.clone()).collect();
        assert_eq!(add(h.path(), &mut s, d.path(), &ids).unwrap(), 6);
        let shop = s.mcp.iter().find(|m| m.name == "shop").unwrap();
        assert_eq!((shop.command.join(" ").as_str(), shop.env["SHOP_KEY"].as_str(), shop.on), ("npx -y shop", "s3cret", false));
        assert_eq!((s.commands[0].text.as_str(), s.helpers[0].writes, s.instructions.as_str()), ("ارفع $ARGUMENTS", false, "رد بالعربي"));
        assert!(d.path().join("skills/brew/SKILL.md").is_file());
        assert_eq!(add(h.path(), &mut s, d.path(), &ids).unwrap(), 0, "a second time brings nothing twice");
    }
}
