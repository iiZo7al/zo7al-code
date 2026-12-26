//! skills.sh, the public directory of skills. Only names are asked for and only text comes back: nothing is
//! used until the person adds it, and adding goes the same way as a skill from GitHub.
use crate::{extras::{self, Skill}, util::{e2s, token, within, write_whole, Res}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path, sync::LazyLock, time::Duration};

#[derive(Serialize, Deserialize, Debug)]
pub struct Listed {
    pub name: String,
    #[serde(rename(deserialize = "skillId"))]
    pub slug: String,
    pub source: String,
    #[serde(default)]
    pub installs: u64,
    #[serde(default, rename(deserialize = "isOfficial"))]
    pub official: bool,
}
#[derive(Serialize)]
pub struct Page {
    pub skills: Vec<Listed>,
    pub more: bool,
    pub total: u64,
}
/// A downloaded skill, waiting for the person's yes.
#[derive(Serialize)]
pub struct Got {
    pub id: String,
    #[serde(flatten)]
    pub skill: Skill,
    pub text: String,
    pub paths: Vec<String>,
}
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Origin {
    pub source: String,
    pub slug: String,
    pub hash: String,
}

fn base() -> String {
    if crate::util::testing() {
        if let Ok(u) = std::env::var("Z7_SKILLS_FROM") {
            return u;
        }
    }
    "https://skills.sh".into()
}
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| reqwest::Client::builder().timeout(Duration::from_secs(20)).https_only(!crate::util::testing()).user_agent("Zo7al-Code").build().unwrap_or_default());
async fn get(path: &str, query: &[(&str, &str)]) -> Res<Option<Value>> {
    let r = HTTP.get(format!("{}/{path}", base())).query(query).send().await.map_err(|_| "skills-net")?;
    if r.status() == 404 {
        return Ok(None);
    }
    if !r.status().is_success() || r.content_length().is_some_and(|n| n > MOST) {
        return Err("skills-net".into());
    }
    r.json().await.map(Some).map_err(|_| "skills-net".into())
}
const MOST: u64 = 12 * 1024 * 1024;
fn part(s: &str) -> bool {
    !s.is_empty() && s.len() < 101 && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}
/// `owner/repo`. Skills kept on a company's own site are listed too, but only the site itself hands them out.
fn repo(source: &str) -> Option<(&str, &str)> {
    source.split_once('/').filter(|(o, r)| part(o) && part(r))
}
fn listed(v: &Value) -> Vec<Listed> {
    v["skills"].as_array().into_iter().flatten().filter_map(|s| serde_json::from_value::<Listed>(s.clone()).ok()).filter(|s| repo(&s.source).is_some() && part(&s.slug)).collect()
}

