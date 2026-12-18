use std::ops::{Range, RangeInclusive};
use std::path::PathBuf;

use eframe::egui::{
    self, Align, Align2, CentralPanel, CornerRadius, Frame, Id, Key, Margin, Modifiers, Order,
    Panel, PointerButton, Rect, RichText, ScrollArea, Stroke, TextEdit, TextStyle, Vec2,
    ViewportCommand,
    text::{CCursor, CCursorRange, LayoutJob, TextFormat},
    text_edit::{TextEditOutput, TextEditState},
    text_selection::text_cursor_state::byte_index_from_char_index,
};
use egui_phosphor::regular as icons;

use crate::files;
use crate::find;
use crate::format::{self, Style};
use crate::notes::{self, NoteEntry};
use crate::shortcuts::{self, Shortcut};
use crate::ui::ask_panel::AskPanel;
use crate::ui::confirm::{self, Choice};
use crate::ui::find_bar::{FindAction, FindBar};
use crate::ui::theme::{self, motion};
use crate::ui::topbar::TopbarAction;
use crate::ui::{markdown, sidebar, topbar, vapeur, widgets};

/// An action that would replace the open text, waiting for the user to confirm
/// what to do with the unsaved changes.
enum Pending {
    Open(PathBuf),
    NewNote,
    Close,
}

pub struct JovianApp {
    text: String,
    /// Content as it is on disk, to know whether there are unsaved changes.
    saved_text: String,
    current_path: Option<PathBuf>,
    preview: bool,
    sidebar_open: bool,
    /// Ask Jovian panel (on the right, like the notes panel: only one of the two at a time).
    ask_open: bool,
    ask: AskPanel,
    notes: Vec<NoteEntry>,
    /// The notes folder changed (or was never read): list it again before the
    /// panel shows it. Reading every note is only done when it is needed.
    notes_stale: bool,
    status: Option<String>,
    /// Last message shown, kept while the bubble fades out.
    toast_text: String,
    /// Note whose move to the trash failed (a warning replaces its cross).
    delete_failed: Option<PathBuf>,
    /// Note being renamed in the panel (right-click → Rename).
    renaming: Option<sidebar::Renaming>,
    /// Editor selection on the previous frame (right-click clears it, see `editor_menu`).
    last_selection: Option<CCursorRange>,
    /// Selection the right-click menu acts on, while it is open.
    menu_selection: Option<CCursorRange>,
    /// Time (egui) the notes panel was opened, for the cards' entrance.
    sidebar_opened_at: f64,
    /// The displayed content changed (another note, MD preview): it fades in.
    view_changed: bool,
    view_since: f64,
    /// Scroll position forced during a mouse selection (see `edge_scroll`).
    drag_scroll: Option<f32>,
    /// Action waiting for the unsaved-changes confirmation.
    pending: Option<Pending>,
    /// The user confirmed closing: the next close request goes through.
    allow_close: bool,
    /// Notes panel search.
    search: sidebar::Search,
    /// ⌘F search bar.
    find: FindBar,
    /// Scroll to the current match on the next frame.
    find_scroll: bool,
    /// Match to select in the editor on the next frame (when the bar closes).
    select: Option<Range<usize>>,
    /// ⌘F matches, recomputed only when the text or the query changes.
    find_cache: find::Cache,
    /// Identifies the open document: changes with every note or file opened and every
    /// new note, so Jovian's edits only apply to the note they were asked about.
    doc: u64,
    /// The text was replaced from outside the editor (another note…): forget its undo
    /// history on the next frame, otherwise ⌘Z would bring back the previous note.
    reset_undo: bool,
    /// Widget that had the keyboard focus when the confirmation window opened.
    confirm_focus: Option<Id>,
    #[cfg(target_os = "macos")]
    _menu: Option<muda::Menu>,
}

