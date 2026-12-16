//! Opens links from notes in the browser.

use std::process::Command;

/// Openable address of a Markdown link: web (`https://…`, or `www.…` completed),
/// `mailto:`… `None` for a relative link (`other-note.md`), which leads nowhere.
pub fn target(url: &str) -> Option<String> {
    let url = url.trim();
    if url.starts_with("www.") {
        Some(format!("https://{url}"))
    } else if url.contains("://") || url.starts_with("mailto:") {
        Some(url.to_owned())
    } else {
        None
    }
}

/// Opens `url` (web page, `mailto:`…) with the system's default app.
/// Runs in a thread so the interface does not freeze meanwhile.
pub fn open(url: String) {
    std::thread::spawn(move || {
        let _ = default_app(&url).status();
    });
}

fn default_app(url: &str) -> Command {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "cmd"
    } else {
        "xdg-open"
    };
    let mut cmd = Command::new(opener);
    if cfg!(windows) {
        cmd.args(["/C", "start", ""]);
    }
    cmd.arg(url);
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_addresses_open() {
        assert_eq!(target("https://a.fr").as_deref(), Some("https://a.fr"));
        assert_eq!(target("www.a.fr").as_deref(), Some("https://www.a.fr"));
        assert_eq!(
            target("mailto:moi@a.fr").as_deref(),
            Some("mailto:moi@a.fr")
        );
        assert_eq!(target("autre-note.md"), None);
        assert_eq!(target("#titre"), None);
    }
}
