//! Code block highlighting (Markdown preview and Jovian's replies).
//!
//! `syntect` engine (the one from Sublime Text), with the ~200 syntaxes from `bat`
//! provided by `two-face` (Rust, Swift, Dockerfile, TypeScript, Python…). They are built
//! into the binary: nothing is downloaded. Colors come from `theme::syntax`.

use std::sync::OnceLock;

use eframe::egui::{
    self, Color32, FontId, TextFormat,
    cache::{ComputerMut, FrameCache},
    text::LayoutJob,
};
use syntect::easy::HighlightLines;
use syntect::highlighting::{
    Color, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

use super::theme::{self, syntax as colors};

/// Syntaxes and theme, loaded only once, on the first code block.
fn syntaxes() -> &'static (SyntaxSet, Theme) {
    static DATA: OnceLock<(SyntaxSet, Theme)> = OnceLock::new();
    DATA.get_or_init(|| (two_face::syntax::extra_newlines(), jovian_theme()))
}

fn color(c: Color32) -> Color {
    Color {
        r: c.r(),
        g: c.g(),
        b: c.b(),
        a: 255,
    }
}

/// syntect theme built from `theme::syntax`: which color for which text
/// category ("scope"). The most specific selectors win.
fn jovian_theme() -> Theme {
    let rules: [(&str, Color32); 7] = [
        ("comment, punctuation.definition.comment", colors::COMMENT),
        ("string, punctuation.definition.string", colors::STRING),
        (
            "constant.numeric, constant.language, constant.character, constant.other",
            colors::NUMBER,
        ),
        (
            "keyword, storage, keyword.operator.word, variable.language",
            colors::KEYWORD,
        ),
        (
            "entity.name.function, support.function, variable.function, meta.function-call",
            colors::FUNCTION,
        ),
        (
            "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, \
             support.type, support.class, storage.type.numeric, entity.name.tag, \
             entity.other.attribute-name, meta.attribute, meta.annotation",
            colors::TYPE,
        ),
        ("keyword.operator, punctuation", colors::PUNCTUATION),
    ];
    Theme {
        name: Some("Brume jovienne".into()),
        author: None,
        settings: ThemeSettings {
            foreground: Some(color(theme::CODE_TEXT)),
            background: Some(color(theme::CODE_BG)),
            ..Default::default()
        },
        scopes: rules
            .into_iter()
            .map(|(scope, c)| ThemeItem {
                scope: scope.parse::<ScopeSelectors>().unwrap_or_default(),
                style: StyleModifier {
                    foreground: Some(color(c)),
                    ..Default::default()
                },
            })
            .collect(),
    }
}

/// Language of a ` ```lang ` block: extension (`rs`, `py`, `ts`…) or name (`rust`,
/// `swift`, `Dockerfile`…), case-insensitive.
fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let lang = lang.trim();
    if lang.is_empty() {
        return None;
    }
    set.find_syntax_by_token(lang)
        .or_else(|| set.find_syntax_by_token(&lang.to_lowercase()))
        .or_else(|| {
            set.syntaxes().iter().find(|s| {
                s.file_extensions
                    .iter()
                    .any(|e| e.eq_ignore_ascii_case(lang))
            })
        })
}

/// Highlights `code` written in `lang`. `None` if the language is unknown: the block
/// then keeps a single color.
fn compute(code: &str, lang: &str, font: &FontId) -> Option<LayoutJob> {
    let (set, theme) = syntaxes();
    let syntax = find(set, lang)?;
    let mut lines = HighlightLines::new(syntax, theme);
    let mut job = LayoutJob::default();
    for line in LinesWithEndings::from(code) {
        let Ok(ranges) = lines.highlight_line(line, set) else {
            // Grammar error: the rest in the normal color, without losing anything.
            job.append(
                line,
                0.0,
                TextFormat::simple(font.clone(), theme::CODE_TEXT),
            );
            continue;
        };
        for (style, text) in ranges {
            let c = style.foreground;
            job.append(
                text,
                0.0,
                TextFormat::simple(font.clone(), Color32::from_rgb(c.r, c.g, c.b)),
            );
        }
    }
    Some(job)
}

#[derive(Default)]
struct Highlighter;

impl ComputerMut<(&str, &str, &FontId), Option<LayoutJob>> for Highlighter {
    fn compute(&mut self, (code, lang, font): (&str, &str, &FontId)) -> Option<LayoutJob> {
        compute(code, lang, font)
    }
}

/// Like `compute`, but cached: egui redraws up to 30 times per second, and
/// re-highlighting on every frame would be costly. A block no longer shown is forgotten.
pub fn highlight(ctx: &egui::Context, code: &str, lang: &str, font: &FontId) -> Option<LayoutJob> {
    ctx.memory_mut(|m| {
        m.caches
            .cache::<FrameCache<Option<LayoutJob>, Highlighter>>()
            .get((code, lang, font))
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> FontId {
        FontId::monospace(15.0)
    }

    fn colors_of(job: &LayoutJob) -> Vec<Color32> {
        job.sections.iter().map(|s| s.format.color).collect()
    }

    #[test]
    fn rust_is_colored() {
        let code = "// salut\nfn main() {\n    let x = \"jovian\";\n    println!(\"{}\", 42);\n}\n";
        let job = compute(code, "rust", &font()).expect("rust connu");
        assert_eq!(job.text, code, "le texte doit rester identique");
        let used = colors_of(&job);
        for c in [
            colors::KEYWORD,
            colors::STRING,
            colors::COMMENT,
            colors::NUMBER,
        ] {
            assert!(used.contains(&c), "couleur {c:?} absente : {used:?}");
        }
        // `fn` is a keyword.
        let fn_section = job
            .sections
            .iter()
            .find(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0] == "fn")
            .expect("section `fn`");
        assert_eq!(fn_section.format.color, colors::KEYWORD);
    }

    #[test]
    fn many_languages_are_known() {
        let samples = [
            ("swift", "let name: String = \"Jovian\" // ok\n"),
            ("dockerfile", "FROM rust:1.95\nRUN cargo build --release\n"),
            ("Dockerfile", "FROM alpine\n"),
            ("typescript", "const n: number = 3;\n"),
            ("ts", "let a = 1;\n"),
            ("toml", "[package]\nname = \"jovian\"\n"),
            ("kotlin", "fun main() { println(\"hi\") }\n"),
            ("py", "def f():\n    return 1\n"),
            ("json", "{\"a\": 1}\n"),
            ("sh", "echo \"salut\"\n"),
        ];
        for (lang, code) in samples {
            let job = compute(code, lang, &font()).unwrap_or_else(|| panic!("{lang} inconnu"));
            assert_eq!(job.text, code);
            let mut used = colors_of(&job);
            used.dedup();
            assert!(used.len() > 1, "{lang} : une seule couleur");
        }
    }

    #[test]
    fn unknown_language_is_not_colored() {
        assert!(compute("x", "brainfuck42", &font()).is_none());
        assert!(compute("x", "", &font()).is_none());
    }
}
