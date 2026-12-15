//! Windows integration: window show/hide and the HKCU Run auto-start entry.
use std::process::Command;
use std::sync::atomic::AtomicIsize;

use crate::APP_NAME;

pub static HWND: AtomicIsize = AtomicIsize::new(0);

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

mod api {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_HIDE, SW_SHOW,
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
}

pub fn find_window() -> isize { api::find(APP_NAME) }
pub fn show_window(h: isize) { api::show(h); }
pub fn hide_window(h: isize) { api::hide(h); }

fn exe_path() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

pub fn autostart_enabled() -> bool {
    Command::new("reg").args(["query", RUN_KEY, "/v", APP_NAME]).output().map(|o| o.status.success()).unwrap_or(false)
}

pub fn set_autostart(on: bool) -> bool {
    let ok = if on {
        let val = format!("\"{}\" --hidden", exe_path());
        Command::new("reg").args(["add", RUN_KEY, "/v", APP_NAME, "/t", "REG_SZ", "/d", &val, "/f"])
            .output().map(|o| o.status.success()).unwrap_or(false)
    } else {
        Command::new("reg").args(["delete", RUN_KEY, "/v", APP_NAME, "/f"])
            .output().map(|o| o.status.success()).unwrap_or(false)
    };
    ok
}
