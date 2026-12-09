use std::path::PathBuf;

use eframe::egui::{
    self, CentralPanel, Color32, CornerRadius, FontFamily, FontId, Frame, Key, KeyboardShortcut,
    Margin, Modifiers, Panel, PointerButton, ScrollArea, TextEdit, TextStyle,
    text::{CCursor, CCursorRange},
    text_edit::TextEditOutput,
};
use jovian_plugin_api::{Editor, Plugin};

use crate::notes::{self, NoteEntry};
use crate::plugins;
use crate::ui::plugins_window::{PluginsWindow, WindowAction};
use crate::ui::{self, fonts, markdown, sidebar, topbar};

const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
/// Ouvre la fenêtre des plugins (sur macOS, le menu Jovian → Plugins… a le même raccourci).
const PLUGINS: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Comma);

pub struct JovianApp {
    text: String,
    /// Contenu tel qu'il est sur le disque, pour savoir s'il y a des changements non enregistrés.
    saved_text: String,
    current_path: Option<PathBuf>,
    preview: bool,
    sidebar_open: bool,
    notes: Vec<NoteEntry>,
    status: Option<String>,
    /// Plugins compilés dans ce binaire (voir `plugins-host`).
    plugins: Vec<Box<dyn Plugin>>,
    plugins_window: Option<PluginsWindow>,
    /// Sélection de l'éditeur à l'image précédente (le clic droit l'efface, voir `editor_menu`).
    last_selection: Option<CCursorRange>,
    /// Sélection sur laquelle agit le menu du clic droit, tant qu'il est ouvert.
    menu_selection: Option<CCursorRange>,
    #[cfg(target_os = "macos")]
    menu: Option<crate::menu::AppMenu>,
}

impl JovianApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_style(&cc.egui_ctx);
        let status = notes::ensure_dir()
            .err()
            .map(|e| format!("Impossible de créer le dossier des notes : {e}"));
        Self {
            text: String::new(),
            saved_text: String::new(),
            current_path: None,
            preview: false,
            sidebar_open: false,
            notes: notes::list(),
            status,
            plugins: jovian_plugins_host::load(),
            plugins_window: None,
            last_selection: None,
            menu_selection: None,
            #[cfg(target_os = "macos")]
            menu: crate::menu::AppMenu::install(&cc.egui_ctx),
        }
    }

    fn plugins_menu_clicked(&self) -> bool {
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.menu {
            return menu.take_plugins_clicked();
        }
        false
    }

    /// Fenêtre des plugins : ouverture, recompilation, relance.
    fn update_plugins_window(&mut self, ctx: &egui::Context) {
        let shortcut = ctx.input_mut(|i| i.consume_shortcut(&PLUGINS));
        if (self.plugins_menu_clicked() || shortcut) && self.plugins_window.is_none() {
            self.plugins_window = Some(PluginsWindow::open());
        }
        let Some(window) = &mut self.plugins_window else {
            return;
        };
        match window.show(ctx) {
            Some(WindowAction::Close) => self.plugins_window = None,
            Some(WindowAction::Rebuild(enabled)) => {
                if self.dirty() {
                    self.save();
                }
                let build = plugins::start_rebuild(&enabled, ctx.clone());
                if let Some(window) = &mut self.plugins_window {
                    window.set_build(build);
                }
            }
            Some(WindowAction::Relaunch) => {
                // Retirer la fenêtre tout de suite : elle renverrait `Relaunch` à chaque image,
                // ce qui lancerait plusieurs nouvelles instances.
                self.plugins_window = None;
                if self.dirty() {
                    self.save();
                }
                match plugins::relaunch() {
                    // Quitter immédiatement (la note est enregistrée) : une seule instance de Jovian.
                    Ok(()) => std::process::exit(0),
                    Err(e) => {
                        self.status = Some(format!(
                            "Compilation réussie, mais impossible de relancer l'app : {e}. Relance-la à la main."
                        ));
                    }
                }
            }
            None => {}
        }
    }

    /// Menu du clic droit sur du texte sélectionné, rempli par les plugins.
    fn editor_menu(&mut self, ui: &mut egui::Ui, output: TextEditOutput) {
        if !self.plugins.iter().any(|p| p.has_editor_menu()) {
            return;
        }
        let response = output.response.response;
        let mut state = output.state;

        // egui place le curseur au clic, même au clic droit, ce qui efface la sélection :
        // on remet celle de l'image précédente et on la garde pour le menu.
        let right_press =
            response.hovered() && ui.input(|i| i.pointer.button_pressed(PointerButton::Secondary));
        if right_press {
            self.menu_selection = self.last_selection.filter(|r| !r.is_empty());
            if let Some(range) = self.menu_selection {
                state.cursor.set_char_range(Some(range));
                state.clone().store(ui.ctx(), response.id);
            }
        }
        self.last_selection = state.cursor.char_range();

        let Some(range) = self.menu_selection else {
            return;
        };
        let chars = range.as_sorted_char_range();
        let mut editor = Editor {
            selection: byte_offset(&self.text, chars.start.0)..byte_offset(&self.text, chars.end.0),
            text: &mut self.text,
        };
        let before = (editor.text.clone(), editor.selection.clone());
        let plugins = &mut self.plugins;
        let menu = response.context_menu(|ui| {
            for p in plugins.iter_mut().filter(|p| p.has_editor_menu()) {
                p.editor_menu(ui, &mut editor);
            }
        });
        if (editor.text.as_str(), &editor.selection) != (before.0.as_str(), &before.1) {
            // Un plugin a modifié le texte : réappliquer la sélection dans l'éditeur.
            let range = CCursorRange::two(
                CCursor::new(char_offset(editor.text, editor.selection.start)),
                CCursor::new(char_offset(editor.text, editor.selection.end)),
            );
            state.cursor.set_char_range(Some(range));
            state.store(ui.ctx(), response.id);
            response.request_focus();
            self.last_selection = Some(range);
        }
        // Le menu s'ouvre au relâchement du clic droit : ne l'oublier qu'une fois refermé.
        if menu.is_none() && !right_press && !ui.input(|i| i.pointer.secondary_down()) {
            self.menu_selection = None;
        }
    }

    fn dirty(&self) -> bool {
        self.text != self.saved_text
    }

    fn save(&mut self) {
        if self.plugins.iter_mut().any(|p| p.on_save(&self.text)) {
            self.saved_text = self.text.clone();
            return;
        }
        match notes::save(self.current_path.as_deref(), &self.text) {
            Ok(path) => {
                self.current_path = Some(path);
                self.saved_text = self.text.clone();
                self.status = None;
                self.notes = notes::list();
            }
            Err(e) => self.status = Some(format!("Erreur d'enregistrement : {e}")),
        }
    }

    fn new_note(&mut self) {
        self.text.clear();
        self.saved_text.clear();
        self.current_path = None;
        self.preview = false;
    }

    fn open(&mut self, path: PathBuf) {
        match notes::load(&path) {
            Ok(text) => {
                self.saved_text = text.clone();
                self.text = text;
                self.current_path = Some(path);
                self.status = None;
            }
            Err(e) => self.status = Some(format!("Impossible d'ouvrir la note : {e}")),
        }
    }
}

