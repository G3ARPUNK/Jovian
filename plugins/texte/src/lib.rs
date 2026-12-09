//! Plugin Texte : clic droit sur du texte sélectionné → menu flottant pour le mettre en
//! gras, en italique, en code, en titre ou en sous-titre (syntaxe Markdown).
//! Chaque action est réversible : la réappliquer retire la mise en forme.

use std::ops::Range;

use jovian_plugin_api::{Editor, Plugin, egui};

pub fn plugin() -> Box<dyn Plugin> {
    Box::new(Texte)
}

struct Texte;

#[derive(Clone, Copy, Debug)]
enum Style {
    Bold,
    Italic,
    Code,
    Title,
    Subtitle,
}

const ACTIONS: [(&str, Style); 5] = [
    ("Gras", Style::Bold),
    ("Italique", Style::Italic),
    ("Code", Style::Code),
    ("Titre", Style::Title),
    ("Sous-titre", Style::Subtitle),
];

impl Plugin for Texte {
    fn has_editor_menu(&self) -> bool {
        true
    }

    fn editor_menu(&mut self, ui: &mut egui::Ui, editor: &mut Editor<'_>) {
        ui.set_min_width(140.0);
        for (label, style) in ACTIONS {
            if ui.button(label).clicked() {
                apply(editor.text, &mut editor.selection, style);
                ui.close();
            }
        }
    }
}

/// Applique (ou retire) `style` sur la sélection `sel` (en octets) et met `sel` à jour.
fn apply(text: &mut String, sel: &mut Range<usize>, style: Style) {
    match style {
        Style::Bold => toggle_inline(text, sel, '*', 2),
        Style::Italic => toggle_inline(text, sel, '*', 1),
        Style::Code if text[sel.clone()].contains('\n') => code_block(text, sel),
        Style::Code => toggle_inline(text, sel, '`', 1),
        Style::Title => toggle_heading(text, sel, 1),
        Style::Subtitle => toggle_heading(text, sel, 2),
    }
}

/// Entoure la sélection de `width` fois `marker` (`**gras**`, `*italique*`, `` `code` ``),
/// ou retire ces marqueurs s'ils sont déjà là.
fn toggle_inline(text: &mut String, sel: &mut Range<usize>, marker: char, width: usize) {
    // `**mot** ` sélectionné en entier → on travaille sur `mot` : les espaces et les
    // marqueurs du bord restent dehors (Markdown n'accepte pas `** mot**`).
    let selected = &text[sel.clone()];
    let inner = selected.trim_matches(|c: char| c.is_whitespace() || c == marker);
    if inner.is_empty() {
        return;
    }
    let start = sel.start + (inner.as_ptr() as usize - selected.as_ptr() as usize);
    let end = start + inner.len();

    let left = text[..start]
        .chars()
        .rev()
        .take_while(|&c| c == marker)
        .count();
    let right = text[end..].chars().take_while(|&c| c == marker).count();
    let present = match (marker, width) {
        // `***x***` est à la fois en gras et en italique.
        ('*', 1) => (left == 1 || left >= 3) && (right == 1 || right >= 3),
        _ => left >= width && right >= width,
    };

    let m = marker.len_utf8() * width;
    if present {
        text.replace_range(end..end + m, "");
        text.replace_range(start - m..start, "");
        *sel = start - m..end - m;
    } else {
        let mark = marker.to_string().repeat(width);
        text.insert_str(end, &mark);
        text.insert_str(start, &mark);
        *sel = start + m..end + m;
    }
}

/// Plage des lignes entières couvertes par la sélection.
fn line_range(text: &str, sel: &Range<usize>) -> Range<usize> {
    let start = text[..sel.start].rfind('\n').map_or(0, |i| i + 1);
    // Une sélection qui s'arrête juste après un retour à la ligne n'inclut pas la ligne suivante.
    let end = if sel.end > sel.start && text[..sel.end].ends_with('\n') {
        sel.end - 1
    } else {
        sel.end
    };
    let end = text[end..].find('\n').map_or(text.len(), |i| end + i);
    start..end.max(start)
}

/// Entoure les lignes sélectionnées d'un bloc de code ```.
fn code_block(text: &mut String, sel: &mut Range<usize>) {
    let lines = line_range(text, sel);
    text.insert_str(lines.end, "\n```");
    text.insert_str(lines.start, "```\n");
    *sel = lines.start + 4..lines.end + 4;
}

