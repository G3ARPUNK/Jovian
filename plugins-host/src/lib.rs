// Généré par Jovian (Jovian → Plugins…). Ne pas modifier à la main.

use jovian_plugin_api::Plugin;

pub const ENABLED: &[&str] = &["dossier", "supprimer", "texte"];

/// Crée les plugins activés.
pub fn load() -> Vec<Box<dyn Plugin>> {
    vec![
        dossier::plugin(),
        supprimer::plugin(),
        texte::plugin(),
    ]
}
