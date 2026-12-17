//! Opens links from notes in the browser.

use std::process::Command;

/// Schemes a link may use. Anything else (`file://`, app schemes…) could launch a
/// local program from a note received from someone else: it is not clickable.
const SCHEMES: [&str; 3] = ["https://", "http://", "mailto:"];

/// Openable address of a Markdown link: web (`https://…`, or `www.…` completed),
/// `mailto:`. `None` for a relative link (`other-note.md`), which leads nowhere,
/// and for any other scheme.
pub fn target(url: &str) -> Option<String> {
    let url = url.trim();
    let has_scheme = |scheme: &str| {
        url.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    };
    if url.starts_with("www.") {
        Some(format!("https://{url}"))
    } else if SCHEMES.iter().any(|s| has_scheme(s)) {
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
    // Windows: no `cmd /C start`, which would read `&`, `|` or `^` in the address
    // as shell commands. `url.dll` opens it with the default app, without a shell.
    let mut cmd = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut cmd = Command::new("rundll32");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    } else {
        Command::new("xdg-open")
    };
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
        assert_eq!(target("HTTP://a.fr").as_deref(), Some("HTTP://a.fr"));
        assert_eq!(target("autre-note.md"), None);
        assert_eq!(target("#titre"), None);
        // Local files and app schemes could launch a program.
        assert_eq!(target("file:///Applications/Calculator.app"), None);
        assert_eq!(target("someapp://cmd?x=1"), None);
        assert_eq!(target("été://x"), None);
    }
}
