//! Barre de menus native macOS : Jovian → À propos, Masquer, Quitter.
//!
//! Pas de menu Édition natif : il intercepterait ⌘C / ⌘V avant egui et casserait
//! le copier-coller de l'éditeur.

use muda::{AboutMetadata, Menu, PredefinedMenuItem, Submenu};

/// Installe la barre de menus. À appeler sur le thread principal, une fois l'app lancée.
/// Le menu retourné doit rester en vie tant que l'app tourne.
pub fn install() -> Option<Menu> {
    let about = PredefinedMenuItem::about(
        Some("À propos de Jovian"),
        Some(AboutMetadata {
            name: Some("Jovian".into()),
            version: Some(env!("CARGO_PKG_VERSION").into()),
            ..Default::default()
        }),
    );
    let app_menu = Submenu::with_items(
        "Jovian",
        true,
        &[
            &about,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(Some("Masquer Jovian")),
            &PredefinedMenuItem::hide_others(Some("Masquer les autres")),
            &PredefinedMenuItem::show_all(Some("Tout afficher")),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(Some("Quitter Jovian")),
        ],
    )
    .ok()?;
    let menu = Menu::with_items(&[&app_menu]).ok()?;
    menu.init_for_nsapp();
    Some(menu)
}
