//! Application state, configuration persistence and the eframe lifecycle hooks.
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use tray_icon::TrayIcon;
use tray_icon::menu::MenuItem;

use crate::audio::{self, Shared, Settings};
use crate::{i18n, logger, platform, theme, tray, ui, update};

#[derive(PartialEq, Clone, Copy)]
pub enum View {
    Main,
    Settings,
}

pub struct App {
    pub shared: Arc<Shared>,
    pub cfg: Settings,
    pub view: View,
    pub start_hidden: bool,
    pub hidden_once: bool,
    pub last_running: bool,
    pub autostart: bool,
    pub update_status: Option<update::Status>,
    pub checking: bool,
    pub update_slot: Arc<Mutex<Option<update::Status>>>,
    pub downloading: bool,
    pub install_error: Option<String>,
    pub install_slot: Arc<Mutex<Option<String>>>,
    pub devices: Vec<String>,
    pub devices_mon: Vec<String>,
    pub tray: TrayIcon,
    pub toggle_item: MenuItem,
}

fn config_path() -> Option<std::path::PathBuf> {
    logger::dir().map(|d| d.join("config.json"))
}

fn load_config() -> Option<Settings> {
    let p = config_path()?;
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

fn save_config(s: &Settings) {
    if let Some(p) = config_path() {
        if let Some(dir) = p.parent() { let _ = std::fs::create_dir_all(dir); }
        if let Ok(txt) = serde_json::to_string_pretty(s) { let _ = std::fs::write(p, txt); }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool) -> Self {
        theme::apply(&cc.egui_ctx);
        let cfg = load_config().unwrap_or_default();
        save_config(&cfg);
        i18n::set_lang(&cfg.lang);
        let shared = Arc::new(Shared::new(&cfg));
        audio::spawn(shared.clone());
        let parts = tray::build(&shared, &cc.egui_ctx, cfg.running);
        let h = platform::find_window();
        if h != 0 {
            platform::HWND.store(h, Ordering::SeqCst);
        }
        Self {
            last_running: cfg.running,
            shared,
            cfg,
            view: View::Main,
            start_hidden,
            hidden_once: false,
            autostart: platform::autostart_enabled(),
            update_status: None,
            checking: false,
            update_slot: Arc::new(Mutex::new(None)),
            downloading: false,
            install_error: None,
            install_slot: Arc::new(Mutex::new(None)),
            devices: audio::list_output_devices(),
            devices_mon: audio::list_input_devices(),
            tray: parts.tray,
            toggle_item: parts.toggle_item,
        }
    }

    pub fn save_cfg(&self) {
        save_config(&self.cfg);
    }

    pub fn refresh_devices(&mut self) {
        self.devices = audio::list_output_devices();
        self.devices_mon = audio::list_input_devices();
    }

    /// Downloads the release asset, replaces the running executable and restarts the app.
    pub fn start_update_install(&mut self, ctx: &egui::Context, asset_url: &str) {
        if self.downloading { return; }
        self.downloading = true;
        self.install_error = None;
        let slot = self.install_slot.clone();
        let ctx = ctx.clone();
        let url = asset_url.to_string();
        std::thread::spawn(move || {
            let dir = logger::dir().unwrap_or_else(std::env::temp_dir);
            let _ = std::fs::create_dir_all(&dir);
            let dest = dir.join("veltora-update.exe");
            let res = update::download(&url, &dest).and_then(|_| update::install_and_restart(&dest));
            let msg = match res { Ok(()) => String::new(), Err(e) => e };
            if let Ok(mut g) = slot.lock() { *g = Some(msg); }
            ctx.request_repaint();
        });
    }

    pub fn start_update_check(&mut self, ctx: &egui::Context) {
        if self.checking { return; }
        self.checking = true;
        self.update_status = None;
        let slot = self.update_slot.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = update::check();
            if let Ok(mut g) = slot.lock() { *g = Some(res); }
            ctx.request_repaint();
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if platform::HWND.load(Ordering::Relaxed) == 0 {
            let h = platform::find_window();
            if h != 0 { platform::HWND.store(h, Ordering::SeqCst); }
        }
        if self.start_hidden && !self.hidden_once && platform::HWND.load(Ordering::Relaxed) != 0 {
            self.hidden_once = true;
            platform::hide_window(platform::HWND.load(Ordering::Relaxed));
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.shared.quitting.load(Ordering::SeqCst) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                platform::hide_window(platform::HWND.load(Ordering::Relaxed));
            }
        }
        // the window is locked to one size; refuse maximise requests (e.g. double click on title bar)
        if ctx.input(|i| matches!(i.viewport().maximized, Some(true))) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        }

        let running = self.shared.running.load(Ordering::SeqCst);
        if running != self.last_running {
            self.last_running = running;
            self.cfg.running = running;
            self.save_cfg();
            tray::refresh(&self.tray, &self.toggle_item, running);
        }

        ctx.request_repaint_after(Duration::from_millis(500));
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui::draw(self, root);
    }
}
