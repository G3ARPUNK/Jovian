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

use std::ops::Range;
use std::path::{Path, PathBuf};

pub use egui;

/// Dossier des notes : `~/Documents/Jovian/notes` (ou `~/Jovian/notes` sans dossier Documents).
pub fn notes_dir() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Jovian")
        .join("notes")
}

/// Texte de la note et sélection, passés au menu du clic droit de l'éditeur.
pub struct Editor<'a> {
    pub text: &'a mut String,
    /// Sélection en octets dans `text` (`start < end`). Si le plugin modifie le texte,
    /// il met à jour la sélection : l'app la réapplique dans l'éditeur.
    pub selection: Range<usize>,
}

/// Un plugin Jovian. Toutes les méthodes ont une implémentation vide par défaut :
/// un plugin n'implémente que ce dont il a besoin.
pub trait Plugin {
    /// Ajoute des éléments dans la barre du haut (à gauche des boutons du cœur).
    /// `text` est le contenu de la note ouverte, modifiable.
    fn toolbar_ui(&mut self, _ui: &mut egui::Ui, _text: &mut String) {}

    /// Ajoute des éléments à droite d'une note, dans le panneau des notes
    /// (disposition de droite à gauche, hauteur de la ligne). Retourne `true` si le plugin
    /// a modifié ou supprimé le fichier : l'app recharge alors la liste.
    fn note_ui(&mut self, _ui: &mut egui::Ui, _path: &Path) -> bool {
        false
    }

    /// `true` si le plugin ajoute des éléments au menu du clic droit de l'éditeur.
    /// Le menu ne s'ouvre que si au moins un plugin le demande et que du texte est sélectionné.
    fn has_editor_menu(&self) -> bool {
        false
    }

    /// Contenu du menu du clic droit sur du texte sélectionné. Appeler `ui.close()`
    /// après une action pour refermer le menu.
    fn editor_menu(&mut self, _ui: &mut egui::Ui, _editor: &mut Editor<'_>) {}

    /// Appelé juste avant l'enregistrement d'une note. Retourne `true` si le plugin a géré
    /// lui-même l'enregistrement (ex. plugin cloud).
    fn on_save(&mut self, _text: &str) -> bool {
        false
    }
}
