//! Central palette loaded from themes/dark.json — no colours are hardcoded in UI code.
use std::sync::OnceLock;

use eframe::egui::{Color32, Context, Visuals};

#[derive(serde::Deserialize)]
struct Raw {
    bg: String, card: String, chip: String, border: String, text: String,
    muted: String, accent: String, warn: String, focus: String, bg_input: String,
}

pub struct Palette {
    pub bg: Color32, pub card: Color32, pub chip: Color32, pub border: Color32, pub text: Color32,
    pub muted: Color32, pub accent: Color32, pub warn: Color32, pub focus: Color32, pub bg_input: Color32,
}

static PAL: OnceLock<Palette> = OnceLock::new();

fn hex(s: &str) -> Color32 {
    let h = s.trim_start_matches('#');
    let r = u8::from_str_radix(h.get(0..2).unwrap_or("00"), 16).unwrap_or(0);
    let g = u8::from_str_radix(h.get(2..4).unwrap_or("00"), 16).unwrap_or(0);
    let b = u8::from_str_radix(h.get(4..6).unwrap_or("00"), 16).unwrap_or(0);
    Color32::from_rgb(r, g, b)
}

pub fn init() {}

pub fn p() -> &'static Palette {
    PAL.get_or_init(|| {
        let raw: Raw = serde_json::from_str(include_str!("../themes/dark.json")).expect("themes/dark.json");
        Palette {
            bg: hex(&raw.bg), card: hex(&raw.card), chip: hex(&raw.chip), border: hex(&raw.border),
            text: hex(&raw.text), muted: hex(&raw.muted), accent: hex(&raw.accent),
            warn: hex(&raw.warn), focus: hex(&raw.focus), bg_input: hex(&raw.bg_input),
        }
    })
}

pub fn apply(ctx: &Context) {
    let pal = p();
    let mut v = Visuals::dark();
    v.panel_fill = pal.bg;
    v.window_fill = pal.card;
    v.extreme_bg_color = pal.bg_input;
    v.widgets.inactive.bg_fill = pal.chip;
    v.widgets.hovered.bg_fill = pal.border;
    v.widgets.active.bg_fill = pal.muted;
    v.selection.bg_fill = pal.accent.gamma_multiply(0.35);
    ctx.set_visuals(v);
}
