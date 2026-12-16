//! ⌘F search bar, floating at the top right of the editor: the query, the match
//! count, previous / next and close. Matches are found by `crate::find`.

use eframe::egui::{
    self, Align2, CornerRadius, Frame, Id, Key, Margin, Order, Pos2, RichText, Stroke, TextEdit,
};
use egui_phosphor::regular as icons;

use super::theme::{self, radius};

/// What the bar asks the editor to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FindAction {
    /// The query changed: go back to the first match.
    Changed,
    Next,
    Previous,
    /// Escape or the cross: close the bar and select the current match.
    Close,
}

#[derive(Default)]
pub struct FindBar {
    pub open: bool,
    pub query: String,
    /// Index of the current match.
    pub current: usize,
    /// Give the field the focus on the next frame.
    focus: bool,
}

impl FindBar {
    /// Opens the bar (⌘F) with the query selected.
    pub fn open(&mut self) {
        self.open = true;
        self.focus = true;
    }

    /// Moves to the next or previous match among `count`, wrapping around.
    pub fn step(&mut self, count: usize, forward: bool) {
        if count == 0 {
            self.current = 0;
        } else if forward {
            self.current = (self.current + 1) % count;
        } else {
            self.current = (self.current + count - 1) % count;
        }
    }

    /// Draws the bar with its top right corner at `corner`. `count`: number of matches.
    pub fn show(&mut self, ctx: &egui::Context, corner: Pos2, count: usize) -> Option<FindAction> {
        let mut action = None;
        egui::Area::new(Id::unique("find-bar"))
            .order(Order::Foreground)
            .pivot(Align2::RIGHT_TOP)
            .fixed_pos(corner)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(radius::LG))
                    .shadow(theme::SHADOW_FLOAT)
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(icons::MAGNIFYING_GLASS)
                                    .size(17.0)
                                    .color(theme::TEXT_FAINT),
                            );
                            let field = ui.add(
                                TextEdit::singleline(&mut self.query)
                                    .frame(Frame::NONE)
                                    .text_color(theme::TEXT)
                                    .hint_text(
                                        RichText::new("Rechercher…").color(theme::TEXT_FAINT),
                                    )
                                    .desired_width(180.0),
                            );
                            if std::mem::take(&mut self.focus) {
                                field.request_focus();
                            }
                            if field.changed() {
                                action = Some(FindAction::Changed);
                            }
                            // A single-line field gives up the focus on Enter and Escape.
                            if field.lost_focus() {
                                let (enter, shift, escape) = ui.input(|i| {
                                    (
                                        i.key_pressed(Key::Enter),
                                        i.modifiers.shift,
                                        i.key_pressed(Key::Escape),
                                    )
                                });
                                if escape {
                                    action = Some(FindAction::Close);
                                } else if enter {
                                    action = Some(if shift {
                                        FindAction::Previous
                                    } else {
                                        FindAction::Next
                                    });
                                    field.request_focus();
                                }
                            }
                            let label = match count {
                                0 if self.query.is_empty() => String::new(),
                                0 => "Aucun résultat".to_owned(),
                                n => format!("{} / {n}", self.current + 1),
                            };
                            ui.label(RichText::new(label).size(13.5).color(theme::TEXT_DIM));
                            let small = |icon: &str| {
                                egui::Button::new(RichText::new(icon).size(16.0)).frame(false)
                            };
                            if ui.add(small(icons::CARET_UP)).clicked() {
                                action = Some(FindAction::Previous);
                            }
                            if ui.add(small(icons::CARET_DOWN)).clicked() {
                                action = Some(FindAction::Next);
                            }
                            if ui.add(small(icons::X)).clicked() {
                                action = Some(FindAction::Close);
                            }
                        });
                    });
            });
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_wrap_around() {
        let mut bar = FindBar::default();
        bar.step(3, false);
        assert_eq!(bar.current, 2);
        bar.step(3, true);
        assert_eq!(bar.current, 0);
        bar.step(0, true);
        assert_eq!(bar.current, 0);
    }
}
