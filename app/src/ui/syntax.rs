//! Coloration des blocs de code (aperçu Markdown et réponses de Jovian).
//!
//! Moteur `syntect` (celui de Sublime Text), avec les ~200 syntaxes de `bat` fournies
//! par `two-face` (Rust, Swift, Dockerfile, TypeScript, Python…). Elles sont intégrées
//! au binaire : rien n'est téléchargé. Les couleurs viennent de `theme::syntax`.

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

/// Syntaxes et thème, chargés une seule fois, au premier bloc de code.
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

/// Thème syntect construit à partir de `theme::syntax` : quelle couleur pour quelle
/// catégorie (« scope ») de texte. Les sélecteurs les plus précis l'emportent.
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

/// Langage d'un bloc ` ```lang ` : extension (`rs`, `py`, `ts`…) ou nom (`rust`,
/// `swift`, `Dockerfile`…), sans tenir compte de la casse.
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

/// Colore `code` écrit en `lang`. `None` si le langage est inconnu : le bloc garde
/// alors une seule couleur.
fn compute(code: &str, lang: &str, font: &FontId) -> Option<LayoutJob> {
    let (set, theme) = syntaxes();
    let syntax = find(set, lang)?;
    let mut lines = HighlightLines::new(syntax, theme);
    let mut job = LayoutJob::default();
    for line in LinesWithEndings::from(code) {
        let Ok(ranges) = lines.highlight_line(line, set) else {
            // Erreur de la grammaire : le reste en couleur normale, sans rien perdre.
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

/// Comme `compute`, mais gardé en cache : egui redessine jusqu'à 30 fois par seconde,
/// recolorer à chaque image serait coûteux. Un bloc qui n'est plus affiché est oublié.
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
        // `fn` est un mot-clé.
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
