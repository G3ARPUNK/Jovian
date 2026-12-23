//! Edits to the note by Jovian.
//!
//! Claude has no tools: to edit the note, it writes tagged blocks in its reply,
//! which the app applies to the editor's text (in memory, saving is done with ⌘S):
//!
//! ```text
//! <modif>
//! <avant>
//! exact passage from the note
//! </avant>
//! <apres>
//! new text
//! </apres>
//! </modif>
//! ```
//!
//! Empty `<avant>`: `<apres>` is appended at the end. Empty `<apres>`: the passage is
//! deleted. `<reecrire>…</reecrire>` replaces the whole note.

/// An edit requested by Jovian.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Replaces `avant` with `apres` (deletion if `apres` is empty).
    Replace { avant: String, apres: String },
    /// Appends text at the end of the note.
    Append(String),
    /// Replaces the whole note.
    Rewrite(String),
}

impl Op {
    /// Label shown on the edit's card.
    pub fn label(&self) -> &'static str {
        let t = crate::i18n::t();
        match self {
            Op::Replace { apres, .. } if apres.is_empty() => t.edit_deleted,
            Op::Replace { .. } => t.edit_replaced,
            Op::Append(_) => t.edit_added,
            Op::Rewrite(_) => t.edit_rewritten,
        }
    }
}

/// Piece of a Jovian reply.
#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    /// Normal text (Markdown), shown as is.
    Text(String),
    /// Complete edit block.
    Edit(Op),
    /// Block started but not finished yet (the reply is still arriving).
    Pending,
}

/// Recognized opening tags, with their closing tag.
const BLOCKS: [(&str, &str); 2] = [("<modif>", "</modif>"), ("<reecrire>", "</reecrire>")];

/// Splits a reply into normal text and edit blocks.
pub fn split(reply: &str) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut rest = reply;
    loop {
        // Next block, whatever its kind.
        let next = BLOCKS
            .iter()
            .filter_map(|&(open, close)| rest.find(open).map(|i| (i, open, close)))
            .min_by_key(|&(i, ..)| i);
        let Some((start, open, close)) = next else {
            push_text(&mut segments, cut_partial_tag(rest));
            return segments;
        };
        push_text(&mut segments, &rest[..start]);
        let body = &rest[start + open.len()..];
        let Some(end) = body.find(close) else {
            segments.push(Segment::Pending);
            return segments;
        };
        if let Some(op) = parse_block(open, &body[..end]) {
            segments.push(Segment::Edit(op));
        }
        rest = &body[end + close.len()..];
    }
}

/// The edits contained in a finished reply.
pub fn ops(reply: &str) -> Vec<Op> {
    split(reply)
        .into_iter()
        .filter_map(|s| match s {
            Segment::Edit(op) => Some(op),
            _ => None,
        })
        .collect()
}

/// The reply without its blocks, for the history sent back to Claude (it already
/// receives the updated note: no need to send it the text of the edits again).
pub fn summarize(reply: &str) -> String {
    split(reply)
        .into_iter()
        .map(|s| match s {
            Segment::Text(t) => t,
            Segment::Edit(_) => format!("\n{}\n", crate::i18n::t().edit_applied_marker),
            Segment::Pending => String::new(),
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Applies `ops` to `note`, in order. One result per edit: those that fail
/// (passage not found) change nothing, the others still apply.
pub fn apply(note: &mut String, ops: &[Op]) -> Vec<Result<(), String>> {
    ops.iter().map(|op| apply_one(note, op)).collect()
}

fn apply_one(note: &mut String, op: &Op) -> Result<(), String> {
    // Files written on Windows end their lines with CRLF: the new text follows.
    let crlf = note.contains("\r\n");
    let eol = if crlf { "\r\n" } else { "\n" };
    let adapt = |text: &str| {
        if crlf { to_crlf(text) } else { text.to_owned() }
    };
    match op {
        Op::Rewrite(text) => *note = adapt(text),
        Op::Append(text) => {
            if !note.is_empty() && !note.ends_with('\n') {
                note.push_str(eol);
            }
            note.push_str(&adapt(text));
        }
        Op::Replace { avant, apres } => {
            // Exact match, otherwise without the surrounding spaces and line breaks. Each
            // is also tried with CRLF, as Jovian writes LF.
            let found = [avant.as_str(), avant.trim()]
                .into_iter()
                .filter(|wanted| !wanted.is_empty())
                .flat_map(|wanted| [wanted.to_owned(), adapt(wanted)])
                .find_map(|wanted| note.find(&wanted).map(|i| (i, wanted.len())));
            let Some((start, len)) = found else {
                return Err(crate::i18n::t().passage_not_found.into());
            };
            let mut end = start + len;
            // Deleting a whole line: also remove its line break, so as not to
            // leave an empty line.
            let whole_line = start == 0 || note[..start].ends_with('\n');
            if apres.is_empty() && whole_line {
                if note[end..].starts_with("\r\n") {
                    end += 2;
                } else if note[end..].starts_with('\n') {
                    end += 1;
                }
            }
            note.replace_range(start..end, &adapt(apres));
        }
    }
    Ok(())
}

/// `text` with every line ending turned into CRLF.
fn to_crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

fn push_text(segments: &mut Vec<Segment>, text: &str) {
    if !text.trim().is_empty() {
        segments.push(Segment::Text(text.to_owned()));
    }
}

/// While streaming, the reply can end with the start of a tag (`<mod`):
/// it is hidden so it does not flash for a fraction of a second.
fn cut_partial_tag(text: &str) -> &str {
    if let Some(i) = text.rfind('<') {
        let tail = &text[i..];
        if BLOCKS
            .iter()
            .any(|(open, _)| open.len() > tail.len() && open.starts_with(tail))
        {
            return &text[..i];
        }
    }
    text
}

fn parse_block(open: &str, body: &str) -> Option<Op> {
    if open == "<reecrire>" {
        return Some(Op::Rewrite(trim_newlines(body).to_owned()));
    }
    let avant = inner(body, &["avant"]).unwrap_or_default();
    let apres = inner(body, &["apres", "après"]).unwrap_or_default();
    if avant.trim().is_empty() {
        (!apres.trim().is_empty()).then(|| Op::Append(apres.to_owned()))
    } else {
        Some(Op::Replace {
            avant: avant.to_owned(),
            apres: apres.to_owned(),
        })
    }
}

/// Content of the first `<name>…</name>` tag in `body` (one of `names`).
fn inner<'a>(body: &'a str, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        let open = format!("<{name}>");
        let close = format!("</{name}>");
        let start = body.find(&open)? + open.len();
        let end = start + body[start..].find(&close)?;
        Some(trim_newlines(&body[start..end]))
    })
}