impl JovianApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let status = notes::ensure_dir()
            .err()
            .map(crate::i18n::cannot_create_folder);
        Self {
            text: String::new(),
            saved_text: String::new(),
            current_path: None,
            preview: false,
            sidebar_open: false,
            ask_open: false,
            ask: AskPanel::default(),
            notes: Vec::new(),
            notes_stale: true,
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
            pending: None,
            allow_close: false,
            search: sidebar::Search::default(),
            find: FindBar::default(),
            find_scroll: false,
            select: None,
            find_cache: find::Cache::default(),
            doc: 0,
            reset_undo: false,
            confirm_focus: None,
            #[cfg(target_os = "macos")]
            _menu: crate::menu::install(&cc.egui_ctx),
        }
    }

    /// Right-click menu on selected text: formatting (see `format`).
    fn editor_menu(&mut self, ui: &mut egui::Ui, output: TextEditOutput) {
        let response = output.response.response;
        let mut state = output.state;

        // egui moves the cursor on click, even on right-click, which clears the selection:
        // restore the one from the previous frame and keep it for the menu.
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
        let mut selection = byte_index_from_char_index(&self.text, chars.start).0
            ..byte_index_from_char_index(&self.text, chars.end).0;
        let text = &mut self.text;
        let mut applied = false;
        let menu = response.context_menu(|ui| {
            ui.set_min_width(170.0);
            for style in format::STYLES {
                let label = style.label();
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
            // The text changed: reapply the selection in the editor.
            let range = select_bytes(ui.ctx(), state, response.id, &self.text, selection);
            response.request_focus();
            self.last_selection = Some(range);
        }
        // The menu opens when the right button is released: only forget it once it is closed.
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
                self.notes_stale = true;
            }
            Err(e) => self.status = Some(crate::i18n::save_error(e)),
        }
    }

    /// Runs `action` now, or asks first if there are unsaved changes.
    fn request(&mut self, ctx: &egui::Context, action: Pending) {
        if self.dirty() {
            self.pending = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    fn perform(&mut self, ctx: &egui::Context, action: Pending) {
        match action {
            Pending::Open(path) => self.open(path),
            Pending::NewNote => self.new_note(),
            Pending::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    /// A top bar button was clicked, or its keyboard shortcut pressed.
    fn act(&mut self, ctx: &egui::Context, action: TopbarAction, now: f64) {
        match action {
            TopbarAction::NewNote => self.request(ctx, Pending::NewNote),
            TopbarAction::ToggleSidebar => {
                self.sidebar_open = !self.sidebar_open;
                if self.sidebar_open {
                    self.notes_stale = true;
                    self.sidebar_opened_at = now;
                    self.search.focus = true;
                    self.ask_open = false;
                }
            }
            TopbarAction::ToggleAsk => {
                self.ask_open = !self.ask_open;
                if self.ask_open {
                    self.sidebar_open = false;
                }
            }
            TopbarAction::TogglePreview => {
                self.preview = !self.preview;
                self.view_changed = true;
            }
            TopbarAction::OpenFile => {
                if let Some(path) = files::pick() {
                    self.request(ctx, Pending::Open(path));
                }
            }
            TopbarAction::OpenFolder => {
                if let Err(e) = notes::open_dir() {
                    self.status = Some(crate::i18n::cannot_open_folder(e));
                }
            }
        }
    }

    /// Keyboard shortcuts (see `shortcuts`): they do what the matching buttons do.
    fn shortcuts(&mut self, ctx: &egui::Context, now: f64) {
        let Some(shortcut) = shortcuts::read(ctx) else {
            return;
        };
        // While the confirmation window is open, only ⌘S still works.
        if self.pending.is_some() && shortcut != Shortcut::Save {
            return;
        }
        match shortcut {
            Shortcut::Save => self.save(),
            // ⌘F again closes the bar, like its cross (unless the MD preview hides it).
            Shortcut::Find if self.find.open && !self.showing_preview() => self.close_find(ctx),
            Shortcut::Find => self.open_find(),
            // Panel already open: only the focus goes back to its search field.
            Shortcut::Notes if self.sidebar_open => self.search.focus = true,
            Shortcut::Notes => self.act(ctx, TopbarAction::ToggleSidebar, now),
            Shortcut::Ask => {
                self.act(ctx, TopbarAction::ToggleAsk, now);
                if self.ask_open {
                    self.ask.focus_input();
                } else if !self.showing_preview() {
                    ctx.memory_mut(|m| m.request_focus(editor_id()));
                }
            }
            Shortcut::NewNote => self.act(ctx, TopbarAction::NewNote, now),
            Shortcut::OpenFile => self.act(ctx, TopbarAction::OpenFile, now),
        }
    }

    /// Whether the MD preview is shown: a file that is not Markdown (text, script,
    /// config…) stays as plain text, even with the preview on.
    fn showing_preview(&self) -> bool {
        self.preview && self.current_path.as_deref().is_none_or(files::is_markdown)
    }

    /// Opens the ⌘F bar. The matches are shown in the editor, so the MD preview turns off.
    fn open_find(&mut self) {
        self.find.open();
        self.find_scroll = true;
        if self.preview {
            self.preview = false;
            self.view_changed = true;
        }
    }

    /// Closes the ⌘F bar (cross, Escape, ⌘F again) and selects the match it was on.
    fn close_find(&mut self, ctx: &egui::Context) {
        self.find.open = false;
        let found = self.find_cache.get(&self.text, &self.find.query);
        self.select = found.get(self.find.current).cloned();
        self.find_cache = find::Cache::default();
        ctx.memory_mut(|m| m.request_focus(editor_id()));
    }

    /// Unsaved-changes confirmation, while an action is waiting.
    fn confirm(&mut self, ctx: &egui::Context) {
        if self.pending.is_none() {
            return;
        }
        // egui's `Modal` leaves the keyboard focus to the editor behind it: take it away
        // while the window is open, or typing (and Enter) would edit the note.
        if let Some(id) = ctx.memory(|m| m.focused()) {
            self.confirm_focus.get_or_insert(id);
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        let name = notes::first_heading(&self.text)
            .or_else(|| {
                let path = self.current_path.as_deref()?;
                Some(path.file_name()?.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| crate::i18n::t().new_note.to_owned());
        let Some(choice) = confirm::show(ctx, &name) else {
            return;
        };
        let Some(action) = self.pending.take() else {
            return;
        };
        if let Some(id) = self.confirm_focus.take() {
            // The key that closed the window (Enter is consumed by `confirm::show`) must
            // not reach the field that gets the focus back.
            ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            ctx.memory_mut(|m| m.request_focus(id));
        }
        match choice {
            Choice::Save => {
                self.save();
                // If saving failed, the error bubble shows and nothing else happens.
                if !self.dirty() {
                    self.perform(ctx, action);
                }
            }
            Choice::Discard => self.perform(ctx, action),
            Choice::Cancel => {}
        }
    }

    fn new_note(&mut self) {
        self.text.clear();
        self.saved_text.clear();
        self.current_path = None;
        self.preview = false;
        self.new_document();
    }

    /// The editor shows another document (note, file or new note).
    fn new_document(&mut self) {
        self.view_changed = true;
        self.doc += 1;
        self.reset_undo = true;
    }

    /// Moves the note to the trash. If it was the open note, the editor starts over with an empty note.
    fn delete(&mut self, path: PathBuf) {
        match notes::trash(&path) {
            Ok(()) => {
                self.delete_failed = None;
                self.notes_stale = true;
                if self.current_path.as_ref() == Some(&path) {
                    self.new_note();
                }
            }
            Err(e) => {
                self.status = Some(crate::i18n::cannot_delete(e));
                self.delete_failed = Some(path);
            }
        }
    }

    /// Renames a note (heading and file name). If it is the open note, the editor
    /// follows: new path and new heading, without losing unsaved changes.
    fn rename(&mut self, path: PathBuf, title: String) {
        let dirty = self.dirty();
        match notes::rename(&path, &title) {
            Ok((new, written)) => {
                if self.current_path.as_ref() == Some(&path) {
                    self.saved_text = written;
                    self.text = if dirty {
                        notes::set_heading(&self.text, title.trim())
                    } else {
                        self.saved_text.clone()
                    };
                    self.current_path = Some(new);
                }
                self.notes_stale = true;
            }
            Err(e) => self.status = Some(crate::i18n::cannot_rename(e)),
        }
    }

    /// Floating error bubble at the bottom of the window: it rises with a small bounce
    /// and slides back down, fading out, when the error goes away.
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

    /// Opens a note or any text file (refused if it is not readable).
    fn open(&mut self, path: PathBuf) {
        match files::read_text(&path) {
            Ok(text) => {
                self.saved_text = text.clone();
                self.text = text;
                self.current_path = Some(path);
                self.status = None;
                self.new_document();
            }
            Err(e) => self.status = Some(crate::i18n::cannot_open_file(e)),
        }
    }

    /// Files dropped onto the window: the first one is opened (if readable).
    /// While hovering, a veil invites the user to drop it.
    fn drop_files(&mut self, ctx: &egui::Context) {
        let ctx = ctx.clone();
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
            self.request(&ctx, Pending::Open(path));
        }

        let t = ctx.animate_bool_with_time(Id::unique("drop-veil"), hovering, motion::FAST);
        if t <= 0.0 {
            return;
        }
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::unique("drop")));
        painter.rect_filled(screen, 0, theme::VEIL.gamma_multiply(t));
        painter.rect_stroke(
            screen.shrink(12.0),
            CornerRadius::same(theme::radius::XL),
            Stroke::new(2.0, theme::ACCENT.gamma_multiply(t)),
            egui::StrokeKind::Inside,
        );
        painter.text(
            screen.center(),
            Align2::CENTER_CENTER,
            format!(
                "{}   {}",
                icons::FILE_ARROW_DOWN,
                crate::i18n::t().drop_to_open
            ),
            egui::FontId::proportional(22.0),
            theme::ACCENT_BRIGHT.gamma_multiply(t),
        );
    }
}

impl eframe::App for JovianApp {
    /// Runs every frame, even when the window is minimized: closing the window
    /// (red button, ⌘Q) with unsaved changes is cancelled and asks first.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let close = ctx.input(|i| i.viewport().close_requested());
        if close && !self.allow_close && self.dirty() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            self.pending = Some(Pending::Close);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::VOID.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        self.shortcuts(&ctx, now);
        // Vapour in the background, before everything else (the panels are transparent).
        vapeur::paint(&ctx);

        // Top bar (below the macOS buttons).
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
        // Bottom edge of the bar: a line of vapour that brightens towards the right.
        let edge = bar.response.rect;
        widgets::fade_line(
            ui.painter(),
            Rect::from_x_y_ranges(edge.x_range(), edge.bottom() - 1.0..=edge.bottom()),
            theme::ACCENT,
            &[0.0, 0.15, 0.45],
        );
        if let Some(action) = action {
            self.act(&ctx, action, now);
        }

        // Jovian's finished replies edit the note, even with its panel closed.
        self.ask.apply_edits(&mut self.text, self.doc);
        self.drop_files(&ctx);
        self.confirm(&ctx);
        self.toast(&ctx);

        // Notes panel: it slides in from the right.
        if self.sidebar_open && std::mem::take(&mut self.notes_stale) {
            self.notes = notes::list();
        }
        let mut out = sidebar::SidebarOutput::default();
        glass_panel(
            ui,
            "notes",
            320.0,
            200.0..=500.0,
            &mut self.sidebar_open,
            |ui| {
                out = sidebar::show(
                    ui,
                    &self.notes,
                    self.current_path.as_deref(),
                    self.delete_failed.as_deref(),
                    self.sidebar_opened_at,
                    &mut self.renaming,
                    &mut self.search,
                );
            },
        );
        // Ask Jovian panel, in the same place. Jovian can edit the note (in memory:
        // saving is done with ⌘S).
        glass_panel(ui, "ask", 360.0, 280.0..=560.0, &mut self.ask_open, |ui| {
            self.ask.show(ui, &mut self.text, self.doc);
        });
        if let Some((path, title)) = out.renamed {
            self.rename(path, title);
        }
        if let Some(path) = out.deleted {
            self.delete(path);
        }
        // Clicking the note that is already open changes nothing.
        let other = |p: &PathBuf| p.exists() && self.current_path.as_ref() != Some(p);
        if let Some(path) = out.clicked.filter(other) {
            self.request(&ctx, Pending::Open(path));
        }

        // Editor / preview. A file that is not Markdown (text, script, config…)
        // stays as plain text, even with the MD preview on.
        let preview = self.showing_preview();
        if std::mem::take(&mut self.view_changed) {
            self.view_since = now;
        }
        CentralPanel::no_frame()
            .frame(Frame::new().inner_margin(Margin::symmetric(28, 18)))
            .show(ui, |ui| {
                // ⌘F bar, floating at the top right of the editor.
                let searching = self.find.open && !preview;
                if searching {
                    let count = self.find_cache.get(&self.text, &self.find.query).len();
                    if self.find.current >= count {
                        self.find.current = 0;
                    }
                    let corner = ui.max_rect().right_top();
                    match self.find.show(ui.ctx(), corner, count) {
                        Some(FindAction::Changed) => {
                            self.find.current = 0;
                            self.find_scroll = true;
                        }
                        Some(FindAction::Next) => {
                            self.find.step(count, true);
                            self.find_scroll = true;
                        }
                        Some(FindAction::Previous) => {
                            self.find.step(count, false);
                            self.find_scroll = true;
                        }
                        Some(FindAction::Close) => self.close_find(ui.ctx()),
                        None => {}
                    }
                }
                let searching = self.find.open && !preview;
                let highlight =
                    searching && !self.find_cache.get(&self.text, &self.find.query).is_empty();
                let current = self.find.current;

                // Note or view change: the content rises and fades in.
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
                        if std::mem::take(&mut self.reset_undo)
                            && let Some(mut state) = TextEditState::load(ui.ctx(), editor_id())
                        {
                            state.clear_undoer();
                            state.store(ui.ctx(), editor_id());
                        }
                        // With the ⌘F bar open, the matches are highlighted.
                        let query = &self.find.query;
                        let cache = &mut self.find_cache;
                        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap| {
                            let text = text.as_str();
                            let job = highlighted(ui, text, cache.get(text, query), current, wrap);
                            ui.fonts_mut(|f| f.layout_job(job))
                        };
                        let mut editor = TextEdit::multiline(&mut self.text)
                            .id(editor_id())
                            .frame(Frame::NONE)
                            .font(TextStyle::Body)
                            .text_color(theme::TEXT)
                            .hint_text(
                                RichText::new(crate::i18n::t().new_note_hint)
                                    .color(theme::TEXT_FAINT),
                            )
                            .desired_width(f32::INFINITY)
                            .desired_rows(30)
                            .lock_focus(true);
                        if highlight {
                            editor = editor.layouter(&mut layouter);
                        }
                        let output = editor.show(ui);
                        let response = output.response.response.clone();
                        // Bring the current match into view after a search or a jump.
                        if std::mem::take(&mut self.find_scroll)
                            && searching
                            && let Some(r) = self
                                .find_cache
                                .get(&self.text, &self.find.query)
                                .get(current)
                        {
                            let at = CCursor::new(char_offset(&self.text, r.start));
                            let rect = output.galley.pos_from_cursor(at);
                            let rect = rect.translate(output.galley_pos.to_vec2());
                            ui.scroll_to_rect(rect, Some(Align::Center));
                        }
                        // The bar was closed: select the match it was on.
                        if let Some(r) = self.select.take() {
                            let state = output.state.clone();
                            let range = select_bytes(ui.ctx(), state, response.id, &self.text, r);
                            self.last_selection = Some(range);
                        }
                        // Empty note: the cursor goes there by itself, unless another
                        // field (Ask Jovian) has the focus.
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

/// Collapsible right panel (notes, Ask Jovian): transparent, with a tinted glass
/// card floating above the vapour. `size`: default width, `range`: allowed widths.
fn glass_panel(
    ui: &mut egui::Ui,
    id: &str,
    size: f32,
    range: RangeInclusive<f32>,
    open: &mut bool,
    add: impl FnOnce(&mut egui::Ui),
) {
    Panel::right(id)
        .resizable(true)
        .default_size(size)
        .size_range(range)
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin {
            left: 4,
            right: 10,
            top: 10,
            bottom: 10,
        }))
        .show_collapsible(ui, open, |ui| {
            Frame::new()
                .fill(theme::PANEL)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(CornerRadius::same(theme::radius::XL))
                .shadow(theme::SHADOW_FLOAT)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    add(ui);
                });
        });
}

/// The editor's id, to give it back the focus when the ⌘F bar closes.
fn editor_id() -> Id {
    Id::unique("editor")
}

/// Editor layout with every match (`found`, byte ranges) on a highlighted background, the
/// `current` one brighter. Same font and spacing as egui's default layout.
fn highlighted(
    ui: &egui::Ui,
    text: &str,
    found: &[Range<usize>],
    current: usize,
    wrap: f32,
) -> LayoutJob {
    let font = TextStyle::Body.resolve(ui.style());
    let line_height = ui.fonts_mut(|f| f.row_height(&font)) + ui.spacing().extra_text_line_spacing;
    let plain = TextFormat {
        line_height: Some(line_height),
        ..TextFormat::simple(font, theme::TEXT)
    };
    let mut job = LayoutJob::default();
    let mut pos = 0;
    for (i, r) in found.iter().enumerate() {
        job.append(&text[pos..r.start], 0.0, plain.clone());
        let background = if i == current {
            theme::FIND_CURRENT
        } else {
            theme::FIND_MATCH
        };
        job.append(
            &text[r.clone()],
            0.0,
            TextFormat {
                background,
                ..plain.clone()
            },
        );
        pos = r.end;
    }
    job.append(&text[pos..], 0.0, plain);
    job.wrap.max_width = wrap;
    job.break_on_newline = true;
    job.keep_trailing_whitespace = true;
    job
}

/// ⌘Z word by word. egui only creates an undo point after 1 s without typing
/// (or every 30 s): when writing in one go, ⌘Z erased the whole passage.
/// We add one at the end of every word (space, Enter) and on every paste.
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
        // The undoer is shared (Arc) with the state kept by egui.
        let mut state = output.state.clone();
        let mut undoer = state.undoer();
        undoer.add_undo(&(range, text.to_owned()));
        state.set_undoer(undoer);
    }
}

