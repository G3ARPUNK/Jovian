//! Barre du haut : les boutons, alignés à droite.

use eframe::egui::{self, Align, Layout};
use egui_phosphor::regular as icons;

use super::widgets::{icon_button, save_indicator};

/// Action déclenchée par un bouton de la barre.
pub enum TopbarAction {
    NewNote,
    ToggleSidebar,
    TogglePreview,
    ToggleAsk,
    OpenFolder,
    OpenFile,
}

pub struct TopbarState {
    pub preview: bool,
    pub sidebar_open: bool,
    pub ask_open: bool,
    pub dirty: bool,
}

/// Dessine les boutons et retourne l'action cliquée, s'il y en a une.
pub fn show(ui: &mut egui::Ui, state: &TopbarState) -> Option<TopbarAction> {
    let mut action = None;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        if icon_button(ui, icons::NOTE_PENCIL, false).clicked() {
            action = Some(TopbarAction::NewNote);
        }
        if icon_button(ui, icons::SIDEBAR_SIMPLE, state.sidebar_open).clicked() {
            action = Some(TopbarAction::ToggleSidebar);
        }
        if icon_button(ui, "MD", state.preview).clicked() {
            action = Some(TopbarAction::TogglePreview);
        }
        // Ask Jovian : appel vidéo avec Jovian (Claude) sur la note en cours.
        if icon_button(ui, icons::ALIEN, state.ask_open).clicked() {
            action = Some(TopbarAction::ToggleAsk);
        }
        // Point « non enregistré » (⌘S pour enregistrer), puis coche après l'enregistrement.
        save_indicator(ui, state.dirty);
        if icon_button(ui, icons::FOLDER_OPEN, false).clicked() {
            action = Some(TopbarAction::OpenFolder);
        }
        // Ouvrir n'importe quel `.md` ou `.txt` du disque.
        if icon_button(ui, icons::FILE_ARROW_UP, false).clicked() {
            action = Some(TopbarAction::OpenFile);
        }
    });
    action
}