/// Removes a line break right after the opening tag and right before the closing one.
fn trim_newlines(text: &str) -> &str {
    let text = text
        .strip_prefix("\r\n")
        .or_else(|| text.strip_prefix('\n'))
        .unwrap_or(text);
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replace(avant: &str, apres: &str) -> Op {
        Op::Replace {
            avant: avant.into(),
            apres: apres.into(),
        }
    }

    #[test]
    fn splits_text_and_blocks() {
        assert_eq!(split("Bonjour"), vec![Segment::Text("Bonjour".into())]);
        let reply = "C'est fait.\n<modif>\n<avant>\nchat\n</avant>\n<apres>\nchien\n</apres>\n</modif>\nEt aussi :\n<modif><apres>Fin.</apres></modif>";
        assert_eq!(
            split(reply),
            vec![
                Segment::Text("C'est fait.\n".into()),
                Segment::Edit(replace("chat", "chien")),
                Segment::Text("\nEt aussi :\n".into()),
                Segment::Edit(Op::Append("Fin.".into())),
            ]
        );
        assert_eq!(
            split("<reecrire>\n# Nouveau\n</reecrire>"),
            vec![Segment::Edit(Op::Rewrite("# Nouveau".into()))]
        );
        // Accented variant, deletion.
        assert_eq!(
            ops("<modif><avant>x</avant><après></après></modif>"),
            vec![replace("x", "")]
        );
    }

    #[test]
    fn streaming_never_shows_tags() {
        assert_eq!(
            split("Je modifie.\n<modif>\n<avant>\nch"),
            vec![Segment::Text("Je modifie.\n".into()), Segment::Pending]
        );
        assert_eq!(
            split("Je modifie.\n<mod"),
            vec![Segment::Text("Je modifie.\n".into())]
        );
        // An ordinary "<" stays displayed.
        assert_eq!(split("a < b"), vec![Segment::Text("a < b".into())]);
    }

    #[test]
    fn applies_edits() {
        let mut note = String::from("# Courses\n- lait\n- pain\n- œufs");
        let results = apply(
            &mut note,
            &[
                replace("- lait", "- lait d'avoine"),
                replace("- pain", ""),
                Op::Append("- café".into()),
                replace("- beurre", "- confiture"),
            ],
        );
        assert_eq!(note, "# Courses\n- lait d'avoine\n- œufs\n- café");
        assert!(results[..3].iter().all(Result::is_ok));
        assert!(results[3].is_err());

        // Extra spaces around the searched passage.
        let mut note = String::from("Une phrase.\nUne autre.");
        assert!(apply(&mut note, &[replace("  Une autre.\n", "Fin.")])[0].is_ok());
        assert_eq!(note, "Une phrase.\nFin.");

        let mut note = String::from("vieux");
        apply(&mut note, &[Op::Rewrite("neuf".into())]);
        assert_eq!(note, "neuf");

        let mut empty = String::new();
        apply(&mut empty, &[Op::Append("# Titre".into())]);
        assert_eq!(empty, "# Titre");
    }

    /// Files written on Windows end their lines with CRLF, Jovian's blocks with LF.
    #[test]
    fn applies_edits_to_crlf_files() {
        let mut note = String::from("# T\r\nun\r\ndeux\r\ntrois");
        assert!(apply(&mut note, &[replace("un\ndeux", "a\nb")])[0].is_ok());
        assert_eq!(note, "# T\r\na\r\nb\r\ntrois");
        assert!(apply(&mut note, &[replace("b", "")])[0].is_ok());
        assert_eq!(note, "# T\r\na\r\ntrois");
        apply(&mut note, &[Op::Append("x\ny".into())]);
        assert_eq!(note, "# T\r\na\r\ntrois\r\nx\r\ny");
        apply(&mut note, &[Op::Rewrite("neuf\nfin".into())]);
        assert_eq!(note, "neuf\r\nfin");
    }

    #[test]
    fn summary_hides_blocks() {
        let s = summarize("Voilà.\n<modif><avant>a</avant><apres>b</apres></modif>");
        assert_eq!(s, "Voilà.\n\n[modification de la note appliquée]");
    }
}
