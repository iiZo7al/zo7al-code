mod bring;
mod checkpoints;
mod claude;
mod commands;
mod engine;
mod extras;
mod files;
mod git;
mod library;
mod modes;
mod plugins;
mod remote;
mod secrets;
mod settings;
mod shop;
mod tasks;
mod terminal;
mod toast;
mod util;

use serde_json::Value;
use std::path::PathBuf;
use tauri::{Emitter, Manager};

/// The engine of this system in its npm package, for development.
pub const ENGINE: &str = if cfg!(windows) { "cli-windows-x64/bin/opencode.exe" } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) { "cli-darwin-arm64/bin/opencode" } else if cfg!(target_os = "macos") { "cli-darwin-x64/bin/opencode" } else { "cli-linux-x64/bin/opencode" };

fn engine_path(app: &tauri::App) -> PathBuf {
    if cfg!(debug_assertions) {
        return PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../engine/node_modules/@opencode")).join(ENGINE);
    }
    util::plain(&app.path().resource_dir().unwrap_or_default()).join("engine").join(if cfg!(windows) { "engine.exe" } else { "engine" })
}
/// A notification, only when the person is looking at something else.
fn notify(app: &tauri::AppHandle, kind: &str, v: &Value) {
    let Some(core) = app.try_state::<std::sync::Arc<engine::Core>>() else { return };
    let (on, ar) = {
        let b = core.book();
        (b.settings.notify, b.settings.lang == "ar")
    };
    if !on || app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false)) {
        return;
    }
    let text = match kind {
        "permission" => if ar { "يحتاج موافقتك عشان يكمل" } else { "Needs your approval to continue" },
        "turn" if v["state"] == "done" => if ar { "خلص الطلب" } else { "The request is done" },
        "notice" if v["code"] == "cost-cap" => if ar { "وصل حد التكلفة فأوقفته" } else { "Stopped at your cost limit" },
        "task" => if v["ok"] == true { if ar { "بدأت مهمة مجدولة" } else { "A scheduled task started" } } else if ar { "تعذر تشغيل مهمة مجدولة" } else { "A scheduled task could not start" },
        _ => return,
    };
    // the tests finish many requests, and none of them is the person's
    if util::testing() {
        return;
    }
    let h = app.clone();
    let _ = toast::show(text, move || {
        if let Some(w) = h.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.set_focus();
        }
    });
}

pub fn run() {
    // with NVIDIA's driver the page would stay empty
    #[cfg(target_os = "linux")]
    if std::path::Path::new("/proc/driver/nvidia/version").exists() && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    #[cfg(unix)]
    util::take_path();
    let context = tauri::generate_context!();
    let mut b = tauri::Builder::default();
    if std::env::var_os("ZO7AL_CODE_DATA").is_none() {
        b = b.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }));
    }
    b = b.plugin(tauri_plugin_dialog::init()).plugin(tauri_plugin_opener::init());
    if context.config().plugins.0.contains_key("updater") {
        b = b.plugin(tauri_plugin_updater::Builder::new().build());
    }
    b.manage(terminal::Terminals::default())
        .manage(commands::Previews::default())
        .manage(remote::Remote::default())
        .manage(library::Library::default())
        .setup(|app| {
            // tests point this at an empty folder, so they never touch real chats
            let data = std::env::var_os("ZO7AL_CODE_DATA").map(PathBuf::from).unwrap_or(app.path().app_local_data_dir()?);
            if !util::testing() {
                let _ = toast::register(&data);
            }
            let h = app.handle().clone();
            let core = engine::Core::new(data, engine_path(app), Box::new(move |kind, v| {
                if kind != "event" {
                    notify(&h, kind, &v);
                }
                let _ = h.emit(kind, v);
            }));
            app.manage(core.clone());
            core.tasks_start();
            {
                let core = core.clone();
                std::thread::spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                    if core.busy() && core.book().settings.awake {
                        extras::stay_awake();
                    }
                });
            }
            let h = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                // a paired phone stays paired after a restart
                let phone = core.book().settings.phone.clone();
                if !phone.is_empty() {
                    let _ = h.state::<remote::Remote>().start(core.clone(), phone == "far").await;
                }
                let _ = core.boot().await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::state, commands::settings_save, commands::bypass_allow, commands::key_set, commands::project_open, commands::project_update, commands::project_remove, commands::project_mcp,
            commands::api, commands::chat_create, commands::chat_fork, commands::chat_mode, commands::chat_send, commands::chat_stop, commands::chat_delete, commands::chat_merge, commands::permission_answer, commands::questions,
            commands::points, commands::point_pair, commands::point_undo, commands::point_accept, commands::files_list, commands::files_search, commands::files_grep, commands::doctor, commands::port_open, commands::file_read, commands::file_write, commands::preview,
            commands::git_status, commands::git_do, commands::term_open, commands::term_write, commands::term_resize, commands::term_close, commands::detect, commands::claude_install, commands::claude_cancel, commands::claude_login, commands::accounts, commands::account_use, commands::update_check, commands::update_install,
            commands::chat_flag, commands::task_save, commands::task_remove, commands::task_run, commands::remote_start, commands::remote_stop, commands::shop_top, commands::shop_search, commands::shop_audit, commands::shop_get, commands::shop_newer, commands::skill_origins, commands::bring_look, commands::bring_add, commands::git_changes, commands::git_pair, commands::git_commits, commands::path_open, commands::project_scripts, commands::project_actions, commands::always_remove, commands::skill_look, commands::skill_add, commands::skill_remove, commands::plugin_look, commands::plugin_add, commands::plugin_remove, commands::looks_load, commands::looks_save, commands::project_edit, commands::project_new, commands::chats_search, commands::library_list, commands::library_content, commands::library_add, commands::library_remove,
            commands::page_open, commands::save_file, commands::open_in, commands::dictate, commands::folder_add, commands::folder_remove, commands::remember
        ])
        .build(context)
        .expect("Zo7al Code could not start")
        .run(|app, e| {
            if let tauri::RunEvent::Exit = e {
                app.state::<terminal::Terminals>().close_all();
                app.state::<std::sync::Arc<engine::Core>>().shut();
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        });
}
