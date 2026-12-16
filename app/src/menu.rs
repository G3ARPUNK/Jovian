//! Native macOS menu bar: Jovian → About, Hide, Quit.
//!
//! No native Edit menu: it would intercept ⌘C / ⌘V before egui and break
//! copy and paste in the editor.

use muda::{AboutMetadata, Menu, PredefinedMenuItem, Submenu};

/// Installs the menu bar. Call on the main thread, once the app is running.
/// The returned menu must stay alive as long as the app runs.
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
