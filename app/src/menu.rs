//! Native macOS menu bar: Jovian → About, Hide, Quit.
//!
//! Quit is a custom item (⌘Q) that asks the window to close, so unsaved changes
//! can still be confirmed; the predefined one would end the app at once.
//!
//! No native Edit menu: it would intercept ⌘C / ⌘V before egui and break
//! copy and paste in the editor.

use eframe::egui;
use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

const QUIT: &str = "quit";

/// Installs the menu bar. Call on the main thread, once the app is running.
/// The returned menu must stay alive as long as the app runs.
pub fn install(ctx: &egui::Context) -> Option<Menu> {
    let t = crate::i18n::t();
    let about = PredefinedMenuItem::about(
        Some(t.menu_about),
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
            &PredefinedMenuItem::hide(Some(t.menu_hide)),
            &PredefinedMenuItem::hide_others(Some(t.menu_hide_others)),
            &PredefinedMenuItem::show_all(Some(t.menu_show_all)),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(
                QUIT,
                t.menu_quit,
                true,
                Some(Accelerator::new(Modifiers::META, Code::KeyQ)),
            ),
        ],
    )
    .ok()?;
    let menu = Menu::with_items(&[&app_menu]).ok()?;
    menu.init_for_nsapp();
    let ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
        if event.id() == QUIT {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    })));
    Some(menu)
}
