//! Polices embarquées dans le binaire (identiques sur macOS, Windows et Linux) :
//! - **Nunito** (texte et interface) : ronde et douce, mais très lisible ;
//! - **JetBrains Mono** (code).
//!
//! Ce sont des polices variables : un seul fichier contient toutes les graisses. egui ne
//! gère pas les graisses, donc chaque graisse utilisée est enregistrée comme une famille
//! nommée, avec l'axe `wght` fixé par `FontTweak::coords`.
//! Licences : `app/assets/fonts/OFL-*.txt` (SIL Open Font License).

use eframe::egui::{
    FontData, FontDefinitions, FontFamily, FontTweak, epaint::text::VariationCoords,
};

const NUNITO: &[u8] = include_bytes!("../../assets/fonts/Nunito.ttf");
const NUNITO_ITALIC: &[u8] = include_bytes!("../../assets/fonts/Nunito-Italic.ttf");
const JETBRAINS_MONO: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMono.ttf");

const BOLD: &str = "bold";
const ITALIC: &str = "italic";
const BOLD_ITALIC: &str = "bold-italic";
const HEAVY: &str = "heavy";
const ICONS_FILL: &str = "icons-fill";

/// Graisses (axe `wght`, de 200 à 1000 pour Nunito).
const W_REGULAR: f32 = 500.0;
const W_BOLD: f32 = 800.0;
const W_HEAVY: f32 = 900.0;

pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD.into())
}
pub fn italic() -> FontFamily {
    FontFamily::Name(ITALIC.into())
}
pub fn bold_italic() -> FontFamily {
    FontFamily::Name(BOLD_ITALIC.into())
}
/// Très gras, pour les grands titres.
pub fn heavy() -> FontFamily {
    FontFamily::Name(HEAVY.into())
}
/// Icônes Phosphor en version pleine (boutons actifs).
pub fn icons_fill() -> FontFamily {
    FontFamily::Name(ICONS_FILL.into())
}

fn weighted(bytes: &'static [u8], weight: f32) -> FontData {
    FontData::from_static(bytes).tweak(FontTweak {
        coords: VariationCoords::new([(b"wght", weight)]),
        ..Default::default()
    })
}

pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    // Polices d'egui en secours (emoji, symboles absents de Nunito).
    let fallback = fonts.families[&FontFamily::Proportional].clone();

    let faces = [
        ("nunito", NUNITO, W_REGULAR, None),
        ("nunito-bold", NUNITO, W_BOLD, Some(BOLD)),
        ("nunito-italic", NUNITO_ITALIC, W_REGULAR, Some(ITALIC)),
        (
            "nunito-bold-italic",
            NUNITO_ITALIC,
            W_BOLD,
            Some(BOLD_ITALIC),
        ),
        ("nunito-heavy", NUNITO, W_HEAVY, Some(HEAVY)),
    ];
    for (key, bytes, weight, family) in faces {
        fonts
            .font_data
            .insert(key.into(), weighted(bytes, weight).into());
        let mut keys = vec![key.to_owned()];
        keys.extend(fallback.iter().cloned());
        let family = family.map_or(FontFamily::Proportional, |name| {
            FontFamily::Name(name.into())
        });
        fonts.families.insert(family, keys);
    }

    fonts.font_data.insert(
        "jetbrains-mono".into(),
        weighted(JETBRAINS_MONO, 400.0).into(),
    );
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "jetbrains-mono".into());

    // Icônes : la variante normale sert de secours au texte, la pleine a sa propre famille.
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_font_bytes_as_family(
        &mut fonts,
        ICONS_FILL,
        egui_phosphor::bytes::fill::FONT,
    );
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Context, FontId, RawInput};

    /// L'axe `wght` est bien appliqué : le gras est plus large que le normal.
    #[test]
    fn weights_are_applied() {
        let ctx = Context::default();
        ctx.set_fonts(definitions());
        let mut widths = (0.0, 0.0);
        // Les polices ne sont chargées qu'au début de la passe suivante.
        for _ in 0..2 {
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                widths = ui.fonts_mut(|f| {
                    let mut width = |family| {
                        f.layout_no_wrap(
                            "Jovian, notes joviennes".into(),
                            FontId::new(18.0, family),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                    };
                    (width(FontFamily::Proportional), width(bold()))
                });
            });
            // Pas de rendu dans un test : on jette les textures préparées.
            output.textures_delta.clear();
        }
        assert!(widths.1 > widths.0 * 1.03, "{widths:?}");
    }
}
