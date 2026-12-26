//! The parts that talk to Windows: running copies, shortcuts, saved keys, free space.
use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::{Path, PathBuf}, time::{Duration, Instant}};
use windows::{
    core::{w, Interface, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::{CloseHandle, PROPERTYKEY},
        Security::Credentials::{CredDeleteW, CredEnumerateW, CredFree, CREDENTIALW, CRED_TYPE_GENERIC},
        Storage::{EnhancedStorage::PKEY_AppUserModel_ID, FileSystem::GetDiskFreeSpaceExW},
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, StructuredStorage::PROPVARIANT, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
            Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS},
            Threading::{OpenProcess, QueryFullProcessImageNameW, TerminateProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE},
        },
        UI::{
            Shell::{FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, PropertiesSystem::IPropertyStore, SHGetKnownFolderPath, ShellExecuteW, ShellLink, KF_FLAG_DEFAULT},
            WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONINFORMATION, MB_YESNO, SW_SHOWNORMAL},
        },
    },
};

pub fn free_space(p: &Path) -> u64 {
    let Some(dir) = p.ancestors().find(|a| a.exists()) else { return 0 };
    let mut free = 0u64;
    let _ = unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir.as_os_str()), Some(&mut free), None, None) };
    free
}

/// Programs running from inside `dir`. Asked by path, since other programs may share our file names.
fn running(dir: &Path) -> Vec<u32> {
    let mut out = vec![];
    let root = format!("{}\\", dir.display()).to_lowercase();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            if e.th32ProcessID != std::process::id() {
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                    let mut buf = [0u16; 1024];
                    let mut n = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).is_ok() && String::from_utf16_lossy(&buf[..n as usize]).to_lowercase().starts_with(&root) {
                        out.push(e.th32ProcessID);
                    }
                    let _ = CloseHandle(h);
                }
            }
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}
pub fn is_running(dir: &Path) -> bool {
    !running(dir).is_empty()
}
/// Gives the app `grace` to leave by itself, then ends it.
pub fn close(dir: &Path, grace: Duration) {
    let t = Instant::now();
    while is_running(dir) && t.elapsed() < grace {
        std::thread::sleep(Duration::from_millis(150));
    }
    for id in running(dir) {
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, id) {
                let _ = TerminateProcess(h, 0);
                let _ = CloseHandle(h);
            }
        }
    }
    let t = Instant::now();
    while is_running(dir) && t.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn places() -> Vec<(char, PathBuf)> {
    [('d', &FOLDERID_Desktop), ('s', &FOLDERID_Programs)]
        .into_iter()
        .filter_map(|(k, id)| unsafe {
            let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const c_void));
            Some((k, PathBuf::from(s?).join(format!("{}.lnk", crate::PRODUCT))))
        })
        .collect()
}
/// The app id on the shortcut is what lets Windows show the app's notifications under its own name.
unsafe fn link(exe: &Path, lnk: &Path) -> windows::core::Result<()> {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe.as_os_str()))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe).as_os_str()))?;
        l.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;
        let store: IPropertyStore = l.cast()?;
        let key: PROPERTYKEY = PKEY_AppUserModel_ID;
        store.SetValue(&key, &PROPVARIANT::from(crate::APP_ID))?;
        store.Commit()?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(lnk.as_os_str()), true)?;
        Ok(())
}
/// An update only renews shortcuts that are still there: one the person deleted stays deleted.
pub fn shortcuts(exe: &Path, desk: bool, start: bool, update: bool) -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        for (k, lnk) in places() {
            if !(if k == 'd' { desk } else { start }) || (update && !lnk.exists()) {
                continue;
            }
            link(exe, &lnk)?;
        }
    }
    Ok(())
}
fn leads_into(lnk: &Path, dir: &Path) -> bool {
    let target = || unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), Default::default()).ok()?;
        let mut buf = [0u16; 1024];
        l.GetPath(&mut buf, std::ptr::null_mut(), 0).ok()?;
        Some(String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0)?]).to_lowercase())
    };
    target().is_some_and(|t| t.starts_with(&format!("{}\\", dir.display()).to_lowercase()))
}
/// Only shortcuts that lead into `dir`.
pub fn remove_shortcuts(dir: &Path) {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    for (_, lnk) in places() {
        if leads_into(&lnk, dir) {
            let _ = std::fs::remove_file(lnk);
        }
    }
}

/// API keys the app keeps in Windows Credential Manager, named "<service>.zo7al-code".
pub fn remove_keys() {
    unsafe {
        let (mut n, mut list) = (0u32, std::ptr::null_mut::<*mut CREDENTIALW>());
        if CredEnumerateW(PCWSTR::null(), None, &mut n, &mut list).is_err() {
            return;
        }
        for c in std::slice::from_raw_parts(list, n as usize) {
            let c = &**c;
            if c.Type == CRED_TYPE_GENERIC && c.TargetName.to_string().is_ok_and(|t| t.ends_with(".zo7al-code")) {
                let _ = CredDeleteW(PCWSTR(c.TargetName.0), CRED_TYPE_GENERIC, None);
            }
        }
        CredFree(list as *const c_void);
    }
}

/// This window and the app both draw with WebView2. Windows 11 has it; an old Windows 10 may not.
pub fn offer_webview() {
    let text = w!("Zo7al Code يحتاج WebView2 من مايكروسوفت، وهو غير موجود على جهازك.\nتفتح صفحة تحميله من مايكروسوفت؟ ثبّته ثم شغّل الإعداد مرة ثانية.\n\nZo7al Code needs Microsoft WebView2, which this PC does not have.\nOpen Microsoft's download page? Install it, then run Setup again.");
    unsafe {
        if MessageBoxW(None, text, w!("Zo7al Code"), MB_YESNO | MB_ICONINFORMATION) == IDYES {
            ShellExecuteW(None, w!("open"), w!("https://developer.microsoft.com/microsoft-edge/webview2/consumer/"), None, None, SW_SHOWNORMAL);
        }
    }
}
/// Whether a path is short enough for Windows once our longest file name is added.
pub fn fits(p: &Path) -> bool {
    p.as_os_str().encode_wide().count() < 220
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shortcut_carries_the_app_id_and_goes_with_its_folder() {
        let lnk = std::env::temp_dir().join(format!("z7-زحل-{}.lnk", std::process::id()));
        let exe = std::env::current_exe().unwrap();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            link(&exe, &lnk).unwrap();
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            l.cast::<IPersistFile>().unwrap().Load(&HSTRING::from(lnk.as_os_str()), Default::default()).unwrap();
            assert_eq!(l.cast::<IPropertyStore>().unwrap().GetValue(&PKEY_AppUserModel_ID).unwrap().to_string(), crate::APP_ID);
        }
        assert!(leads_into(&lnk, exe.parent().unwrap()));
        assert!(!leads_into(&lnk, Path::new("C:\\Other")));
        std::fs::remove_file(lnk).unwrap();
    }
}
