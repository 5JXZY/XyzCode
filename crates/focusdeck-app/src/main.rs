//! XyzCode — 100% Pure Rust Native GPU Desktop Workbench (Native Edition).
//! Clean Modular Architecture:
//!   - `state`:   Application state, persisted UI prefs, workspace refresh & `/` slash router
//!   - `theme`:   Calibrated XyzCode Carbon/Paper palettes, embedded fonts & brand icon
//!   - `widgets`: Vector icons, XyzCode chrome components, cards, inputs & Diff syntax highlighter
//!   - `views`:   4-column XyzCode layout (App Rail, Sidebar, Chat/Terminal, Diff, Inspector & sub-views)
//!   - `modals`:  Dispatch Worker, New Worktree, `Ctrl+P` Spotlight Palette & Zero-Token Digest

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod companion_metaverse_ui;
mod companion_modal;
mod companion_pasture_tab;
mod companion_roadmap;
mod companion_studio_tab;
mod floating_pet;
mod i18n;
mod modals;
mod onboarding;
mod state;
mod theme;
mod views;
mod widgets;

use crate::state::FocusDeckApp;
use crate::theme::load_embedded_window_icon;
use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 880.0])
        .with_min_inner_size([1040.0, 680.0])
        .with_title("XyzCode");
    if let Some(icon) = load_embedded_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "XyzCode",
        options,
        Box::new(|cc| Ok(Box::new(FocusDeckApp::new(cc)))),
    )
}
