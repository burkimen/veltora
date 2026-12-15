//! GitHub Releases based update check, silent download and self-install.
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO: &str = "burkimen/veltora";

#[derive(Clone)]
pub enum Status {
    UpToDate(String),
    Newer { version: String, page: String, asset: String },
    Failed(String),
}

fn field(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = body.find(&pat)?;
    let rest = &body[i + pat.len()..];
    let q1 = rest.find('"')?;
    let rest = &rest[q1 + 1..];
    let q2 = rest.find('"')?;
    Some(rest[..q2].to_string())
}

fn parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split('.')
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
        .collect()
}

fn newer(a: &str, b: &str) -> bool {
    let (x, y) = (parts(a), parts(b));
    for i in 0..x.len().max(y.len()) {
        let xi = x.get(i).copied().unwrap_or(0);
        let yi = y.get(i).copied().unwrap_or(0);
        if xi != yi { return xi > yi; }
    }
    false
}

pub fn check() -> Status {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = std::process::Command::new("curl")
        .args(["-sS", "-m", "8", "-H", "User-Agent: Veltora", "-H", "Accept: application/vnd.github+json", &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let out = match out {
        Ok(o) => o,
        Err(e) => return Status::Failed(e.to_string()),
    };
    if !out.status.success() {
        return Status::Failed(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let body = String::from_utf8_lossy(&out.stdout).to_string();
    let (tag, page, asset) = (
        field(&body, "tag_name"),
        field(&body, "html_url"),
        field(&body, "browser_download_url"),
    );
    match (tag, page, asset) {
        (Some(tag), Some(page), Some(asset)) => {
            let latest = tag.trim_start_matches('v').to_string();
            if newer(&latest, VERSION) {
                Status::Newer { version: latest, page, asset }
            } else {
                Status::UpToDate(latest)
            }
        }
        _ => Status::Failed(String::from("no release")),
    }
}

/// Downloads the new executable to `dest` (silently, via the bundled curl).
pub fn download(url: &str, dest: &std::path::Path) -> Result<(), String> {
    let out = std::process::Command::new("curl")
        .args(["-sS", "-L", "-m", "180", "-H", "User-Agent: Veltora", "-o"])
        .arg(dest)
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let len = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    if len < 1_000_000 {
        return Err(format!("downloaded file too small ({len} bytes)"));
    }
    Ok(())
}

/// Swaps the running executable with `new_exe`, starts the new copy hidden and returns.
pub fn install_and_restart(new_exe: &std::path::Path) -> Result<(), String> {
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let old = cur.with_file_name("veltora.old.exe");
    if old.exists() { let _ = std::fs::remove_file(&old); }
    std::fs::rename(&cur, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::copy(new_exe, &cur) {
        let _ = std::fs::rename(&old, &cur);
        return Err(e.to_string());
    }
    std::process::Command::new(&cur).arg("--hidden").spawn().map_err(|e| e.to_string())?;
    Ok(())
}
