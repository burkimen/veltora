//! Windows integration: window show/hide and the HKCU Run auto-start entry.
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::AtomicIsize;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use crate::APP_NAME;

pub static HWND: AtomicIsize = AtomicIsize::new(0);

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

mod api {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_HIDE, SW_SHOW,
    };

    pub fn find(title: &str) -> isize {
        let w: Vec<u16> = std::ffi::OsStr::new(title).encode_wide().chain(std::iter::once(0)).collect();
        unsafe { FindWindowW(std::ptr::null(), w.as_ptr()) as isize }
    }
    pub fn show(h: isize) {
        if h != 0 {
            unsafe {
                ShowWindow(h as HWND, SW_SHOW);
                SetForegroundWindow(h as HWND);
            }
        }
    }
    pub fn hide(h: isize) {
        if h != 0 {
            unsafe { ShowWindow(h as HWND, SW_HIDE); }
        }
    }
    pub fn visible(h: isize) -> bool {
        h != 0 && unsafe { IsWindowVisible(h as HWND) != 0 }
    }
}

/// Gives the process a stable identity so the taskbar shows "Veltora" with its own icon.
pub fn set_app_id() {
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let id: Vec<u16> = "BurakSaglik.Veltora\0".encode_utf16().collect();
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()); }
    // display name + icon for that AppUserModelId (taskbar right-click menu title)
    let key = r"HKCU\Software\Classes\AppUserModelId\BurakSaglik.Veltora";
    let _ = Command::new("reg").args(["add", key, "/v", "DisplayName", "/t", "REG_SZ", "/d", APP_NAME, "/f"])
        .creation_flags(CREATE_NO_WINDOW).output();
    let icon = format!("{},0", exe_path());
    let _ = Command::new("reg").args(["add", key, "/v", "IconResource", "/t", "REG_SZ", "/d", &icon, "/f"])
        .creation_flags(CREATE_NO_WINDOW).output();
    // shell registration: friendly name for Open With / association queries
    let app_key = format!(r"HKCU\Software\Classes\Applications\{APP_NAME}.exe");
    let _ = Command::new("reg").args(["add", &app_key, "/v", "FriendlyAppName", "/t", "REG_SZ", "/d", APP_NAME, "/f"])
        .creation_flags(CREATE_NO_WINDOW).output();
    let _ = Command::new("reg").args(["add", &app_key, "/v", "DefaultIcon", "/t", "REG_SZ", "/d", &icon, "/f"])
        .creation_flags(CREATE_NO_WINDOW).output();
}

pub fn reveal_settings_dir() {
    if let Some(d) = crate::logger::dir() {
        let _ = std::fs::create_dir_all(&d);
        let _ = Command::new("explorer").arg(d).spawn();
    }
}

pub fn find_window() -> isize { api::find(APP_NAME) }
pub fn show_window(h: isize) { api::show(h); }
pub fn hide_window(h: isize) { api::hide(h); }
pub fn is_visible(h: isize) -> bool { api::visible(h) }

fn exe_path() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

pub fn autostart_enabled() -> bool {
    Command::new("reg").args(["query", RUN_KEY, "/v", APP_NAME]).creation_flags(CREATE_NO_WINDOW).output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn set_autostart(on: bool) -> bool {
    let ok = if on {
        let val = format!("\"{}\" --hidden", exe_path());
        Command::new("reg").args(["add", RUN_KEY, "/v", APP_NAME, "/t", "REG_SZ", "/d", &val, "/f"])
            .creation_flags(CREATE_NO_WINDOW).output().map(|o| o.status.success()).unwrap_or(false)
    } else {
        Command::new("reg").args(["delete", RUN_KEY, "/v", APP_NAME, "/f"])
            .creation_flags(CREATE_NO_WINDOW).output().map(|o| o.status.success()).unwrap_or(false)
    };
    ok
}
