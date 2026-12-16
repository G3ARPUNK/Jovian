//! Thème « Brume jovienne » : une planète gazeuse verte, comme l'icône de l'app.
//! Fonds vert-noir, bandes de vapeur vert lime qui dérivent derrière l'interface
//! (`vapeur.rs`), accent lime, formes arrondies et lueurs vertes au survol.
//!
//! **Toutes** les valeurs visuelles (couleurs, rayons, ombres, durées) sont ici :
//! les autres fichiers ne doivent pas coder de couleur en dur.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2,
    style::{Selection, TextCursorStyle},
};

use super::fonts;

// ---------------------------------------------------------------------------
// Couleurs (tirées de l'icône : bandes lime #78AC00, olive #5A8A00, ombre #2C4A00)

/// Fond de la fenêtre, derrière la vapeur.
pub const VOID: Color32 = Color32::from_rgb(0x08, 0x0d, 0x05);
/// Barre du haut : un peu transparente, pour laisser deviner la vapeur.
pub const BAR: Color32 = Color32::from_rgba_unmultiplied_const(0x0e, 0x16, 0x09, 0xd8);
/// Panneau des notes (verre teinté, la vapeur passe derrière).
pub const PANEL: Color32 = Color32::from_rgba_unmultiplied_const(0x10, 0x19, 0x0a, 0xe0);
/// Cartes (notes, menus, blocs de code).
pub const CARD: Color32 = Color32::from_rgb(0x17, 0x24, 0x10);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0x21, 0x34, 0x16);
/// Note actuellement ouverte.
pub const CARD_CURRENT: Color32 = Color32::from_rgb(0x2b, 0x45, 0x13);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x3a, 0x18);

pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xf0, 0xd6);
/// Texte secondaire (citations, libellés discrets).
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9d, 0xb3, 0x8a);
/// Texte d'indication (« # Nouvelle note »), icônes au repos.
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x74, 0x8a, 0x64);

/// Accent lime (bouton actif, puces, curseur).
pub const ACCENT: Color32 = Color32::from_rgb(0x8c, 0xc2, 0x1a);
/// Accent clair (grands titres, survols forts).
pub const ACCENT_BRIGHT: Color32 = Color32::from_rgb(0xb4, 0xe4, 0x4a);
/// Accent sombre (barres de citation, séparateurs).
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(0x4e, 0x7a, 0x0a);
/// Texte et icônes posés sur l'accent.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0b, 0x12, 0x05);

/// Couleurs des bandes de vapeur.
pub const CLOUD_LIGHT: Color32 = Color32::from_rgb(0x78, 0xac, 0x00);
pub const CLOUD_MID: Color32 = Color32::from_rgb(0x5a, 0x8a, 0x00);
pub const CLOUD_DARK: Color32 = Color32::from_rgb(0x2c, 0x4a, 0x00);

/// Liens : vert jade, pour les distinguer de l'accent.
pub const LINK: Color32 = Color32::from_rgb(0x7f, 0xd8, 0xb4);
pub const CODE_BG: Color32 = Color32::from_rgb(0x0f, 0x17, 0x0a);
pub const CODE_TEXT: Color32 = Color32::from_rgb(0xc5, 0xe3, 0x9a);
pub const DANGER: Color32 = Color32::from_rgb(0xf0, 0x7a, 0x62);
pub const DANGER_BG: Color32 = Color32::from_rgb(0x2c, 0x14, 0x0e);
/// Lignes ajoutées par Jovian (texte `ACCENT_BRIGHT`) ; les lignes retirées sont en
/// `DANGER` sur `DANGER_BG`.
pub const ADDED_BG: Color32 = Color32::from_rgb(0x1a, 0x2e, 0x0a);
/// Voile posé sur la fenêtre pendant qu'on y glisse un fichier.
pub const DROP_VEIL: Color32 = Color32::from_rgba_unmultiplied_const(0x08, 0x0d, 0x05, 0xc8);
pub const SELECTION: Color32 = Color32::from_rgba_unmultiplied_const(0x8c, 0xc2, 0x1a, 0x5a);

/// Coloration des blocs de code (`ui/syntax.rs`), sur `CODE_BG`. Le texte sans
/// catégorie reste en `CODE_TEXT`.
pub mod syntax {
    use super::Color32;

