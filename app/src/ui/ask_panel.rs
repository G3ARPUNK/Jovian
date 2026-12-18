//! "Ask Jovian" panel: a cosmic video call with Jovian, the conversation, and a
//! field to ask a question about the current note (see `crate::ask`).

use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontFamily, FontId, Frame, Key, Layout,
    Margin, Modifiers, Pos2, Rect, RichText, ScrollArea, Shape, Stroke, StrokeKind, TextEdit,
    TextureHandle, TextureOptions, Vec2, epaint::RectShape,
};
use egui_phosphor::regular as icons;

use super::theme::{self, motion, radius};
use super::{markdown, widgets};
use crate::ask::{self, Ask, EditState, Reply};
use crate::i18n::t;
use crate::note_edit::{self, Op, Segment};

const JOVIAN: &[u8] = include_bytes!("../../assets/jovian.png");
/// Height of the input area, at the bottom of the panel.
const INPUT_HEIGHT: f32 = 92.0;
/// Maximum height of the question field's text: beyond it, it scrolls.
const INPUT_MAX_TEXT: f32 = 160.0;
/// Maximum lines shown on each side of an edit card.
const EDIT_PREVIEW_LINES: usize = 6;

/// What Jovian is doing: the screen animates differently.
#[derive(Clone, Copy, PartialEq)]
enum Activity {
    Idle,
    /// Question sent, the reply has not started: the signal is searching.
    Listening,
    /// The reply is arriving.
    Speaking,
}

#[derive(Default)]
pub struct AskPanel {
    ask: Ask,
    input: String,
    /// Height of the question field on the previous frame: it grows with the text,
    /// and the conversation makes room for it.
    input_height: f32,
    texture: Option<TextureHandle>,
    /// Whether Claude Code was found (checked once, again with "Réessayer").
    claude_found: Option<bool>,
    /// Give the question field the focus on the next frame (⌘?).
    focus: bool,
}

impl AskPanel {
    /// The question field gets the keyboard focus the next time it is shown.
    pub fn focus_input(&mut self) {
        self.focus = true;
    }

    /// Draws the panel. `note`: the open note (document `doc`), sent with the
    /// question. "Undo" under a reply edits `note`; the edits themselves are applied
    /// by `apply_edits`.
    pub fn show(&mut self, ui: &mut egui::Ui, note: &mut String, doc: u64) {
        let activity = match self.ask.exchanges.last().and_then(|e| e.reply.lock().ok()) {
            Some(r) if !r.done && r.text.is_empty() => Activity::Listening,
            Some(r) if !r.done => Activity::Speaking,
            _ => Activity::Idle,
        };

        // Call screen.
        let width = ui.available_width();
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(width, width * 0.68), egui::Sense::hover());
        let texture = self.texture(ui.ctx()).clone();
        screen(ui, rect, &texture, activity);
        ui.add_space(8.0);

        // Without Claude Code, a help card replaces the conversation.
        if !*self.claude_found.get_or_insert_with(ask::claude_available) {
            // No field to focus: forget the request rather than apply it much later.
            self.focus = false;
            if setup_help(ui) {
                self.claude_found = None;
            }
            return;
        }

