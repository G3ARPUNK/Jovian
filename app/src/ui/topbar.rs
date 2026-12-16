//! Top bar: the buttons, aligned to the right.

use eframe::egui::{self, Align, Layout};
use egui_phosphor::regular as icons;

use super::widgets::{icon_button, save_indicator};

/// Action triggered by a bar button.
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

/// Draws the buttons and returns the clicked action, if any.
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
        // Ask Jovian: video call with Jovian (Claude) about the current note.
        if icon_button(ui, icons::ALIEN, state.ask_open).clicked() {
            action = Some(TopbarAction::ToggleAsk);
        }
        // "Unsaved" dot (⌘S to save), then a check mark after saving.
        save_indicator(ui, state.dirty);
        if icon_button(ui, icons::FOLDER_OPEN, false).clicked() {
            action = Some(TopbarAction::OpenFolder);
        }
        // Open any text file from disk.
        if icon_button(ui, icons::FILE_ARROW_UP, false).clicked() {
            action = Some(TopbarAction::OpenFile);
        }
    });
    action
}
