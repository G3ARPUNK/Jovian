//! Panneau de droite : liste des notes enregistrées, avec une croix pour mettre
//! chaque note à la corbeille.

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, RichText, Role,
    ScrollArea, Sense, Stroke, StrokeKind, TextWrapMode, Vec2, WidgetInfo, WidgetText,
};
use egui_phosphor::regular as icons;

use super::{NOTE_BUTTON, TEXT, fonts};

const HEIGHT: f32 = 52.0;
const RADIUS: u8 = 16;
/// Couleur au survol (le bouton s'éclaircit progressivement vers celle-ci).
const NOTE_HOVER: Color32 = Color32::from_rgb(0xa2, 0xa2, 0xa2);
/// Note actuellement ouverte.
const NOTE_CURRENT: Color32 = Color32::from_rgb(0xb0, 0xb0, 0xb0);
const NOTE_CURRENT_HOVER: Color32 = Color32::from_rgb(0xc0, 0xc0, 0xc0);
/// Croix de suppression, au repos et au survol (ou après un échec).
const DELETE_IDLE: Color32 = Color32::from_rgb(0x8a, 0x8a, 0x8a);
const DELETE_HOVER: Color32 = Color32::from_rgb(0xe0, 0x70, 0x60);

/// Résultat d'un affichage du panneau.
#[derive(Default)]
pub struct SidebarOutput {
    /// Note cliquée, à ouvrir.
    pub clicked: Option<PathBuf>,
    /// Note dont la croix a été cliquée, à mettre à la corbeille.
    pub deleted: Option<PathBuf>,
}

/// Dessine la liste. `failed` est la note dont la suppression a échoué : un avertissement
/// remplace sa croix.
pub fn show(
    ui: &mut egui::Ui,
    notes: &[crate::notes::NoteEntry],
    current: Option<&Path>,
    failed: Option<&Path>,
) -> SidebarOutput {
    let mut out = SidebarOutput::default();
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        if notes.is_empty() {
            ui.add_space(8.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Aucune note").weak()));
        }
        for note in notes {
            let is_current = current == Some(note.path.as_path());
            let size = Vec2::new(ui.available_width(), HEIGHT);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let failed = failed == Some(note.path.as_path());
                if delete_button(ui, failed).clicked() {
                    out.deleted = Some(note.path.clone());
                }
                if note_button(ui, &note.title, is_current).clicked() {
                    out.clicked = Some(note.path.clone());
                }
            });
        }
    });
    out
}

fn note_button(ui: &mut egui::Ui, title: &str, is_current: bool) -> egui::Response {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        // Transition douce (≈ 0,1 s) entre la couleur normale et celle du survol.
        let t = ui.ctx().animate_bool(response.id, response.hovered());
        let (base, hover) = if is_current {
            (NOTE_CURRENT, NOTE_CURRENT_HOVER)
        } else {
            (NOTE_BUTTON, NOTE_HOVER)
        };
        let mut fill = base.lerp_to_gamma(hover, t);
        if response.is_pointer_button_down_on() {
            fill = fill.gamma_multiply(0.9);
        }

        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
        if response.has_focus() {
            // Navigation au clavier (Tab) : contour visible.
            painter.rect_stroke(
                rect.shrink(1.0),
                CornerRadius::same(RADIUS),
                Stroke::new(2.0, TEXT),
                StrokeKind::Inside,
            );
        }

        // Titre centré, tronqué avec « … » s'il est trop long.
        let text = WidgetText::from(
            RichText::new(title)
                .font(FontId::new(17.0, fonts::bold()))
                .color(Color32::WHITE),
        );
        let galley = text.into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            rect.width() - 24.0,
            egui::TextStyle::Body,
        );
        let pos = Align2::CENTER_CENTER
            .align_size_within_rect(galley.size(), rect)
            .min;
        ui.painter().galley(pos, galley, Color32::WHITE);
    }
    response
}

fn delete_button(ui: &mut egui::Ui, failed: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Supprimer la note"));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    let color = if failed || response.hovered() || response.has_focus() {
        DELETE_HOVER
    } else {
        DELETE_IDLE
    };
    let icon = if failed { icons::WARNING } else { icons::X };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(18.0),
        color,
    );
    response
}
