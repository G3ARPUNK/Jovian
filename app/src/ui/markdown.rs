//! Rendu Markdown maison (pulldown-cmark → `LayoutJob` egui).
//!
//! Gère : titres (tailles), gras, italique, barré, code, blocs de code, listes
//! (puces, numéros, cases à cocher), citations, liens, séparateurs et tableaux.
//! Couleurs et polices : `theme`.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Frame, Galley, Label, Margin, Pos2, Rect,
    ScrollArea, Stroke, StrokeKind, TextFormat, Vec2, text::LayoutJob,
};
use egui_phosphor::regular as icons;
use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::theme::{self, BODY_SIZE, CODE_SIZE};
use super::{fonts, syntax, widgets};

pub fn show(ui: &mut egui::Ui, text: &str) {
    show_scaled(ui, text, 1.0);
}

/// Version plus petite, pour les réponses de Jovian dans le panneau Ask Jovian.
pub fn show_compact(ui: &mut egui::Ui, text: &str) {
    show_scaled(ui, text, 0.82);
}

fn show_scaled(ui: &mut egui::Ui, text: &str, scale: f32) {
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let mut r = Renderer::new(ui, scale);
    for event in Parser::new_ext(text, options) {
        r.event(event);
    }
    r.flush();
}

fn heading_font(level: HeadingLevel) -> FontId {
    theme::heading_font(level as u8)
}

struct Renderer<'a> {
    ui: &'a mut egui::Ui,
    job: LayoutJob,
    strong: u32,
    emphasis: u32,
    strike: u32,
    link: u32,
    /// Liens du bloc en cours : passage (en octets dans `job`) et adresse.
    links: Vec<(Range<usize>, String)>,
    /// Liens ouverts mais pas encore refermés : début du passage et adresse.
    open_links: Vec<(usize, String)>,
    quote: u32,
    heading: Option<HeadingLevel>,
    code_block: bool,
    /// Langage du bloc de code en cours (` ```rust ` → `rust`), pour la coloration.
    code_lang: String,
    /// Pile des listes ouvertes : `Some(n)` = numérotée (prochain numéro), `None` = puces.
    lists: Vec<Option<u64>>,
    /// Facteur appliqué à toutes les tailles de texte.
    scale: f32,
    /// Tableau en cours de lecture : il est dessiné d'un coup à sa fin.
    table: Option<Table>,
    table_head: bool,
    /// Nombre de tableaux déjà dessinés (identifiant de leur zone de défilement).
    tables: usize,
}

struct Table {
    align: Vec<Alignment>,
    /// Une case = un `LayoutJob` (le texte garde gras, code, liens…). La première ligne est l'en-tête.
    rows: Vec<Vec<LayoutJob>>,
    row: Vec<LayoutJob>,
}

impl<'a> Renderer<'a> {
    fn new(ui: &'a mut egui::Ui, scale: f32) -> Self {
        Self {
            ui,
            job: LayoutJob::default(),
            strong: 0,
            emphasis: 0,
            strike: 0,
            link: 0,
            links: Vec::new(),
            open_links: Vec::new(),
            quote: 0,
            heading: None,
            code_block: false,
            code_lang: String::new(),
            lists: Vec::new(),
            scale,
            table: None,
            table_head: false,
            tables: 0,
        }
    }

