use crate::util::{e2s, Res};
use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use std::{
    collections::HashMap,
    io::{Read, Write},
    path::Path,
    sync::Mutex,
};
use tauri::ipc::{Channel, InvokeResponseBody};

struct Tab {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}
#[derive(Default)]
pub struct Terminals(Mutex<HashMap<String, Tab>>);

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { rows: rows.max(2), cols: cols.max(10), pixel_width: 0, pixel_height: 0 }
}
impl Terminals {
    fn tabs(&self) -> std::sync::MutexGuard<'_, HashMap<String, Tab>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Opens PowerShell, or the person's own shell, in the project. Output goes to `out`; an empty message means it closed.
    pub fn open(&self, dir: &Path, cols: u16, rows: u16, out: Channel<InvokeResponseBody>) -> Res<String> {
        let pair = native_pty_system().openpty(size(cols, rows)).map_err(e2s)?;
        let mut cmd = if cfg!(windows) {
            let mut c = CommandBuilder::new("powershell.exe");
            c.args(["-NoLogo"]);
            c
        } else {
            let mut c = CommandBuilder::new(std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()));
            c.arg("-l");
            c.env("TERM", "xterm-256color");
            for (k, v) in crate::util::outside() {
                match v { Some(v) => c.env(k, v), None => c.env_remove(k) }
            }
            c
        };
        cmd.cwd(dir);
        let mut child = pair.slave.spawn_command(cmd).map_err(e2s)?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().map_err(e2s)?;
        let writer = pair.master.take_writer().map_err(e2s)?;
        let id = crate::util::token()[..12].to_owned();
        self.tabs().insert(id.clone(), Tab { master: pair.master, writer, killer: child.clone_killer() });
        let done = out.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 16384];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || out.send(InvokeResponseBody::Raw(buf[..n].to_vec())).is_err() {
                    break;
                }
            }
        });
        std::thread::spawn(move || {
            let _ = child.wait();
            let _ = done.send(InvokeResponseBody::Raw(vec![]));
        });
        Ok(id)
    }
    pub fn write(&self, id: &str, data: &str) -> Res<()> {
        let mut t = self.tabs();
        let w = &mut t.get_mut(id).ok_or("closed")?.writer;
        w.write_all(data.as_bytes()).and_then(|_| w.flush()).map_err(e2s)
    }
    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Res<()> {
        self.tabs().get(id).ok_or("closed")?.master.resize(size(cols, rows)).map_err(e2s)
    }
    pub fn close(&self, id: &str) {
        if let Some(mut t) = self.tabs().remove(id) {
            let _ = t.killer.kill();
        }
    }
    pub fn close_all(&self) {
        let ids: Vec<_> = self.tabs().keys().cloned().collect();
        ids.iter().for_each(|i| self.close(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};
    #[test]
    fn runs_a_command_in_an_arabic_folder() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("مجلد عربي");
        std::fs::create_dir(&dir).unwrap();
        let (tx, rx) = mpsc::channel();
        let terms = Terminals::default();
        let id = terms.open(&dir, 80, 24, Channel::new(move |b| { let _ = tx.send(b); Ok(()) })).unwrap();
        // ConPTY waits for the terminal to say where its cursor is
        terms.write(&id, "\x1b[1;1R").unwrap();
        terms.write(&id, if cfg!(windows) { "Set-Content done.txt ok; exit\r" } else { "echo ok > done.txt; exit\r" }).unwrap();
        let end = std::time::Instant::now() + Duration::from_secs(20);
        while std::time::Instant::now() < end && !dir.join("done.txt").exists() {
            let _ = rx.recv_timeout(Duration::from_millis(100));
        }
        assert!(dir.join("done.txt").exists());
        terms.close_all();
        std::thread::sleep(Duration::from_millis(500));
    }
}
