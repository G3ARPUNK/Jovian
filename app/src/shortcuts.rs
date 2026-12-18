//! Keyboard shortcuts. `Modifiers::COMMAND` is ⌘ on macOS and Ctrl on Windows / Linux.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};

/// A shortcut the app reacts to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shortcut {
    /// ⌘S: save.
    Save,
    /// ⌘F: open or close the search bar.
    Find,
    /// ⌘L: notes panel, focus in its search field.
    Notes,
    /// ⌘?: open or close Ask Jovian.
    Ask,
    /// ⌘N: new note.
    NewNote,
    /// ⌘⇧N: open a file.
    OpenFile,
}

/// Most specific first: egui ignores an extra Shift when matching, so ⌘⇧N must be
/// checked before ⌘N, or it would also create a note. "?" is the logical key, so ⌘?
/// works whatever the layout (Shift+/ in QWERTY, Shift+, in AZERTY).
const SHORTCUTS: [(KeyboardShortcut, Shortcut); 6] = [
    (
        KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::N),
        Shortcut::OpenFile,
    ),
    (
        KeyboardShortcut::new(Modifiers::COMMAND, Key::N),
        Shortcut::NewNote,
    ),
    (
        KeyboardShortcut::new(Modifiers::COMMAND, Key::S),
        Shortcut::Save,
    ),
    (
        KeyboardShortcut::new(Modifiers::COMMAND, Key::F),
        Shortcut::Find,
    ),
    (
        KeyboardShortcut::new(Modifiers::COMMAND, Key::L),
        Shortcut::Notes,
    ),
    (
        KeyboardShortcut::new(Modifiers::COMMAND, Key::Questionmark),
        Shortcut::Ask,
    ),
];

/// The shortcut pressed this frame, if any (its key is consumed).
pub fn read(ctx: &egui::Context) -> Option<Shortcut> {
    ctx.input_mut(|i| {
        SHORTCUTS
            .iter()
            .find(|(keys, _)| i.consume_shortcut(keys))
            .map(|(_, shortcut)| *shortcut)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, RawInput};

    fn press(key: Key, modifiers: Modifiers) -> Option<Shortcut> {
        let ctx = Context::default();
        let input = RawInput {
            events: vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let mut found = None;
        let mut output = ctx.run_ui(input, |ui| found = read(ui.ctx()));
        output.textures_delta.clear();
        found
    }

    #[test]
    fn shift_n_opens_a_file_not_a_note() {
        let shift = Modifiers::COMMAND.plus(Modifiers::SHIFT);
        assert_eq!(press(Key::N, shift), Some(Shortcut::OpenFile));
        assert_eq!(press(Key::N, Modifiers::COMMAND), Some(Shortcut::NewNote));
    }

    #[test]
    fn question_mark_with_shift() {
        let shift = Modifiers::COMMAND.plus(Modifiers::SHIFT);
        assert_eq!(press(Key::Questionmark, shift), Some(Shortcut::Ask));
    }

    #[test]
    fn other_shortcuts() {
        assert_eq!(press(Key::S, Modifiers::COMMAND), Some(Shortcut::Save));
        assert_eq!(press(Key::F, Modifiers::COMMAND), Some(Shortcut::Find));
        assert_eq!(press(Key::L, Modifiers::COMMAND), Some(Shortcut::Notes));
    }

    #[test]
    fn no_command_no_shortcut() {
        assert_eq!(press(Key::N, Modifiers::NONE), None);
        assert_eq!(press(Key::Questionmark, Modifiers::SHIFT), None);
    }
}