    /// `fn`, `if`, `return`, `import`…
    pub const KEYWORD: Color32 = super::ACCENT_BRIGHT;
    /// Chaînes de caractères : jade, comme les liens.
    pub const STRING: Color32 = super::LINK;
    /// Commentaires : discrets.
    pub const COMMENT: Color32 = super::TEXT_FAINT;
    /// Nombres et constantes (`true`, `None`…) : ambre doux.
    pub const NUMBER: Color32 = Color32::from_rgb(0xe3, 0xc0, 0x6e);
    /// Noms de fonctions : lime pâle.
    pub const FUNCTION: Color32 = Color32::from_rgb(0xd4, 0xf0, 0x9c);
    /// Types, classes, attributs et balises : vert-bleu.
    pub const TYPE: Color32 = Color32::from_rgb(0x7c, 0xc8, 0xd8);
    /// Opérateurs et ponctuation.
    pub const PUNCTUATION: Color32 = super::TEXT_DIM;
}

// ---------------------------------------------------------------------------
// Formes

pub mod radius {
    pub const SM: u8 = 8;
    pub const MD: u8 = 12;
    pub const LG: u8 = 16;
    pub const XL: u8 = 22;
}

/// Ombre portée des panneaux et menus.
pub const SHADOW_FLOAT: Shadow = Shadow {
    offset: [0, 10],
    blur: 28,
    spread: 0,
    color: Color32::from_black_alpha(150),
};

/// Lueur verte (survol, élément actif). `strength` de 0 à 1.
pub fn glow(strength: f32) -> Shadow {
    Shadow {
        offset: [0, 0],
        blur: 18,
        spread: 1,
        color: ACCENT.gamma_multiply(0.45 * strength.clamp(0.0, 1.0)),
    }
}

// ---------------------------------------------------------------------------
// Mouvement

pub mod motion {
    /// Vapeur animée en fond. Mettre à `false` si l'app consomme trop ou rame.
    pub const AMBIENT: bool = true;
    /// Images par seconde de la vapeur (lente : pas besoin de plus).
    pub const AMBIENT_FPS: u64 = 30;
    /// Durées, en secondes.
    pub const FAST: f32 = 0.12;
    pub const NORMAL: f32 = 0.22;
    pub const SLOW: f32 = 0.4;
    /// Décalage entre l'apparition de deux cartes de note.
    pub const STAGGER: f32 = 0.04;
    /// Sélection à la souris près du haut ou du bas de l'éditeur : la page défile.
    /// Zone sensible (px depuis le bord) et vitesse maximale (px par seconde).
    pub const EDGE_SCROLL_ZONE: f32 = 40.0;
    pub const EDGE_SCROLL_SPEED: f32 = 1400.0;

    pub use eframe::egui::emath::easing::{back_out, cubic_out};
}

// ---------------------------------------------------------------------------
// Typographie

pub const BODY_SIZE: f32 = 18.0;
pub const CODE_SIZE: f32 = 15.5;

pub fn heading_font(level: u8) -> FontId {
    match level {
        1 => FontId::new(34.0, fonts::heavy()),
        2 => FontId::new(27.0, fonts::heavy()),
        3 => FontId::new(22.0, fonts::bold()),
        4 => FontId::new(20.0, fonts::bold()),
        _ => FontId::new(BODY_SIZE, fonts::bold()),
    }
}

// ---------------------------------------------------------------------------

