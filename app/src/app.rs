use std::path::PathBuf;

use eframe::egui::{
    self, Align2, CentralPanel, CornerRadius, Frame, Id, Key, KeyboardShortcut, Margin, Modifiers,
    Order, Panel, PointerButton, Rect, RichText, ScrollArea, Stroke, TextEdit, TextStyle, Vec2,
    text::{CCursor, CCursorRange},
    text_edit::TextEditOutput,
};
use egui_phosphor::regular as icons;

use crate::files;
use crate::format::{self, Style};
use crate::notes::{self, NoteEntry};
use crate::ui::ask_panel::AskPanel;
use crate::ui::theme::{self, motion};
use crate::ui::{markdown, sidebar, topbar, vapeur, widgets};

const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);

pub struct JovianApp {
    text: String,
    /// Contenu tel qu'il est sur le disque, pour savoir s'il y a des changements non enregistrés.
    saved_text: String,
    current_path: Option<PathBuf>,
    preview: bool,
    sidebar_open: bool,
    /// Panneau Ask Jovian (à droite, comme celui des notes : un seul des deux à la fois).
    ask_open: bool,
    ask: AskPanel,
    notes: Vec<NoteEntry>,
    status: Option<String>,
    /// Dernier message affiché, gardé pendant que la bulle disparaît.
    toast_text: String,
    /// Note dont la mise à la corbeille a échoué (un avertissement remplace sa croix).
    delete_failed: Option<PathBuf>,
    /// Note en cours de renommage dans le panneau (clic droit → Renommer).
    renaming: Option<sidebar::Renaming>,
    /// Sélection de l'éditeur à l'image précédente (le clic droit l'efface, voir `editor_menu`).
    last_selection: Option<CCursorRange>,
    /// Sélection sur laquelle agit le menu du clic droit, tant qu'il est ouvert.
    menu_selection: Option<CCursorRange>,
    /// Heure (egui) d'ouverture du panneau des notes, pour l'apparition des cartes.
    sidebar_opened_at: f64,
    /// Le contenu affiché a changé (autre note, aperçu MD) : il apparaît en fondu.
    view_changed: bool,
    view_since: f64,
    /// Position de défilement imposée pendant une sélection à la souris (voir `edge_scroll`).
    drag_scroll: Option<f32>,
    #[cfg(target_os = "macos")]
    _menu: Option<muda::Menu>,
}