        // Conversation.
        let input_height = self.input_height.max(INPUT_HEIGHT);
        let height = (ui.available_height() - input_height).max(60.0);
        ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| self.conversation(ui, note));

        // Input.
        ui.add_space(6.0);
        self.input_row(ui, note, doc);
    }

    /// Applies to `note` (open as document `doc`) the edits of the replies that just
    /// finished. Called every frame, even with the panel closed. A stopped or failed
    /// reply changes nothing, nor does one about a note that is no longer open.
    pub fn apply_edits(&mut self, note: &mut String, doc: u64) {
        for exchange in &mut self.ask.exchanges {
            if exchange.edit.processed {
                continue;
            }
            let ops = match exchange.reply.lock() {
                Ok(r) if !r.done => continue,
                Ok(r) if r.error.is_none() && !r.stopped => note_edit::ops(&r.text),
                _ => Vec::new(),
            };
            let edit = &mut exchange.edit;
            edit.processed = true;
            if ops.is_empty() {
                continue;
            }
            if exchange.doc != doc {
                edit.results = vec![Err(t().other_note_open.to_owned()); ops.len()];
                continue;
            }
            let before = note.clone();
            edit.results = note_edit::apply(note, &ops);
            if *note != before {
                edit.before = Some(before);
                edit.after = Some(note.clone());
            }
        }
    }

    fn texture(&mut self, ctx: &egui::Context) -> &TextureHandle {
        self.texture.get_or_insert_with(|| {
            let image = eframe::icon_data::from_png_bytes(JOVIAN)
                .map(|i| {
                    ColorImage::from_rgba_unmultiplied(
                        [i.width as usize, i.height as usize],
                        &i.rgba,
                    )
                })
                .unwrap_or_else(|_| ColorImage::filled([1, 1], theme::CARD));
            ctx.load_texture("jovian", image, TextureOptions::LINEAR)
        })
    }

    fn conversation(&mut self, ui: &mut egui::Ui, note: &mut String) {
        ui.spacing_mut().item_spacing.y = 10.0;
        if self.ask.exchanges.is_empty() {
            ui.add_space(6.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new(t().ask_welcome)
                        .size(14.5)
                        .color(theme::TEXT_DIM),
                );
            });
            return;
        }
        let time = ui.input(|i| i.time);
        for (i, exchange) in self.ask.exchanges.iter_mut().enumerate() {
            question_bubble(ui, &exchange.question);
            // Drawn under the lock (no copy of the reply every frame): the reading
            // thread only takes it briefly to append text.
            let reply = exchange
                .reply
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            answer_bubble(ui, i, &reply, &mut exchange.edit, note, time);
        }
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clear = ui.add(
                    egui::Button::new(
                        RichText::new(format!(
                            "{}  {}",
                            icons::ARROWS_CLOCKWISE,
                            t().new_conversation
                        ))
                        .size(13.0)
                        .color(theme::TEXT_FAINT),
                    )
                    .frame(false),
                );
                if clear.clicked() {
                    self.ask.clear();
                }
            });
        });
    }

    fn input_row(&mut self, ui: &mut egui::Ui, note: &str, doc: u64) {
        let id = ui.scope_id().with("ask-input");
        // Enter sends, Shift+Enter inserts a line break. The key is removed before the
        // field sees it (otherwise it would insert a line break).
        let focused = ui.memory(|m| m.has_focus(id));
        let enter = focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        let busy = self.ask.busy();

        let mut send = enter;
        let frame = Frame::new()
            .fill(theme::CARD)
            .stroke(Stroke::new(
                1.0,
                if focused {
                    theme::ACCENT_DEEP
                } else {
                    theme::BORDER
                },
            ))
            .corner_radius(CornerRadius::same(radius::LG))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_min_height(INPUT_HEIGHT - 30.0);
                ui.horizontal_top(|ui| {
                    let width = ui.available_width() - 44.0;
                    let font = FontId::new(15.5, FontFamily::Proportional);
                    // Height wanted by the text, measured here: otherwise the scroll area would only
                    // take the space left at the bottom of the panel, and the field would never
                    // grow. 8: the field's inner margins.
                    let text_height =
                        ui.fonts_mut(|f| {
                            f.layout(self.input.clone(), font.clone(), theme::TEXT, width - 8.0)
                        })
                        .size()
                        .y + 8.0;
                    let edit = TextEdit::multiline(&mut self.input)
                        .id(id)
                        .frame(Frame::NONE)
                        .font(font)
                        .text_color(theme::TEXT)
                        .hint_text(RichText::new(t().ask_hint).color(theme::TEXT_FAINT))
                        .desired_rows(2)
                        .desired_width(width);
                    // The field grows with the text up to INPUT_MAX_TEXT, then scrolls
                    // (the cursor stays visible: egui scrolls to it).
                    let field = ScrollArea::vertical()
                        .id_salt("ask-input-scroll")
                        .max_height(INPUT_MAX_TEXT)
                        .min_scrolled_height(text_height.min(INPUT_MAX_TEXT))
                        .max_width(width)
                        .auto_shrink([false, true])
                        .show(ui, |ui| ui.add(edit));
                    if std::mem::take(&mut self.focus) {
                        field.inner.request_focus();
                    }
                    ui.with_layout(Layout::top_down(Align::Center), |ui| {
                        let icon = if busy {
                            icons::STOP
                        } else {
                            icons::PAPER_PLANE_RIGHT
                        };
                        if widgets::icon_button(ui, icon, busy).clicked() {
                            if busy {
                                self.ask.stop();
                            } else {
                                send = true;
                            }
                        }
                    });
                });
            });
        // 6: the space above the field. If the height changes, redraw right away
        // so the conversation makes room for it.
        let height = frame.response.rect.height() + 6.0;
        if (height - self.input_height).abs() > 0.5 {
            self.input_height = height;
            ui.ctx().request_repaint();
        }

        if send && !busy && !self.input.trim().is_empty() {
            let question = std::mem::take(&mut self.input).trim().to_owned();
            let title = crate::notes::first_heading(note);
            self.ask
                .send(question, note, title.as_deref(), doc, ui.ctx());
        }
    }
}

