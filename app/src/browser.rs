//! Ouverture des liens des notes dans le navigateur.

use std::process::Command;

/// Navigateur utilisé pour les liens web. S'il n'est pas installé, le navigateur par
/// défaut du système prend le relais.
const BROWSER: &str = "Firefox";

/// Adresse ouvrable d'un lien Markdown : web (`https://…`, ou `www.…` complété),
/// `mailto:`… `None` pour un lien relatif (`autre-note.md`), qui ne mène nulle part.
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

/// Ouvre `url` : les liens web dans Firefox, le reste (`mailto:`…) avec l'app par défaut.
/// Lancé dans un thread : l'interface ne se fige pas pendant ce temps.
pub fn open(url: String) {
    std::thread::spawn(move || {
        let web = url.starts_with("http://") || url.starts_with("https://");
        if !(web && run(firefox(&url))) {
            run(default_app(&url));
        }
    });
}

/// Lance la commande et dit si elle a réussi (`false` si Firefox est absent, par exemple).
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