pub async fn top(page: u32) -> Res<Page> {
    let v = get(&format!("api/skills/all-time/{page}"), &[]).await?.unwrap_or_default();
    Ok(Page { skills: listed(&v), more: v["hasMore"] == true, total: v["total"].as_u64().unwrap_or(0) })
}
pub async fn search(q: &str) -> Res<Page> {
    let v = get("api/search", &[("q", q), ("limit", "60")]).await?.unwrap_or_default();
    let skills = listed(&v);
    Ok(Page { total: skills.len() as u64, skills, more: false })
}
/// What the three scanners skills.sh works with said about each skill.
pub async fn audit(source: &str, slug: &str) -> Res<BTreeMap<String, String>> {
    if repo(source).is_none() || !part(slug) {
        return Err("bad-source".into());
    }
    let v = get("tele/audit", &[("source", source), ("skills", slug)]).await?.unwrap_or_default();
    let ok = ["safe", "low", "medium", "high", "critical"];
    Ok(v[slug].as_object().into_iter().flatten().filter_map(|(k, a)| Some((k.clone(), a["risk"].as_str().filter(|r| ok.contains(r))?.to_owned()))).collect())
}
async fn files(source: &str, slug: &str) -> Res<Option<(Vec<(String, String)>, String)>> {
    let (o, r) = repo(source).ok_or("bad-source")?;
    if !part(slug) {
        return Err("bad-source".into());
    }
    let Some(v) = get(&format!("api/download/{o}/{r}/{slug}"), &[]).await? else { return Ok(None) };
    let list: Vec<(String, String)> = v["files"].as_array().into_iter().flatten().filter_map(|f| Some((f["path"].as_str()?.to_owned(), f["contents"].as_str()?.to_owned()))).collect();
    if list.len() > 600 || list.iter().map(|f| f.1.len() as u64).sum::<u64>() > MOST {
        return Err("too-big".into());
    }
    Ok(list.iter().any(|f| f.0 == "SKILL.md").then(|| (list, v["hash"].as_str().unwrap_or("").into())))
}
/// The folder name decides what the skill is called here, so it must be a plain one.
fn folder(slug: &str) -> String {
    slug.chars().map(|c| if c == '.' { '-' } else { c }).take(64).collect()
}
/// Writes the files into the waiting folder. One pointing outside it stops everything.
fn unpack(data: &Path, slug: &str, list: &[(String, String)], origin: &Origin) -> Res<String> {
    let id = token()[..12].to_owned();
    let top = data.join("incoming").join(&id);
    let dir = top.join(folder(slug));
    let put = || -> Res<()> {
        std::fs::create_dir_all(&dir).map_err(e2s)?;
        for (p, text) in list {
            if p.contains(':') || p.starts_with(['/', '\\']) {
                return Err("outside".into());
            }
            write_whole(&within(&dir, p)?, text.as_bytes()).map_err(e2s)?;
        }
        write_whole(&top.join("origin.json"), &serde_json::to_vec(origin).map_err(e2s)?).map_err(e2s)
    };
    put().inspect_err(|_| drop(std::fs::remove_dir_all(&top)))?;
    Ok(id)
}
fn show(data: &Path, id: String, name: &str) -> Res<Got> {
    let top = data.join("incoming").join(&id);
    let dir = extras::skill_folders(&top).into_iter().find(|d| d.file_name().is_some_and(|n| n == name)).ok_or("no-skills")?;
    let skill = extras::describe(&dir).ok_or("no-skills")?;
    let text = std::fs::read_to_string(dir.join("SKILL.md")).map_err(e2s)?.chars().take(60_000).collect();
    let mut paths: Vec<String> = walkdir::WalkDir::new(&dir).into_iter().flatten().filter(|e| e.file_type().is_file()).filter_map(|e| Some(e.path().strip_prefix(&dir).ok()?.to_string_lossy().replace('\\', "/"))).collect();
    paths.sort();
    Ok(Got { id, skill, text, paths })
}
/// Downloads one skill to look at. What skills.sh does not keep itself comes from its GitHub repository.
pub async fn fetch(data: &Path, source: &str, slug: &str) -> Res<Got> {
    let data = data.to_path_buf();
    if let Some((list, hash)) = files(source, slug).await? {
        let id = unpack(&data, slug, &list, &Origin { source: source.into(), slug: slug.into(), hash })?;
        return show(&data, id, &folder(slug));
    }
    let (source, slug) = (source.to_owned(), slug.to_owned());
    tokio::task::spawn_blocking(move || {
        let (id, found) = extras::skill_look(&data, &source)?;
        // the site names a skill after its title, which its folder does not always share
        let name = found.iter().find(|s| s.name == slug).or(if found.len() == 1 { found.first() } else { None }).map(|s| s.name.clone());
        let Some(name) = name else {
            let _ = std::fs::remove_dir_all(data.join("incoming").join(&id));
            return Err("no-skills".into());
        };
        show(&data, id, &name)
    })
    .await
    .map_err(e2s)?
}
/// Which of the skills added from the site have a newer copy there.
pub async fn newer(data: &Path) -> Res<Vec<(String, Origin)>> {
    let mine: Vec<(String, Origin)> = extras::origins(data).into_iter().filter(|(_, o)| !o.hash.is_empty()).collect();
    let mut out = vec![];
    for some in mine.chunks(6) {
        let got = futures_util::future::join_all(some.iter().map(|(_, o)| files(&o.source, &o.slug))).await;
        for ((name, o), g) in some.iter().zip(got) {
            if let Some((_, hash)) = g? {
                if !hash.is_empty() && hash != o.hash {
                    out.push((name.clone(), o.clone()));
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_the_list_and_drops_what_is_not_a_repository() {
        let v = serde_json::json!({ "skills": [{ "source": "a/b", "skillId": "x", "name": "X", "installs": 5, "isOfficial": true }, { "source": "open.example.com", "skillId": "y", "name": "Y" }, { "source": "a/..", "skillId": "z", "name": "Z" }, { "source": "a/b", "skillId": "../z", "name": "Z" }] });
        let l = listed(&v);
        assert_eq!((l.len(), l[0].slug.as_str(), l[0].installs, l[0].official), (1, "x", 5, true));
    }
    #[test]
    fn a_download_cannot_write_outside_its_folder() {
        let t = tempfile::tempdir().unwrap();
        let f = |p: &str| vec![("SKILL.md".to_owned(), "---\nname: x\ndescription: d\n---\nنص".to_owned()), (p.to_owned(), "1".to_owned())];
        for p in ["../evil.txt", "a/../../evil.txt", "C:/evil.txt", "/evil.txt", "\\evil.txt", "x:stream"] {
            assert!(unpack(t.path(), "x", &f(p), &Origin::default()).is_err(), "{p}");
        }
        assert_eq!(std::fs::read_dir(t.path().join("incoming")).unwrap().count(), 0);
        let o = Origin { source: "a/b".into(), slug: "x.y".into(), hash: "1".into() };
        let id = unpack(t.path(), "x.y", &f("scripts/run.py"), &o).unwrap();
        let g = show(t.path(), id.clone(), "x-y").unwrap();
        assert_eq!((g.skill.programs, g.paths.len(), g.skill.note.as_str()), (1, 2, "d"));
        extras::skill_add(t.path(), &id, &["x-y".into()]).unwrap();
        assert_eq!(extras::origins(t.path())["x-y"].source, "a/b");
        extras::skill_remove(t.path(), "x-y").unwrap();
        assert!(extras::origins(t.path()).is_empty());
    }
}
