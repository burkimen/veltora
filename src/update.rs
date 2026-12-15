//! GitHub Releases based update check (uses the bundled Windows curl, no console window).
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO: &str = "burkimen/veltora";

pub enum Status {
    UpToDate(String),
    Newer(String, String),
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
    match (field(&body, "tag_name"), field(&body, "html_url")) {
        (Some(tag), Some(url)) => {
            let latest = tag.trim_start_matches('v').to_string();
            if newer(&latest, VERSION) { Status::Newer(latest, url) } else { Status::UpToDate(latest) }
        }
        _ => Status::Failed(String::from("no release")),
    }
}
