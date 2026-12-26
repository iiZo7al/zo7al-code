//! Plugins in the Claude Code format: a folder that brings skills, commands, helpers and MCP servers together.
//! Only text and MCP entries are read from it. Its hooks are never run, and nothing is used until the person adds it.
use crate::{extras::{copy_dir, download, field, plain_name, skill_folders}, settings::{mcp_from, Helper, Installed, McpServer, Template}, util::{e2s, inside, Res}};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Serialize, Debug, Clone)]
pub struct Plugin {
    pub name: String,
    pub note: String,
    pub version: String,
    pub author: String,
    pub skills: Vec<String>,
    pub commands: Vec<Template>,
    pub agents: Vec<Helper>,
    pub mcp: Vec<McpServer>,
    /// It has hooks, which stay off here.
    pub hooks: bool,
    #[serde(skip)]
    pub skill_dirs: Vec<PathBuf>,
}

fn read_json(p: &Path) -> Value {
    std::fs::read(p).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default()
}
/// The usual folder plus any others the plugin names, as long as they are inside it.
fn places(dir: &Path, info: &Value, key: &str) -> Vec<PathBuf> {
    let named: Vec<&str> = match &info[key] {
        Value::String(s) => vec![s],
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    let mut all: Vec<PathBuf> = std::iter::once(key).chain(named).map(|n| dir.join(n.trim_start_matches("./"))).filter(|p| p.exists() && inside(dir, p)).collect();
    all.sort();
    all.dedup();
    all
}
pub fn texts(places: &[PathBuf]) -> Vec<(String, String)> {
    places
        .iter()
        .flat_map(|p| walkdir::WalkDir::new(p).max_depth(3).sort_by_file_name().into_iter().flatten())
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "md") && !e.file_name().eq_ignore_ascii_case("readme.md"))
        .filter_map(|e| Some((e.path().file_stem()?.to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).ok()?.replace("\r\n", "\n"))))
        .filter(|(n, _)| plain_name(n))
        .collect()
}
/// The text under the `---` header.
pub fn body(t: &str) -> String {
    t.strip_prefix("---\n").and_then(|r| r.split_once("\n---")).map_or(t, |(_, b)| b).trim().chars().take(40_000).collect()
}
/// Fills in the plugin's own folder. Other variables take their default or stay empty.
fn fill(s: &str, dir: &Path) -> String {
    static VAR: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"\$\{(\w+)(?::-([^}]*))?\}").unwrap());
    VAR.replace_all(s, |c: &regex::Captures| if &c[1] == "CLAUDE_PLUGIN_ROOT" { dir.to_string_lossy().into_owned() } else { c.get(2).map_or(String::new(), |d| d.as_str().into()) }).into_owned()
}
pub fn read(dir: &Path, called: Option<&str>) -> Option<Plugin> {
    let info = read_json(&dir.join(".claude-plugin/plugin.json"));
    let name = info["name"].as_str().or(called).map(str::to_owned).or_else(|| Some(dir.file_name()?.to_string_lossy().into_owned())).filter(|n| plain_name(n))?;
    let skill_dirs = places(dir, &info, "skills");
    let skills = skill_dirs.iter().flat_map(|d| skill_folders(d)).filter_map(|d| Some(d.file_name()?.to_string_lossy().into_owned())).collect();
    let commands = texts(&places(dir, &info, "commands")).into_iter().map(|(name, t)| Template { name, text: body(&t) }).filter(|c| !c.text.is_empty()).collect();
    let agents = texts(&places(dir, &info, "agents"))
        .into_iter()
        .map(|(name, t)| {
            let tools = field(&t, "tools:");
            Helper { name, note: field(&t, "description:").chars().take(600).collect(), text: body(&t), model: None, writes: tools.is_empty() || ["Edit", "Write", "Bash", "*"].iter().any(|x| tools.contains(x)) }
        })
        .collect();
    let mut servers = mcp_from(&read_json(&dir.join(".mcp.json")));
    match &info["mcpServers"] {
        Value::String(p) if inside(dir, &dir.join(p)) => servers.extend(mcp_from(&read_json(&dir.join(p)))),
        v @ Value::Object(_) => servers.extend(mcp_from(v)),
        _ => {}
    }
    for m in &mut servers {
        m.command.iter_mut().for_each(|c| *c = fill(c, dir));
        m.url = fill(&m.url, dir);
        m.env.values_mut().for_each(|v| *v = fill(v, dir));
    }
    servers.sort_by(|a, b| a.name.cmp(&b.name));
    servers.dedup_by(|a, b| a.name == b.name);
    let text = |v: &Value| v.as_str().unwrap_or("").chars().take(400).collect::<String>();
    let p = Plugin { name, note: text(&info["description"]), version: text(&info["version"]), author: text(if info["author"].is_object() { &info["author"]["name"] } else { &info["author"] }), skills, commands, agents, mcp: servers, hooks: dir.join("hooks").is_dir() || !info["hooks"].is_null(), skill_dirs };
    let empty = p.skills.is_empty() && p.commands.is_empty() && p.agents.is_empty() && p.mcp.is_empty();
    (!empty || info["name"].is_string()).then_some(p)
}
/// The plugins in a downloaded repository: those its marketplace file lists, or every folder that says it is one.
fn found(root: &Path) -> Vec<(PathBuf, Plugin)> {
    let market = read_json(&root.join(".claude-plugin/marketplace.json"));
    let mut all: Vec<(PathBuf, Plugin)> = market["plugins"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let d = root.join(p["source"].as_str()?.trim_start_matches("./"));
            let mut one = inside(root, &d).then(|| read(&d, p["name"].as_str())).flatten()?;
            if one.note.is_empty() {
                one.note = p["description"].as_str().unwrap_or("").chars().take(400).collect();
            }
            Some((d, one))
        })
        .collect();
    if all.is_empty() {
        let dirs = walkdir::WalkDir::new(root).max_depth(6).into_iter().filter_entry(|e| e.file_name() != ".git").flatten().filter(|e| e.file_name() == "plugin.json" && e.path().parent().is_some_and(|p| p.ends_with(".claude-plugin")));
        all = dirs.filter_map(|e| { let d = e.path().parent()?.parent()?.to_path_buf(); let p = read(&d, None)?; Some((d, p)) }).collect();
    }
    if all.is_empty() {
        all.extend(read(root, None).map(|p| (root.to_path_buf(), p)));
    }
    all.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    all.dedup_by(|a, b| a.1.name == b.1.name);
    all
}
/// Downloads a repository to look at. Nothing is used until `add`.
pub fn look(data: &Path, source: &str) -> Res<(String, Vec<Plugin>)> {
    let (id, start) = download(data, source)?;
    let list: Vec<Plugin> = found(&start).into_iter().map(|x| x.1).collect();
    if list.is_empty() {
        let _ = std::fs::remove_dir_all(data.join("incoming").join(&id));
        return Err("no-plugins".into());
    }
    Ok((id, list))
}
pub fn add(data: &Path, id: &str, inner: &str, names: &[String]) -> Res<Vec<String>> {
    if !plain_name(id) {
        return Err("bad name".into());
    }
    let top = data.join("incoming").join(id);
    let start = top.join(inner);
    if !inside(&top, &start) {
        return Err("bad name".into());
    }
    let mut done = vec![];
    for (d, p) in found(&start).into_iter().filter(|(_, p)| names.contains(&p.name)) {
        let to = data.join("plugins").join(&p.name);
        let _ = std::fs::remove_dir_all(&to);
        copy_dir(&d, &to)?;
        done.push(p.name);
    }
    let _ = std::fs::remove_dir_all(&top);
    Ok(done)
}
pub fn remove(data: &Path, name: &str) -> Res<()> {
    if !plain_name(name) {
        return Err("bad name".into());
    }
    match std::fs::remove_dir_all(data.join("plugins").join(name)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e2s(e)),
        _ => Ok(()),
    }
}
pub fn installed(data: &Path, list: &[Installed]) -> Vec<Plugin> {
    list.iter().filter(|p| plain_name(&p.name)).filter_map(|p| read(&data.join("plugins").join(&p.name), Some(&p.name))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn put(p: PathBuf, t: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    #[test]
    fn a_plugin_is_read_whole_and_added_only_when_chosen() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path().join("incoming/abc");
        put(r.join(".claude-plugin/marketplace.json"), r#"{"plugins":[{"name":"tea","source":"./plugins/tea","description":"makes tea"},{"name":"far","source":{"source":"github","repo":"a/b"}},{"name":"out","source":"../../.."}]}"#);
        let d = r.join("plugins/tea");
        put(d.join(".claude-plugin/plugin.json"), r#"{"name":"tea","version":"1.2.0","author":{"name":"زحل"}}"#);
        put(d.join("skills/brew/SKILL.md"), "---\nname: brew\ndescription: x\n---\nنص");
        put(d.join("commands/pour.md"), "---\r\ndescription: x\r\n---\r\nصب $ARGUMENTS");
        put(d.join("agents/taster.md"), "---\nname: taster\ndescription: tastes\ntools: Read, Grep\n---\nذق");
        put(d.join(".mcp.json"), r#"{"mcpServers":{"kettle":{"command":"node","args":["${CLAUDE_PLUGIN_ROOT}/k.mjs"],"env":{"A":"${NOPE:-7}"}}}}"#);
        put(d.join("hooks/hooks.json"), "{}");
        let list = found(&r);
        assert_eq!(list.len(), 1);
        let p = &list[0].1;
        assert_eq!((p.note.as_str(), p.version.as_str(), p.author.as_str(), p.hooks), ("makes tea", "1.2.0", "زحل", true));
        assert_eq!((p.skills[0].as_str(), p.commands[0].text.as_str()), ("brew", "صب $ARGUMENTS"));
        assert!(p.agents[0].text == "ذق" && !p.agents[0].writes);
        assert!(p.mcp[0].command[1].ends_with("k.mjs") && !p.mcp[0].command[1].contains('$') && p.mcp[0].env["A"] == "7");
        assert!(add(t.path(), "../x", "", &["tea".into()]).is_err() && add(t.path(), "abc", "../..", &["tea".into()]).is_err());
        assert_eq!(add(t.path(), "abc", "", &["tea".into()]).unwrap(), ["tea"]);
        let on = [Installed { name: "tea".into(), source: String::new(), on: true }];
        // the servers now start from the installed copy, not from the download that was looked at
        assert!(installed(t.path(), &on)[0].mcp[0].command[1].contains("plugins") && !installed(t.path(), &on)[0].mcp[0].command[1].contains("incoming"));
        assert!(remove(t.path(), "..").is_err());
        remove(t.path(), "tea").unwrap();
        assert!(installed(t.path(), &on).is_empty());
    }
    /// Needs the network: `cargo test --lib known_repositories -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn known_repositories_can_be_read() {
        let t = tempfile::tempdir().unwrap();
        let (_, skills) = crate::extras::skill_look(t.path(), "anthropics/skills").unwrap();
        assert!(skills.len() > 3);
        let (_, many) = look(t.path(), "anthropics/claude-plugins-official").unwrap();
        println!("{} skills, {} plugins", skills.len(), many.len());
        assert!(many.len() > 5);
        let (id, one) = look(t.path(), "https://github.com/obra/superpowers").unwrap();
        println!("{} {}: {} skills, {} commands, {} agents, {} servers", one[0].name, one[0].version, one[0].skills.len(), one[0].commands.len(), one[0].agents.len(), one[0].mcp.len());
        assert!(!one[0].skills.is_empty());
        assert_eq!(add(t.path(), &id, "", &[one[0].name.clone()]).unwrap(), [one[0].name.clone()]);
        let on = [Installed { name: one[0].name.clone(), source: String::new(), on: true }];
        assert_eq!(installed(t.path(), &on)[0].skills.len(), one[0].skills.len());
    }
}