    fn format(&self, inline_code: bool) -> TextFormat {
        let bold = self.strong > 0;
        let italic = self.emphasis > 0;
        let code = inline_code || self.code_block;

        let mut font_id = match (code, self.heading, bold, italic) {
            (true, ..) => FontId::new(CODE_SIZE, FontFamily::Monospace),
            (false, Some(level), ..) => heading_font(level),
            (false, None, true, true) => FontId::new(BODY_SIZE, fonts::bold_italic()),
            (false, None, true, false) => FontId::new(BODY_SIZE, fonts::bold()),
            (false, None, false, true) => FontId::new(BODY_SIZE, fonts::italic()),
            (false, None, false, false) => FontId::new(BODY_SIZE, FontFamily::Proportional),
        };
        font_id.size *= self.scale;
        let color = if self.link > 0 {
            theme::LINK
        } else if code {
            theme::CODE_TEXT
        } else if self.heading == Some(HeadingLevel::H1) || self.table_head {
            theme::ACCENT_BRIGHT
        } else if self.quote > 0 {
            theme::TEXT_DIM
        } else {
            theme::TEXT
        };
        TextFormat {
            font_id,
            color,
            background: if inline_code {
                theme::CODE_BG
            } else {
                Color32::TRANSPARENT
            },
            strikethrough: if self.strike > 0 {
                Stroke::new(1.5, color)
            } else {
                Stroke::NONE
            },
            underline: if self.link > 0 {
                Stroke::new(1.0, theme::LINK)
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

    /// Puce, numéro ou case à cocher, en couleur d'accent.
    fn push_marker(&mut self, text: &str, family: FontFamily) {
        let format = TextFormat {
            font_id: FontId::new(BODY_SIZE * self.scale, family),
            color: theme::ACCENT,
            ..self.format(false)
        };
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
                self.ui.add_space(10.0);
                let (rect, _) = self.ui.allocate_exact_size(
                    Vec2::new(self.ui.available_width(), 2.0),
                    egui::Sense::hover(),
                );
                widgets::fade_line(
                    self.ui.painter(),
                    rect,
                    theme::ACCENT,
                    &[0.0, 0.5, 0.8, 0.5, 0.0],
                );
                self.ui.add_space(12.0);
            }
            Event::TaskListMarker(done) => {
                // Le texte de la tâche suit l'icône ; une tâche faite a une case pleine.
                let (icon, family) = if done {
                    (icons::CHECK_SQUARE, fonts::icons_fill())
                } else {
                    (icons::SQUARE, FontFamily::Proportional)
                };
                self.push_marker(icon, family);
                self.push(" ", false);
            }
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
            Tag::Link { dest_url, .. } => {
                self.link += 1;
                self.open_links
                    .push((self.job.text.len(), dest_url.into_string()));
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quote += 1;
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                self.code_block = true;
                // ` ```rust title ` : seul le premier mot compte.
                self.code_lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        info.split_whitespace().next().unwrap_or("").to_owned()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Tag::List(start) => {
                self.flush();
                self.lists.push(start);
            }
            Tag::Table(align) => {
                self.flush();
                self.table = Some(Table {
                    align,
                    rows: Vec::new(),
                    row: Vec::new(),
                });
            }
            Tag::TableHead => {
                self.table_head = true;
                self.strong += 1;
            }
            Tag::Item => {
                self.flush();
                let indent = "    ".repeat(self.lists.len().saturating_sub(1));
                self.push(&indent, false);
                let marker = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}. ", *n - 1)
                    }
                    _ => "•  ".to_owned(),
                };
                self.push_marker(&marker, fonts::bold());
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
            TagEnd::Link => {
                self.link = self.link.saturating_sub(1);
                if let Some((start, url)) = self.open_links.pop() {
                    let end = self.job.text.len();
                    if let Some(url) = crate::browser::target(&url)
                        && end > start
                    {
                        self.links.push((start..end, url));
                    }
                }
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                self.flush();
                self.code_block = false;
            }
            TagEnd::TableCell => {
                // Les liens des tableaux ne sont pas cliquables (cases dessinées à la main).
                self.links.clear();
                let cell = std::mem::take(&mut self.job);
                if let Some(table) = &mut self.table {
                    table.row.push(cell);
                }
            }
            TagEnd::TableHead | TagEnd::TableRow => {
                if self.table_head {
                    self.table_head = false;
                    self.strong = self.strong.saturating_sub(1);
                }
                if let Some(table) = &mut self.table {
                    let row = std::mem::take(&mut table.row);
                    table.rows.push(row);
                }
            }
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.show_table(table);
                }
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
        // Dans un tableau, le texte reste dans sa case jusqu'à la fin du tableau.
        if self.job.is_empty() || self.table.is_some() {
            return;
        }
        let job = std::mem::take(&mut self.job);
        let links = std::mem::take(&mut self.links);
        if self.code_block {
            // On reconstruit le bloc sans le retour à la ligne final : coloré selon son
            // langage s'il est connu (`syntax`), sinon d'une seule couleur.
            let code = job.text.trim_end_matches('\n');
            let format = self.format(false);
            let lang = std::mem::take(&mut self.code_lang);
            let job = syntax::highlight(self.ui.ctx(), code, &lang, &format.font_id)
                .unwrap_or_else(|| LayoutJob::single_section(code.to_owned(), format));
            let scale = self.scale;
            Frame::new()
                .fill(theme::CODE_BG)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(CornerRadius::same(theme::radius::MD))
                .inner_margin(Margin::same(12))
                .show(self.ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Nom du langage, discret, en haut à droite (comme sur GitHub).
                    if !lang.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            ui.label(
                                egui::RichText::new(lang.to_lowercase())
                                    .font(FontId::new(11.0 * scale, FontFamily::Monospace))
                                    .color(theme::TEXT_FAINT),
                            );
                        });
                    }
                    ui.add(Label::new(job).wrap());
                });
            self.ui.add_space(8.0);
            return;
        }

        let in_list = !self.lists.is_empty();
        let quote = self.quote;
        let heading = self.heading;
        if heading.is_some() {
            self.ui.add_space(8.0);
        }
        if quote > 0 {
            let response = self
                .ui
                .horizontal(|ui| {
                    ui.add_space(14.0 * quote as f32);
                    text_with_links(ui, job, &links);
                })
                .response;
            let bar = Rect::from_x_y_ranges(
                response.rect.left()..=response.rect.left() + 4.0,
                response.rect.y_range(),
            );
            self.ui
                .painter()
                .rect_filled(bar, CornerRadius::same(2), theme::ACCENT_DEEP);
        } else {
            let response = text_with_links(self.ui, job, &links);
            if heading == Some(HeadingLevel::H1) {
                // Souligné de vapeur sous le grand titre.
                let r = response.rect;
                // Sans dépasser du bord (bulle d'Ask Jovian).
                let max = self.ui.max_rect().right() - r.left();
                let line = Rect::from_min_size(
                    r.left_bottom() + Vec2::new(0.0, 4.0),
                    Vec2::new((r.width().max(120.0) * 1.2).min(max), 3.0),
                );
                widgets::fade_line(self.ui.painter(), line, theme::ACCENT, &[0.9, 0.5, 0.0]);
                self.ui.add_space(6.0);
            }
        }
        self.ui.add_space(if in_list { 2.0 } else { 8.0 });
    }

    /// Dessine un tableau : en-tête en couleur d'accent, lignes de séparation, alignement
    /// des colonnes (`:---:`). Les colonnes trop larges passent à la ligne ; s'il reste trop
    /// large (beaucoup de colonnes), il défile horizontalement au lieu de déborder.
    fn show_table(&mut self, table: Table) {
        let cols = table.rows.iter().map(Vec::len).max().unwrap_or(0);
        if cols == 0 {
            return;
        }
        let pad = Vec2::new(12.0, 7.0) * self.scale;
        let layout = |ui: &egui::Ui, mut job: LayoutJob, max: f32| {
            job.wrap.max_width = max;
            ui.fonts_mut(|f| f.layout_job(job))
        };

        // Largeur naturelle de chaque colonne, puis plafond commun si ça ne tient pas.
        let mut natural = vec![0.0_f32; cols];
        let rows: Vec<Vec<Arc<Galley>>> = table
            .rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .enumerate()
                    .map(|(c, job)| {
                        let galley = layout(self.ui, job, f32::INFINITY);
                        natural[c] = natural[c].max(galley.size().x);
                        galley
                    })
                    .collect()
            })
            .collect();
        let room = self.ui.available_width() - cols as f32 * 2.0 * pad.x;
        let cap = column_cap(&natural, room, 110.0 * self.scale);
        let rows: Vec<Vec<Arc<Galley>>> = rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|g| {
                        if g.size().x > cap {
                            layout(self.ui, (*g.job).clone(), cap)
                        } else {
                            g
                        }
                    })
                    .collect()
            })
            .collect();

        let mut widths = vec![0.0_f32; cols];
        for row in &rows {
            for (c, g) in row.iter().enumerate() {
                widths[c] = widths[c].max(g.size().x);
            }
        }
        let heights: Vec<f32> = rows
            .iter()
            .map(|row| row.iter().map(|g| g.size().y).fold(0.0, f32::max) + 2.0 * pad.y)
            .collect();
        let size = Vec2::new(
            widths.iter().map(|w| w + 2.0 * pad.x).sum(),
            heights.iter().sum(),
        );

        let align = table.align;
        ScrollArea::horizontal()
            .id_salt(("md-table", self.tables))
            .auto_shrink([false, true])
            .show(self.ui, |ui| {
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let painter = ui.painter();
                let radius = CornerRadius::same(theme::radius::MD);
                painter.rect_filled(rect, radius, theme::CODE_BG);
                // En-tête.
                let head = Rect::from_min_size(rect.min, Vec2::new(size.x, heights[0]));
                painter.rect_filled(
                    head,
                    CornerRadius {
                        sw: 0,
                        se: 0,
                        ..radius
                    },
                    theme::CARD_CURRENT,
                );

                let mut y = rect.top();
                for (r, row) in rows.iter().enumerate() {
                    if r > 0 {
                        let color = if r == 1 {
                            theme::ACCENT_DEEP
                        } else {
                            theme::BORDER
                        };
                        painter.hline(rect.x_range(), y, Stroke::new(1.0, color));
                    }
                    let mut x = rect.left();
                    for (c, width) in widths.iter().enumerate() {
                        let cell = Rect::from_min_size(
                            Pos2::new(x, y),
                            Vec2::new(width + 2.0 * pad.x, heights[r]),
                        );
                        if let Some(g) = row.get(c) {
                            let free = width - g.size().x;
                            let dx = match align.get(c) {
                                Some(Alignment::Center) => free / 2.0,
                                Some(Alignment::Right) => free,
                                _ => 0.0,
                            };
                            let pos = cell.min + pad + Vec2::new(dx, 0.0);
                            painter.galley(pos, g.clone(), theme::TEXT);
                        }
                        if c > 0 {
                            painter.vline(x, cell.y_range(), Stroke::new(1.0, theme::BORDER));
                        }
                        x = cell.right();
                    }
                    y += heights[r];
                }
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0, theme::BORDER),
                    StrokeKind::Inside,
                );
            });
        self.tables += 1;
        self.ui.add_space(8.0);
    }
}