impl JovianApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let status = notes::ensure_dir()
            .err()
            .map(|e| format!("Impossible de créer le dossier des notes : {e}"));
        Self {
            text: String::new(),
            saved_text: String::new(),
            current_path: None,
            preview: false,
            sidebar_open: false,
            ask_open: false,
            ask: AskPanel::default(),
            notes: notes::list(),
            toast_text: status.clone().unwrap_or_default(),
            status,
            delete_failed: None,
            renaming: None,
            last_selection: None,
            menu_selection: None,
            sidebar_opened_at: 0.0,
            view_changed: false,
            view_since: 0.0,
            drag_scroll: None,
            #[cfg(target_os = "macos")]
            _menu: crate::menu::install(),
        }
    }

    /// Menu du clic droit sur du texte sélectionné : mise en forme (voir `format`).
    fn editor_menu(&mut self, ui: &mut egui::Ui, output: TextEditOutput) {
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
        let mut selection =
            byte_offset(&self.text, chars.start.0)..byte_offset(&self.text, chars.end.0);
        let text = &mut self.text;
        let mut applied = false;
        let menu = response.context_menu(|ui| {
            ui.set_min_width(170.0);
            for (label, style) in format::ACTIONS {
                if ui
                    .button(format!("{}   {label}", style_icon(style)))
                    .clicked()
                {
                    format::apply(text, &mut selection, style);
                    applied = true;
                    ui.close();
                }
            }
        });
        if applied {
            // Le texte a changé : réappliquer la sélection dans l'éditeur.
            let range = CCursorRange::two(
                CCursor::new(char_offset(&self.text, selection.start)),
                CCursor::new(char_offset(&self.text, selection.end)),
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
        self.view_changed = true;
    }

    /// Met la note à la corbeille. Si c'était la note ouverte, l'éditeur repart d'une note vide.
    fn delete(&mut self, path: PathBuf) {
        match notes::trash(&path) {
            Ok(()) => {
                self.delete_failed = None;
                self.notes = notes::list();
                if self.current_path.as_ref() == Some(&path) {
                    self.new_note();
                }
            }
            Err(e) => {
                self.status = Some(format!("Impossible de supprimer la note : {e}"));
                self.delete_failed = Some(path);
            }
        }
    }

    /// Renomme une note (titre et nom du fichier). Si c'est la note ouverte, l'éditeur
    /// suit : nouveau chemin et nouveau titre, sans perdre les changements non enregistrés.
    fn rename(&mut self, path: PathBuf, title: String) {
        let dirty = self.dirty();
        match notes::rename(&path, &title) {
            Ok(new) => {
                if self.current_path.as_ref() == Some(&path) {
                    self.saved_text = notes::load(&new).unwrap_or_default();
                    self.text = if dirty {
                        notes::set_heading(&self.text, title.trim())
                    } else {
                        self.saved_text.clone()
                    };
                    self.current_path = Some(new);
                }
                self.notes = notes::list();
            }
            Err(e) => self.status = Some(format!("Impossible de renommer la note : {e}")),
        }
    }

    /// Bulle d'erreur flottante en bas de la fenêtre : elle monte avec un petit rebond
    /// et redescend en s'effaçant quand l'erreur disparaît.
    fn toast(&mut self, ctx: &egui::Context) {
        if let Some(status) = &self.status {
            self.toast_text.clone_from(status);
        }
        let t = ctx.animate_bool_with_time_and_easing(
            Id::unique("toast"),
            self.status.is_some(),
            motion::SLOW,
            motion::back_out,
        );
        if t <= 0.0 {
            return;
        }
        egui::Area::new(Id::unique("toast-area"))
            .anchor(
                Align2::CENTER_BOTTOM,
                Vec2::new(0.0, -20.0 + (1.0 - t) * 40.0),
            )
            .order(Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.multiply_opacity(t.min(1.0));
                Frame::new()
                    .fill(theme::DANGER_BG)
                    .stroke(Stroke::new(1.0, theme::DANGER.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(theme::radius::XL))
                    .inner_margin(Margin::symmetric(16, 10))
                    .shadow(theme::SHADOW_FLOAT)
                    .show(ui, |ui| {
                        ui.set_max_width(520.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(icons::WARNING_CIRCLE)
                                    .size(18.0)
                                    .color(theme::DANGER),
                            );
                            ui.label(
                                RichText::new(&self.toast_text)
                                    .size(15.0)
                                    .color(theme::TEXT),
                            );
                        });
                    });
            });
    }

    /// Ouvre une note ou n'importe quel fichier texte (refusé s'il n'est pas lisible).
    fn open(&mut self, path: PathBuf) {
        match files::read_text(&path) {
            Ok(text) => {
                self.saved_text = text.clone();
                self.text = text;
                self.current_path = Some(path);
                self.status = None;
                self.view_changed = true;
            }
            Err(e) => self.status = Some(format!("Impossible d'ouvrir le fichier : {e}")),
        }
    }

    /// Fichiers glissés dans la fenêtre : le premier est ouvert (s'il est lisible).
    /// Pendant le survol, un voile invite à le déposer.
    fn drop_files(&mut self, ctx: &egui::Context) {
        let (hovering, dropped) = ctx.input(|i| {
            let dropped: Vec<PathBuf> = i
                .raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect();
            (!i.raw.hovered_files.is_empty(), dropped)
        });
        if let Some(path) = dropped.into_iter().next() {
            self.open(path);
        }

        let t = ctx.animate_bool_with_time(Id::unique("drop-veil"), hovering, motion::FAST);
        if t <= 0.0 {
            return;
        }
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::unique("drop")));
        painter.rect_filled(screen, 0, theme::DROP_VEIL.gamma_multiply(t));
        painter.rect_stroke(
            screen.shrink(12.0),
            CornerRadius::same(theme::radius::XL),
            Stroke::new(2.0, theme::ACCENT.gamma_multiply(t)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            screen.center(),
            Align2::CENTER_CENTER,
            format!("{}   Déposer pour ouvrir", icons::FILE_ARROW_DOWN),
            egui::FontId::proportional(22.0),
            theme::ACCENT_BRIGHT.gamma_multiply(t),
        );
    }
}

