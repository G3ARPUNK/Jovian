//! Plugin Dossier : un bouton dans la barre du haut ouvre le dossier des notes
//! dans le gestionnaire de fichiers (Finder, Explorateur, etc.).

use std::process::Command;

use egui_phosphor::regular as icons;
use jovian_plugin_api::{
    Plugin,
    egui::{self, Button, RichText, Vec2},
    notes_dir,
};

pub fn plugin() -> Box<dyn Plugin> {
    Box::new(Dossier)
}

struct Dossier;

impl Plugin for Dossier {
    fn toolbar_ui(&mut self, ui: &mut egui::Ui, _text: &mut String) {
        // Même apparence que les boutons du cœur.
        let button = Button::new(RichText::new(icons::FOLDER_OPEN).size(15.0))
            .min_size(Vec2::new(32.0, 24.0))
            .corner_radius(8.0);
        if ui.add(button).clicked() {
            open_notes_dir();
        }
    }
}

fn open_notes_dir() {
    let dir = notes_dir();
    let _ = std::fs::create_dir_all(&dir);
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    if let Err(e) = Command::new(opener).arg(&dir).spawn() {
        eprintln!(
            "Jovian / Dossier : impossible d'ouvrir {} : {e}",
            dir.display()
        );
    }
}