/// Largeur maximale d'une colonne pour que le tableau tienne dans `room` : les colonnes
/// étroites gardent leur taille, les larges se partagent le reste (jamais sous `min`).
fn column_cap(natural: &[f32], room: f32, min: f32) -> f32 {
    let mut widths = natural.to_vec();
    widths.sort_by(f32::total_cmp);
    let mut left = room;
    for (i, w) in widths.iter().enumerate() {
        let share = left / (widths.len() - i) as f32;
        if *w > share {
            return share.max(min);
        }
        left -= w;
    }
    f32::INFINITY
}

/// Texte d'un bloc, dont les liens s'ouvrent au clic (main au survol). Sans lien :
/// un simple `Label`. Le texte reste sélectionnable dans les deux cas.
fn text_with_links(
    ui: &mut egui::Ui,
    job: LayoutJob,
    links: &[(Range<usize>, String)],
) -> egui::Response {
    if links.is_empty() {
        return ui.add(Label::new(job).wrap());
    }
    let (pos, galley, response) = Label::new(job)
        .wrap()
        .sense(egui::Sense::click())
        .layout_in_ui(ui);
    let hovered = response
        .hover_pos()
        .and_then(|p| link_at(&galley, p - pos, links));
    egui::text_selection::LabelSelectionState::label_text_selection(
        ui,
        &response,
        pos,
        galley,
        theme::TEXT,
        Stroke::NONE,
    );
    // Après la sélection, qui mettrait sinon le curseur de texte par-dessus la main.
    if let Some(url) = hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if response.clicked() {
            crate::browser::open(url.to_owned());
        }
    }
    response
}