impl eframe::App for JovianApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::VOID.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.ctx().input_mut(|i| i.consume_shortcut(&SAVE)) {
            self.save();
        }
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        // Vapeur en fond, avant tout le reste (les panneaux sont transparents).
        vapeur::paint(&ctx);

        // Barre du haut (sous les boutons macOS).
        let state = topbar::TopbarState {
            preview: self.preview,
            sidebar_open: self.sidebar_open,
            ask_open: self.ask_open,
            dirty: self.dirty(),
        };
        let mut action = None;
        let bar = Panel::top("topbar")
            .exact_size(40.0)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(theme::BAR)
                    .inner_margin(Margin::symmetric(10, 0)),
            )
            .show(ui, |ui| action = topbar::show(ui, &state));
        // Bord inférieur de la barre : un trait de vapeur qui s'éclaire vers la droite.
        let edge = bar.response.rect;
        widgets::fade_line(
            ui.painter(),
            Rect::from_x_y_ranges(edge.x_range(), edge.bottom() - 1.0..=edge.bottom()),
            theme::ACCENT,
            &[0.0, 0.15, 0.45],
        );
        match action {
            Some(topbar::TopbarAction::NewNote) => self.new_note(),
            Some(topbar::TopbarAction::ToggleSidebar) => {
                self.sidebar_open = !self.sidebar_open;
                if self.sidebar_open {
                    self.notes = notes::list();
                    self.sidebar_opened_at = now;
                    self.ask_open = false;
                }
            }
            Some(topbar::TopbarAction::ToggleAsk) => {
                self.ask_open = !self.ask_open;
                if self.ask_open {
                    self.sidebar_open = false;
                }
            }
            Some(topbar::TopbarAction::TogglePreview) => {
                self.preview = !self.preview;
                self.view_changed = true;
            }
            Some(topbar::TopbarAction::OpenFile) => {
                if let Some(path) = files::pick() {
                    self.open(path);
                }
            }
            Some(topbar::TopbarAction::OpenFolder) => {
                if let Err(e) = notes::open_dir() {
                    self.status = Some(format!("Impossible d'ouvrir le dossier des notes : {e}"));
                }
            }
            None => {}
        }

        self.drop_files(&ctx);
        self.toast(&ctx);

        // Panneau des notes.
        // Panneau des notes : il glisse depuis la droite.
        let mut out = sidebar::SidebarOutput::default();
        Panel::right("notes")
            .resizable(true)
            .default_size(320.0)
            .size_range(200.0..=500.0)
            .show_separator_line(false)
            // Panneau transparent : la carte de verre teinté flotte au-dessus de la vapeur.
            .frame(Frame::new().inner_margin(Margin {
                left: 4,
                right: 10,
                top: 10,
                bottom: 10,
            }))
            .show_collapsible(ui, &mut self.sidebar_open, |ui| {
                Frame::new()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(theme::radius::XL))
                    .shadow(theme::SHADOW_FLOAT)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        out = sidebar::show(
                            ui,
                            &self.notes,
                            self.current_path.as_deref(),
                            self.delete_failed.as_deref(),
                            self.sidebar_opened_at,
                            &mut self.renaming,
                        );
                    });
            });
        // Panneau Ask Jovian, au même endroit.
        Panel::right("ask")
            .resizable(true)
            .default_size(360.0)
            .size_range(280.0..=560.0)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin {
                left: 4,
                right: 10,
                top: 10,
                bottom: 10,
            }))
            .show_collapsible(ui, &mut self.ask_open, |ui| {
                Frame::new()
                    .fill(theme::PANEL)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(CornerRadius::same(theme::radius::XL))
                    .shadow(theme::SHADOW_FLOAT)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        // Jovian peut modifier la note (en mémoire : on enregistre avec ⌘S).
                        let title = notes::first_heading(&self.text);
                        self.ask.show(ui, &mut self.text, title.as_deref());
                    });
            });
        if let Some((path, title)) = out.renamed {
            self.rename(path, title);
        }
        if let Some(path) = out.deleted {
            self.delete(path);
        }
        if let Some(path) = out.clicked.filter(|p| p.exists()) {
            self.open(path);
        }

        // Éditeur / rendu. Un fichier qui n'est pas du Markdown (texte, script, config…)
        // reste en texte brut, même avec l'aperçu MD allumé.
        let preview = self.preview && self.current_path.as_deref().is_none_or(files::is_markdown);
        if std::mem::take(&mut self.view_changed) {
            self.view_since = now;
        }
        CentralPanel::no_frame()
            .frame(Frame::new().inner_margin(Margin::symmetric(28, 18)))
            .show(ui, |ui| {
                // Changement de note ou d'affichage : le contenu monte en fondu.
                let t = widgets::appear(ui, self.view_since, 0.0, motion::SLOW);
                ui.multiply_opacity(t);
                ui.add_space((1.0 - t) * 18.0);
                let mut area = ScrollArea::vertical().auto_shrink(false);
                if let Some(y) = self.drag_scroll {
                    area = area.vertical_scroll_offset(y);
                }
                let scroll = area.show(ui, |ui| {
                    if preview {
                        markdown::show(ui, &self.text);
                        None
                    } else {
                        let editor = TextEdit::multiline(&mut self.text)
                            .frame(Frame::NONE)
                            .font(TextStyle::Body)
                            .text_color(theme::TEXT)
                            .hint_text(RichText::new("# Nouvelle note").color(theme::TEXT_FAINT))
                            .desired_width(f32::INFINITY)
                            .desired_rows(30)
                            .lock_focus(true);
                        let output = editor.show(ui);
                        let response = output.response.response.clone();
                        // Note vide : le curseur s'y place tout seul, sauf si un autre
                        // champ (Ask Jovian) a le focus.
                        let nothing_focused = ui.memory(|m| m.focused().is_none());
                        if self.text.is_empty() && nothing_focused {
                            response.request_focus();
                        }
                        word_undo_point(ui, &output, &self.text);
                        self.editor_menu(ui, output);
                        edge_scroll(ui, &response)
                    }
                });
                let max = (scroll.content_size.y - scroll.inner_rect.height()).max(0.0);
                self.drag_scroll = scroll.inner.map(|step| {
                    let y = self.drag_scroll.unwrap_or(scroll.state.clamped_offset().y);
                    (y + step).clamp(0.0, max)
                });
            });
    }
}

