//! API des plugins de Jovian.
//!
//! Un plugin est une crate dans `plugins/<nom>/` qui dépend de cette crate et expose
//! une fonction publique `plugin()` :
//!
//! ```
//! use jovian_plugin_api::{Plugin, egui};
//!
//! pub fn plugin() -> Box<dyn Plugin> {
//!     Box::new(MonPlugin)
//! }
//!
//! struct MonPlugin;
//!
//! impl Plugin for MonPlugin {
//!     fn toolbar_ui(&mut self, ui: &mut egui::Ui, _text: &mut String) {
//!         ui.label("Bonjour");
//!     }
//! }
//! ```
//!
//! Le nom et la description affichés dans Jovian → Plugins… viennent du `Cargo.toml`
//! du plugin (`description` et `[package.metadata.jovian] name`). Les plugins cochés
//! sont listés dans la crate générée `plugins-host`, puis l'app est recompilée avec eux.

pub use egui;

/// Un plugin Jovian. Toutes les méthodes ont une implémentation vide par défaut :
/// un plugin n'implémente que ce dont il a besoin.
pub trait Plugin {
    /// Ajoute des éléments dans la barre du haut (à gauche des boutons du cœur).
    /// `text` est le contenu de la note ouverte, modifiable.
    fn toolbar_ui(&mut self, _ui: &mut egui::Ui, _text: &mut String) {}

    /// Appelé juste avant l'enregistrement d'une note. Retourne `true` si le plugin a géré
    /// lui-même l'enregistrement (ex. plugin cloud).
    fn on_save(&mut self, _text: &str) -> bool {
        false
    }
}