/// Applique le thème à tous les widgets egui (boutons, menus, champs, sélection…).
pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts::definitions());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        use FontFamily::Proportional;
        style.text_styles = [
            (TextStyle::Body, FontId::new(BODY_SIZE, Proportional)),
            (TextStyle::Button, FontId::new(15.5, Proportional)),
            (TextStyle::Small, FontId::new(13.0, Proportional)),
            (TextStyle::Heading, heading_font(2)),
            (
                TextStyle::Monospace,
                FontId::new(CODE_SIZE, FontFamily::Monospace),
            ),
        ]
        .into();
        style.animation_time = motion::NORMAL;

        let s = &mut style.spacing;
        s.item_spacing = Vec2::new(8.0, 6.0);
        s.button_padding = Vec2::new(12.0, 6.0);
        s.menu_margin = Margin::same(8);
        s.interact_size.y = 28.0;

        let v = &mut style.visuals;
        v.panel_fill = Color32::TRANSPARENT;
        v.window_fill = CARD;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.window_corner_radius = CornerRadius::same(radius::LG);
        v.window_shadow = SHADOW_FLOAT;
        v.menu_corner_radius = CornerRadius::same(radius::LG);
        v.popup_shadow = SHADOW_FLOAT;
        v.extreme_bg_color = CODE_BG;
        v.faint_bg_color = CARD;
        v.hyperlink_color = LINK;
        v.warn_fg_color = ACCENT_BRIGHT;
        v.error_fg_color = DANGER;
        v.selection = Selection {
            bg_fill: SELECTION,
            stroke: Stroke::new(1.0, TEXT),
        };
        v.text_cursor = TextCursorStyle {
            stroke: Stroke::new(2.0, ACCENT),
            ..v.text_cursor
        };

        let w = &mut v.widgets;
        let r = CornerRadius::same(radius::SM);
        w.noninteractive.bg_fill = CARD;
        w.noninteractive.weak_bg_fill = CARD;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.noninteractive.corner_radius = r;
        // Boutons « fantômes » : invisibles au repos, teintés au survol.
        w.inactive.bg_fill = CARD;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = CARD_HOVER;
        w.hovered.weak_bg_fill = CARD_HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, ACCENT_DEEP);
        w.hovered.fg_stroke = Stroke::new(1.5, ACCENT_BRIGHT);
        w.hovered.corner_radius = r;
        w.hovered.expansion = 1.0;
        w.active.bg_fill = ACCENT;
        w.active.weak_bg_fill = ACCENT;
        w.active.bg_stroke = Stroke::NONE;
        w.active.fg_stroke = Stroke::new(1.5, ON_ACCENT);
        w.active.corner_radius = r;
        w.active.expansion = 0.0;
        w.open.bg_fill = CARD_HOVER;
        w.open.weak_bg_fill = CARD_HOVER;
        w.open.bg_stroke = Stroke::new(1.0, ACCENT_DEEP);
        w.open.fg_stroke = Stroke::new(1.0, TEXT);
        w.open.corner_radius = r;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Couleur `top` (éventuellement transparente) posée sur `bottom` (opaque).
    fn over(top: Color32, bottom: Color32) -> Color32 {
        let a = top.a() as f32 / 255.0;
        let [r, g, b, _] = top.to_srgba_unmultiplied();
        let mix = |t: u8, u: u8| (t as f32 * a + u as f32 * (1.0 - a)).round() as u8;
        Color32::from_rgb(mix(r, bottom.r()), mix(g, bottom.g()), mix(b, bottom.b()))
    }

    /// Luminance relative WCAG 2.x.
    fn luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Fond le plus clair possible sous le texte : deux bandes de vapeur au maximum.
    fn brightest_vapour() -> Color32 {
        let max = super::super::vapeur::MAX_ALPHA;
        let light = over(CLOUD_LIGHT.gamma_multiply(max), VOID);
        over(CLOUD_MID.gamma_multiply(max), light)
    }

    #[test]
    fn readable_contrast() {
        let bg = brightest_vapour();
        let cases = [
            ("texte / vapeur", TEXT, bg, 7.0),
            ("indice / vapeur", TEXT_FAINT, bg, 3.0),
            ("lien / vapeur", LINK, bg, 4.5),
            ("citation / vapeur", TEXT_DIM, bg, 4.5),
            ("code / bloc", CODE_TEXT, CODE_BG, 7.0),
            ("texte / tableau", TEXT, CODE_BG, 7.0),
            ("en-tête de tableau", ACCENT_BRIGHT, CARD_CURRENT, 4.5),
            ("texte / carte survolée", TEXT, CARD_HOVER, 7.0),
            ("texte / note ouverte", TEXT, CARD_CURRENT, 4.5),
            ("texte secondaire / panneau", TEXT_DIM, over(PANEL, bg), 4.5),
            ("icône / accent", ON_ACCENT, ACCENT, 4.5),
            ("accent / barre", ACCENT, over(BAR, bg), 4.5),
            (
                "glisser un fichier",
                ACCENT_BRIGHT,
                over(DROP_VEIL, bg),
                4.5,
            ),
            ("erreur", DANGER, DANGER_BG, 4.5),
            ("ligne ajoutée", ACCENT_BRIGHT, ADDED_BG, 4.5),
            ("code : mot-clé", syntax::KEYWORD, CODE_BG, 4.5),
            ("code : chaîne", syntax::STRING, CODE_BG, 4.5),
            ("code : commentaire", syntax::COMMENT, CODE_BG, 4.5),
            ("code : nombre", syntax::NUMBER, CODE_BG, 4.5),
            ("code : fonction", syntax::FUNCTION, CODE_BG, 4.5),
            ("code : type", syntax::TYPE, CODE_BG, 4.5),
            ("code : ponctuation", syntax::PUNCTUATION, CODE_BG, 4.5),
        ];
        for (name, fg, bg, min) in cases {
            let c = contrast(fg, bg);
            assert!(c >= min, "{name} : contraste {c:.2} < {min}");
        }
    }
}