/// ⌘Z mot par mot. egui ne crée un point d'annulation qu'après 1 s sans taper
/// (ou toutes les 30 s) : en écrivant d'une traite, ⌘Z effaçait tout le passage.
/// On en ajoute un à chaque fin de mot (espace, Entrée) et à chaque collage.
fn word_undo_point(ui: &egui::Ui, output: &TextEditOutput, text: &str) {
    if !output.response.response.changed() {
        return;
    }
    let word_break = ui.input(|i| {
        i.events.iter().any(|e| match e {
            egui::Event::Text(t) => t.chars().any(char::is_whitespace),
            egui::Event::Paste(_) => true,
            egui::Event::Key {
                key: Key::Enter,
                pressed: true,
                ..
            } => true,
            _ => false,
        })
    });
    let Some(range) = output.cursor_range else {
        return;
    };
    if word_break {
        // L'annuleur est partagé (Arc) avec l'état gardé par egui.
        let mut state = output.state.clone();
        let mut undoer = state.undoer();
        undoer.add_undo(&(range, text.to_owned()));
        state.set_undoer(undoer);
    }
}

/// Sélection à la souris : quand le pointeur s'approche du haut ou du bas de la zone
/// visible (ou en sort), la page défile, d'autant plus vite qu'il est loin. Retourne
/// le pas de défilement de cette image (`None` hors sélection). Pendant la sélection,
/// l'app impose elle-même la position (`drag_scroll`) : sinon egui, qui fait défiler
/// la page pour garder le curseur visible, saccade.
fn edge_scroll(ui: &egui::Ui, editor: &egui::Response) -> Option<f32> {
    if !editor.dragged() {
        return None;
    }
    let (pointer, dt) = ui.input(|i| (i.pointer.latest_pos(), i.stable_dt.min(0.1)));
    let visible = ui.clip_rect();
    let speed = pointer.map_or(0.0, |p| edge_speed(p.y, visible.top(), visible.bottom()));
    if speed != 0.0 {
        // Continuer à défiler même si la souris ne bouge plus.
        ui.ctx().request_repaint();
    }
    Some(speed * dt)
}

