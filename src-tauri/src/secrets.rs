//! API keys, kept in the system's own password store. The window can set or clear them, never read them.
use crate::util::{e2s, Res};

const SERVICE: &str = "zo7al-code";

/// Service id and the environment name the engine reads its key from.
pub const KEYS: &[(&str, &str)] = &[
    ("anthropic", "ANTHROPIC_API_KEY"),
    ("openai", "OPENAI_API_KEY"),
    ("google", "GEMINI_API_KEY"),
    ("deepseek", "DEEPSEEK_API_KEY"),
    ("openrouter", "OPENROUTER_API_KEY"),
    ("xai", "XAI_API_KEY"),
    ("groq", "GROQ_API_KEY"),
    ("mistral", "MISTRAL_API_KEY"),
];

fn valid(id: &str) -> bool {
    KEYS.iter().any(|k| k.0 == id) || id.strip_prefix("custom-").is_some_and(|r| !r.is_empty() && r.len() < 40 && r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}
fn entry(id: &str) -> Res<keyring::Entry> {
    if !valid(id) {
        return Err("unknown service".into());
    }
    keyring::Entry::new(SERVICE, id).map_err(e2s)
}
pub fn get(id: &str) -> Option<String> {
    entry(id).ok()?.get_password().ok()
}
pub fn set(id: &str, value: &str) -> Res<()> {
    let (e, v) = (entry(id)?, value.trim());
    if !v.is_empty() {
        return e.set_password(v).map_err(e2s);
    }
    match e.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(x) => Err(e2s(x)),
    }
}
/// The key of a paired phone. Tests keep it in their own folder.
pub fn phone(data: &std::path::Path) -> Option<String> {
    if crate::util::testing() {
        return std::fs::read_to_string(data.join("phone.key")).ok();
    }
    keyring::Entry::new(SERVICE, "phone").ok()?.get_password().ok()
}
pub fn set_phone(data: &std::path::Path, key: Option<&str>) -> Res<()> {
    if crate::util::testing() {
        let f = data.join("phone.key");
        return key.map_or_else(|| { let _ = std::fs::remove_file(&f); Ok(()) }, |k| std::fs::write(&f, k).map_err(e2s));
    }
    let e = keyring::Entry::new(SERVICE, "phone").map_err(e2s)?;
    match key.map_or_else(|| e.delete_credential(), |k| e.set_password(k)) {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(x) => Err(e2s(x)),
    }
}
/// `custom-my-ai` is handed over as `Z7_KEY_MY_AI`.
pub fn env_name(id: &str) -> String {
    KEYS.iter().find(|k| k.0 == id).map_or_else(|| format!("Z7_KEY_{}", id.trim_start_matches("custom-").replace('-', "_").to_uppercase()), |k| k.1.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_key_is_saved_and_removed() {
        let id = "custom-z7-selftest";
        set(id, " abc ").unwrap();
        assert_eq!(get(id).as_deref(), Some("abc"));
        set(id, "").unwrap();
        assert_eq!(get(id), None);
        assert!(set("../x", "a").is_err());
        assert_eq!(env_name(id), "Z7_KEY_Z7_SELFTEST");
    }
}
