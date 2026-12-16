mod app;
mod ask;
mod browser;
mod files;
mod format;
#[cfg(target_os = "macos")]
mod menu;
mod note_edit;
mod notes;
mod ui;

use eframe::egui;

/// Icône intégrée au binaire : fenêtre / barre des tâches (Windows, Linux) et Dock (macOS).
const ICON: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result {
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
            // Barre de titre transparente : les boutons macOS restent, la barre est dessinée par l'app.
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
