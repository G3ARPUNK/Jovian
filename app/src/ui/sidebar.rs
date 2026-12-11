//! Panneau de droite : liste des notes enregistrées, avec une croix pour mettre
//! chaque note à la corbeille.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, Vec2};
use egui_phosphor::regular as icons;

use super::theme::{self, motion};
use super::widgets;

const HEIGHT: f32 = 52.0;

/// Résultat d'un affichage du panneau.
#[derive(Default)]
pub struct SidebarOutput {
    /// Note cliquée, à ouvrir.
    pub clicked: Option<PathBuf>,
    /// Note dont la croix a été cliquée, à mettre à la corbeille.
    pub deleted: Option<PathBuf>,
}

/// Dessine la liste. `failed` est la note dont la suppression a échoué : un avertissement
/// remplace sa croix. `opened_at` est l'heure (egui) d'ouverture du panneau : les cartes
/// glissent alors en place l'une après l'autre.
pub fn show(
    ui: &mut egui::Ui,
    notes: &[crate::notes::NoteEntry],
    current: Option<&Path>,
    failed: Option<&Path>,
    opened_at: f64,
) -> SidebarOutput {
    let mut out = SidebarOutput::default();
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        if notes.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(icons::CLOUD)
                        .font(FontId::proportional(34.0))
                        .color(theme::TEXT_FAINT),
                );
                ui.label(RichText::new("Aucune note").color(theme::TEXT_DIM));
            });
        }
        for (i, note) in notes.iter().enumerate() {
            let is_current = current == Some(note.path.as_path());
            let failed = failed == Some(note.path.as_path());
            let delay = motion::STAGGER * i.min(12) as f32;
            let t = widgets::appear(ui, opened_at, delay, motion::SLOW);
            let size = Vec2::new(ui.available_width(), HEIGHT);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                // Apparition : fondu et glissement vers la droite.
                ui.multiply_opacity(t);
                ui.add_space((1.0 - t) * 28.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                if widgets::delete_button(ui, failed).clicked() {
                    out.deleted = Some(note.path.clone());
                }
                if widgets::note_card(ui, &note.title, is_current, HEIGHT).clicked() {
                    out.clicked = Some(note.path.clone());
                }
            });
        }
    });
    out
}
