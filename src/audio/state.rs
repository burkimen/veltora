use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::{i18n, logger};

pub const THRESH: f32 = 0.003;
const LOG_CAP: usize = 140;

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub running: bool,
    pub idle_secs: u64,
    pub burst_secs: f32,
    pub amp: f32,
    pub freq: f32,
    pub lang: String,
    pub device: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self { running: true, idle_secs: 180, burst_secs: 5.0, amp: 0.05, freq: 22050.0, lang: "tr".into(), device: String::new() }
    }
}

pub struct Shared {
    pub running: AtomicBool,
    pub quitting: AtomicBool,
    pub force_burst: AtomicBool,
    pub idle_ms: AtomicU64,
    pub burst_ms: AtomicU64,
    pub amp_bits: AtomicU32,
    pub freq_bits: AtomicU32,
    pub last_sound_ms: AtomicU64,
    pub burst_end_ms: AtomicU64,
    pub last_burst_ms: AtomicU64,
    pub monitor_peak_bits: AtomicU32,
    pub out_ok: AtomicBool,
    pub mon_ok: AtomicBool,
    pub stream_err: AtomicBool,
    pub reload: AtomicBool,
    pub device: Mutex<String>,
    pub log: Mutex<VecDeque<(u64, String)>>,
}

impl Shared {
    pub fn new(s: &Settings) -> Self {
        Self {
            running: AtomicBool::new(s.running),
            quitting: AtomicBool::new(false),
            force_burst: AtomicBool::new(false),
            idle_ms: AtomicU64::new(s.idle_secs.max(1) * 1000),
            burst_ms: AtomicU64::new((s.burst_secs.max(0.2) * 1000.0) as u64),
            amp_bits: AtomicU32::new(s.amp.to_bits()),
            freq_bits: AtomicU32::new(s.freq.to_bits()),
            last_sound_ms: AtomicU64::new(now_ms()),
            burst_end_ms: AtomicU64::new(0),
            last_burst_ms: AtomicU64::new(0),
            monitor_peak_bits: AtomicU32::new(0),
            out_ok: AtomicBool::new(false),
            mon_ok: AtomicBool::new(false),
            stream_err: AtomicBool::new(false),
            reload: AtomicBool::new(false),
            device: Mutex::new(s.device.clone()),
            log: Mutex::new(VecDeque::new()),
        }
    }

    pub fn log(&self, msg: impl AsRef<str>) {
        let t = now_ms();
        let m = msg.as_ref().to_string();
        if let Ok(mut l) = self.log.lock() {
            l.push_back((t, m.clone()));
            while l.len() > LOG_CAP { l.pop_front(); }
        }
        logger::append(t, &m);
    }

    pub fn log_key(&self, key: &str) {
        self.log(i18n::t(key));
    }

    pub fn apply(&self, s: &Settings) {
        self.running.store(s.running, Ordering::SeqCst);
        self.idle_ms.store(s.idle_secs.max(1) * 1000, Ordering::Relaxed);
        self.burst_ms.store((s.burst_secs.max(0.2) * 1000.0) as u64, Ordering::Relaxed);
        self.amp_bits.store(s.amp.to_bits(), Ordering::Relaxed);
        self.freq_bits.store(s.freq.to_bits(), Ordering::Relaxed);
        if let Ok(mut d) = self.device.lock() {
            if *d != s.device {
                *d = s.device.clone();
                self.reload.store(true, Ordering::SeqCst);
            }
        }
    }

    pub fn target_device(&self) -> String {
        self.device.lock().map(|d| d.clone()).unwrap_or_default()
    }

    pub fn peak(&self) -> f32 {
        f32::from_bits(self.monitor_peak_bits.load(Ordering::Relaxed))
    }
}
