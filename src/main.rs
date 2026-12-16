#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod i18n;
mod icon;
mod logger;
mod platform;
mod theme;
mod tray;
mod ui;
mod update;

use std::sync::Arc;

pub const APP_NAME: &str = "Veltora";
pub const WINDOW_W: f32 = 380.0;
pub const WINDOW_H: f32 = 640.0;

fn main() -> eframe::Result {
    platform::set_app_id();
    theme::init();
    i18n::init();
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list-devices") {
        for n in audio::list_output_devices() { println!("out|{n}"); }
        for n in audio::list_input_devices() { println!("in|{n}"); }
        return Ok(());
    }
    let start_hidden = args.iter().any(|a| a == "--hidden" || a == "--gizli");
    let rgba = icon::rgba(true);
    let size = icon::SIZE;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size([WINDOW_W, WINDOW_H])
            .with_min_inner_size([WINDOW_W, WINDOW_H])
            .with_max_inner_size([WINDOW_W, WINDOW_H])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_fullscreen(false)
            .with_visible(!start_hidden)
            .with_icon(Arc::new(eframe::egui::IconData {
                rgba,
                width: size,
                height: size,
            })),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, start_hidden)))),
    )
}
