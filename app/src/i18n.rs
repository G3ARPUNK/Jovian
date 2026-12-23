//! Interface languages: French and English, chosen from the system language at startup
//! (French if it starts with `fr`, English otherwise). Without `init` (tests), French.
//!
//! Every string lives in `Strings`, filled once per language (`FR`, `EN`): the compiler
//! refuses a missing translation. Strings with parameters are small functions below.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lang {
    Fr,
    En,
}

static LANG: OnceLock<Lang> = OnceLock::new();

/// Reads the system language. Call once, before the window opens.
pub fn init() {
    let _ = LANG.set(from_locale(sys_locale::get_locale().as_deref()));
}

/// Language for a system locale such as `fr-FR` or `en_US`.
fn from_locale(locale: Option<&str>) -> Lang {
    match locale {
        Some(l) if l.to_ascii_lowercase().starts_with("fr") => Lang::Fr,
        _ => Lang::En,
    }
}

pub fn lang() -> Lang {
    LANG.get().copied().unwrap_or(Lang::Fr)
}

/// The interface strings, in the current language.
pub fn t() -> &'static Strings {
    match lang() {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

pub struct Strings {
    // Editor and files.
    pub new_note: &'static str,
    pub new_note_hint: &'static str,
    pub drop_to_open: &'static str,
    pub open_file: &'static str,
    pub file_too_large: &'static str,
    pub not_text_file: &'static str,
    pub name_needs_letter: &'static str,
    // Right-click formatting.
    pub bold: &'static str,
    pub italic: &'static str,
    pub code: &'static str,
    pub heading: &'static str,
    pub subheading: &'static str,
    // macOS menu.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_about: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_hide: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_hide_others: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_show_all: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_quit: &'static str,
    // Unsaved changes.
    pub unsaved_title: &'static str,
    pub save: &'static str,
    pub dont_save: &'static str,
    pub cancel: &'static str,
    // Notes panel and search.
    pub no_notes: &'static str,
    pub no_results: &'static str,
    pub rename: &'static str,
    pub search_hint: &'static str,
    pub delete_note: &'static str,
    // Ask Jovian.
    pub ask_welcome: &'static str,
    pub ask_hint: &'static str,
    /// Call screen: idle, waiting, Jovian speaking.
    pub screen_idle: &'static str,
    pub screen_listening: &'static str,
    pub screen_speaking: &'static str,
    /// Badge with a blinking dot on the call screen.
    pub screen_live: &'static str,
    pub new_conversation: &'static str,
    pub jovian_writing: &'static str,
    pub receiving_signal: &'static str,
    pub transmission_stopped: &'static str,
    pub other_note_open: &'static str,
    pub not_applied: &'static str,
    pub edits_undone: &'static str,
    pub undo_edits: &'static str,
    pub note_changed_since: &'static str,
    pub help_title: &'static str,
    pub help_text: &'static str,
    pub help_steps: [&'static str; 3],
    pub retry: &'static str,
    pub login_help: &'static str,
    pub update_help: &'static str,
    pub no_pipe: &'static str,
    // Note edits by Jovian.
    pub edit_deleted: &'static str,
    pub edit_replaced: &'static str,
    pub edit_added: &'static str,
    pub edit_rewritten: &'static str,
    pub passage_not_found: &'static str,
    /// Replaces an edit block in the history sent back to Claude.
    pub edit_applied_marker: &'static str,
    // Text sent to Claude.
    pub system_prompt: &'static str,
    pub prompt_note_empty: &'static str,
    pub prompt_history: &'static str,
    pub prompt_question: &'static str,
}

pub const FR: Strings = Strings {
    new_note: "Nouvelle note",
    new_note_hint: "# Nouvelle note",
    drop_to_open: "Déposer pour ouvrir",
    open_file: "Ouvrir un fichier",
    file_too_large: "fichier trop volumineux (plus de 10 Mo)",
    not_text_file: "ce n'est pas un fichier texte",
    name_needs_letter: "le nom doit contenir au moins une lettre ou un chiffre",
    bold: "Gras",
    italic: "Italique",
    code: "Code",
    heading: "Titre",
    subheading: "Sous-titre",
    menu_about: "À propos de Jovian",
    menu_hide: "Masquer Jovian",
    menu_hide_others: "Masquer les autres",
    menu_show_all: "Tout afficher",
    menu_quit: "Quitter Jovian",
    unsaved_title: "Modifications non enregistrées",
    save: "Enregistrer",
    dont_save: "Ne pas enregistrer",
    cancel: "Annuler",
    no_notes: "Aucune note",
    no_results: "Aucun résultat",
    rename: "Renommer",
    search_hint: "Rechercher…",
    delete_note: "Supprimer la note",
    ask_welcome: "Canal ouvert. Pose une question sur ta note :\nJovian la voit en même temps que toi.",
    ask_hint: "Demande à Jovian…",
    screen_idle: "JOVIAN · CANAL 7",
    screen_listening: "RÉCEPTION…",
    screen_speaking: "JOVIAN PARLE",
    screen_live: "EN DIRECT",
    new_conversation: "Nouvelle conversation",
    jovian_writing: "Jovian écrit dans la note",
    receiving_signal: "Réception du signal",
    transmission_stopped: "Transmission interrompue.",
    other_note_open: "Une autre note est ouverte : rien n'a changé.",
    not_applied: "Non appliqué.",
    edits_undone: "Modifications annulées.",
    undo_edits: "Annuler les modifications",
    note_changed_since: "La note a changé depuis ces modifications.",
    help_title: "Jovian a besoin de Claude Code",
    help_text: "Ask Jovian passe par Claude Code, installé sur ton ordinateur. \
                Il est introuvable pour l'instant.",
    help_steps: [
        "1.  Installe Claude Code :",
        "2.  Lance `claude` une fois dans un terminal.",
        "3.  Connecte-toi (`/login`), puis reviens ici.",
    ],
    retry: "Réessayer",
    login_help: "Connecte-toi à Claude Code : lance `claude` dans un terminal, puis `/login`.",
    update_help: "Ta version de Claude Code est trop ancienne : lance `claude update` dans un terminal.",
    no_pipe: "impossible de communiquer avec Claude Code",
    edit_deleted: "Supprimé",
    edit_replaced: "Remplacé",
    edit_added: "Ajouté",
    edit_rewritten: "Note réécrite",
    passage_not_found: "Passage introuvable, rien n'a changé.",
    edit_applied_marker: "[modification de la note appliquée]",
    system_prompt: "Tu joues Jovian, un extraterrestre vert qui vit sur une planète verte \
appelée elle aussi Jovian. Tu es l'assistant d'une app de notes. Tu aides la personne à \
réfléchir à la note qu'elle est en train d'écrire : réponds aux questions, explique, résume, \
propose des idées ou des corrections. Réponds en français (sauf si on te parle dans une autre \
langue), de façon concise et chaleureuse, en Markdown simple (listes, gras, code).

Tu peux modifier la note ouverte, mais seulement quand on te le demande (ajouter, supprimer, \
corriger, compléter, réécrire…). Pour cela, écris dans ta réponse un ou plusieurs blocs comme \
celui-ci, que l'app applique directement à la note :

<modif>
<avant>
passage exact de la note
</avant>
<apres>
nouveau texte
</apres>
</modif>

Règles :
- <avant> est une copie exacte (espaces, ponctuation et Markdown compris) d'un passage court \
mais unique de la note. Il est remplacé par <apres>.
- Pour supprimer un passage : <apres> vide. Pour ajouter à la fin de la note : <avant> vide. \
Pour insérer ailleurs : mets dans <avant> la ligne qui précède et répète-la au début de <apres>.
- Pour réécrire toute la note : <reecrire>nouvelle note complète</reecrire>.
- Les blocs sont affichés à la personne sous forme de résumé des changements : ajoute juste \
une phrase courte pour dire ce que tu as fait, sans recopier le texte modifié.
- N'utilise jamais ces balises pour autre chose, et ne modifie pas la note si on te pose \
seulement une question.",
    prompt_note_empty: " : elle est vide pour l'instant.",
    prompt_history: "Échanges précédents :",
    prompt_question: "Nouvelle question :",
};

pub const EN: Strings = Strings {
    new_note: "New note",
    new_note_hint: "# New note",
    drop_to_open: "Drop to open",
    open_file: "Open a file",
    file_too_large: "file too large (over 10 MB)",
    not_text_file: "this is not a text file",
    name_needs_letter: "the name must contain at least one letter or digit",
    bold: "Bold",
    italic: "Italic",
    code: "Code",
    heading: "Heading",
    subheading: "Subheading",
    menu_about: "About Jovian",
    menu_hide: "Hide Jovian",
    menu_hide_others: "Hide Others",
    menu_show_all: "Show All",
    menu_quit: "Quit Jovian",
    unsaved_title: "Unsaved changes",
    save: "Save",
    dont_save: "Don't Save",
    cancel: "Cancel",
    no_notes: "No notes",
    no_results: "No results",
    rename: "Rename",
    search_hint: "Search…",
    delete_note: "Delete note",
    ask_welcome: "Channel open. Ask a question about your note:\nJovian sees it at the same time as you.",
    ask_hint: "Ask Jovian…",
    screen_idle: "JOVIAN · CHANNEL 7",
    screen_listening: "RECEIVING…",
    screen_speaking: "JOVIAN SPEAKING",
    screen_live: "LIVE",
    new_conversation: "New conversation",
    jovian_writing: "Jovian is writing in the note",
    receiving_signal: "Receiving signal",
    transmission_stopped: "Transmission interrupted.",
    other_note_open: "Another note is open: nothing changed.",
    not_applied: "Not applied.",
    edits_undone: "Changes undone.",
    undo_edits: "Undo changes",
    note_changed_since: "The note has changed since these edits.",
    help_title: "Jovian needs Claude Code",
    help_text: "Ask Jovian goes through Claude Code, installed on your computer. \
                It cannot be found for now.",
    help_steps: [
        "1.  Install Claude Code:",
        "2.  Run `claude` once in a terminal.",
        "3.  Sign in (`/login`), then come back here.",
    ],
    retry: "Retry",
    login_help: "Sign in to Claude Code: run `claude` in a terminal, then `/login`.",
    update_help: "Your Claude Code is too old: run `claude update` in a terminal.",
    no_pipe: "cannot communicate with Claude Code",
    edit_deleted: "Deleted",
    edit_replaced: "Replaced",
    edit_added: "Added",
    edit_rewritten: "Note rewritten",
    passage_not_found: "Passage not found, nothing changed.",
    edit_applied_marker: "[note edit applied]",
    system_prompt:
        "You play Jovian, a green alien who lives on a green planet also called Jovian. You \
are the assistant of a notes app. You help the person think about the note they are writing: answer questions, explain, summarize, suggest ideas or \
corrections. Reply in English (unless spoken to in another language), concisely and warmly, \
in simple Markdown (lists, bold, code).

You can edit the open note, but only when asked to (add, delete, correct, complete, \
rewrite…). To do so, write one or more blocks like this one in your reply, which the app \
applies directly to the note:

<modif>
<avant>
exact passage of the note
</avant>
<apres>
new text
</apres>
</modif>

Rules:
- <avant> is an exact copy (spaces, punctuation and Markdown included) of a short but unique \
passage of the note. It is replaced by <apres>.
- To delete a passage: empty <apres>. To add at the end of the note: empty <avant>. To insert \
elsewhere: put the preceding line in <avant> and repeat it at the start of <apres>.
- To rewrite the whole note: <reecrire>complete new note</reecrire>.
- The blocks are shown to the person as a summary of the changes: just add a short sentence \
saying what you did, without copying the edited text.
- Never use these tags for anything else, and do not edit the note if you are only asked a \
question.",
    prompt_note_empty: ": it is empty for now.",
    prompt_history: "Previous exchanges:",
    prompt_question: "New question:",
};

/// Picks the French or English version of a message with parameters.
fn pick(fr: String, en: String) -> String {
    match lang() {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

pub fn cannot_create_folder(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible de créer le dossier des notes : {e}"),
        format!("Cannot create the notes folder: {e}"),
    )
}

pub fn save_error(e: impl std::fmt::Display) -> String {
    pick(
        format!("Erreur d'enregistrement : {e}"),
        format!("Could not save: {e}"),
    )
}

pub fn cannot_delete(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible de supprimer la note : {e}"),
        format!("Cannot delete the note: {e}"),
    )
}

pub fn cannot_rename(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible de renommer la note : {e}"),
        format!("Cannot rename the note: {e}"),
    )
}

pub fn cannot_open_file(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible d'ouvrir le fichier : {e}"),
        format!("Cannot open the file: {e}"),
    )
}

