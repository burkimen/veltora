use std::sync::Arc;
use std::sync::atomic::Ordering;

use cpal::traits::DeviceTrait;
use cpal::{FromSample, Sample, SampleFormat, SizedSample, StreamConfig};

use super::state::{Shared, now_ms};
use crate::i18n;

pub(super) fn build_out(dev: &cpal::Device, sh: Arc<Shared>) -> Result<cpal::Stream, String> {
    let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
    let fmt = cfg.sample_format();
    let sc: StreamConfig = cfg.into();
    match fmt {
        SampleFormat::F32 => out_typed::<f32>(dev, sc, sh),
        SampleFormat::I16 => out_typed::<i16>(dev, sc, sh),
        SampleFormat::U16 => out_typed::<u16>(dev, sc, sh),
        SampleFormat::I32 => out_typed::<i32>(dev, sc, sh),
        SampleFormat::F64 => out_typed::<f64>(dev, sc, sh),
        other => Err(format!("unsupported sample format: {other}")),
    }
}

fn out_typed<T>(dev: &cpal::Device, cfg: StreamConfig, sh: Arc<Shared>) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let sr = cfg.sample_rate as f32;
    let ch = cfg.channels as usize;
    let mut phase_u: f32 = 0.0;
    let mut phase_b: f32 = 0.0;
    let s2 = sh.clone();
    dev.build_output_stream::<T, _, _>(
        cfg,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let now = now_ms();
            let idle = s2.idle_ms.load(Ordering::Relaxed);
            let burst = s2.burst_ms.load(Ordering::Relaxed);
            let mut end = s2.burst_end_ms.load(Ordering::Relaxed);

            if s2.force_burst.swap(false, Ordering::SeqCst) {
                end = now + burst;
                s2.burst_end_ms.store(end, Ordering::SeqCst);
                s2.last_burst_ms.store(now, Ordering::SeqCst);
                s2.log_key("log.manual");
            } else if now >= end {
                let last = s2.last_sound_ms.load(Ordering::Relaxed);
                let last_b = s2.last_burst_ms.load(Ordering::Relaxed);
                if now.saturating_sub(last) >= idle && now >= last_b.saturating_add(500) {
                    end = now + burst;
                    s2.burst_end_ms.store(end, Ordering::SeqCst);
                    s2.last_burst_ms.store(now, Ordering::SeqCst);
                    s2.log(i18n::tf(
                        "log.burst",
                        &[("idle", &(idle / 1000).to_string()), ("burst", &format!("{:.0}", burst as f32 / 1000.0))],
                    ));
                }
            }

            if now < end {
                let amp = f32::from_bits(s2.amp_bits.load(Ordering::Relaxed));
                let prof = s2.profile_code.load(Ordering::Relaxed);
                let mut freq = f32::from_bits(s2.freq_bits.load(Ordering::Relaxed));
                if freq > sr * 0.47 { freq = sr * 0.45; }
                let inc_u = std::f32::consts::TAU * freq / sr;
                let inc_b = std::f32::consts::TAU * 45.0 / sr;
                for frame in data.chunks_mut(ch) {
                    phase_u += inc_u;
                    if phase_u > std::f32::consts::TAU { phase_u -= std::f32::consts::TAU; }
                    phase_b += inc_b;
                    if phase_b > std::f32::consts::TAU { phase_b -= std::f32::consts::TAU; }
                    let s = match prof {
                        0 => amp * phase_u.sin(),
                        1 => amp * (0.85 * phase_u.sin() + 0.65 * phase_b.sin()),
                        _ => amp * phase_b.sin(),
                    };
                    let v: T = T::from_sample(s);
                    for x in frame.iter_mut() { *x = v; }
                }
            } else {
                for x in data.iter_mut() { *x = T::EQUILIBRIUM; }
            }
        },
        {
            let s3 = sh.clone();
            move |e| {
                s3.stream_err.store(true, Ordering::SeqCst);
                s3.log(i18n::tf("log.stream_err", &[("e", &e.to_string())]));
            }
        },
        None,
    )
    .map_err(|e| e.to_string())
}

pub(super) fn build_mon(dev: &cpal::Device, sh: Arc<Shared>) -> Result<cpal::Stream, String> {
    let cfg = dev.default_input_config().map_err(|e| e.to_string())?;
    let fmt = cfg.sample_format();
    let sc: StreamConfig = cfg.into();
    match fmt {
        SampleFormat::F32 => mon_typed::<f32>(dev, sc, sh),
        SampleFormat::I16 => mon_typed::<i16>(dev, sc, sh),
        SampleFormat::U16 => mon_typed::<u16>(dev, sc, sh),
        SampleFormat::I32 => mon_typed::<i32>(dev, sc, sh),
        SampleFormat::F64 => mon_typed::<f64>(dev, sc, sh),
        other => Err(format!("unsupported sample format: {other}")),
    }
}

fn mon_typed<T>(dev: &cpal::Device, cfg: StreamConfig, sh: Arc<Shared>) -> Result<cpal::Stream, String>
where
    T: SizedSample + Sample,
    f32: FromSample<T>,
{
    let s2 = sh.clone();
    dev.build_input_stream::<T, _, _>(
        cfg,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mut peak = 0.0f32;
            for &v in data {
                let f: f32 = f32::from_sample(v);
                let a = f.abs();
                if a > peak { peak = a; }
            }
            s2.monitor_peak_bits.store(peak.to_bits(), Ordering::Relaxed);
            if peak > super::state::THRESH {
                s2.last_sound_ms.store(now_ms(), Ordering::Relaxed);
            }
        },
        {
            let s3 = sh.clone();
            move |e| {
                s3.stream_err.store(true, Ordering::SeqCst);
                s3.log(i18n::tf("log.mon_err", &[("e", &e.to_string())]));
            }
        },
        None,
    )
    .map_err(|e| e.to_string())
}
