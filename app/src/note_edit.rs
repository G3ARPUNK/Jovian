//! Modifications de la note par Jovian.
//!
//! Claude n'a aucun outil : pour modifier la note, il écrit dans sa réponse des blocs
//! balisés, que l'app applique au texte de l'éditeur (en mémoire, on enregistre avec ⌘S) :
//!
//! ```text
//! <modif>
//! <avant>
//! passage exact de la note
//! </avant>
//! <apres>
//! nouveau texte
//! </apres>
//! </modif>
//! ```
//!
//! `<avant>` vide : `<apres>` est ajouté à la fin. `<apres>` vide : le passage est
//! supprimé. `<reecrire>…</reecrire>` remplace toute la note.

/// Une modification demandée par Jovian.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Remplace `avant` par `apres` (suppression si `apres` est vide).
    Replace { avant: String, apres: String },
    /// Ajoute du texte à la fin de la note.
    Append(String),
    /// Remplace toute la note.
    Rewrite(String),
}

impl Op {
    /// Libellé affiché sur la carte de la modification.
    pub fn label(&self) -> &'static str {
        match self {
            Op::Replace { apres, .. } if apres.is_empty() => "Supprimé",
            Op::Replace { .. } => "Remplacé",
            Op::Append(_) => "Ajouté",
            Op::Rewrite(_) => "Note réécrite",
        }
    }
}

/// Morceau d'une réponse de Jovian.
#[derive(Clone, Debug, PartialEq)]
pub enum Segment {
    /// Texte normal (Markdown), affiché tel quel.
    Text(String),
    /// Bloc de modification complet.
    Edit(Op),
    /// Bloc commencé mais pas encore terminé (la réponse arrive encore).
    Pending,
}

/// Balises ouvrantes reconnues, avec leur balise fermante.
const BLOCKS: [(&str, &str); 2] = [("<modif>", "</modif>"), ("<reecrire>", "</reecrire>")];

/// Découpe une réponse en texte normal et blocs de modification.
pub fn split(reply: &str) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut rest = reply;
    loop {
        // Prochain bloc, quel que soit son type.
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

/// Les modifications contenues dans une réponse terminée.
pub fn ops(reply: &str) -> Vec<Op> {
    split(reply)
        .into_iter()
        .filter_map(|s| match s {
            Segment::Edit(op) => Some(op),
            _ => None,
        })
        .collect()
}

/// La réponse sans ses blocs, pour l'historique renvoyé à Claude (il reçoit déjà la note
/// à jour : inutile de lui renvoyer le texte des modifications).
pub fn summarize(reply: &str) -> String {
    split(reply)
        .into_iter()
        .map(|s| match s {
            Segment::Text(t) => t,
            Segment::Edit(_) => "\n[modification de la note appliquée]\n".to_owned(),
            Segment::Pending => String::new(),
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Applique `ops` à `note`, dans l'ordre. Un résultat par modification : celles qui
/// échouent (passage introuvable) ne changent rien, les autres s'appliquent quand même.
pub fn apply(note: &mut String, ops: &[Op]) -> Vec<Result<(), String>> {
    ops.iter().map(|op| apply_one(note, op)).collect()
}

fn apply_one(note: &mut String, op: &Op) -> Result<(), String> {
    match op {
        Op::Rewrite(text) => text.clone_into(note),
        Op::Append(text) => {
            if !note.is_empty() && !note.ends_with('\n') {
                note.push('\n');
            }
            note.push_str(text);
        }
        Op::Replace { avant, apres } => {
            // Correspondance exacte, sinon sans les espaces et retours à la ligne autour.
            let found = note
                .find(avant.as_str())
                .map(|i| (i, avant.len()))
                .or_else(|| {
                    let trimmed = avant.trim();
                    (!trimmed.is_empty())
                        .then(|| note.find(trimmed).map(|i| (i, trimmed.len())))
                        .flatten()
                });
            let Some((start, len)) = found else {
                return Err("Passage introuvable, rien n'a changé.".into());
            };
            let mut end = start + len;
            // Suppression d'une ligne entière : retirer aussi son retour à la ligne, pour
            // ne pas laisser de ligne vide.
            let whole_line = start == 0 || note[..start].ends_with('\n');
            if apres.is_empty() && whole_line && note[end..].starts_with('\n') {
                end += 1;
            }
            note.replace_range(start..end, apres);
        }
    }
    Ok(())
}

fn push_text(segments: &mut Vec<Segment>, text: &str) {
    if !text.trim().is_empty() {
        segments.push(Segment::Text(text.to_owned()));
    }
}

/// Pendant le flux, la réponse peut se terminer par le début d'une balise (`<mod`) :
/// on le cache pour ne pas l'afficher une fraction de seconde.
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

/// Contenu de la première balise `<nom>…</nom>` de `body` (un des `names`).
fn inner<'a>(body: &'a str, names: &[&str]) -> Option<&'a str> {
    names.iter().find_map(|name| {
        let open = format!("<{name}>");
        let close = format!("</{name}>");
        let start = body.find(&open)? + open.len();
        let end = start + body[start..].find(&close)?;
        Some(trim_newlines(&body[start..end]))
    })
}

/// Retire un retour à la ligne juste après la balise ouvrante et juste avant la fermante.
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
        // Variante accentuée, suppression.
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
        // Un « < » ordinaire reste affiché.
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

        // Espaces en trop autour du passage cherché.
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

    #[test]
    fn summary_hides_blocks() {
        let s = summarize("Voilà.\n<modif><avant>a</avant><apres>b</apres></modif>");
        assert_eq!(s, "Voilà.\n\n[modification de la note appliquée]");
    }
}
