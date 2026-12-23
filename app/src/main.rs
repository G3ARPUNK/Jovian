// Windows: a release build opens no console window behind the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod ask;
mod browser;
mod files;
mod find;
mod format;
mod i18n;
#[cfg(target_os = "macos")]
mod menu;
mod note_edit;
mod notes;
mod shortcuts;
mod ui;

use eframe::egui;

/// Icon embedded in the binary: window / taskbar (Windows, Linux) and Dock (macOS).
const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
    i18n::init();
    let mut viewport = egui::ViewportBuilder::default();
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_title("Jovian")
            .with_app_id("jovian")
            .with_inner_size([900.0, 700.0])
            .with_min_inner_size([400.0, 300.0])
            // Transparent title bar: the macOS buttons stay, the bar is drawn by the app.
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false),
        ..Default::default()
    };
    eframe::run_native(
        "Jovian",
        options,
        Box::new(|cc| Ok(Box::new(app::JovianApp::new(cc)))),
    )
}
