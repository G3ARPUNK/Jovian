//! Confirmation window shown before unsaved changes would be lost (opening another
//! note or file, new note, closing the app).

use eframe::egui::{
    self, Align, CornerRadius, Frame, Id, Key, Layout, Margin, Modal, Modifiers, RichText,
};
use egui_phosphor::regular as icons;

use super::theme::{self, radius};

/// What the user chose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Save,
    Discard,
    Cancel,
}

/// Draws the window for the note called `name`. Returns the choice once made:
/// Enter saves, Escape or a click outside cancels.
pub fn show(ctx: &egui::Context, name: &str) -> Option<Choice> {
    let mut choice = None;
    let modal = Modal::new(Id::unique("confirm-unsaved"))
        .backdrop_color(theme::VEIL)
        .frame(
            Frame::new()
                .fill(theme::PANEL)
                .stroke(egui::Stroke::new(1.0, theme::BORDER))
                .corner_radius(CornerRadius::same(radius::XL))
                .shadow(theme::SHADOW_FLOAT)
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(
                RichText::new(format!(
                    "{}  Modifications non enregistrées",
                    icons::WARNING
                ))
                .size(17.0)
                .color(theme::ACCENT_BRIGHT),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "Enregistrer les modifications de « {name} » avant de continuer ?"
                    ))
                    .size(15.0)
                    .color(theme::TEXT_DIM),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let save = egui::Button::new(
                    RichText::new("Enregistrer")
                        .color(theme::ON_ACCENT)
                        .strong(),
                )
                .fill(theme::ACCENT);
                // Enter is consumed: it must not also reach the editor afterwards.
                let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                if ui.add(save).clicked() || enter {
                    choice = Some(Choice::Save);
                }
                if ui.button("Ne pas enregistrer").clicked() {
                    choice = Some(Choice::Discard);
                }
                if ui.button("Annuler").clicked() {
                    choice = Some(Choice::Cancel);
                }
            });
        });
    if choice.is_none() && modal.should_close() {
        choice = Some(Choice::Cancel);
    }
    choice
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, RawInput, TextEdit};

    use super::*;

    fn press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    /// No choice while waiting; Enter saves, Escape cancels.
    #[test]
    fn keyboard_choices() {
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let pass = |events: Vec<Event>| {
            let mut choice = None;
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| choice = show(ui.ctx(), "Ma note"),
            );
            output.textures_delta.clear();
            choice
        };
        assert_eq!(pass(vec![]), None);
        assert_eq!(pass(vec![press(Key::Enter)]), Some(Choice::Save));
        assert_eq!(pass(vec![press(Key::Escape)]), Some(Choice::Cancel));
    }

    /// The Enter that saves does not also insert a line break in the editor.
    #[test]
    fn enter_does_not_reach_the_editor() {
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let mut text = String::from("note");
        let mut choice = None;
        for events in [vec![], vec![press(Key::Enter)]] {
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    choice = show(ui.ctx(), "Ma note");
                    let editor = TextEdit::multiline(&mut text).id(Id::unique("ed")).show(ui);
                    editor.response.response.request_focus();
                },
            );
            output.textures_delta.clear();
        }
        assert_eq!(choice, Some(Choice::Save));
        assert_eq!(text, "note");
    }
}
