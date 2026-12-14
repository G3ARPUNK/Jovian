//! Panneau de droite : liste des notes enregistrées, avec une croix pour mettre
//! chaque note à la corbeille, et un clic droit pour la renommer.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Align, FontId, Key, Layout, RichText, ScrollArea, Vec2};
use egui_phosphor::regular as icons;

use super::theme::{self, motion};
use super::widgets;

const HEIGHT: f32 = 52.0;

/// Note en cours de renommage : son chemin et le nom tapé.
pub struct Renaming {
    pub path: PathBuf,
    pub text: String,
    /// Le champ a déjà reçu le focus (on le lui donne une seule fois, à l'ouverture).
    focused: bool,
}

/// Résultat d'un affichage du panneau.
#[derive(Default)]
pub struct SidebarOutput {
    /// Note cliquée, à ouvrir.
    pub clicked: Option<PathBuf>,
    /// Note dont la croix a été cliquée, à mettre à la corbeille.
    pub deleted: Option<PathBuf>,
    /// Renommage validé (Entrée ou clic ailleurs) : la note et son nouveau nom.
    pub renamed: Option<(PathBuf, String)>,
}

/// Dessine la liste. `failed` est la note dont la suppression a échoué : un avertissement
/// remplace sa croix. `opened_at` est l'heure (egui) d'ouverture du panneau : les cartes
/// glissent alors en place l'une après l'autre. `renaming` : la note dont le nom est en
/// train d'être changé (un champ remplace sa carte ; Échap annule).
pub fn show(
    ui: &mut egui::Ui,
    notes: &[crate::notes::NoteEntry],
    current: Option<&Path>,
    failed: Option<&Path>,
    opened_at: f64,
    renaming: &mut Option<Renaming>,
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
                if let Some(r) = renaming.as_mut().filter(|r| r.path == note.path) {
                    let field = widgets::rename_field(ui, &mut r.text, HEIGHT);
                    if !r.focused {
                        field.request_focus();
                        r.focused = true;
                    } else if field.lost_focus() {
                        // Entrée ou clic ailleurs : on valide. Échap : on annule.
                        if !ui.input(|i| i.key_pressed(Key::Escape)) {
                            out.renamed = Some((r.path.clone(), r.text.clone()));
                        }
                        *renaming = None;
                    }
                    return;
                }
                if widgets::delete_button(ui, failed).clicked() {
                    out.deleted = Some(note.path.clone());
                }
                let card = widgets::note_card(ui, &note.title, is_current, HEIGHT);
                if card.clicked() {
                    out.clicked = Some(note.path.clone());
                }
                card.context_menu(|ui| {
                    ui.set_min_width(150.0);
                    if ui
                        .button(format!("{}   Renommer", icons::PENCIL_SIMPLE))
                        .clicked()
                    {
                        *renaming = Some(Renaming {
                            path: note.path.clone(),
                            text: note.title.clone(),
                            focused: false,
                        });
                        ui.close();
                    }
                });
            });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Modifiers, RawInput};

    use super::*;
    use crate::notes::NoteEntry;

    /// Champ de renommage : on tape un nom, Entrée valide ; Échap annule.
    #[test]
    fn rename_field_commits_on_enter_and_cancels_on_escape() {
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let notes = [NoteEntry {
            path: PathBuf::from("/tmp/vieux.md"),
            title: "Vieux".into(),
        }];
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let select_all = Event::Key {
            key: Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let pass = |renaming: &mut Option<Renaming>, events: Vec<Event>| {
            let mut out = SidebarOutput::default();
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| out = show(ui, &notes, None, None, -10.0, renaming),
            );
            output.textures_delta.clear();
            out.renamed
        };
        let start = || {
            Some(Renaming {
                path: notes[0].path.clone(),
                text: notes[0].title.clone(),
                focused: false,
            })
        };

        let mut renaming = start();
        pass(&mut renaming, vec![]);
        pass(
            &mut renaming,
            vec![select_all.clone(), Event::Text("Neuf".into())],
        );
        let renamed = pass(&mut renaming, vec![key(Key::Enter)]);
        assert_eq!(renamed, Some((notes[0].path.clone(), "Neuf".into())));
        assert!(renaming.is_none());

        let mut renaming = start();
        pass(&mut renaming, vec![]);
        pass(&mut renaming, vec![select_all, Event::Text("Autre".into())]);
        assert_eq!(pass(&mut renaming, vec![key(Key::Escape)]), None);
        assert!(renaming.is_none());
    }
}