pub fn cannot_open_folder(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible d'ouvrir le dossier des notes : {e}"),
        format!("Cannot open the notes folder: {e}"),
    )
}

pub fn claude_not_found(url: &str) -> String {
    pick(
        format!(
            "Claude Code est introuvable. Installe-le ({url}), puis connecte-toi en lançant \
             `claude` une fois dans un terminal."
        ),
        format!(
            "Claude Code cannot be found. Install it ({url}), then sign in by running \
             `claude` once in a terminal."
        ),
    )
}

/// Lines of an edit card that are not shown.
pub fn more_lines(n: usize) -> String {
    let s = if n > 1 { "s" } else { "" };
    pick(
        format!("… {n} ligne{s} de plus"),
        format!("… {n} more line{s}"),
    )
}

pub fn cannot_start_claude(e: impl std::fmt::Display) -> String {
    pick(
        format!("Impossible de lancer Claude Code : {e}"),
        format!("Cannot start Claude Code: {e}"),
    )
}

pub fn claude_stopped(status: impl std::fmt::Display) -> String {
    pick(
        format!("Claude Code s'est arrêté ({status})."),
        format!("Claude Code stopped ({status})."),
    )
}

/// Question of the confirmation window.
pub fn save_changes_of(name: &str) -> String {
    pick(
        format!("Enregistrer les modifications de « {name} » avant de continuer ?"),
        format!("Save the changes to “{name}” before continuing?"),
    )
}