impl eframe::App for JovianApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        ui::BG.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.ctx().input_mut(|i| i.consume_shortcut(&SAVE)) {
            self.save();
        }
        let ctx = ui.ctx().clone();
        self.update_plugins_window(&ctx);

        // Barre du haut (sous les boutons macOS).
        let state = topbar::TopbarState {
            preview: self.preview,
            sidebar_open: self.sidebar_open,
            dirty: self.dirty(),
        };
        let mut action = None;
        Panel::top("topbar")
            .exact_size(38.0)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(ui::BAR)
                    .inner_margin(Margin::symmetric(10, 0)),
            )
            .show(ui, |ui| {
                let plugins = &mut self.plugins;
                let text = &mut self.text;
                action = topbar::show(ui, &state, |ui| {
                    for p in plugins.iter_mut() {
                        p.toolbar_ui(ui, text);
                    }
                });
            });
        match action {
            Some(topbar::TopbarAction::NewNote) => self.new_note(),
            Some(topbar::TopbarAction::ToggleSidebar) => {
                self.sidebar_open = !self.sidebar_open;
                if self.sidebar_open {
                    self.notes = notes::list();
                }
            }
            Some(topbar::TopbarAction::TogglePreview) => self.preview = !self.preview,
            None => {}
        }

        if let Some(status) = &self.status {
            Panel::bottom("status")
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(ui::BAR)
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| {
                    ui.colored_label(Color32::from_rgb(0xe0, 0x80, 0x70), status)
                });
        }

        // Panneau des notes.
        if self.sidebar_open {
            let mut out = sidebar::SidebarOutput::default();
            Panel::right("notes")
                .resizable(true)
                .default_size(320.0)
                .size_range(200.0..=500.0)
                .show_separator_line(false)
                // Le panneau a le même fond que l'éditeur ; le cadre sombre arrondi est dessiné dedans.
                .frame(Frame::new().fill(ui::BG).inner_margin(Margin {
                    left: 4,
                    right: 8,
                    top: 8,
                    bottom: 8,
                }))
                .show(ui, |ui| {
                    Frame::new()
                        .fill(ui::BAR)
                        .corner_radius(CornerRadius::same(18))
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            let plugins = &mut self.plugins;
                            out = sidebar::show(
                                ui,
                                &self.notes,
                                self.current_path.as_deref(),
                                |ui, path| {
                                    plugins
                                        .iter_mut()
                                        .fold(false, |changed, p| p.note_ui(ui, path) | changed)
                                },
                            );
                        });
                });
            if out.changed {
                self.notes = notes::list();
                // La note ouverte a été supprimée par un plugin : repartir d'une note vide.
                if self.current_path.as_ref().is_some_and(|p| !p.exists()) {
                    self.new_note();
                }
            }
            if let Some(path) = out.clicked.filter(|p| p.exists()) {
                self.open(path);
            }
        }

        // Éditeur / rendu.
        CentralPanel::no_frame()
            .frame(
                Frame::new()
                    .fill(ui::BG)
                    .inner_margin(Margin::symmetric(24, 16)),
            )
            .show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    if self.preview {
                        markdown::show(ui, &self.text);
                    } else {
                        let editor = TextEdit::multiline(&mut self.text)
                            .frame(Frame::NONE)
                            .font(TextStyle::Body)
                            .text_color(ui::TEXT)
                            .hint_text("# Nouvelle note")
                            .desired_width(f32::INFINITY)
                            .desired_rows(30)
                            .lock_focus(true);
                        let output = editor.show(ui);
                        let response = output.response.response.clone();
                        if self.text.is_empty() && !response.has_focus() {
                            response.request_focus();
                        }
                        self.editor_menu(ui, output);
                    }
                });
            });
    }
}

/// Position en octets du `chars`-ième caractère de `text`.
fn byte_offset(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(i, _)| i)
}

/// Nombre de caractères avant la position `bytes` de `text`.
fn char_offset(text: &str, bytes: usize) -> usize {
    // Robuste même si un plugin donne une position au milieu d'un caractère.
    text.char_indices().take_while(|(i, _)| *i < bytes).count()
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_fonts(fonts::definitions());

    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(18.0, FontFamily::Proportional));
        style.visuals.panel_fill = ui::BG;
        style.visuals.override_text_color = Some(ui::TEXT);
    });
}
