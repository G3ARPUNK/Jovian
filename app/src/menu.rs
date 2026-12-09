//! Barre de menus native macOS : Jovian → À propos, Plugins…, Masquer, Quitter.
//!
//! Pas de menu Édition natif : il intercepterait ⌘C / ⌘V avant egui et casserait
//! le copier-coller de l'éditeur.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;
use muda::{
    AboutMetadata, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu, accelerator::Accelerator,
};

const PLUGINS_ID: &str = "jovian.plugins";

/// Garde la barre de menus en vie et indique si « Plugins… » a été cliqué.
pub struct AppMenu {
    _menu: Menu,
    plugins_clicked: Arc<AtomicBool>,
}

impl AppMenu {
    /// Installe la barre de menus. À appeler sur le thread principal, une fois l'app lancée.
    pub fn install(ctx: &egui::Context) -> Option<Self> {
        let shortcut: Option<Accelerator> = "CmdOrCtrl+Comma".parse().ok();
        let plugins = MenuItem::with_id(PLUGINS_ID, "Plugins…", true, shortcut);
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
                &plugins,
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

        let plugins_clicked = Arc::new(AtomicBool::new(false));
        let flag = plugins_clicked.clone();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            if event.id.0 == PLUGINS_ID {
                flag.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            }
        })));

        Some(Self {
            _menu: menu,
            plugins_clicked,
        })
    }

    /// `true` une seule fois après chaque clic sur « Plugins… ».
    pub fn take_plugins_clicked(&self) -> bool {
        self.plugins_clicked.swap(false, Ordering::Relaxed)
    }
}
