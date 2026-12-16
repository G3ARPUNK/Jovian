//! Right panel: list of saved notes, with a cross to move each note
//! to the trash, and a right-click to rename it.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Align, FontId, Key, Layout, RichText, ScrollArea, Vec2};
use egui_phosphor::regular as icons;

use super::theme::{self, motion};
use super::widgets;

const HEIGHT: f32 = 52.0;

/// Note being renamed: its path and the typed name.
pub struct Renaming {
    pub path: PathBuf,
    pub text: String,
    /// The field has already received focus (it is given only once, when opening).
    focused: bool,
}

/// Notes search, at the top of the panel.
#[derive(Default)]
pub struct Search {
    pub query: String,
    /// Give the field the focus on the next frame (when the panel opens).
    pub focus: bool,
}

/// Result of one display of the panel.
#[derive(Default)]
pub struct SidebarOutput {
    /// Clicked note, to open.
    pub clicked: Option<PathBuf>,
    /// Note whose cross was clicked, to move to the trash.
    pub deleted: Option<PathBuf>,
    /// Rename confirmed (Enter or click elsewhere): the note and its new name.
    pub renamed: Option<(PathBuf, String)>,
}

/// Whether `note` matches the search `query` (already lowercase): in its title or its text.
pub fn matches(note: &crate::notes::NoteEntry, query: &str) -> bool {
    query.is_empty()
        || note.title.to_lowercase().contains(query)
        || note.body.to_lowercase().contains(query)
}

/// Draws the search field and the list. `search` filters the notes; Escape in the
/// field clears it.  `failed` is the note whose deletion failed: a warning replaces
/// its cross. `opened_at` is the time (egui) the panel was opened: the cards then
/// slide into place one after another. `renaming`: the note whose name is being
/// changed (a field replaces its card; Escape cancels).
pub fn show(
    ui: &mut egui::Ui,
    notes: &[crate::notes::NoteEntry],
    current: Option<&Path>,
    failed: Option<&Path>,
    opened_at: f64,
    renaming: &mut Option<Renaming>,
    search: &mut Search,
) -> SidebarOutput {
    let mut out = SidebarOutput::default();
    let field = widgets::search_field(ui, &mut search.query);
    if std::mem::take(&mut search.focus) {
        field.request_focus();
    }
    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
        search.query.clear();
    }
    ui.add_space(10.0);
    let lower = search.query.trim().to_lowercase();
    let shown: Vec<&crate::notes::NoteEntry> =
        notes.iter().filter(|n| matches(n, &lower)).collect();
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        if shown.is_empty() {
            let empty = if notes.is_empty() {
                "Aucune note"
            } else {
                "Aucun résultat"
            };
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(icons::CLOUD)
                        .font(FontId::proportional(34.0))
                        .color(theme::TEXT_FAINT),
                );
                ui.label(RichText::new(empty).color(theme::TEXT_DIM));
            });
        }
        for (i, note) in shown.into_iter().enumerate() {
            let is_current = current == Some(note.path.as_path());
            let failed = failed == Some(note.path.as_path());
            let delay = motion::STAGGER * i.min(12) as f32;
            let t = widgets::appear(ui, opened_at, delay, motion::SLOW);
            let size = Vec2::new(ui.available_width(), HEIGHT);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                // Entrance: fade and slide to the right.
                ui.multiply_opacity(t);
                ui.add_space((1.0 - t) * 28.0);
                ui.spacing_mut().item_spacing.x = 4.0;
                if let Some(r) = renaming.as_mut().filter(|r| r.path == note.path) {
                    let field = widgets::rename_field(ui, &mut r.text, HEIGHT);
                    if !r.focused {
                        field.request_focus();
                        r.focused = true;
                    } else if field.lost_focus() {
                        // Enter or click elsewhere: confirm. Escape: cancel.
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

    #[test]
    fn search_matches_title_and_text() {
        let note = NoteEntry {
            path: PathBuf::from("/tmp/a.md"),
            title: "Courses".into(),
            body: "# Courses\nPommes et Café".into(),
        };
        assert!(matches(&note, ""));
        assert!(matches(&note, "cours"));
        assert!(matches(&note, "café"));
        assert!(!matches(&note, "poires"));
    }

    /// Rename field: type a name, Enter confirms; Escape cancels.
    #[test]
    fn rename_field_commits_on_enter_and_cancels_on_escape() {
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let notes = [NoteEntry {
            path: PathBuf::from("/tmp/vieux.md"),
            title: "Vieux".into(),
            body: "# Vieux\ncontenu".into(),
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
                |ui| {
                    let mut search = Search::default();
                    out = show(ui, &notes, None, None, -10.0, renaming, &mut search);
                },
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
