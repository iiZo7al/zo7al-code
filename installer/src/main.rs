//! Zo7al Code Setup: one small window that installs, updates and removes the app.
//!
//!   Zo7al-Code-Setup.exe                    the window
//!   Zo7al-Code-Setup.exe /S [/D=folder] [/NOLINKS]   no window; the exit code says whether it worked
//!   ... /UPDATE [/R]                        the app's own updater: progress only, then the app opens again
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod win;
mod work;

use serde::{Deserialize, Serialize};
use std::{
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{atomic::{AtomicBool, Ordering}, Arc},
};
use tauri::{AppHandle, Emitter, State, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use work::{clean, Job, Payload, Stop};

pub const PRODUCT: &str = "Zo7al Code";
pub const APP_EXE: &str = "zo7al-code.exe";
pub const UNINSTALLER: &str = "Uninstall Zo7al Code.exe";
pub const APP_ID: &str = "com.zo7al.code";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const NO_WINDOW: u32 = 0x0800_0000;
const COPIED: &str = "ZO7AL_SETUP_COPIED";

#[derive(Clone, Default)]
struct Args {
    update: bool,
    silent: bool,
    uninstall: bool,
    no_links: bool,
    dir: Option<PathBuf>,
}
fn args() -> Args {
    let mut a = Args::default();
    let v: Vec<String> = std::env::args().skip(1).collect();
    for (i, x) in v.iter().enumerate() {
        match x.to_ascii_uppercase().as_str() {
            "/UPDATE" => a.update = true,
            "/S" => a.silent = true,
            "/NOLINKS" => a.no_links = true,
            "--UNINSTALL" => a.uninstall = true,
            "/ARGS" => break, // the rest belongs to the app
            u if u.starts_with("/D=") => a.dir = Some(clean(&v[i..].join(" ")[3..])),
            _ => {}
        }
    }
    a
}

struct Ctx {
    args: Args,
    pay: Option<Payload>,
    cancel: Arc<AtomicBool>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    version: &'static str,
    mode: &'static str,
    dir: PathBuf,
    installed: Option<PathBuf>,
    has_payload: bool,
    needed: u64,
    data_bytes: u64,
}
#[tauri::command]
async fn info(ctx: State<'_, Ctx>) -> Result<Info, ()> {
    let a = &ctx.args;
    let installed = a.dir.clone().filter(|_| a.uninstall).or_else(work::installed_dir);
    Ok(Info {
        version: VERSION,
        mode: if a.uninstall { "uninstall" } else if a.update { "update" } else { "install" },
        dir: a.dir.clone().or_else(|| installed.clone()).unwrap_or_else(work::default_dir),
        installed,
        has_payload: ctx.pay.is_some(),
        needed: ctx.pay.as_ref().map_or(0, |p| p.raw() + (24 << 20)),
        data_bytes: if a.uninstall { work::data_dir().map_or(0, |d| work::size_of(&d)) } else { 0 },
    })
}
#[derive(Serialize)]
struct Place {
    ok: bool,
    free: u64,
    exists: bool,
    running: bool,
}
#[tauri::command]
async fn place(path: String) -> Place {
    let p = clean(&path);
    let ok = p.is_absolute() && p.parent().is_some() && win::fits(&p) && !p.to_string_lossy().chars().skip(2).any(|c| "<>|?*:\"".contains(c));
    let exists = ok && p.join(APP_EXE).exists();
    Place { ok, free: if ok { win::free_space(&p) } else { 0 }, exists, running: exists && win::is_running(&p) }
}
#[tauri::command]
async fn pick(app: AppHandle, current: String) -> Option<PathBuf> {
    let mut d = app.dialog().file();
    if let Some(p) = clean(&current).ancestors().skip(1).find(|p| p.exists()) {
        d = d.set_directory(p);
    }
    let p = d.blocking_pick_folder()?.into_path().ok()?;
    let named = p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(PRODUCT));
    Some(if named { p } else { p.join(PRODUCT) })
}
#[derive(Deserialize)]
struct Opts {
    dir: String,
    desk: bool,
    start: bool,
}
#[tauri::command]
fn install(app: AppHandle, ctx: State<'_, Ctx>, opts: Opts) -> Result<(), String> {
    let pay = ctx.pay.clone().ok_or("no app inside")?;
    let (cancel, update) = (ctx.cancel.clone(), ctx.args.update);
    cancel.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let dir = clean(&opts.dir);
        let step = |step: &'static str, done: u64, total: u64| drop(app.emit("progress", (step, done, total)));
        let _ = match work::install(&pay, &Job { dir: &dir, desk: opts.desk, start: opts.start, update, cancel: &cancel, step: &step }) {
            Ok(()) => app.emit("done", &dir),
            Err(Stop::Cancelled) => app.emit("cancelled", ()),
            Err(Stop::Failed(f)) => app.emit("fail", f),
        };
    });
    Ok(())
}
#[tauri::command]
fn cancel(ctx: State<'_, Ctx>) {
    ctx.cancel.store(true, Ordering::SeqCst);
}
#[tauri::command]
fn launch(app: AppHandle, dir: String) -> Result<(), String> {
    let dir = clean(&dir);
    Command::new(dir.join(APP_EXE)).current_dir(&dir).spawn().map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}
