//! UI root: shared widgets (cards, chips, buttons) and the header bar.
pub mod main_view;
pub mod settings_view;

use std::sync::atomic::Ordering;

use eframe::egui;

use crate::app::{App, View};
use crate::{i18n, theme};

pub fn draw(app: &mut App, root: &mut egui::Ui) {
    let pal = theme::p();
    let running = app.shared.running.load(Ordering::SeqCst);
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(pal.bg).inner_margin(egui::Margin::same(14)))
        .show(root, |ui| {
            header(ui, app, running);
            ui.add_space(12.0);
            match app.view {
                View::Main => main_view::show(ui, app, running),
                View::Settings => settings_view::show(ui, app),
            }
        });
    let done = app.update_slot.lock().ok().and_then(|mut g| g.take());
    if let Some(r) = done {
        app.update_status = Some(r);
        app.checking = false;
    }
    let install = app.install_slot.lock().ok().and_then(|mut g| g.take());
    if let Some(msg) = install {
        app.downloading = false;
        if msg.is_empty() {
            std::process::exit(0); // the freshly installed copy is already running
        }
        app.install_error = Some(msg);
    }
}

fn header(ui: &mut egui::Ui, app: &mut App, running: bool) {
    let pal = theme::p();
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
        let c = rect.center();
        let accent = if running { pal.accent } else { pal.warn };
        ui.painter().circle_filled(c, 16.0, accent);
        for (i, h) in [8.0f32, 13.0, 6.0].iter().enumerate() {
            let x = c.x - 7.0 + i as f32 * 6.5;
            let r = egui::Rect::from_min_max(
                egui::pos2(x - 1.6, c.y - h / 2.0),
                egui::pos2(x + 1.6, c.y + h / 2.0),
            );
            ui.painter().rect_filled(r, 1.6, egui::Color32::WHITE);
        }
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(crate::APP_NAME).size(21.0).strong().color(pal.text));
                ui.label(
                    egui::RichText::new(format!("v{}", crate::update::VERSION))
                        .size(11.0)
                        .color(pal.muted),
                );
            });
            ui.label(egui::RichText::new(i18n::t("app.subtitle")).size(11.0).color(pal.muted));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            if app.view == View::Settings {
                let b = egui::Button::new(egui::RichText::new(i18n::t("btn.back")).size(13.0).color(pal.text))
                    .fill(pal.chip)
                    .corner_radius(8);
                if ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { app.view = View::Main; }
            } else {
                let b = egui::Button::new(egui::RichText::new("⚙").size(16.0).color(pal.muted)).frame(false);
                if ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(i18n::t("btn.settings")).clicked() {
                    app.refresh_devices();
                    app.view = View::Settings;
                }
            }
        });
    });
}

pub fn card<R>(ui: &mut egui::Ui, stroke: egui::Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let pal = theme::p();
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(1.0, stroke))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn chip(ui: &mut egui::Ui, text: &str, ok: bool) {
    let pal = theme::p();
    let col = if ok { pal.accent } else { pal.warn };
    egui::Frame::new()
        .fill(pal.chip)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(format!("● {text}")).size(11.0).color(col));
        });
}

pub fn paint_button(ui: &mut egui::Ui, label: &str, fill: egui::Color32, text: egui::Color32, height: f32, font: f32) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let r = egui::CornerRadius::same(10);
    let bg = if pressed {
        fill.gamma_multiply(0.85)
    } else if hovered {
        fill.linear_multiply(1.0).gamma_multiply(1.45).blend(egui::Color32::from_white_alpha(18))
    } else {
        fill
    };
    ui.painter().rect_filled(rect, r, bg);
    if hovered || pressed {
        let edge = egui::Color32::from_white_alpha(if pressed { 60 } else { 110 });
        ui.painter().rect_stroke(rect, r, egui::Stroke::new(1.2, edge), egui::StrokeKind::Inside);
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(font),
        text,
    );
    resp.clicked()
}

pub fn ago_text(now: u64, t: u64) -> String {
    let s = now.saturating_sub(t) / 1000;
    if s < 2 { i18n::t("ago.now") }
    else if s < 60 { i18n::tf("ago.sec", &[("n", &s.to_string())]) }
    else if s < 3600 { i18n::tf("ago.min", &[("n", &(s / 60).to_string())]) }
    else { i18n::tf("ago.hour", &[("n", &(s / 3600).to_string())]) }
}
