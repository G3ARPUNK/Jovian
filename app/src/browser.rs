//! Opens links from notes in the browser.

use std::process::Command;

/// Browser used for web links. If it is not installed, the system's default
/// browser takes over.
const BROWSER: &str = "Firefox";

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

/// Opens `url`: web links in Firefox, the rest (`mailto:`…) with the default app.
/// Runs in a thread so the interface does not freeze meanwhile.
pub fn open(url: String) {
    std::thread::spawn(move || {
        let web = url.starts_with("http://") || url.starts_with("https://");
        if !(web && run(firefox(&url))) {
            run(default_app(&url));
        }
    });
}

/// Runs the command and reports whether it succeeded (`false` if Firefox is missing, for example).
fn run(mut cmd: Command) -> bool {
    cmd.status().is_ok_and(|s| s.success())
}

fn firefox(url: &str) -> Command {
    if cfg!(target_os = "macos") {
        let mut cmd = Command::new("open");
        cmd.args(["-a", BROWSER, url]);
        cmd
    } else if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", &BROWSER.to_lowercase(), url]);
        cmd
    } else {
        let mut cmd = Command::new(BROWSER.to_lowercase());
        cmd.arg(url);
        cmd
    }
}

fn default_app(url: &str) -> Command {
    if cfg!(target_os = "macos") {
        let mut cmd = Command::new("open");
        cmd.arg(url);
        cmd
    } else if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", url]);
        cmd
    } else {
        let mut cmd = Command::new("xdg-open");
        cmd.arg(url);
        cmd
    }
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
