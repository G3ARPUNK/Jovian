//! External files: any text file on disk (Markdown, plain text, scripts,
//! configuration…), opened with the "Open a file" button or dropped onto the
//! window. They are saved in place.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Beyond this, the editor would get too slow: opening is refused.
const MAX_SIZE: u64 = 10 * 1024 * 1024;

/// Markdown file (`.md`, `.markdown`): the only kind the MD preview affects.
pub fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
}

/// Reads a file if it is readable text (UTF-8, no null byte, reasonable size).
pub fn read_text(path: &Path) -> io::Result<String> {
    if fs::metadata(path)?.len() > MAX_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "fichier trop volumineux (plus de 10 Mo)",
        ));
    }
    let bytes = fs::read(path)?;
    let not_text = || io::Error::new(io::ErrorKind::InvalidData, "ce n'est pas un fichier texte");
    if bytes.contains(&0) {
        return Err(not_text());
    }
    String::from_utf8(bytes).map_err(|_| not_text())
}

/// The system file picker, showing all files.
pub fn pick() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Ouvrir un fichier")
        .pick_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_extensions() {
        assert!(is_markdown(Path::new("/a/note.md")));
        assert!(is_markdown(Path::new("NOTE.MD")));
        assert!(is_markdown(Path::new("doc.markdown")));
        assert!(!is_markdown(Path::new("liste.txt")));
        assert!(!is_markdown(Path::new("main.rs")));
        assert!(!is_markdown(Path::new("README")));
    }

    #[test]
    fn only_text_is_read() {
        let dir = std::env::temp_dir().join(format!("jovian-files-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("script.sh");
        fs::write(&script, "#!/bin/sh\necho été\n").unwrap();
        assert_eq!(read_text(&script).unwrap(), "#!/bin/sh\necho été\n");
        let binary = dir.join("image.png");
        fs::write(&binary, [0x89, b'P', b'N', b'G', 0, 1, 2]).unwrap();
        assert!(read_text(&binary).is_err());
        let latin1 = dir.join("vieux.txt");
        fs::write(&latin1, [b'e', 0xe9, b't', 0xe9]).unwrap();
        assert!(read_text(&latin1).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }
}