/// Vitesse de défilement (px/s, positive vers le bas) pour un pointeur à la hauteur `y`
/// dans une zone visible allant de `top` à `bottom`.
fn edge_speed(y: f32, top: f32, bottom: f32) -> f32 {
    let zone = motion::EDGE_SCROLL_ZONE;
    let depth = if y < top + zone {
        y - (top + zone)
    } else if y > bottom - zone {
        y - (bottom - zone)
    } else {
        return 0.0;
    };
    // Démarrage en douceur (courbe au carré), pleine vitesse à deux zones de profondeur.
    let t = (depth / (2.0 * zone)).clamp(-1.0, 1.0);
    t * t.abs() * motion::EDGE_SCROLL_SPEED
}

/// Position en octets du `chars`-ième caractère de `text`.
fn byte_offset(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(i, _)| i)
}

/// Nombre de caractères avant la position `bytes` de `text`.
fn char_offset(text: &str, bytes: usize) -> usize {
    // Robuste même si une position tombe au milieu d'un caractère.
    text.char_indices().take_while(|(i, _)| *i < bytes).count()
}

/// Icône de chaque action du menu du clic droit.
fn style_icon(style: Style) -> &'static str {
    match style {
        Style::Bold => icons::TEXT_B,
        Style::Italic => icons::TEXT_ITALIC,
        Style::Code => icons::CODE,
        Style::Title => icons::TEXT_H_ONE,
        Style::Subtitle => icons::TEXT_H_TWO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, RawInput};

    #[test]
    fn edge_speed_zones() {
        let zone = motion::EDGE_SCROLL_ZONE;
        assert_eq!(edge_speed(300.0, 0.0, 600.0), 0.0);
        assert!(edge_speed(zone / 2.0, 0.0, 600.0) < 0.0);
        assert!(edge_speed(600.0 - zone / 2.0, 0.0, 600.0) > 0.0);
        // Loin hors de la vue : vitesse maximale, pas plus.
        assert_eq!(edge_speed(5000.0, 0.0, 600.0), motion::EDGE_SCROLL_SPEED);
        assert_eq!(edge_speed(-5000.0, 0.0, 600.0), -motion::EDGE_SCROLL_SPEED);
    }

    /// Taper « bonjour le monde » d'une traite puis ⌘Z ne retire que le dernier mot.
    #[test]
    fn undo_removes_one_word() {
        let ctx = Context::default();
        let mut text = String::new();
        let mut time = 0.0;
        let mut pass = |text: &mut String, events: Vec<Event>| {
            time += 0.02; // bien moins que la seconde de pause d'egui
            let input = RawInput {
                events,
                time: Some(time),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let output = TextEdit::multiline(text).id(Id::unique("editeur")).show(ui);
                output.response.response.request_focus();
                word_undo_point(ui, &output, text);
            });
            output.textures_delta.clear();
        };
        pass(&mut text, vec![]);
        for c in "bonjour le monde".chars() {
            pass(&mut text, vec![Event::Text(c.to_string())]);
        }
        assert_eq!(text, "bonjour le monde");
        let undo = Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        pass(&mut text, vec![undo.clone()]);
        assert_eq!(text, "bonjour le ");
        pass(&mut text, vec![]);
        pass(&mut text, vec![undo]);
        assert_eq!(text, "bonjour ");
    }
}
