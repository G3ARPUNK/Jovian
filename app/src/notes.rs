//! Access to the local notes folder (`~/Documents/Jovian/notes`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::files;

/// A note on disk.
pub struct NoteEntry {
    pub path: PathBuf,
    pub title: String,
    /// Title and full text in lowercase, for the notes panel search (computed once
    /// here rather than on every frame).
    pub search: String,
}

impl NoteEntry {
    /// The note at `path`, whose content is `body`.
    pub fn new(path: PathBuf, body: &str) -> Self {
        let title = first_heading(body).unwrap_or_else(|| file_stem(&path));
        let search = format!("{title}\n{body}").to_lowercase();
        Self {
            path,
            title,
            search,
        }
    }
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
            let body = files::read_text(&path).unwrap_or_default();
            (modified, NoteEntry::new(path, &body))
        })
        .collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.0));
    entries.into_iter().map(|(_, e)| e).collect()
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
/// same folder. Returns the new path and the content written.
pub fn rename(path: &Path, title: &str) -> io::Result<(PathBuf, String)> {
    let title = title.trim();
    let base = slugify(title);
    if base.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            crate::i18n::t().name_needs_letter,
        ));
    }
    let text = set_heading(&files::read_text(path)?, title);
    fs::write(path, &text)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let new = unique_path(dir, &base, Some(path));
    if new != path {
        fs::rename(path, &new)?;
    }
    Ok((new, text))
}

/// `text` with `title` as its first heading: the first heading's text is replaced
/// (its level is kept), or `# title` is added at the top if there is no heading.
pub fn set_heading(text: &str, title: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if let Some((i, level, _)) = headings(text).next() {
        let line = &mut lines[i];
        let indent = line.len() - line.trim_start_matches(' ').len();
        let cr = if line.ends_with('\r') { "\r" } else { "" };
        *line = format!("{}{} {title}{cr}", &line[..indent], "#".repeat(level));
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
    headings(text)
        .next()
        .map(|(.., content)| content.to_owned())
        .filter(|t| !t.is_empty())
}

/// The headings of the text, outside code blocks: line number (from 0, lines split
/// on `\n`), level and content.
fn headings(text: &str) -> impl Iterator<Item = (usize, usize, &str)> {
    let mut in_code = false;
    text.split('\n').enumerate().filter_map(move |(i, line)| {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code = !in_code;
            return None;
        }
        if in_code {
            return None;
        }
        heading(line).map(|(level, content)| (i, level, content))
    })
}

/// A Markdown heading line: 1 to 6 `#` (up to 3 spaces before), then a space or
/// nothing. `#hashtag` is not one. Returns its level and its trimmed content.
fn heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let level = rest.bytes().take_while(|&b| b == b'#').count();
    let content = &rest[level..];
    let separated = content.is_empty() || content.starts_with([' ', '\t', '\r']);
    ((1..=6).contains(&level) && separated).then(|| (level, content.trim()))
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Longest file name taken from a heading (file systems stop at 255 bytes).
const MAX_NAME_BYTES: usize = 120;

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let mut end = out.len().min(MAX_NAME_BYTES);
    while !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    let mut name = out.trim_end_matches('-').to_owned();
    if is_reserved(&name) {
        name.push_str("-note");
    }
    name
}

/// Device names Windows refuses as file names, whatever the extension.
fn is_reserved(name: &str) -> bool {
    matches!(name, "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|prefix| {
            name.strip_prefix(prefix)
                .is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'))
        })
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
        // Neither a hashtag nor a `#` in a code block is a heading.
        assert_eq!(first_heading("#idée\ntexte"), None);
        let code = "```c\n#include <stdio.h>\n```\n## Vrai titre";
        assert_eq!(first_heading(code).as_deref(), Some("Vrai titre"));
        assert_eq!(first_heading("####### sept"), None);
    }

    /// Names that Windows or the file system would refuse.
    #[test]
    fn slug_is_a_valid_file_name() {
        assert_eq!(slugify("CON"), "con-note");
        assert_eq!(slugify("Lpt1"), "lpt1-note");
        assert_eq!(slugify("console"), "console");
        let long = slugify(&"é".repeat(300));
        assert!(!long.is_empty() && long.len() <= MAX_NAME_BYTES);
        assert!(!slugify(&"ab ".repeat(100)).ends_with('-'));
    }

    #[test]
    fn set_heading_replaces_or_adds() {
        assert_eq!(
            set_heading("intro\n## Vieux\ntexte", "Neuf"),
            "intro\n## Neuf\ntexte"
        );
        assert_eq!(set_heading("du texte", "Neuf"), "# Neuf\n\ndu texte");
        assert_eq!(set_heading("", "Neuf"), "# Neuf\n");
        // The code block and the hashtag are left alone.
        assert_eq!(
            set_heading("#tag\n```\n#include x\n```", "Neuf"),
            "# Neuf\n\n#tag\n```\n#include x\n```"
        );
        assert_eq!(set_heading("# Vieux\r\nsuite", "Neuf"), "# Neuf\r\nsuite");
    }

    #[test]
    fn rename_moves_file_and_changes_title() {
        let dir = std::env::temp_dir().join(format!("jovian-rename-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("vieux.md");
        fs::write(&old, "# Vieux\ncontenu").unwrap();
        fs::write(dir.join("pris.md"), "autre").unwrap();

        // New name: the file is moved, the heading changes, the content stays.
        let (new, text) = rename(&old, "Mon Nouveau Nom").unwrap();
        assert_eq!(new, dir.join("mon-nouveau-nom.md"));
        assert!(!old.exists());
        assert_eq!(text, "# Mon Nouveau Nom\ncontenu");
        assert_eq!(fs::read_to_string(&new).unwrap(), text);

        // Same file name (only the case changes): the note keeps its file.
        assert_eq!(rename(&new, "mon nouveau NOM").unwrap().0, new);
        // Name already taken by another note: -2 suffix, the other note is untouched.
        let (other, _) = rename(&new, "Pris").unwrap();
        assert_eq!(other, dir.join("pris-2.md"));
        assert_eq!(fs::read_to_string(dir.join("pris.md")).unwrap(), "autre");
        // Empty name: refused, nothing moves.
        assert!(rename(&other, "  !! ").is_err());
        assert!(other.exists());

        fs::remove_dir_all(&dir).unwrap();
    }
}
