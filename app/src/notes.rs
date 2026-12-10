//! Accès au dossier local des notes (`~/Documents/Jovian/notes`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Une note présente sur le disque.
pub struct NoteEntry {
    pub path: PathBuf,
    pub title: String,
}

/// Dossier des notes : `~/Documents/Jovian/notes` (ou `~/Jovian/notes` sans dossier Documents).
pub fn notes_dir() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Jovian")
        .join("notes")
}

pub fn ensure_dir() -> io::Result<()> {
    fs::create_dir_all(notes_dir())
}

/// Liste les fichiers `.md`, les plus récemment modifiés en premier.
pub fn list() -> Vec<NoteEntry> {
    let Ok(read) = fs::read_dir(notes_dir()) else {
        return Vec::new();
    };
    let mut entries: Vec<(SystemTime, NoteEntry)> = read
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "md"))
        .map(|path| {
            let modified = fs::metadata(&path)
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            let title = fs::read_to_string(&path)
                .ok()
                .and_then(|t| first_heading(&t))
                .unwrap_or_else(|| file_stem(&path));
            (modified, NoteEntry { path, title })
        })
        .collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.0));
    entries.into_iter().map(|(_, e)| e).collect()
}

pub fn load(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Enregistre `text`. Si `path` est `None`, un nouveau fichier est créé avec un nom
/// tiré du premier titre (ou de l'heure actuelle). Retourne le chemin utilisé.
pub fn save(path: Option<&Path>, text: &str) -> io::Result<PathBuf> {
    let path = match path {
        Some(p) => p.to_path_buf(),
        None => {
            ensure_dir()?;
            new_path(text)
        }
    };
    fs::write(&path, text)?;
    Ok(path)
}

/// Ouvre le dossier des notes dans le gestionnaire de fichiers (Finder, Explorateur, etc.).
pub fn open_dir() -> io::Result<()> {
    ensure_dir()?;
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(notes_dir())
        .spawn()
        .map(drop)
}

/// Met la note à la corbeille du système : elle reste récupérable.
pub fn trash(path: &Path) -> Result<(), trash::Error> {
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // Par défaut, `trash` passe par le Finder (AppleScript), ce qui demande une
        // autorisation macOS. NSFileManager fait la même chose sans autorisation.
        let mut ctx = trash::TrashContext::default();
        ctx.set_delete_method(DeleteMethod::NsFileManager);
        ctx.delete(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        trash::delete(path)
    }
}

/// Premier titre `#` (n'importe quel niveau) du texte, sans les `#`.
pub fn first_heading(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim_start)
        .find(|l| l.starts_with('#'))
        .map(|l| l.trim_start_matches('#').trim().to_string())
        .filter(|t| !t.is_empty())
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

fn new_path(text: &str) -> PathBuf {
    let base = first_heading(text)
        .map(|h| slugify(&h))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("note-{secs}")
        });
    let dir = notes_dir();
    let mut candidate = dir.join(format!("{base}.md"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{base}-{n}.md"));
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_and_slug() {
        let t = "\n## Mon Titre: été 2026 !\ntexte";
        assert_eq!(first_heading(t).as_deref(), Some("Mon Titre: été 2026 !"));
        assert_eq!(slugify("Mon Titre: été 2026 !"), "mon-titre-été-2026");
        assert_eq!(first_heading("pas de titre"), None);
        assert_eq!(first_heading("#   "), None);
    }
}
