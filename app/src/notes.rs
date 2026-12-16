//! Access to the local notes folder (`~/Documents/Jovian/notes`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A note on disk.
pub struct NoteEntry {
    pub path: PathBuf,
    pub title: String,
    /// Full text, for the notes panel search.
    pub body: String,
}

/// Notes folder: `~/Documents/Jovian/notes` (or `~/Jovian/notes` without a Documents folder).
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

/// Lists the `.md` files, most recently modified first.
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
            let body = fs::read_to_string(&path).unwrap_or_default();
            let title = first_heading(&body).unwrap_or_else(|| file_stem(&path));
            (modified, NoteEntry { path, title, body })
        })
        .collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.0));
    entries.into_iter().map(|(_, e)| e).collect()
}

pub fn load(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Saves `text`. If `path` is `None`, a new file is created with a name taken
/// from the first heading (or the current time). Returns the path used.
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

/// Opens the notes folder in the file manager (Finder, Explorer, etc.).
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

/// Moves the note to the system trash: it stays recoverable.
pub fn trash(path: &Path) -> Result<(), trash::Error> {
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // By default, `trash` goes through the Finder (AppleScript), which asks for a
        // macOS permission. NSFileManager does the same without a permission.
        let mut ctx = trash::TrashContext::default();
        ctx.set_delete_method(DeleteMethod::NsFileManager);
        ctx.delete(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        trash::delete(path)
    }
}

/// Renames a note: its first heading becomes `title` (added at the top if there is
/// none) and the file takes the matching name (`My Title` → `my-title.md`), in the
/// same folder. Returns the new path.
pub fn rename(path: &Path, title: &str) -> io::Result<PathBuf> {
    let title = title.trim();
    let base = slugify(title);
    if base.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "le nom doit contenir au moins une lettre ou un chiffre",
        ));
    }
    let text = fs::read_to_string(path)?;
    fs::write(path, set_heading(&text, title))?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let new = unique_path(dir, &base, Some(path));
    if new != path {
        fs::rename(path, &new)?;
    }
    Ok(new)
}

/// `text` with `title` as its first heading: the first heading's text is replaced
/// (its level is kept), or `# title` is added at the top if there is no heading.
pub fn set_heading(text: &str, title: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let found = lines.iter_mut().find(|l| l.trim_start().starts_with('#'));
    if let Some(line) = found {
        let indent = line.len() - line.trim_start().len();
        let hashes = line[indent..].chars().take_while(|&c| c == '#').count();
        *line = format!("{}{} {title}", &line[..indent], "#".repeat(hashes));
        return lines.join("\n");
    }
    if text.is_empty() {
        format!("# {title}\n")
    } else {
        format!("# {title}\n\n{text}")
    }
}

/// First `#` heading (any level) of the text, without the `#`.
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
    unique_path(&notes_dir(), &base, None)
}

/// `dir/base.md`, or `base-2.md`, `base-3.md`… if the name is already taken by a file
/// other than `except` (the note being renamed keeps its name if it does not change).
fn unique_path(dir: &Path, base: &str, except: Option<&Path>) -> PathBuf {
    let mut candidate = dir.join(format!("{base}.md"));
    let mut n = 2;
    while candidate.exists() && except != Some(candidate.as_path()) {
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

    #[test]
    fn set_heading_replaces_or_adds() {
        assert_eq!(
            set_heading("intro\n## Vieux\ntexte", "Neuf"),
            "intro\n## Neuf\ntexte"
        );
        assert_eq!(set_heading("du texte", "Neuf"), "# Neuf\n\ndu texte");
        assert_eq!(set_heading("", "Neuf"), "# Neuf\n");
    }

    #[test]
    fn rename_moves_file_and_changes_title() {
        let dir = std::env::temp_dir().join(format!("jovian-rename-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("vieux.md");
        fs::write(&old, "# Vieux\ncontenu").unwrap();
        fs::write(dir.join("pris.md"), "autre").unwrap();

        // New name: the file is moved, the heading changes, the content stays.
        let new = rename(&old, "Mon Nouveau Nom").unwrap();
        assert_eq!(new, dir.join("mon-nouveau-nom.md"));
        assert!(!old.exists());
        assert_eq!(
            fs::read_to_string(&new).unwrap(),
            "# Mon Nouveau Nom\ncontenu"
        );

        // Same file name (only the case changes): the note keeps its file.
        assert_eq!(rename(&new, "mon nouveau NOM").unwrap(), new);
        // Name already taken by another note: -2 suffix, the other note is untouched.
        let other = rename(&new, "Pris").unwrap();
        assert_eq!(other, dir.join("pris-2.md"));
        assert_eq!(fs::read_to_string(dir.join("pris.md")).unwrap(), "autre");
        // Empty name: refused, nothing moves.
        assert!(rename(&other, "  !! ").is_err());
        assert!(other.exists());

        fs::remove_dir_all(&dir).unwrap();
    }
}
