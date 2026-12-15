//! Main screen: live status card, primary actions and the event log.
use std::sync::atomic::Ordering;

use eframe::egui;

use crate::app::App;
use crate::audio::{THRESH, now_ms};
use crate::ui::{ago_text, card, chip, paint_button};
use crate::{i18n, theme, tray};

pub fn show(ui: &mut egui::Ui, app: &mut App, running: bool) {
    let pal = theme::p();
    let s = app.shared.clone();
    let now = now_ms();

    let last = s.last_sound_ms.load(Ordering::Relaxed);
    let silence = now.saturating_sub(last);
    let idle = s.idle_ms.load(Ordering::Relaxed);
    let burst_end = s.burst_end_ms.load(Ordering::Relaxed);
    let sending = running && now < burst_end;
    let peak = s.peak();
    let out_ok = s.out_ok.load(Ordering::Relaxed);
    let mon_ok = s.mon_ok.load(Ordering::Relaxed);
    let has_audio = running && !sending && silence < 1500 && peak > THRESH;

    let (accent, title, sub) = if sending {
        (pal.focus, i18n::t("status.sending.title"), i18n::t("status.sending.sub"))
    } else if !running {
        (pal.warn, i18n::t("status.paused.title"), i18n::t("status.paused.sub"))
    } else if has_audio {
        (pal.accent, i18n::t("status.audio.title"), i18n::t("status.audio.sub"))
    } else {
        (
            pal.accent,
            i18n::t("status.idle.title"),
            i18n::tf(
                "status.idle.sub",
                &[
                    ("next", &fmt_left(idle.saturating_sub(silence))),
                    ("elapsed", &fmt_left(silence)),
                ],
            ),
        )
    };

    card(ui, accent.gamma_multiply(0.45), |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("●").size(12.0).color(accent));
            ui.label(egui::RichText::new(title).size(18.0).strong().color(pal.text));
        });
        ui.add_space(2.0);
        ui.label(egui::RichText::new(sub).size(12.0).color(pal.muted));
        ui.add_space(10.0);
        let frac = if idle == 0 { 0.0 } else { ((silence.min(idle)) as f32 / idle as f32).clamp(0.0, 1.0) };
        ui.add(
            egui::ProgressBar::new(if running { frac } else { 0.0 })
                .desired_width(ui.available_width())
                .fill(accent),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            chip(ui, &i18n::t("chip.output"), out_ok);
            chip(ui, &i18n::t("chip.monitor"), mon_ok);
        });
    });

    ui.add_space(10.0);

    let (lbl, fill, tcol) = if running {
        (i18n::t("btn.pause"), pal.chip, pal.text)
    } else {
        (i18n::t("btn.start"), pal.accent, pal.bg)
    };
    if paint_button(ui, &lbl, fill, tcol, 42.0, 15.0) {
        tray::toggle_running();
    }
    ui.add_space(6.0);
    if paint_button(ui, &i18n::t("btn.burst"), pal.card, pal.text, 34.0, 13.0) {
        s.force_burst.store(true, Ordering::SeqCst);
    }

    ui.add_space(12.0);

    card(ui, pal.border, |ui| {
        ui.label(egui::RichText::new(i18n::t("log.title")).size(11.5).color(pal.muted).strong());
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .max_height(128.0)
            .auto_shrink([false, true])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                let entries: Vec<(u64, String)> =
                    s.log.lock().map(|l| l.iter().cloned().collect()).unwrap_or_default();
                for (t, msg) in entries {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(egui::RichText::new(ago_text(now, t)).size(11.0).color(pal.muted));
                        ui.label(egui::RichText::new(msg).size(11.0).color(pal.text));
                    });
                }
            });
    });

    ui.add_space(8.0);
    ui.label(egui::RichText::new(i18n::t("footer.hint")).size(10.5).color(pal.muted));
}

fn fmt_left(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}