fn question_bubble(ui: &mut egui::Ui, text: &str) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        Frame::new()
            .fill(theme::CARD_CURRENT)
            .corner_radius(CornerRadius {
                nw: radius::LG,
                ne: radius::SM / 2,
                sw: radius::LG,
                se: radius::LG,
            })
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() * 0.85);
                // The bubble is in a horizontal layout (right-aligned), where text does
                // not wrap by default: a long question would make the panel grow and push
                // the bubbles out of the frame. `wrap` forces it.
                ui.add(egui::Label::new(RichText::new(text).size(15.0).color(theme::TEXT)).wrap());
            });
    });
}

/// `index`: position of the reply in the conversation (identifier of its scroll areas).
/// `edit`: what the reply changed in `note`, which can be undone.
fn answer_bubble(
    ui: &mut egui::Ui,
    index: usize,
    reply: &Reply,
    edit: &mut EditState,
    note: &mut String,
    time: f64,
) {
    Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius {
            nw: radius::SM / 2,
            ne: radius::LG,
            sw: radius::LG,
            se: radius::LG,
        })
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!("{}  JOVIAN", icons::ALIEN))
                    .font(FontId::new(11.5, FontFamily::Monospace))
                    .color(theme::ACCENT),
            );
            if !reply.text.is_empty() {
                let mut edits = 0;
                for (k, segment) in note_edit::split(&reply.text).iter().enumerate() {
                    match segment {
                        // The bubble keeps the panel's width: an element that is too wide (long
                        // table…) scrolls inside it instead of overflowing.
                        Segment::Text(text) => {
                            ScrollArea::horizontal()
                                .id_salt(("reply", index, k))
                                .auto_shrink([false, true])
                                .show(ui, |ui| markdown::show_compact(ui, text));
                        }
                        Segment::Edit(op) => {
                            let status = edit.processed.then(|| edit.results.get(edits));
                            edit_card(ui, op, status);
                            edits += 1;
                        }
                        Segment::Pending => {
                            ui.label(
                                RichText::new(format!(
                                    "{}  {}{}",
                                    icons::PENCIL_SIMPLE,
                                    t().jovian_writing,
                                    dots(time)
                                ))
                                .size(14.0)
                                .color(theme::ACCENT),
                            );
                        }
                    }
                }
                undo_row(ui, edit, note);
            } else if !reply.done {
                // Dots that blink while waiting for the first word.
                ui.label(
                    RichText::new(format!("{}{}", t().receiving_signal, dots(time)))
                        .size(14.5)
                        .color(theme::TEXT_DIM),
                );
            }
            if let Some(error) = &reply.error {
                ui.label(
                    RichText::new(format!("{}  {error}", icons::WARNING_CIRCLE))
                        .size(14.0)
                        .color(theme::DANGER),
                );
            } else if reply.stopped {
                ui.label(
                    RichText::new(t().transmission_stopped)
                        .size(13.0)
                        .color(theme::TEXT_FAINT),
                );
            }
        });
}

/// From zero to three dots, changing three times per second ("Jovian écrit…").
fn dots(time: f64) -> String {
    ".".repeat((time * 3.0) as usize % 4)
}

