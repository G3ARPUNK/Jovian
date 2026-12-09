//! Barre du haut : les boutons du cœur, alignés à droite.

use eframe::egui::{self, Align, Button, Layout, RichText, Vec2};
use egui_phosphor::regular as icons;

/// Action déclenchée par un bouton de la barre.
pub enum TopbarAction {
    NewNote,
    ToggleSidebar,
    TogglePreview,
}

pub struct TopbarState {
    pub preview: bool,
    pub sidebar_open: bool,
    pub dirty: bool,
}

/// Dessine les boutons et retourne l'action cliquée, s'il y en a une.
/// `extra` permet aux plugins d'ajouter leurs boutons à gauche de ceux du cœur.
pub fn show(
    ui: &mut egui::Ui,
    state: &TopbarState,
    extra: impl FnOnce(&mut egui::Ui),
) -> Option<TopbarAction> {
    let mut action = None;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let size = Vec2::new(32.0, 24.0);

        if icon_button(ui, icons::NOTE_PENCIL, false, size).clicked() {
            action = Some(TopbarAction::NewNote);
        }
        if icon_button(ui, icons::SIDEBAR_SIMPLE, state.sidebar_open, size).clicked() {
            action = Some(TopbarAction::ToggleSidebar);
        }
        if icon_button(ui, "MD", state.preview, size).clicked() {
            action = Some(TopbarAction::TogglePreview);
        }
        if state.dirty {
            // Indicateur « non enregistré » (⌘S pour enregistrer).
            ui.label(RichText::new("●").size(10.0).weak());
        }

        extra(ui);
    });
    action
}

fn icon_button(ui: &mut egui::Ui, label: &str, selected: bool, size: Vec2) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).size(15.0))
            .selected(selected)
            .min_size(size)
            .corner_radius(8.0),
    )
}
