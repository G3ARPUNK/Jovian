use std::path::PathBuf;

use eframe::egui::{
    self, CentralPanel, Color32, CornerRadius, FontFamily, FontId, Frame, Key, KeyboardShortcut,
    Margin, Modifiers, Panel, ScrollArea, TextEdit, TextStyle,
};
use jovian_plugin_api::Plugin;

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
            let mut to_open = None;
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
                            to_open = sidebar::show(ui, &self.notes, self.current_path.as_deref());
                        });
                });
            if let Some(path) = to_open {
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
                        let response = ui.add(editor);
                        if self.text.is_empty() && !response.has_focus() {
                            response.request_focus();
                        }
                    }
                });
            });
    }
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
