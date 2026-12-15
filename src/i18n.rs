//! Minimal JSON based message catalogue: Turkish is the default, English secondary.
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static TR: OnceLock<HashMap<String, String>> = OnceLock::new();
static EN: OnceLock<HashMap<String, String>> = OnceLock::new();
static ENGLISH: AtomicBool = AtomicBool::new(false);

fn load(raw: &str) -> HashMap<String, String> {
    serde_json::from_str(raw).unwrap_or_default()
}

pub fn init() {
    TR.get_or_init(|| load(include_str!("../locales/tr.json")));
    EN.get_or_init(|| load(include_str!("../locales/en.json")));
}

pub fn set_lang(code: &str) {
    ENGLISH.store(code == "en", Ordering::SeqCst);
}

pub fn lang() -> &'static str {
    if ENGLISH.load(Ordering::SeqCst) { "en" } else { "tr" }
}

pub fn t(key: &str) -> String {
    let map = if ENGLISH.load(Ordering::SeqCst) { EN.get() } else { TR.get() };
    if let Some(m) = map {
        if let Some(v) = m.get(key) {
            return v.clone();
        }
    }
    TR.get().and_then(|m| m.get(key)).cloned().unwrap_or_else(|| key.to_string())
}

/// Translate `key` and substitute `{name}` placeholders.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}
