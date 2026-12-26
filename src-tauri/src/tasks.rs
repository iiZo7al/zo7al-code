//! Work that starts by itself at a set time, while the app is open.
use crate::{engine::{Core, Say}, modes::Mode, util::{now, token, Res}};
use chrono::{Datelike, Days, Local, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{sync::Arc, time::Duration};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum When {
    Every { minutes: u64 },
    /// Minutes after midnight, on these days. Sunday is 0; no days means every day.
    Daily { at: u32, days: Vec<u32> },
    Once { at: u64 },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub project: String,
    pub text: String,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub model: Option<Value>,
    pub when: When,
    pub on: bool,
    #[serde(default)]
    pub next: u64,
    #[serde(default)]
    pub last: u64,
    #[serde(default)]
    pub chat: Option<String>,
    #[serde(default)]
    pub error: String,
}

pub fn next(w: &When, from: u64) -> Option<u64> {
    match w {
        When::Every { minutes } => Some(from + (*minutes).max(5) * 60_000),
        When::Once { at } => (*at > from).then_some(*at),
        When::Daily { at, days } => {
            let t = NaiveTime::from_hms_opt(at / 60, at % 60, 0)?;
            let day = Local.timestamp_millis_opt(from as i64).earliest()?.date_naive();
            // a clock change can skip the hour on one day, so the following days are tried too
            (0..15).filter_map(|n| day.checked_add_days(Days::new(n))).filter(|d| days.is_empty() || days.contains(&d.weekday().num_days_from_sunday())).find_map(|d| {
                let ms = d.and_time(t).and_local_timezone(Local).earliest()?.timestamp_millis() as u64;
                (ms > from).then_some(ms)
            })
        }
    }
}

impl Core {
    pub fn task_save(&self, mut t: Task) -> Res<Task> {
        if t.name.trim().is_empty() || t.text.trim().is_empty() {
            return Err("empty".into());
        }
        if t.mode == Mode::Bypass {
            t.mode = Mode::Ask;
        }
        let mut b = self.book();
        if b.project(&t.project).is_none() {
            return Err("unknown folder".into());
        }
        if t.id.is_empty() {
            t.id = token()[..12].into();
        }
        t.error.clear();
        t.next = next(&t.when, now()).unwrap_or(0);
        t.on = t.on && t.next > 0;
        b.tasks.retain(|x| x.id != t.id);
        b.tasks.push(t.clone());
        b.save()?;
        Ok(t)
    }
    pub async fn task_run(self: &Arc<Self>, id: &str) -> Res<String> {
        let t = self.book().tasks.iter().find(|t| t.id == id).cloned().ok_or("gone")?;
        let dir = self.dir_for(&t.project)?;
        if self.working_in(&dir) {
            return Err("folder-busy".into());
        }
        let model = t.model.clone().or_else(|| self.book().settings.model.clone());
        let s = self.create(&t.project, &dir, None, t.mode, model).await?;
        let chat = s["id"].as_str().ok_or("no session")?.to_owned();
        let _ = self.api("PATCH", &format!("/api/session/{chat}"), Some(json!({ "title": t.name }))).await;
        let sent = self.send(Say { session: chat.clone(), text: t.text.clone(), files: vec![], skills: vec![], no_undo: false }).await;
        let mut b = self.book();
        if let Some(x) = b.tasks.iter_mut().find(|x| x.id == id) {
            x.last = now();
            x.chat = Some(chat.clone());
            x.error = sent.as_ref().err().cloned().unwrap_or_default();
        }
        b.save()?;
        drop(b);
        (self.emit)("task", json!({ "id": id, "chat": chat, "name": t.name, "ok": sent.is_ok() }));
        sent.map(|_| chat)
    }
    /// Starts what is due. One that is late, because the app was closed, runs once and not once per missed time.
    pub async fn task_tick(self: &Arc<Self>) {
        if !self.ready() {
            return;
        }
        let due: Vec<Task> = self.book().tasks.iter().filter(|t| t.on && t.next > 0 && t.next <= now()).cloned().collect();
        for t in due {
            if self.dir_for(&t.project).is_ok_and(|d| self.working_in(&d)) {
                continue; // the folder is in use; tried again in a moment
            }
            {
                let mut b = self.book();
                if let Some(x) = b.tasks.iter_mut().find(|x| x.id == t.id) {
                    x.next = next(&x.when, now()).unwrap_or(0);
                    x.on = x.next > 0;
                }
                let _ = b.save();
            }
            if let Err(e) = self.task_run(&t.id).await {
                let mut b = self.book();
                if let Some(x) = b.tasks.iter_mut().find(|x| x.id == t.id) {
                    x.error = e;
                }
                let _ = b.save();
                drop(b);
                (self.emit)("task", json!({ "id": t.id, "name": t.name, "ok": false }));
            }
        }
    }
    pub fn tasks_start(self: &Arc<Self>) {
        let me = self.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(15)).await;
                me.task_tick().await;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_next_time_is_always_later_and_on_a_chosen_day() {
        let n = now();
        assert_eq!(next(&When::Every { minutes: 1 }, n), Some(n + 5 * 60_000));
        assert_eq!(next(&When::Once { at: n - 1 }, n), None);
        for day in 0..7 {
            let ms = next(&When::Daily { at: 9 * 60 + 30, days: vec![day] }, n).unwrap();
            let d = Local.timestamp_millis_opt(ms as i64).unwrap();
            assert!(ms > n && ms <= n + 8 * 86_400_000);
            assert_eq!((d.weekday().num_days_from_sunday(), d.format("%H:%M").to_string()), (day, "09:30".into()));
        }
        assert!(next(&When::Daily { at: 0, days: vec![] }, n).unwrap() <= n + 90_000_000);
    }
}
