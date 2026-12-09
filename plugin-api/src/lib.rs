//! API des plugins de Jovian.
//!
//! Chaque plugin est une crate du workspace activée par une feature Cargo de l'app.
//! Le MVP n'en contient aucun : ce trait est le point d'accroche pour plus tard.

pub use eframe::egui;

/// Un plugin Jovian. Toutes les méthodes (sauf `name`) ont une implémentation vide par défaut.
pub trait Plugin {
    /// Nom affiché dans le menu des plugins.
    fn name(&self) -> &str;

    /// Ajoute des boutons dans la barre du haut (à gauche des boutons du cœur).
    fn toolbar_ui(&mut self, _ui: &mut egui::Ui, _text: &mut String) {}

    /// Appelé juste avant l'enregistrement d'une note. Retourne `true` si le plugin a géré
    /// lui-même l'enregistrement (ex. plugin cloud).
    fn on_save(&mut self, _text: &str) -> bool {
        false
    }
}