/// Mouse selection: when the pointer gets close to the top or bottom of the visible
/// area (or leaves it), the page scrolls, faster the further away it is. Returns
/// this frame's scroll step (`None` outside a selection). During the selection, the
/// app forces the position itself (`drag_scroll`): otherwise egui, which scrolls the
/// page to keep the cursor visible, stutters.
fn edge_scroll(ui: &egui::Ui, editor: &egui::Response) -> Option<f32> {
    if !editor.dragged() {
        return None;
    }
    let (pointer, dt) = ui.input(|i| (i.pointer.latest_pos(), i.stable_dt.min(0.1)));
    let visible = ui.clip_rect();
    let speed = pointer.map_or(0.0, |p| edge_speed(p.y, visible.top(), visible.bottom()));
    if speed != 0.0 {
        // Keep scrolling even if the mouse stops moving.
        ui.ctx().request_repaint();
    }
    Some(speed * dt)
}

/// Scroll speed (px/s, positive downwards) for a pointer at height `y`
/// in a visible area going from `top` to `bottom`.
fn edge_speed(y: f32, top: f32, bottom: f32) -> f32 {
    let zone = motion::EDGE_SCROLL_ZONE;
    let depth = if y < top + zone {
        y - (top + zone)
    } else if y > bottom - zone {
        y - (bottom - zone)
    } else {
        return 0.0;
    };
    // Gentle start (squared curve), full speed at two zones deep.
    let t = (depth / (2.0 * zone)).clamp(-1.0, 1.0);
    t * t.abs() * motion::EDGE_SCROLL_SPEED
}

