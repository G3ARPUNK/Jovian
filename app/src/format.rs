//! Formatting of the selected text (editor right-click menu): bold, italic,
//! code, heading or subheading, in Markdown syntax.
//! Every action is reversible: applying it again removes the formatting.

use std::ops::Range;

#[derive(Clone, Copy, Debug)]
pub enum Style {
    Bold,
    Italic,
    Code,
    Title,
    Subtitle,
}

/// Menu entries, in display order.
pub const STYLES: [Style; 5] = [
    Style::Bold,
    Style::Italic,
    Style::Code,
    Style::Title,
    Style::Subtitle,
];

impl Style {
    /// Menu label, in the interface language.
    pub fn label(self) -> &'static str {
        let t = crate::i18n::t();
        match self {
            Style::Bold => t.bold,
            Style::Italic => t.italic,
            Style::Code => t.code,
            Style::Title => t.heading,
            Style::Subtitle => t.subheading,
        }
    }
}

/// Applies (or removes) `style` on the selection `sel` (in bytes) and updates `sel`.
pub fn apply(text: &mut String, sel: &mut Range<usize>, style: Style) {
    match style {
        Style::Bold => toggle_inline(text, sel, '*', 2),
        Style::Italic => toggle_inline(text, sel, '*', 1),
        Style::Code if text[sel.clone()].contains('\n') => code_block(text, sel),
        Style::Code => toggle_inline(text, sel, '`', 1),
        Style::Title => toggle_heading(text, sel, 1),
        Style::Subtitle => toggle_heading(text, sel, 2),
    }
}

/// Wraps the selection in `width` times `marker` (`**bold**`, `*italic*`, `` `code` ``),
/// or removes these markers if they are already there.
fn toggle_inline(text: &mut String, sel: &mut Range<usize>, marker: char, width: usize) {
    // `**word** ` fully selected → work on `word`: the spaces and the edge markers
    // stay outside (Markdown does not accept `** word**`).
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
        // `***x***` is both bold and italic.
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

/// Range of the whole lines covered by the selection.
fn line_range(text: &str, sel: &Range<usize>) -> Range<usize> {
    let start = text[..sel.start].rfind('\n').map_or(0, |i| i + 1);
    // A selection ending right after a line break does not include the next line.
    let end = if sel.end > sel.start && text[..sel.end].ends_with('\n') {
        sel.end - 1
    } else {
        sel.end
    };
    let end = text[end..].find('\n').map_or(text.len(), |i| end + i);
    start..end.max(start)
}

/// Wraps the selected lines in a ``` code block.
fn code_block(text: &mut String, sel: &mut Range<usize>) {
    let lines = line_range(text, sel);
    text.insert_str(lines.end, "\n```");
    text.insert_str(lines.start, "```\n");
    *sel = lines.start + 4..lines.end + 4;
}

/// Turns the selected lines into level-`level` headings, or back into normal text
/// if they are all already at that level.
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

/// Heading level of a line (0 if it is not one) and its content without the `#`.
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

    /// Applies `style` to the first occurrence of `target` and returns the text
    /// and what is selected afterwards.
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
        // Selection that includes the markers and a space.
        assert_eq!(
            run("un **mot** ici", "**mot** ", Style::Bold).0,
            "un mot ici"
        );
        assert_eq!(run("un été", "été", Style::Italic).0, "un *été*");
        assert_eq!(run("un *mot*", "mot", Style::Italic).0, "un mot");
        // Bold is not italic, and vice versa.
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
