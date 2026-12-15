//! Audio engine: injects ultrasonic bursts into the mixer's virtual input when silent.
mod state;
mod streams;

pub use state::*;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::i18n;

pub const OUT_KEY: &str = "voicemeeter input";
pub const MON_KEY: &str = "voicemeeter out b1";

/// Sorted, de-duplicated list of output (render) device names for the settings dropdown.
pub fn list_output_devices() -> Vec<String> {
    let host = cpal::default_host();
    let mut v: Vec<String> = host
        .output_devices()
        .map(|it| it.filter_map(|d| d.description().ok().map(|x| x.name().to_string())).collect())
        .unwrap_or_default();
    v.sort();
    v.dedup();
    v
}

pub fn spawn(shared: Arc<Shared>) {
    let _ = std::thread::Builder::new().name("veltora-audio".into()).spawn(move || worker(shared));
}

fn find_device(host: &cpal::Host, output: bool, key: &str) -> Option<cpal::Device> {
    let mut list: Box<dyn Iterator<Item = cpal::Device>> = if output {
        Box::new(host.output_devices().ok()?)
    } else {
        Box::new(host.input_devices().ok()?)
    };
    list.find(|d| d.description().map(|x| x.name().to_lowercase().contains(key)).unwrap_or(false))
}

fn worker(sh: Arc<Shared>) {
    let mut was_running = false;
    loop {
        if !sh.running.load(Ordering::SeqCst) {
            if was_running {
                was_running = false;
                sh.out_ok.store(false, Ordering::Relaxed);
                sh.mon_ok.store(false, Ordering::Relaxed);
                sh.log_key("log.paused_streams");
            }
            std::thread::sleep(Duration::from_millis(150));
            continue;
        }
        was_running = true;
        sh.stream_err.store(false, Ordering::SeqCst);

        let host = cpal::default_host();
        let want = sh.target_device();
        let chosen = if want.is_empty() {
            // "system default": prefer the mixer's virtual input when present, else the OS default
            find_device(&host, true, OUT_KEY).or_else(|| host.default_output_device())
        } else {
            find_device(&host, true, &want.to_lowercase()).or_else(|| host.default_output_device())
        };
        let Some(out_dev) = chosen else {
            sh.out_ok.store(false, Ordering::Relaxed);
            sh.log_key("log.no_device");
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let out_name = out_dev.description().map(|d| d.name().to_lowercase()).unwrap_or_default();
        let out = match streams::build_out(&out_dev, sh.clone()) {
            Ok(s) => s,
            Err(e) => {
                sh.out_ok.store(false, Ordering::Relaxed);
                sh.log(i18n::tf("log.out_fail", &[("e", &e)]));
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        // activity monitoring only exists when the mixer exposes its virtual capture endpoint
        let mon = if out_name.contains("voicemeeter input") {
            find_device(&host, false, MON_KEY).and_then(|d| streams::build_mon(&d, sh.clone()).ok())
        } else {
            None
        };
        let ok_out = out.play().is_ok();
        if let Some(m) = &mon { let _ = m.play(); }
        sh.out_ok.store(ok_out, Ordering::Relaxed);
        sh.mon_ok.store(mon.is_some(), Ordering::Relaxed);
        sh.log_key(if mon.is_some() { "log.open_mon" } else { "log.open_nomon" });

        loop {
            std::thread::sleep(Duration::from_millis(250));
            if !sh.running.load(Ordering::SeqCst)
                || sh.stream_err.load(Ordering::SeqCst)
                || sh.reload.swap(false, Ordering::SeqCst)
            {
                break;
            }
        }
        drop(out);
        drop(mon);
        if sh.stream_err.load(Ordering::SeqCst) {
            sh.out_ok.store(false, Ordering::Relaxed);
            sh.mon_ok.store(false, Ordering::Relaxed);
            sh.log_key("log.restart");
            std::thread::sleep(Duration::from_secs(1));
        }
    }
}