/// Start of the text sent to Claude, before the note.
pub fn prompt_note_intro(title: Option<&str>) -> String {
    match (lang(), title) {
        (Lang::Fr, Some(t)) => format!("Voici la note ouverte dans Jovian (« {t} »)"),
        (Lang::Fr, None) => "Voici la note ouverte dans Jovian".to_owned(),
        (Lang::En, Some(t)) => format!("Here is the note open in Jovian (“{t}”)"),
        (Lang::En, None) => "Here is the note open in Jovian".to_owned(),
    }
}

/// Separator before the note's text (French puts a space before the colon).
pub fn colon() -> &'static str {
    match lang() {
        Lang::Fr => " :",
        Lang::En => ":",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_language() {
        assert_eq!(from_locale(Some("fr-FR")), Lang::Fr);
        assert_eq!(from_locale(Some("fr_CA")), Lang::Fr);
        assert_eq!(from_locale(Some("FR")), Lang::Fr);
        assert_eq!(from_locale(Some("en-US")), Lang::En);
        assert_eq!(from_locale(Some("de-DE")), Lang::En);
        assert_eq!(from_locale(None), Lang::En);
    }

    #[test]
    fn french_by_default() {
        assert_eq!(lang(), Lang::Fr);
        assert_eq!(t().save, "Enregistrer");
    }

    #[test]
    fn both_prompts_describe_the_edit_format() {
        for s in [&FR, &EN] {
            for tag in ["<modif>", "<avant>", "<apres>", "<reecrire>"] {
                assert!(s.system_prompt.contains(tag), "{tag} missing");
            }
        }
    }
}