#[tauri::command]
async fn uninstall(dir: String, keep: bool) -> Result<(), work::Fail> {
    work::uninstall(&clean(&dir), keep)
}
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// The uninstaller lives in the folder it removes, so it works from a copy in the temp folder.
fn copy_and_leave(a: &Args) -> bool {
    if !a.uninstall || std::env::var_os(COPIED).is_some() {
        return false;
    }
    let Ok(me) = std::env::current_exe() else { return false };
    let dir = a.dir.clone().or_else(|| me.parent().map(PathBuf::from)).unwrap_or_default();
    let tmp = std::env::temp_dir().join(format!("Zo7al-Code-Uninstall-{}.exe", std::process::id()));
    if std::fs::copy(&me, &tmp).is_err() {
        return false;
    }
    let mut c = Command::new(&tmp);
    c.arg("--uninstall").env(COPIED, "1").current_dir(std::env::temp_dir());
    if a.silent {
        c.arg("/S");
    }
    c.arg(format!("/D={}", dir.display())).spawn().is_ok()
}
/// That copy and this window's browser files go once the program has ended.
fn tidy_later(web: Option<&PathBuf>) {
    let mut line = String::from("/D /C ping 127.0.0.1 -n 3 >nul");
    if let Some(w) = web {
        line += &format!(" & rmdir /s /q \"{}\"", w.display());
    }
    if let (Some(_), Ok(me)) = (std::env::var_os(COPIED), std::env::current_exe()) {
        line += &format!(" & del /f /q \"{}\"", me.display());
    }
    let _ = Command::new("cmd").raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(NO_WINDOW).spawn();
}

fn silent(a: &Args, pay: Option<Payload>) -> i32 {
    let found = work::installed_dir();
    if a.uninstall {
        let ok = a.dir.clone().or(found).is_some_and(|d| work::uninstall(&d, true).is_ok());
        tidy_later(None);
        return i32::from(!ok);
    }
    let Some(pay) = pay else { return 2 };
    let dir = a.dir.clone().or(found).unwrap_or_else(work::default_dir);
    let job = Job { dir: &dir, desk: !a.no_links, start: !a.no_links, update: a.update, cancel: &AtomicBool::new(false), step: &|_, _, _| {} };
    i32::from(work::install(&pay, &job).is_err())
}

fn main() {
    let a = args();
    if copy_and_leave(&a) {
        return;
    }
    let pay = Payload::read();
    if a.silent {
        std::process::exit(silent(&a, pay));
    }
    if !work::has_webview() {
        return win::offer_webview();
    }
    let web = std::env::temp_dir().join(format!("zo7al-code-setup-{}", std::process::id()));
    let data = web.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Ctx { args: a, pay, cancel: Arc::new(AtomicBool::new(false)) })
        .setup(move |app| {
            let conf = app.config().app.windows[0].clone();
            WebviewWindowBuilder::from_config(app.handle(), &conf)?.data_directory(data).build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![info, place, pick, install, cancel, launch, uninstall, quit])
        .build(tauri::generate_context!())
        .expect("Zo7al Code Setup could not start")
        .run(move |_, e| {
            if let tauri::RunEvent::Exit = e {
                tidy_later(Some(&web));
            }
        });
}
