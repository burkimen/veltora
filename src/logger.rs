//! Append-only support log under %APPDATA%/Veltora (outside the repository).
use std::io::Write;

pub fn dir() -> Option<std::path::PathBuf> {
    let base = std::env::var("APPDATA").ok().or_else(|| std::env::var("HOME").ok())?;
    Some(std::path::PathBuf::from(base).join(crate::APP_NAME))
}

pub fn append(t_ms: u64, msg: &str) {
    if let Some(d) = dir() {
        let _ = std::fs::create_dir_all(&d);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("veltora.log")) {
            let _ = writeln!(f, "{} {msg}", t_ms / 1000);
        }
    }
}