/// An edit's card: its kind, then the removed lines (red) and added lines
/// (green). `status`: `None` while the reply is arriving; then the result of the
/// edit, or `Some(None)` if it was not applied (reply interrupted).
fn edit_card(ui: &mut egui::Ui, op: &Op, status: Option<Option<&Result<(), String>>>) {
    let (removed, added) = match op {
        Op::Replace { avant, apres } => (avant.as_str(), apres.as_str()),
        Op::Append(text) | Op::Rewrite(text) => ("", text.as_str()),
    };
    Frame::new()
        .fill(theme::CODE_BG)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(radius::SM))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                RichText::new(format!("{}  {}", icons::PENCIL_SIMPLE, op.label()))
                    .size(13.0)
                    .strong()
                    .color(theme::ACCENT_BRIGHT),
            );
            diff_lines(ui, removed, "−", theme::DANGER, theme::DANGER_BG);
            diff_lines(ui, added, "+", theme::ACCENT_BRIGHT, theme::ADDED_BG);
            let problem = match status {
                Some(Some(Err(e))) => Some(e.as_str()),
                Some(None) => Some(t().not_applied),
                _ => None,
            };
            if let Some(problem) = problem {
                ui.label(
                    RichText::new(format!("{}  {problem}", icons::WARNING_CIRCLE))
                        .size(13.0)
                        .color(theme::DANGER),
                );
            }
        });
}

/// Lines on one side of the edit, on a tinted background, cut after a few lines.
fn diff_lines(ui: &mut egui::Ui, text: &str, sign: &str, color: Color32, fill: Color32) {
    if text.is_empty() {
        return;
    }
    let lines: Vec<&str> = text.lines().collect();
    Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(radius::SM / 2))
        .inner_margin(Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 1.0;
            for line in lines.iter().take(EDIT_PREVIEW_LINES) {
                ui.label(
                    RichText::new(format!("{sign} {line}"))
                        .font(FontId::new(12.5, FontFamily::Monospace))
                        .color(color),
                );
            }
            let more = lines.len().saturating_sub(EDIT_PREVIEW_LINES);
            if more > 0 {
                ui.label(
                    RichText::new(format!(
                        "… {more} ligne{} de plus",
                        if more > 1 { "s" } else { "" }
                    ))
                    .size(12.5)
                    .color(theme::TEXT_FAINT),
                );
            }
        });
}

/// Under a reply that edited the note: "Undo", as long as the note has not changed
/// since (otherwise it would erase what was written afterwards).
fn undo_row(ui: &mut egui::Ui, edit: &mut EditState, note: &mut String) {
    if edit.before.is_none() {
        return;
    }
    let faint = |text: &str| RichText::new(text).size(13.0).color(theme::TEXT_FAINT);
    if edit.undone {
        ui.label(faint(t().edits_undone));
    } else if edit.can_undo(note) {
        let undo = ui.add(
            egui::Button::new(
                RichText::new(format!(
                    "{}  {}",
                    icons::ARROW_COUNTER_CLOCKWISE,
                    t().undo_edits
                ))
                .size(13.0)
                .color(theme::TEXT_DIM),
            )
            .frame(false),
        );
        if undo.clicked() {
            edit.undo(note);
        }
    } else {
        ui.label(faint(t().note_changed_since));
    }
}

/// Card shown when Claude Code cannot be found: how to install it and sign in.
/// Returns `true` when "Réessayer" is clicked.
fn setup_help(ui: &mut egui::Ui) -> bool {
    let mut retry = false;
    Frame::new()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(radius::LG))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(
                RichText::new(format!("{}  {}", icons::PLUG, t().help_title))
                    .size(16.0)
                    .color(theme::ACCENT_BRIGHT),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(t().help_text)
                        .size(14.0)
                        .color(theme::TEXT_DIM),
                )
                .wrap(),
            );
            let steps = t().help_steps;
            for (i, step) in steps.iter().enumerate() {
                ui.add(egui::Label::new(RichText::new(*step).size(14.0).color(theme::TEXT)).wrap());
                if i == 0 {
                    let link = ui.add(egui::Link::new(
                        RichText::new(ask::INSTALL_URL)
                            .size(14.0)
                            .color(theme::LINK),
                    ));
                    if link.clicked() {
                        crate::browser::open(ask::INSTALL_URL.to_owned());
                    }
                }
            }
            ui.add_space(4.0);
            let button = egui::Button::new(
                RichText::new(format!("{}  {}", icons::ARROWS_CLOCKWISE, t().retry)).size(14.0),
            );
            retry = ui.add(button).clicked();
        });
    retry
}