/// Transforme les lignes sélectionnées en titres de niveau `level`, ou les remet en texte
/// normal si elles sont déjà toutes à ce niveau.
fn toggle_heading(text: &mut String, sel: &mut Range<usize>, level: usize) {
    let lines = line_range(text, sel);
    let parsed: Vec<(usize, &str)> = text[lines.clone()].split('\n').map(heading).collect();
    let all_at_level = parsed
        .iter()
        .filter(|(_, content)| !content.trim().is_empty())
        .all(|&(l, _)| l == level);
    let prefix = format!("{} ", "#".repeat(level));
    let replaced: Vec<String> = parsed
        .iter()
        .map(|&(_, content)| {
            if all_at_level || content.trim().is_empty() {
                content.to_owned()
            } else {
                format!("{prefix}{content}")
            }
        })
        .collect();
    let replaced = replaced.join("\n");
    *sel = lines.start..lines.start + replaced.len();
    text.replace_range(lines, &replaced);
}

/// Niveau de titre d'une ligne (0 si ce n'en est pas un) et son contenu sans les `#`.
fn heading(line: &str) -> (usize, &str) {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    match &line[hashes..] {
        rest if (1..=6).contains(&hashes) && rest.starts_with(' ') => (hashes, rest.trim_start()),
        rest if (1..=6).contains(&hashes) && rest.is_empty() => (hashes, rest),
        _ => (0, line),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Applique `style` à la première occurrence de `target` et retourne le texte
    /// et ce qui est sélectionné ensuite.
    fn run(text: &str, target: &str, style: Style) -> (String, String) {
        let start = text.find(target).unwrap();
        let mut text = text.to_owned();
        let mut sel = start..start + target.len();
        apply(&mut text, &mut sel, style);
        let selected = text[sel].to_owned();
        (text, selected)
    }

    #[test]
    fn bold_and_italic_toggle() {
        assert_eq!(
            run("un mot", "mot", Style::Bold),
            ("un **mot**".into(), "mot".into())
        );
        assert_eq!(run("un **mot**", "mot", Style::Bold).0, "un mot");
        // Sélection qui inclut les marqueurs et un espace.
        assert_eq!(
            run("un **mot** ici", "**mot** ", Style::Bold).0,
            "un mot ici"
        );
        assert_eq!(run("un été", "été", Style::Italic).0, "un *été*");
        assert_eq!(run("un *mot*", "mot", Style::Italic).0, "un mot");
        // Le gras n'est pas de l'italique, et inversement.
        assert_eq!(run("un **mot**", "mot", Style::Italic).0, "un ***mot***");
        assert_eq!(run("un ***mot***", "mot", Style::Italic).0, "un **mot**");
        assert_eq!(run("un *mot*", "mot", Style::Bold).0, "un ***mot***");
        assert_eq!(run("a   b", "   ", Style::Bold).0, "a   b");
    }

    #[test]
    fn code() {
        assert_eq!(
            run("lance cargo ici", "cargo", Style::Code).0,
            "lance `cargo` ici"
        );
        assert_eq!(
            run("lance `cargo` ici", "cargo", Style::Code).0,
            "lance cargo ici"
        );
        assert_eq!(
            run("avant\nfn a()\nfn b()\napres", "a()\nfn b", Style::Code),
            (
                "avant\n```\nfn a()\nfn b()\n```\napres".into(),
                "fn a()\nfn b()".into()
            )
        );
    }

    #[test]
    fn headings() {
        assert_eq!(
            run("intro\nmon titre\nfin", "titre", Style::Title),
            ("intro\n# mon titre\nfin".into(), "# mon titre".into())
        );
        assert_eq!(run("# mon titre", "titre", Style::Title).0, "mon titre");
        assert_eq!(
            run("# mon titre", "titre", Style::Subtitle).0,
            "## mon titre"
        );
        assert_eq!(
            run("a\n\nb\n", "a\n\nb\n", Style::Subtitle).0,
            "## a\n\n## b\n"
        );
        assert_eq!(run("#hashtag", "hashtag", Style::Title).0, "# #hashtag");
    }
}
