//! System tray icon, its context menu and the shared action entry points.
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::audio::Shared;
use crate::{i18n, icon, platform};

struct Globals {
    shared: Arc<Shared>,
    ctx: egui::Context,
    show_id: MenuId,
    toggle_id: MenuId,
    burst_id: MenuId,
    quit_id: MenuId,
}

static GLOBAL: OnceLock<Globals> = OnceLock::new();

fn g() -> Option<&'static Globals> { GLOBAL.get() }

pub fn show() {
    platform::show_window(platform::HWND.load(Ordering::Relaxed));
    if let Some(g) = g() { g.ctx.request_repaint(); }
}

pub fn quit() {
    if let Some(g) = g() {
        g.shared.quitting.store(true, Ordering::SeqCst);
        g.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        g.ctx.request_repaint();
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(1200));
        std::process::exit(0);
    });
}

pub fn toggle_running() {
    if let Some(g) = g() {
        let now = !g.shared.running.load(Ordering::SeqCst);
        g.shared.running.store(now, Ordering::SeqCst);
        g.shared.log_key(if now { "log.started" } else { "log.paused" });
        g.ctx.request_repaint();
    }
}

pub struct Parts {
    pub tray: TrayIcon,
    pub toggle_item: MenuItem,
}

fn tooltip(running: bool) -> String {
    i18n::t(if running { "tray.tip_on" } else { "tray.tip_off" })
}

pub fn build(shared: &Arc<Shared>, ctx: &egui::Context, running: bool) -> Parts {
    let show_item = MenuItem::new(i18n::t("tray.show"), true, None);
    let toggle_item = MenuItem::new(i18n::t(if running { "tray.pause" } else { "tray.start" }), true, None);
    let burst_item = MenuItem::new(i18n::t("tray.burst"), true, None);
    let quit_item = MenuItem::new(i18n::t("tray.quit"), true, None);
    let sep = PredefinedMenuItem::separator();
    let menu = Menu::with_items(&[&show_item, &toggle_item, &burst_item, &sep, &quit_item]).expect("tray menu");
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(tooltip(running))
        .with_icon(tray_icon::Icon::from_rgba(icon::rgba(running), icon::SIZE, icon::SIZE).expect("tray icon"))
        .build()
        .expect("tray icon");

    let _ = GLOBAL.set(Globals {
        shared: shared.clone(),
        ctx: ctx.clone(),
        show_id: show_item.id().clone(),
        toggle_id: toggle_item.id().clone(),
        burst_id: burst_item.id().clone(),
        quit_id: quit_item.id().clone(),
    });

    MenuEvent::set_event_handler(Some(Arc::new(|ev: MenuEvent| {
        let Some(g) = g() else { return };
        if ev.id == g.show_id { show(); }
        else if ev.id == g.toggle_id { toggle_running(); }
        else if ev.id == g.burst_id {
            g.shared.force_burst.store(true, Ordering::SeqCst);
            g.ctx.request_repaint();
        } else if ev.id == g.quit_id { quit(); }
    })));

    TrayIconEvent::set_event_handler(Some(|ev: TrayIconEvent| match ev {
        TrayIconEvent::Click { button: MouseButton::Left, .. } | TrayIconEvent::DoubleClick { .. } => show(),
        _ => {}
    }));

    Parts { tray, toggle_item }
}

pub fn refresh(tray: &TrayIcon, toggle_item: &MenuItem, running: bool) {
    if let Ok(ic) = tray_icon::Icon::from_rgba(icon::rgba(running), icon::SIZE, icon::SIZE) {
        let _ = tray.set_icon(Some(ic));
    }
    let _ = tray.set_tooltip(Some(tooltip(running)));
    toggle_item.set_text(i18n::t(if running { "tray.pause" } else { "tray.start" }));
}
