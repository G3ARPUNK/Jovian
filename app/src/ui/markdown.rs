//! Rendu Markdown maison (pulldown-cmark → `LayoutJob` egui).
//!
//! Gère : titres (tailles), gras, italique, barré, code, blocs de code, listes
//! (puces, numéros, cases à cocher), citations, liens et séparateurs.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Frame, Label, Margin, Stroke, TextFormat,
    text::LayoutJob,
};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::{TEXT, fonts};

const BODY_SIZE: f32 = 18.0;
const CODE_SIZE: f32 = 16.0;
const CODE_BG: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const LINK: Color32 = Color32::from_rgb(0x8a, 0xb4, 0xf8);
const QUOTE: Color32 = Color32::from_rgb(0xb0, 0xb0, 0xb0);

pub fn show(ui: &mut egui::Ui, text: &str) {
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut r = Renderer::new(ui);
    for event in Parser::new_ext(text, options) {
        r.event(event);
    }
    r.flush();
}

fn heading_size(level: HeadingLevel) -> f32 {
    match level {
        HeadingLevel::H1 => 32.0,
        HeadingLevel::H2 => 26.0,
        HeadingLevel::H3 => 22.0,
        HeadingLevel::H4 => 20.0,
        _ => BODY_SIZE,
    }
}

struct Renderer<'a> {
    ui: &'a mut egui::Ui,
    job: LayoutJob,
    strong: u32,
    emphasis: u32,
    strike: u32,
    link: u32,
    quote: u32,
    heading: Option<HeadingLevel>,
    code_block: bool,
    /// Pile des listes ouvertes : `Some(n)` = numérotée (prochain numéro), `None` = puces.
    lists: Vec<Option<u64>>,
}

impl<'a> Renderer<'a> {
    fn new(ui: &'a mut egui::Ui) -> Self {
        Self {
            ui,
            job: LayoutJob::default(),
            strong: 0,
            emphasis: 0,
            strike: 0,
            link: 0,
            quote: 0,
            heading: None,
            code_block: false,
            lists: Vec::new(),
        }
    }

    fn format(&self, inline_code: bool) -> TextFormat {
        let bold = self.strong > 0 || self.heading.is_some_and(|h| h <= HeadingLevel::H4);
        let italic = self.emphasis > 0;
        let code = inline_code || self.code_block;
        let size = self.heading.map_or(BODY_SIZE, heading_size);

        let family = match (code, bold, italic) {
            (true, ..) => FontFamily::Monospace,
            (false, true, true) => fonts::bold_italic(),
            (false, true, false) => fonts::bold(),
            (false, false, true) => fonts::italic(),
            (false, false, false) => FontFamily::Proportional,
        };
        let color = if self.link > 0 {
            LINK
        } else if self.quote > 0 {
            QUOTE
        } else {
            TEXT
        };
        TextFormat {
            font_id: FontId::new(if code { CODE_SIZE } else { size }, family),
            color,
            background: if inline_code {
                CODE_BG
            } else {
                Color32::TRANSPARENT
            },
            strikethrough: if self.strike > 0 {
                Stroke::new(1.5, color)
            } else {
                Stroke::NONE
            },
            underline: if self.link > 0 {
                Stroke::new(1.0, LINK)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        }
    }

    fn push(&mut self, text: &str, inline_code: bool) {
        let format = self.format(inline_code);
        self.job.append(text, 0.0, format);
    }

    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => self.push(&t, false),
            Event::Code(t) => self.push(&t, true),
            Event::SoftBreak => self.push(" ", false),
            Event::HardBreak => self.push("\n", false),
            Event::Rule => {
                self.flush();
                self.ui.separator();
            }
            Event::TaskListMarker(done) => self.push(if done { "☑ " } else { "☐ " }, false),
            Event::Html(t) | Event::InlineHtml(t) => self.push(&t, false),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush();
                self.heading = Some(level);
            }
            Tag::Strong => self.strong += 1,
            Tag::Emphasis => self.emphasis += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Link { .. } => self.link += 1,
            Tag::BlockQuote(_) => {
                self.flush();
                self.quote += 1;
            }
            Tag::CodeBlock(_) => {
                self.flush();
                self.code_block = true;
            }
            Tag::List(start) => {
                self.flush();
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush();
                let indent = "    ".repeat(self.lists.len().saturating_sub(1));
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{indent}{}. ", *n - 1)
                    }
                    _ => format!("{indent}•  "),
                };
                self.push(&marker, false);
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Item => self.flush(),
            TagEnd::Heading(_) => {
                self.flush();
                self.heading = None;
            }
            TagEnd::Strong => self.strong = self.strong.saturating_sub(1),
            TagEnd::Emphasis => self.emphasis = self.emphasis.saturating_sub(1),
            TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
            TagEnd::Link => self.link = self.link.saturating_sub(1),
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                self.flush();
                self.code_block = false;
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.ui.add_space(6.0);
                }
            }
            _ => {}
        }
    }

    /// Affiche le bloc en cours (paragraphe, titre, élément de liste…) et repart à zéro.
    fn flush(&mut self) {
        if self.job.is_empty() {
            return;
        }
        let job = std::mem::take(&mut self.job);
        if self.code_block {
            // Un bloc de code n'a qu'un seul style : on le reconstruit sans le retour à la ligne final.
            let code = job.text.trim_end_matches('\n');
            let job = LayoutJob::single_section(code.to_owned(), self.format(false));
            Frame::new()
                .fill(CODE_BG)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(10))
                .show(self.ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(Label::new(job).wrap());
                });
            self.ui.add_space(8.0);
            return;
        }

        let in_list = !self.lists.is_empty();
        let quote = self.quote;
        let heading = self.heading;
        if heading.is_some() {
            self.ui.add_space(6.0);
        }
        if quote > 0 {
            let response = self
                .ui
                .horizontal(|ui| {
                    ui.add_space(14.0 * quote as f32);
                    ui.add(Label::new(job).wrap());
                })
                .response;
            let x = response.rect.left() + 3.0;
            self.ui.painter().vline(
                x,
                response.rect.y_range(),
                Stroke::new(3.0, Color32::from_gray(0x70)),
            );
        } else {
            self.ui.add(Label::new(job).wrap());
        }
        self.ui.add_space(if in_list { 2.0 } else { 8.0 });
    }
}
