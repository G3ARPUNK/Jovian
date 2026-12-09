//! Polices : Helvetica Neue (macOS) avec de vraies variantes grasse / italique.
//!
//! egui ne gère pas les graisses de police : on enregistre donc chaque variante comme
//! une famille nommée. Si le fichier système est absent, ces familles retombent sur
//! la police par défaut d'egui (pas d'erreur, juste pas de vrai gras).

use std::sync::Arc;

use eframe::egui::{FontData, FontDefinitions, FontFamily, epaint::text::Blob};

const HELVETICA_NEUE: &str = "/System/Library/Fonts/HelveticaNeue.ttc";

pub const BOLD: &str = "bold";
pub const ITALIC: &str = "italic";
pub const BOLD_ITALIC: &str = "bold-italic";

pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD.into())
}
pub fn italic() -> FontFamily {
    FontFamily::Name(ITALIC.into())
}
pub fn bold_italic() -> FontFamily {
    FontFamily::Name(BOLD_ITALIC.into())
}

pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();

    let blob: Option<Blob> = std::fs::read(HELVETICA_NEUE)
        .ok()
        .map(|bytes| Arc::new(bytes) as Blob);

    // (nom de la famille, index de la face dans le .ttc)
    let faces = [("regular", 0), (BOLD, 1), (ITALIC, 2), (BOLD_ITALIC, 3)];
    for (name, index) in faces {
        let mut family = Vec::new();
        if let Some(blob) = &blob {
            let key = format!("helvetica-neue-{name}");
            fonts.font_data.insert(
                key.clone(),
                Arc::new(FontData::from_blob(blob.clone(), index)),
            );
            family.push(key);
        }
        family.extend(fallback.iter().cloned());
        if name == "regular" {
            fonts.families.insert(FontFamily::Proportional, family);
        } else {
            fonts.families.insert(FontFamily::Name(name.into()), family);
        }
    }

    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    fonts
}
