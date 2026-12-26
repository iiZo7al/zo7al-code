//! Notifications under the app's own name and logo.
//! The usual plugin borrows PowerShell's identity whenever the app was not installed, so Windows showed "Windows PowerShell".
use crate::util::{e2s, Res};
use std::path::Path;
#[cfg(windows)]
use tauri_winrt_notification::Toast;

/// The development copy has its own identity, so pressing its notification never opens the installed app.
#[cfg(any(windows, target_os = "macos"))]
pub const ID: &str = if cfg!(debug_assertions) { "com.zo7al.code.dev" } else { "com.zo7al.code" };
#[cfg(windows)]
const LOGO: &[u8] = include_bytes!("../icons/128x128@2x.png");

#[cfg(windows)]
/// Tells Windows the name and logo that go with our notifications.
pub fn register(data: &Path) -> Res<()> {
    let logo = data.join("logo.png");
    if std::fs::read(&logo).ok().as_deref() != Some(LOGO) {
        std::fs::create_dir_all(data).map_err(e2s)?;
        std::fs::write(&logo, LOGO).map_err(e2s)?;
    }
    let (key, _) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(format!("Software\\Classes\\AppUserModelId\\{ID}")).map_err(e2s)?;
    key.set_value("DisplayName", &"Zo7al Code").map_err(e2s)?;
    key.set_value("IconUri", &logo.to_string_lossy().as_ref()).map_err(e2s)
}
#[cfg(windows)]
pub fn show(text: &str, pressed: impl Fn() + Send + 'static) -> Res<()> {
    Toast::new(ID)
        .title(text)
        .on_activated(move |_| {
            pressed();
            Ok(())
        })
        .show()
        .map_err(e2s)
}

#[cfg(unix)]
pub fn register(_: &Path) -> Res<()> {
    #[cfg(target_os = "macos")]
    notify_rust::set_application(ID).map_err(e2s)?;
    Ok(())
}
#[cfg(unix)]
pub fn show(text: &str, pressed: impl Fn() + Send + 'static) -> Res<()> {
    let h = notify_rust::Notification::new().appname("Zo7al Code").summary("Zo7al Code").body(text).icon("zo7al-code").action("default", "Zo7al Code").show().map_err(e2s)?;
    #[cfg(target_os = "linux")]
    std::thread::spawn(move || h.wait_for_action(|a| if a == "default" { pressed() }));
    #[cfg(target_os = "macos")]
    drop((h, pressed));
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    /// Shows a real notification, so it is run by hand.
    #[test]
    #[ignore]
    fn a_notification_carries_our_name() {
        let data = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap()).join("com.zo7al.code");
        super::register(&data).unwrap();
        super::show("خلص الطلب", || {}).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(4));
    }
}
