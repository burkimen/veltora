//! Settings screen: timing, signal, output device, system and the About card.
use std::sync::atomic::Ordering;

use eframe::egui;

use crate::app::App;
use crate::ui::card;
use crate::{i18n, platform, theme, tray, update};

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let pal = theme::p();
    let s = app.shared.clone();
    let ctx = ui.ctx().clone();
    let mut dirty = false;
    let mut autostart = app.autostart;
    let mut lang_change: Option<&'static str> = None;
    let devices = app.devices.clone();
    let devices_mon = app.devices_mon.clone();
    let status = app.update_status.clone();
    let install_error = app.install_error.clone();
    let downloading = app.downloading;
    let checking = app.checking;

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.label(egui::RichText::new(i18n::t("settings.title")).size(15.0).strong().color(pal.text));
        ui.add_space(8.0);

        card(ui, pal.border, |ui| {
            section(ui, "sec.timing");
            let mut idle_min = app.cfg.idle_secs as f32 / 60.0;
            if ui.add(egui::Slider::new(&mut idle_min, 1.0..=15.0).step_by(0.5).text(i18n::t("timing.idle"))).changed() {
                app.cfg.idle_secs = (idle_min * 60.0).round() as u64;
                dirty = true;
            }
            ui.add_space(4.0);
            let mut burst = app.cfg.burst_secs;
            if ui.add(egui::Slider::new(&mut burst, 1.0..=15.0).step_by(0.5).text(i18n::t("timing.burst"))).changed() {
                app.cfg.burst_secs = burst;
                dirty = true;
            }
            hint(ui, &i18n::t("timing.hint"));
        });

        ui.add_space(8.0);

        card(ui, pal.border, |ui| {
            section(ui, "sec.signal");
            let mut db = 20.0 * app.cfg.amp.log10();
            if ui.add(egui::Slider::new(&mut db, -44.0..=-14.0).step_by(1.0).text(i18n::t("signal.amp")).suffix(" dBFS")).changed() {
                app.cfg.amp = 10f32.powf(db / 20.0);
                dirty = true;
            }
            ui.add_space(4.0);
            let cur_prof = app.cfg.profile.clone();
            let prof_label = match cur_prof.as_str() {
                "dual" => i18n::t("profile.dual"),
                "low" => i18n::t("profile.low"),
                _ => i18n::t("profile.ultra"),
            };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(i18n::t("signal.profile")).size(12.5).color(pal.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("profile").selected_text(prof_label).show_ui(ui, |ui| {
                        for (code, key) in [("ultra", "profile.ultra"), ("dual", "profile.dual"), ("low", "profile.low")] {
                            if ui.selectable_label(cur_prof == code, i18n::t(key)).clicked() && cur_prof != code {
                                app.cfg.profile = code.to_string();
                                dirty = true;
                            }
                        }
                    });
                });
            });
            hint(ui, &i18n::t("signal.hint"));
            hint(ui, &i18n::t("signal.profile_hint"));
        });

        ui.add_space(8.0);

        // ---- output device ----
        card(ui, pal.border, |ui| {
            section(ui, "sec.output");
            let cur = app.cfg.device.clone();
            let sel = if cur.is_empty() { i18n::t("output.default") } else { cur.clone() };
            egui::ComboBox::from_id_salt("device")
                .width((ui.available_width() - 8.0).max(120.0))
                .selected_text(egui::RichText::new(sel).size(12.5))
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cur.is_empty(), i18n::t("output.default")).clicked() && !cur.is_empty() {
                        app.cfg.device.clear();
                        dirty = true;
                    }
                    for d in &devices {
                        if ui.selectable_label(cur == *d, d.as_str()).clicked() && cur != *d {
                            app.cfg.device = d.clone();
                            dirty = true;
                        }
                    }
                });
            hint(ui, &i18n::t("output.hint"));
        });

        ui.add_space(8.0);

        // ---- activity monitor device ----
        card(ui, pal.border, |ui| {
            section(ui, "sec.monitor");
            let cur = app.cfg.monitor.clone();
            let sel = if cur.is_empty() { i18n::t("monitor.none") } else { cur.clone() };
            egui::ComboBox::from_id_salt("monitor")
                .width((ui.available_width() - 8.0).max(120.0))
                .selected_text(egui::RichText::new(sel).size(12.5))
                .show_ui(ui, |ui| {
                    if ui.selectable_label(cur.is_empty(), i18n::t("monitor.none")).clicked() && !cur.is_empty() {
                        app.cfg.monitor.clear();
                        dirty = true;
                    }
                    for d in &devices_mon {
                        if ui.selectable_label(cur == *d, d.as_str()).clicked() && cur != *d {
                            app.cfg.monitor = d.clone();
                            dirty = true;
                        }
                    }
                });
            hint(ui, &i18n::t("monitor.hint"));
        });

        ui.add_space(8.0);

        card(ui, pal.border, |ui| {
            section(ui, "sec.system");
            let cb = egui::RichText::new(i18n::t("system.autostart")).size(13.0).color(pal.text);
            if ui.checkbox(&mut autostart, cb).changed() {
                platform::set_autostart(autostart);
                autostart = platform::autostart_enabled();
                s.log_key(if autostart { "log.autostart_on" } else { "log.autostart_off" });
            }
            hint(ui, &i18n::t("system.autostart_hint"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(i18n::t("system.lang")).size(13.0).color(pal.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cur = i18n::lang();
                    egui::ComboBox::from_id_salt("lang")
                        .selected_text(if cur == "en" { "English" } else { "Türkçe" })
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(cur == "tr", "Türkçe").clicked() { lang_change = Some("tr"); }
                            if ui.selectable_label(cur == "en", "English").clicked() { lang_change = Some("en"); }
                        });
                });
            });
            ui.add_space(8.0);
            let b = egui::Button::new(egui::RichText::new(i18n::t("system.open_config")).size(12.0).color(pal.text))
                .fill(pal.chip)
                .corner_radius(8);
            if ui.add(b).clicked() {
                platform::reveal_settings_dir();
            }
        });

        ui.add_space(8.0);

        card(ui, pal.accent.gamma_multiply(0.35), |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(i18n::t("sec.about")).size(13.0).strong().color(pal.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(i18n::tf("about.version", &[("v", update::VERSION)])).size(11.0).color(pal.muted));
                });
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new(i18n::t("about.body1")).size(11.5).color(pal.text));
            ui.add_space(6.0);
            ui.label(egui::RichText::new(i18n::t("about.body2")).size(11.5).color(pal.text));
            ui.add_space(6.0);
            ui.label(egui::RichText::new(i18n::t("about.body3")).size(11.0).color(pal.muted));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.hyperlink_to(egui::RichText::new("github.com/burkimen/veltora").size(12.0).color(pal.focus), "https://github.com/burkimen/veltora");
                ui.label(egui::RichText::new("·").color(pal.muted));
                ui.hyperlink_to(egui::RichText::new("github.com/burkimen").size(12.0).color(pal.focus), "https://github.com/burkimen");
            });
            ui.label(egui::RichText::new(i18n::t("about.license")).size(11.0).color(pal.muted));
            ui.add_space(8.0);
            let label = if checking { i18n::t("about.checking") } else { i18n::t("about.check") };
            let btn = egui::Button::new(egui::RichText::new(label).size(12.0).color(pal.text)).fill(pal.chip).corner_radius(8);
            if ui.add_enabled(!checking, btn).clicked() {
                app.start_update_check(&ctx);
            }
            if let Some(st) = &status {
                match st {
                    update::Status::UpToDate(v) => hint(ui, &i18n::tf("about.up_to_date", &[("v", v)])),
                    update::Status::Newer { version, page, asset } => {
                        ui.hyperlink_to(egui::RichText::new(i18n::tf("about.newer", &[("v", version)])).size(11.5).color(pal.focus), page);
                        ui.add_space(4.0);
                        let label = if downloading { i18n::t("about.downloading") } else { i18n::tf("about.update_now", &[("v", version)]) };
                        let b = egui::Button::new(egui::RichText::new(label).size(12.5).strong().color(pal.bg)).fill(pal.accent).corner_radius(8);
                        if ui.add_enabled(!downloading, b).clicked() {
                            app.start_update_install(&ctx, asset);
                        }
                        hint(ui, &i18n::t("about.update_note"));
                    }
                    update::Status::Failed(e) => hint(ui, &i18n::tf("about.fail", &[("e", e)])),
                }
            }
            if let Some(err) = &install_error {
                hint(ui, &i18n::tf("about.install_fail", &[("e", err)]));
            }
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let b = egui::Button::new(egui::RichText::new(i18n::t("about.close")).size(12.0).color(pal.muted)).fill(pal.card).corner_radius(8);
            if ui.add(b).clicked() { tray::quit(); }
            ui.label(egui::RichText::new(i18n::t("about.tech")).size(10.0).color(pal.muted));
        });
    });

    app.autostart = autostart;
    if let Some(l) = lang_change {
        if app.cfg.lang != l {
            app.cfg.lang = l.to_string();
            i18n::set_lang(&app.cfg.lang);
            app.save_cfg();
            let running = app.shared.running.load(Ordering::SeqCst);
            tray::refresh(&app.tray, &app.toggle_item, running);
        }
    }
    if dirty {
        s.apply(&app.cfg);
        app.save_cfg();
    }
}

fn section(ui: &mut egui::Ui, key: &str) {
    let pal = theme::p();
    ui.label(egui::RichText::new(i18n::t(key)).size(10.5).color(pal.muted).strong());
    ui.add_space(6.0);
}

fn hint(ui: &mut egui::Ui, text: &str) {
    let pal = theme::p();
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text).size(10.5).color(pal.muted));
}
