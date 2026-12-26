use crate::{modes::{Always, Mode}, util::{e2s, inside, write_whole, Res}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub lang: String,
    pub theme: String,
    pub default_mode: Mode,
    /// Only `allow_bypass` changes this, after a Windows confirmation.
    pub bypass_enabled: bool,
    /// Dollars per request. Zero means no limit.
    pub cost_cap: f64,
    pub notify: bool,
    pub free_models: bool,
    pub claude_skills: bool,
    pub model: Option<Value>,
    pub welcomed: bool,
    pub custom: Vec<Custom>,
    pub mcp: Vec<McpServer>,
    pub commands: Vec<Template>,
    /// What the person wants every chat to know.
    pub instructions: String,
    pub helpers: Vec<Helper>,
    pub hooks: Vec<Hook>,
    /// What was added from plugin repositories. The files are in the `plugins` folder.
    pub plugins: Vec<Installed>,
    /// Ideas for the next request after each reply. Costs a little, so it starts off.
    pub suggest: bool,
    /// Window text size in percent.
    pub scale: u32,
    /// Whether things move on screen.
    pub motion: bool,
    /// What a message sent during work does: "steer" joins it, "queue" waits for its end.
    pub during: String,
    /// "enter" or "ctrl": which key sends.
    pub send_key: String,
    /// How much of the work a chat shows: "normal", "full" or "clean".
    pub view: String,
    /// The way of answering, one of `style`.
    pub style: String,
    pub awake: bool,
    /// How chats are ordered in the list.
    pub order: String,
    /// Shortcuts the person changed.
    pub keys: BTreeMap<String, String>,
    /// Comparisons side by side, and without changes that are only spaces.
    pub split: bool,
    pub no_spaces: bool,
    /// Which phones may reach the app: "" none, "near" on this network, "far" from anywhere. Only `remote_start` changes it.
    pub phone: String,
}
/// Ways of answering, added to what the chat is told.
pub fn style(name: &str) -> Option<&'static str> {
    Some(match name {
        "brief" => "Answering style: be brief. Lead with the result, skip preambles and recaps, and use as few words as the answer needs.",
        "explain" => "Answering style: explain. Alongside the work, say why you chose each approach and point out patterns in this codebase worth knowing.",
        "learn" => "Answering style: teach. Work step by step, explain ideas simply, and when a small part is a good exercise, leave it marked TODO(human), say exactly what to write there, and wait for the person to try it.",
        "simple" => "Answering style: plain words. Write for someone who does not program: no jargon, or explain it in a few words when it cannot be avoided.",
        _ => return None,
    })
}
impl Default for Settings {
    fn default() -> Self {
        Self { lang: "ar".into(), theme: "dark".into(), default_mode: Mode::Ask, bypass_enabled: false, cost_cap: 5.0, notify: true, free_models: true, claude_skills: false, model: None, welcomed: false, custom: vec![], mcp: vec![], commands: vec![], instructions: String::new(), helpers: vec![], hooks: vec![], plugins: vec![], suggest: false, scale: 100, motion: true, during: "steer".into(), send_key: "enter".into(), view: "normal".into(), style: String::new(), awake: true, order: "updated".into(), keys: BTreeMap::new(), split: false, no_spaces: false, phone: String::new() }
    }
}
/// Any service that speaks the OpenAI format.
#[derive(Clone, Serialize, Deserialize)]
pub struct Custom {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub models: Vec<String>,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct McpServer {
    pub name: String,
    pub command: Vec<String>,
    pub url: String,
    pub env: BTreeMap<String, String>,
    pub on: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Installed {
    pub name: String,
    #[serde(default)]
    pub source: String,
    pub on: bool,
}
/// A subagent the person made: its own job, its own instructions and maybe its own model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Helper {
    pub name: String,
    pub note: String,
    pub text: String,
    #[serde(default)]
    pub model: Option<Value>,
    /// Whether it may ask to change files and run commands, or only read.
    #[serde(default)]
    pub writes: bool,
}
/// A command of the person's own, run when work starts, ends or waits.
#[derive(Clone, Serialize, Deserialize)]
pub struct Hook {
    pub event: String,
    pub command: String,
    pub on: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub path: String,
    #[serde(default)]
    pub trusted: bool,
    #[serde(default)]
    pub always: Vec<Always>,
    #[serde(default)]
    pub opened: u64,
    /// Other folders its chats may read without asking.
    #[serde(default)]
    pub folders: Vec<String>,
    /// What the person calls it here. The folder keeps its own name.
    #[serde(default)]
    pub name: String,
    /// What every chat of this project should know.
    #[serde(default)]
    pub instructions: String,
    /// Commands the person keeps as buttons.
    #[serde(default)]
    pub actions: Vec<Action>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Action {
    pub name: String,
    pub command: String,
    /// Also runs when a separate copy of the project is made.
    pub setup: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Chat {
    #[serde(default)]
    pub mode: Mode,
    /// The project this chat belongs to. Its folder differs when it works on a separate copy.
    pub project: String,
    pub dir: String,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub pin: bool,
    #[serde(default)]
    pub archived: bool,
    /// Chats that got the same request, to compare their answers.
    #[serde(default)]
    pub group: Option<String>,
    /// It finished while the person was elsewhere, or they marked it.
    #[serde(default)]
    pub unread: bool,
    /// Deleted when the person leaves it.
    #[serde(default)]
    pub temp: bool,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub settings: Settings,
    pub projects: Vec<Project>,
    pub chats: BTreeMap<String, Chat>,
    pub tasks: Vec<crate::tasks::Task>,
    #[serde(skip)]
    file: PathBuf,
}
impl Book {
    pub fn open(data: &Path) -> Self {
        let file = data.join("book.json");
        let mut b: Book = match std::fs::read(&file) {
            Ok(d) => serde_json::from_slice(&d).unwrap_or_else(|_| {
                // keep the unreadable file instead of writing over it
                let _ = std::fs::rename(&file, data.join(format!("book-broken-{}.json", crate::util::now())));
                Book::default()
            }),
            Err(_) => Book::default(),
        };
        b.file = file;
        b
    }
    pub fn save(&self) -> Res<()> {
        write_whole(&self.file, &serde_json::to_vec_pretty(self).map_err(e2s)?).map_err(e2s)
    }
    pub fn project(&self, path: &str) -> Option<&Project> {
        self.projects.iter().find(|p| p.path == path)
    }
    /// A folder the person opened, or a separate copy made for one of their chats.
    pub fn folder(&self, dir: &str) -> Res<PathBuf> {
        if self.project(dir).is_some() || self.chats.values().any(|c| c.dir == dir) {
            Ok(PathBuf::from(dir))
        } else {
            Err("unknown folder".into())
        }
    }
}

pub fn agents() -> Value {
    let m: Value = serde_json::from_str(include_str!("../../engine/modes.json")).expect("modes.json");
    json!({
        "z7-work": { "mode": "primary", "permissions": m["strict"] },
        "z7-plan": { "mode": "primary", "permissions": m["plan"], "system": "You are in plan mode. Read and research only. Do not change files or run commands. Finish with a clear plan in the person's language, listing the files to change and how to check the result, then stop and wait for approval." },
        "general": { "permissions": m["strict"] },
        "explore": { "permissions": m["plan"] },
        "build": { "disabled": true },
        "plan": { "disabled": true },
    })
}

/// The engine's own settings file, written fresh on every start.
pub fn engine_config(s: &Settings, data: &Path, secret_names: &[String], trusted: &[String]) -> Value {
    let mut providers = Map::new();
    for c in &s.custom {
        let models: Map<String, Value> = c.models.iter().map(|m| (m.clone(), json!({ "name": m }))).collect();
        let mut p = json!({ "name": c.name, "package": "@opencode/ai/providers/openai-compatible", "env": [crate::secrets::env_name(&c.id)], "settings": { "baseURL": c.url }, "models": models });
        if models.is_empty() {
            p["discovery"] = json!({ "format": "openai" });
        }
        providers.insert(c.id.clone(), p);
    }
    let on: Vec<Installed> = s.plugins.iter().filter(|p| p.on).cloned().collect();
    let plugins = crate::plugins::installed(data, &on);
    let mut servers = Map::new();
    // the person's own server wins over a plugin's with the same name
    for m in plugins.iter().flat_map(|p| &p.mcp).chain(&s.mcp).filter(|m| !m.name.is_empty()) {
        let v = if m.url.is_empty() {
            // an MCP program must not see the AI keys
            let mut env: Map<String, Value> = secret_names.iter().map(|k| (k.clone(), json!(""))).collect();
            env.insert("OPENCODE_PASSWORD".into(), json!(""));
            env.extend(m.env.iter().map(|(k, v)| (k.clone(), json!(v))));
            json!({ "type": "local", "command": m.command, "environment": env, "disabled": !m.on })
        } else {
            json!({ "type": "remote", "url": m.url, "headers": m.env, "disabled": !m.on })
        };
        servers.insert(m.name.clone(), v);
    }
    // skills are plain text, but a folder still has to be trusted before its text is used
    let mut skills = vec![data.join("skills")];
    skills.extend(trusted.iter().flat_map(|p| [".agents/skills", ".claude/skills", ".opencode/skills"].map(|d| Path::new(p).join(d))).filter(|d| d.is_dir()));
    skills.extend(plugins.iter().flat_map(|p| p.skill_dirs.clone()));
    let mut agents = agents_with(&skill_ids(&skills, s.claude_skills));
    for h in s.helpers.iter().chain(plugins.iter().flat_map(|p| &p.agents)) {
        // the built-in names hold the rules every chat depends on
        if h.name.is_empty() || agents.get(&h.name).is_some() {
            continue;
        }
        let mut a = json!({ "mode": "subagent", "description": h.note, "system": h.text, "permissions": agents[if h.writes { "general" } else { "explore" }]["permissions"] });
        if let Some(m) = h.model.as_ref().filter(|m| m["id"].is_string()) {
            a["model"] = json!({ "providerID": m["providerID"], "model": m["id"] });
        }
        agents[&h.name] = a;
    }
    let mut v = json!({
        "update": "disable", "share": "disabled", "snapshots": false, "formatter": false, "lsp": false, "automations": false,
        "default_agent": "z7-work", "agents": agents, "providers": providers, "mcp": { "servers": servers },
        "skills": skills,
    });
    if let Some(m) = s.model.as_ref().filter(|m| m["id"].is_string()) {
        v["model"] = json!({ "providerID": m["providerID"], "model": m["id"] });
    }
    v
}

/// Names of the skills in these folders. The engine also finds the ones in the person's own home folder and
/// ships some of its own, so everything not listed here is refused by rule.
fn skill_ids(folders: &[std::path::PathBuf], home: bool) -> Vec<String> {
    let mut all = folders.to_vec();
    if let (true, Some(h)) = (home, crate::util::home()) {
        all.extend([".agents/skills", ".claude/skills"].map(|d| Path::new(&h).join(d)));
    }
    let mut ids: Vec<String> = all
        .iter()
        .flat_map(|d| walkdir::WalkDir::new(d).max_depth(4).follow_links(true).into_iter().flatten())
        .filter(|e| e.file_name() == "SKILL.md")
        .filter_map(|e| Some(e.path().parent()?.file_name()?.to_string_lossy().into_owned()))
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

fn agents_with(skills: &[String]) -> Value {
    let mut all = agents();
    for a in all.as_object_mut().into_iter().flat_map(|m| m.values_mut()) {
        if let Some(rules) = a["permissions"].as_array_mut() {
            rules.retain(|r| r["action"] != "skill");
            rules.push(json!({ "action": "skill", "resource": "*", "effect": "deny" }));
            rules.extend(skills.iter().map(|s| json!({ "action": "skill", "resource": s, "effect": "allow" })));
        }
    }
    all
}

/// MCP servers a project suggests in `.mcp.json`. They are only shown; the person adds them.
pub fn suggested_mcp(dir: &Path) -> Vec<McpServer> {
    let v: Value = std::fs::read(dir.join(".mcp.json")).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default();
    mcp_from(&v)
}
/// Reads `mcpServers`, or the servers themselves when a file lists them without that name.
pub fn mcp_from(v: &Value) -> Vec<McpServer> {
    let list = if v["mcpServers"].is_object() { &v["mcpServers"] } else { v };
    list.as_object()
        .into_iter()
        .flatten()
        .filter(|(_, s)| s["command"].is_string() || s["url"].is_string())
        .map(|(name, s)| {
            let words = |v: &Value| v.as_array().into_iter().flatten().filter_map(|a| a.as_str().map(str::to_owned)).collect::<Vec<_>>();
            let env = s["env"].as_object().or(s["headers"].as_object()).into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect();
            McpServer { name: name.clone(), command: s["command"].as_str().map(|c| [vec![c.to_owned()], words(&s["args"])].concat()).unwrap_or_default(), url: s["url"].as_str().unwrap_or("").into(), env, on: true }
        })
        .collect()
}

/// What the project says about itself, passed on as plain text only.
pub fn memory(dir: &Path) -> Option<String> {
    ["AGENTS.md", "CLAUDE.md"].iter().map(|n| dir.join(n)).find(|p| p.is_file() && inside(dir, p)).and_then(|p| std::fs::read_to_string(p).ok()).filter(|t| !t.trim().is_empty()).map(|t| t.chars().take(60_000).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_broken_file_is_kept_aside() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("book.json"), "{oops").unwrap();
        let b = Book::open(t.path());
        assert_eq!(b.settings.lang, "ar");
        b.save().unwrap();
        assert_eq!(std::fs::read_dir(t.path()).unwrap().count(), 2);
        assert!(!Book::open(t.path()).settings.bypass_enabled);
    }
    #[test]
    fn engine_settings_hold_no_keys_and_no_loose_agent() {
        let s = Settings { custom: vec![Custom { id: "custom-a".into(), name: "A".into(), url: "http://x/v1".into(), models: vec![] }], mcp: vec![McpServer { name: "m".into(), command: vec!["x".into()], on: true, ..Default::default() }], ..Default::default() };
        let v = engine_config(&s, Path::new("d"), &["OPENAI_API_KEY".into()], &[]);
        assert_eq!(v["providers"]["custom-a"]["env"][0], "Z7_KEY_A");
        assert_eq!(v["mcp"]["servers"]["m"]["environment"]["OPENAI_API_KEY"], "");
        let h = |name: &str, writes| Helper { name: name.into(), note: "n".into(), text: "t".into(), model: None, writes };
        let v = engine_config(&Settings { helpers: vec![h("tester", true), h("reader", false), h("z7-work", true)], ..s }, Path::new("d"), &[], &[]);
        assert_eq!(v["agents"]["z7-work"]["mode"], "primary");
        assert_eq!(v["agents"]["reader"]["permissions"][0]["effect"], "deny");
        for a in ["z7-work", "z7-plan", "general", "explore", "tester", "reader"] {
            assert_eq!(v["agents"][a]["permissions"][0]["resource"], "*");
            assert_ne!(v["agents"][a]["permissions"][0]["effect"], "allow");
        }
    }
}