/// Adresse du lien sous le point `rel` (relatif au texte), s'il y en a un.
fn link_at<'a>(galley: &Galley, rel: Vec2, links: &'a [(Range<usize>, String)]) -> Option<&'a str> {
    // Sur une ligne de texte, pas dans la marge ni après la fin d'une ligne courte.
    if !galley.rows.iter().any(|r| r.rect().contains(rel.to_pos2())) {
        return None;
    }
    let chars = galley.cursor_from_pos(rel).index;
    let byte = galley
        .text()
        .char_indices()
        .nth(chars.0)
        .map_or(galley.text().len(), |(i, _)| i);
    links
        .iter()
        .find(|(range, _)| range.start <= byte && byte <= range.end)
        .map(|(_, url)| url.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_room() {
        // Tout tient : pas de plafond.
        assert_eq!(column_cap(&[50.0, 80.0], 200.0, 40.0), f32::INFINITY);
        // La colonne étroite garde ses 50, les deux larges se partagent les 150 restants.
        assert_eq!(column_cap(&[50.0, 300.0, 400.0], 200.0, 40.0), 75.0);
        // Jamais plus étroit que le minimum (le tableau défilera).
        assert_eq!(column_cap(&[300.0, 300.0, 300.0], 90.0, 40.0), 40.0);
    }

    /// Blocs de code : colorés selon leur langage, dans les deux tailles ; un bloc sans
    /// langage ou dans un langage inconnu reste d'une couleur.
    #[test]
    fn code_blocks_are_colored() {
        let note = "```python\ndef f():\n    return 42\n```\n\n\
                    ```\nsans langage\n```\n\n\
                    ```brainfuck42\n+++\n```\n\n    indenté\n";
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts::definitions());
        for compact in [false, true] {
            let mut colors = Vec::new();
            // Deux images : la seconde passe par le cache.
            for _ in 0..2 {
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    if compact {
                        show_compact(ui, note);
                    } else {
                        show(ui, note);
                    }
                });
                output.textures_delta.clear();
                colors = output
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        egui::Shape::Text(t) => Some(t.galley.job.sections.clone()),
                        _ => None,
                    })
                    .flatten()
                    .map(|section| section.format.color)
                    .collect();
            }
            assert!(colors.contains(&theme::syntax::KEYWORD), "def non coloré");
            assert!(colors.contains(&theme::syntax::NUMBER), "42 non coloré");
            assert!(colors.contains(&theme::CODE_TEXT), "bloc sans langage");
        }
    }

    /// Survoler un lien affiche la main ; le texte normal, non. (Pas de clic : il
    /// ouvrirait vraiment Firefox.)
    #[test]
    fn hovering_a_link_shows_the_hand() {
        let note = "Voir [le site de Jovian](https://example.com) ou [une note](note.md) ici.";
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts::definitions());
        let frame = |events: Vec<egui::Event>| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| show(ui, note),
            );
            output.textures_delta.clear();
            output
        };
        let output = frame(vec![]);
        let text = output
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text().starts_with("Voir") => Some(t.clone()),
                _ => None,
            })
            .expect("paragraphe affiché");
        let at = |needle: &str| {
            let chars = text.galley.text()[..text.galley.text().find(needle).unwrap()]
                .chars()
                .count();
            let r = text
                .galley
                .pos_from_cursor(egui::text::CCursor::new(chars + 2));
            text.pos + r.center().to_vec2()
        };
        let hand = |pos: Pos2| {
            frame(vec![egui::Event::PointerMoved(pos)]);
            frame(vec![]).platform_output.cursor_icon == egui::CursorIcon::PointingHand
        };
        assert!(hand(at("site")), "pas de main sur le lien web");
        assert!(!hand(at("Voir")), "main sur du texte normal");
        // Lien relatif : ne mène nulle part, donc pas cliquable.
        assert!(!hand(at("une note")), "main sur un lien relatif");
    }
}