/// Pseudo-random number between 0 and 1 (screen noise, no dependency).
fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// The call screen: Jovian behind glass, with scan lines, static,
/// vignetting and indicators. It animates according to `activity`.
fn screen(ui: &mut egui::Ui, rect: Rect, texture: &TextureHandle, activity: Activity) {
    let ctx = ui.ctx().clone();
    let time = ctx.input(|i| i.time);
    let t = time as f32;
    let painter = ui.painter();
    let live = ctx.animate_bool_with_time(
        egui::Id::unique("ask-live"),
        activity != Activity::Idle,
        motion::SLOW,
    );

    // Casing and glow (stronger when Jovian speaks).
    let outer = CornerRadius::same(radius::XL);
    let pulse = 0.5 + 0.5 * (t * 2.2).sin();
    painter.add(theme::glow(0.35 + live * (0.4 + 0.25 * pulse)).as_shape(rect, outer));
    painter.rect_filled(rect, outer, theme::CARD);
    painter.rect_stroke(
        rect,
        outer,
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Inside,
    );
    let screen = rect.shrink(7.0);
    let inner = CornerRadius::same(radius::LG);

    // "Cover" image that breathes slowly, with a slight pan.
    let size = texture.resolution_vec2();
    let zoom = 1.06 + 0.025 * (t * 0.45).sin();
    let (sw, sh) = (screen.width(), screen.height());
    let scale = (sw / size.x).max(sh / size.y) * zoom;
    let uv_size = Vec2::new(sw / (size.x * scale), sh / (size.y * scale));
    let pan = Vec2::new(0.015 * (t * 0.23).sin(), 0.012 * (t * 0.31).cos());
    let uv_center = Pos2::new(0.5, 0.42) + pan;
    let uv = Rect::from_center_size(uv_center, uv_size);
    // Green tint, and the image darkens a little while the signal is searching.
    let dim = if activity == Activity::Listening {
        0.75 + 0.15 * (t * 9.0).sin().abs()
    } else {
        1.0
    };
    let tint = theme::SCREEN_TINT.gamma_multiply(dim);
    painter.add(Shape::Rect(
        RectShape::filled(screen, inner, tint).with_texture(texture.id(), uv),
    ));

    let clip = painter.with_clip_rect(screen);

    // Static while the signal is searching: shifted image bands.
    if activity == Activity::Listening {
        let frame = (time * 14.0) as u32;
        for k in 0..3 {
            let y = screen.top() + noise(frame * 7 + k) * sh;
            let h = 4.0 + noise(frame * 13 + k) * 14.0;
            let shift = (noise(frame * 31 + k) - 0.5) * 0.08;
            let strip = Rect::from_min_size(Pos2::new(screen.left(), y), Vec2::new(sw, h));
            let fy = (y - screen.top()) / sh;
            let strip_uv = Rect::from_min_size(
                Pos2::new(uv.left() + shift, uv.top() + fy * uv.height()),
                Vec2::new(uv.width(), h / sh * uv.height()),
            );
            clip.add(Shape::Rect(
                RectShape::filled(strip, 0, tint).with_texture(texture.id(), strip_uv),
            ));
        }
    }

    // Scan lines scrolling gently.
    let roll = (t * 12.0) % 3.0;
    let mut y = screen.top() + roll;
    while y < screen.bottom() {
        clip.hline(screen.x_range(), y, Stroke::new(1.0, theme::SCAN_LINE));
        y += 3.0;
    }

    // Interference band that comes down every few seconds.
    let period = if activity == Activity::Listening {
        1.6
    } else {
        5.0
    };
    let p = (t / period).fract() * 1.4 - 0.2;
    let band = Rect::from_min_size(
        Pos2::new(screen.left(), screen.top() + p * sh),
        Vec2::new(sw, sh * 0.18),
    );
    widgets::fade_rect(&clip, band, theme::ACCENT_BRIGHT, &[0.0, 0.14, 0.0], true);

    // Vignetting: darkened edges.
    let edge = sh * 0.22;
    let black = theme::VIGNETTE;
    widgets::fade_rect(
        &clip,
        Rect::from_min_size(screen.min, Vec2::new(sw, edge)),
        black,
        &[0.55, 0.0],
        true,
    );
    widgets::fade_rect(
        &clip,
        Rect::from_min_size(
            Pos2::new(screen.left(), screen.bottom() - edge),
            Vec2::new(sw, edge),
        ),
        black,
        &[0.0, 0.7],
        true,
    );
    widgets::fade_rect(
        &clip,
        Rect::from_min_size(screen.min, Vec2::new(edge, sh)),
        black,
        &[0.45, 0.0],
        false,
    );
    widgets::fade_rect(
        &clip,
        Rect::from_min_size(
            Pos2::new(screen.right() - edge, screen.top()),
            Vec2::new(edge, sh),
        ),
        black,
        &[0.0, 0.45],
        false,
    );
    painter.rect_stroke(
        screen,
        inner,
        Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.25 + 0.35 * live)),
        StrokeKind::Inside,
    );

    // Indicators.
    let mono = |size| FontId::new(size, FontFamily::Monospace);
    let pad = 12.0;
    // "EN DIRECT" with a blinking dot.
    let dot = Pos2::new(screen.left() + pad + 4.0, screen.top() + pad + 6.0);
    let blink = 0.55 + 0.45 * (t * 3.0).sin();
    painter.circle_filled(dot, 4.0, theme::DANGER.gamma_multiply(blink));
    painter.text(
        dot + Vec2::new(10.0, 0.0),
        Align2::LEFT_CENTER,
        "EN DIRECT",
        mono(11.0),
        theme::TEXT,
    );
    // Signal bars: they search while listening.
    let lit = match activity {
        Activity::Listening => 1 + (time * 5.0) as usize % 4,
        _ => 4,
    };
    for i in 0..4 {
        let h = 4.0 + 3.0 * i as f32;
        let x = screen.right() - pad - (3 - i) as f32 * 6.0 - 4.0;
        let bar = Rect::from_min_max(
            Pos2::new(x, screen.top() + pad + 12.0 - h),
            Pos2::new(x + 4.0, screen.top() + pad + 12.0),
        );
        let color = if i < lit {
            theme::ACCENT_BRIGHT
        } else {
            theme::TEXT.gamma_multiply(0.25)
        };
        painter.rect_filled(bar, CornerRadius::same(1), color);
    }
    // Channel name, and sound waves when Jovian speaks.
    let label = match activity {
        Activity::Idle => crate::i18n::t().screen_idle,
        Activity::Listening => crate::i18n::t().screen_listening,
        Activity::Speaking => crate::i18n::t().screen_speaking,
    };
    painter.text(
        Pos2::new(screen.left() + pad, screen.bottom() - pad),
        Align2::LEFT_BOTTOM,
        label,
        mono(11.0),
        theme::TEXT,
    );
    let wave_base = Pos2::new(screen.right() - pad, screen.bottom() - pad);
    for i in 0..7 {
        let amp = if activity == Activity::Speaking {
            0.25 + 0.75 * (0.5 + 0.5 * (t * (7.0 + i as f32 * 1.7) + i as f32).sin())
        } else {
            0.15
        };
        let h = 3.0 + 13.0 * amp;
        let x = wave_base.x - (6 - i) as f32 * 5.0 - 3.0;
        let bar = Rect::from_min_max(
            Pos2::new(x, wave_base.y - h),
            Pos2::new(x + 3.0, wave_base.y),
        );
        painter.rect_filled(
            bar,
            CornerRadius::same(1),
            theme::ACCENT.gamma_multiply(0.9),
        );
    }

    // The screen moves constantly: 30 frames per second are enough. Like the vapour,
    // it freezes while the window is in the background.
    if ctx.input(|i| i.focused) {
        ctx.request_repaint_after(motion::AMBIENT_FRAME);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    use eframe::egui::{Context, RawInput};

    use super::*;
    use crate::ask::Exchange;

    /// Draws the panel in its three states (without calling Claude): no freeze, no panic.
    #[test]
    fn panel_renders_in_every_state() {
        let (done, wait) = mpsc::channel();
        std::thread::spawn(move || {
            let ctx = Context::default();
            ctx.set_fonts(super::super::fonts::definitions());
            let mut panel = AskPanel::default();
            let states = [
                None,
                Some(Reply::default()),
                Some(Reply {
                    text: "**Bonjour** terrien\n\n- un\n- deux".into(),
                    ..Default::default()
                }),
                Some(Reply {
                    error: Some("introuvable".into()),
                    done: true,
                    ..Default::default()
                }),
                // Edit being written, then finished (including one not found).
                Some(Reply {
                    text: "Je corrige.\n<modif>\n<avant>\ntex".into(),
                    ..Default::default()
                }),
                Some(Reply {
                    text: format!(
                        "C'est fait.\n<modif><avant>texte</avant><apres>{}</apres></modif>\n\
                         <modif><avant>absent</avant><apres></apres></modif>",
                        "ligne\n".repeat(10)
                    ),
                    done: true,
                    ..Default::default()
                }),
            ];
            for reply in states {
                panel.ask = Ask::default();
                if let Some(reply) = reply {
                    panel.ask.exchanges.push(Exchange::new(
                        "Que penses-tu de ma note ?".into(),
                        Arc::new(Mutex::new(reply)),
                        0,
                    ));
                }
                let mut note = String::from("# Note\ntexte");
                for _ in 0..3 {
                    let mut output = ctx.run_ui(RawInput::default(), |ui| {
                        panel.apply_edits(&mut note, 0);
                        panel.show(ui, &mut note, 0);
                    });
                    output.textures_delta.clear();
                }
            }
            done.send(()).unwrap();
        });
        wait.recv_timeout(Duration::from_secs(10))
            .expect("le panneau Ask Jovian s'est figé");
    }

    /// A reply that is too wide (8-column table, long line of code) neither makes the
    /// panel grow nor pushes text out of the bubble.
    #[test]
    fn wide_reply_stays_inside_panel() {
        use eframe::egui::{Panel, Pos2, Shape};

        // Table, long line of code, and an edit card with long lines.
        let long_line = "Soit l'équation **ax² + bx + c = 0** (avec a ≠ 0) qui a deux racines";
        let wide = format!(
            "| {} |\n|{}\n| {} |\n\n```\n{}\n```\n\
             <modif><avant></avant><apres>\n## Résumé\n{long_line}\n{}\n</apres></modif>",
            ["Colonne"; 8].join(" | "),
            "---|".repeat(8),
            ["Hydrogène très abondant"; 8].join(" | "),
            "x".repeat(300),
            "y".repeat(300),
        );
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let mut panel = AskPanel::default();
        // Long question: it must wrap inside its bubble.
        panel.ask.exchanges.push(Exchange::new(
            "Fais-moi un résumé de la théorie de la formule de Viète dans ma note s'il te plaît, \
             avec un tableau et un exemple"
                .into(),
            Arc::new(Mutex::new(Reply {
                text: wide,
                done: true,
                ..Default::default()
            })),
            0,
        ));
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        for _ in 0..4 {
            let input = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let mut rect = Rect::NOTHING;
            let mut output = ctx.run_ui(input, |ui| {
                rect = Panel::right("ask")
                    .resizable(true)
                    .default_size(300.0)
                    .size_range(280.0..=560.0)
                    .show(ui, |ui| panel.show(ui, &mut String::new(), 0))
                    .response
                    .rect;
            });
            output.textures_delta.clear();
            assert_eq!(rect.width(), 300.0, "le panneau a grandi");
            // No visible text goes out of the panel, neither on the right nor on the left.
            for clipped in &output.shapes {
                if let Shape::Text(text) = &clipped.shape {
                    let visible = text.visual_bounding_rect().intersect(clipped.clip_rect);
                    if visible.is_positive() {
                        assert!(visible.max.x <= rect.max.x + 0.5, "{visible:?} / {rect:?}");
                        assert!(visible.min.x >= rect.min.x - 0.5, "{visible:?} / {rect:?}");
                    }
                }
            }
        }
    }

    /// A long question typed in the field does not go out the bottom of the panel: the
    /// field grows, then scrolls, and the conversation shrinks to make room for it.
    #[test]
    fn long_question_stays_inside_panel() {
        use eframe::egui::{Panel, Pos2, Shape};

        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let mut panel = AskPanel {
            input: "Une très longue question pour Jovian. ".repeat(60),
            ..Default::default()
        };
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let mut field = Rect::NOTHING;
        for _ in 0..4 {
            let input = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                Panel::right("ask")
                    .default_size(300.0)
                    .show(ui, |ui| panel.show(ui, &mut String::new(), 0));
            });
            output.textures_delta.clear();
            field = Rect::NOTHING;
            for clipped in &output.shapes {
                if let Shape::Text(text) = &clipped.shape {
                    let visible = text.visual_bounding_rect().intersect(clipped.clip_rect);
                    if visible.is_positive() {
                        assert!(visible.max.y <= screen.max.y + 0.5, "{visible:?}");
                        if text.galley.job.text.starts_with("Une très longue") {
                            field = field.union(visible);
                        }
                    }
                }
            }
        }
        assert!(field.is_positive(), "le texte du champ n'est pas visible");
        assert!(field.height() <= INPUT_MAX_TEXT + 1.0, "{field:?}");
        assert!(field.height() > 60.0, "le champ n'a pas grandi : {field:?}");
    }

    /// A finished reply edits the note, "Undo" restores it; an interrupted
    /// reply changes nothing.
    #[test]
    fn reply_edits_note_and_undo_restores_it() {
        let ctx = Context::default();
        ctx.set_fonts(super::super::fonts::definitions());
        let reply = |text: &str, stopped: bool| {
            Arc::new(Mutex::new(Reply {
                text: text.into(),
                done: true,
                stopped,
                ..Default::default()
            }))
        };
        let mut panel = AskPanel::default();
        let original = "# Courses\n- lait\n- pain";
        let mut note = String::from(original);

        panel.ask.exchanges.push(Exchange::new(
            "Arrête-toi".into(),
            reply("<reecrire>tout effacé</reecrire>", true),
            0,
        ));
        panel.ask.exchanges.push(Exchange::new(
            "Remplace le pain".into(),
            reply(
                "Voilà.\n<modif><avant>- pain</avant><apres>- pommes</apres></modif>",
                false,
            ),
            0,
        ));
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            panel.apply_edits(&mut note, 0);
            panel.show(ui, &mut note, 0);
        });
        output.textures_delta.clear();
        assert_eq!(note, "# Courses\n- lait\n- pommes");
        // Applied only once, even if the panel is redrawn.
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            panel.apply_edits(&mut note, 0);
            panel.show(ui, &mut note, 0);
        });
        output.textures_delta.clear();
        assert_eq!(note, "# Courses\n- lait\n- pommes");

        assert!(panel.ask.exchanges[0].edit.before.is_none());

        // No more undo possible if the note has changed since.
        let edit = &mut panel.ask.exchanges[1].edit;
        note.push('!');
        edit.undo(&mut note);
        assert!(!edit.undone);
        note.pop();
        edit.undo(&mut note);
        assert_eq!(note, original);
        assert!(edit.undone);
    }

    /// A reply that ends after another note was opened does not touch the new one.
    #[test]
    fn edits_meant_for_another_note_are_not_applied() {
        let mut panel = AskPanel::default();
        panel.ask.exchanges.push(Exchange::new(
            "Réécris ma note".into(),
            Arc::new(Mutex::new(Reply {
                text: "<reecrire>note A réécrite</reecrire>".into(),
                done: true,
                ..Default::default()
            })),
            1,
        ));
        let mut note_b = String::from("# Note B");
        panel.apply_edits(&mut note_b, 2);
        assert_eq!(note_b, "# Note B");
        let edit = &panel.ask.exchanges[0].edit;
        assert!(edit.processed && edit.before.is_none());
        assert!(edit.results.iter().all(Result::is_err));
    }
}
