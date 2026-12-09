//! Plugin Supprimer : une croix à droite de chaque note du panneau la met à la corbeille.
//! Une note supprimée par erreur se récupère donc depuis la corbeille du système.

use std::path::{Path, PathBuf};

use egui_phosphor::regular as icons;
use jovian_plugin_api::{
    Plugin,
    egui::{self, Align2, Color32, CursorIcon, FontId, Role, Sense, Vec2, WidgetInfo},
};

pub fn plugin() -> Box<dyn Plugin> {
    Box::new(Supprimer { failed: None })
}

const IDLE: Color32 = Color32::from_rgb(0x8a, 0x8a, 0x8a);
const HOVER: Color32 = Color32::from_rgb(0xe0, 0x70, 0x60);

struct Supprimer {
    /// Note dont la suppression a échoué : un avertissement remplace sa croix.
    failed: Option<PathBuf>,
}

impl Plugin for Supprimer {
    fn note_ui(&mut self, ui: &mut egui::Ui, path: &Path) -> bool {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Supprimer la note"));
        let response = response.on_hover_cursor(CursorIcon::PointingHand);

        let failed = self.failed.as_deref() == Some(path);
        let color = if failed || response.hovered() || response.has_focus() {
            HOVER
        } else {
            IDLE
        };
        let icon = if failed { icons::WARNING } else { icons::X };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon,
            FontId::proportional(18.0),
            color,
        );

        if !response.clicked() {
            return false;
        }
        match move_to_trash(path) {
            Ok(()) => {
                self.failed = None;
                true
            }
            Err(e) => {
                eprintln!("Jovian / Supprimer : {}: {e}", path.display());
                self.failed = Some(path.to_path_buf());
                false
            }
        }
    }
}

fn move_to_trash(path: &Path) -> Result<(), trash::Error> {
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // Par défaut, `trash` passe par le Finder (AppleScript), ce qui demande une
        // autorisation macOS. NSFileManager fait la même chose sans autorisation.
        let mut ctx = trash::TrashContext::default();
        ctx.set_delete_method(DeleteMethod::NsFileManager);
        ctx.delete(path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        trash::delete(path)
    }
}