/// Selects the byte range `bytes` of `text` in the editor (`state` of widget `id`)
/// and returns that selection.
fn select_bytes(
    ctx: &egui::Context,
    mut state: TextEditState,
    id: Id,
    text: &str,
    bytes: Range<usize>,
) -> CCursorRange {
    let range = CCursorRange::two(
        CCursor::new(char_offset(text, bytes.start)),
        CCursor::new(char_offset(text, bytes.end)),
    );
    state.cursor.set_char_range(Some(range));
    state.store(ctx, id);
    range
}

/// Number of characters before byte position `bytes` of `text`.
fn char_offset(text: &str, bytes: usize) -> usize {
    // Robust even if a position falls in the middle of a character.
    text.char_indices().take_while(|(i, _)| *i < bytes).count()
}

/// Icon of each right-click menu action.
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
        // Far outside the view: maximum speed, no more.
        assert_eq!(edge_speed(5000.0, 0.0, 600.0), motion::EDGE_SCROLL_SPEED);
        assert_eq!(edge_speed(-5000.0, 0.0, 600.0), -motion::EDGE_SCROLL_SPEED);
    }

    /// Typing "bonjour le monde" in one go then ⌘Z only removes the last word.
    #[test]
    fn undo_removes_one_word() {
        let ctx = Context::default();
        let mut text = String::new();
        let mut time = 0.0;
        let mut pass = |text: &mut String, events: Vec<Event>| {
            time += 0.02; // well below egui's one-second pause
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
