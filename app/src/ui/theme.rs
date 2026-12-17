//! "Jovian Haze" theme: a green gas planet, like the app icon.
//! Green-black backgrounds, lime vapour bands drifting behind the interface
//! (`vapeur.rs`), lime accent, rounded shapes and green glows on hover.
//!
//! **All** visual values (colors, radii, shadows, durations) live here:
//! other files must not hard-code any color.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Vec2,
    style::{Selection, TextCursorStyle},
};

use super::fonts;

// ---------------------------------------------------------------------------
// Colors (taken from the icon: lime bands #78AC00, olive #5A8A00, shadow #2C4A00)

/// Window background, behind the vapour.
pub const VOID: Color32 = Color32::from_rgb(0x08, 0x0d, 0x05);
/// Top bar: slightly transparent, so the vapour shows through.
pub const BAR: Color32 = Color32::from_rgba_unmultiplied_const(0x0e, 0x16, 0x09, 0xd8);
/// Notes panel (tinted glass, the vapour passes behind).
pub const PANEL: Color32 = Color32::from_rgba_unmultiplied_const(0x10, 0x19, 0x0a, 0xe0);
/// Cards (notes, menus, code blocks).
pub const CARD: Color32 = Color32::from_rgb(0x17, 0x24, 0x10);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0x21, 0x34, 0x16);
/// Currently open note.
pub const CARD_CURRENT: Color32 = Color32::from_rgb(0x2b, 0x45, 0x13);
pub const BORDER: Color32 = Color32::from_rgb(0x26, 0x3a, 0x18);

pub const TEXT: Color32 = Color32::from_rgb(0xe6, 0xf0, 0xd6);
/// Secondary text (quotes, discreet labels).
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9d, 0xb3, 0x8a);
/// Hint text ("# Nouvelle note"), icons at rest.
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x74, 0x8a, 0x64);

/// Lime accent (active button, bullets, cursor).
pub const ACCENT: Color32 = Color32::from_rgb(0x8c, 0xc2, 0x1a);
/// Light accent (large headings, strong hovers).
pub const ACCENT_BRIGHT: Color32 = Color32::from_rgb(0xb4, 0xe4, 0x4a);
/// Dark accent (quote bars, separators).
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(0x4e, 0x7a, 0x0a);
/// Text and icons placed on the accent.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0b, 0x12, 0x05);

/// Vapour band colors.
pub const CLOUD_LIGHT: Color32 = Color32::from_rgb(0x78, 0xac, 0x00);
pub const CLOUD_MID: Color32 = Color32::from_rgb(0x5a, 0x8a, 0x00);
pub const CLOUD_DARK: Color32 = Color32::from_rgb(0x2c, 0x4a, 0x00);

/// Links: jade green, to set them apart from the accent.
pub const LINK: Color32 = Color32::from_rgb(0x7f, 0xd8, 0xb4);
pub const CODE_BG: Color32 = Color32::from_rgb(0x0f, 0x17, 0x0a);
pub const CODE_TEXT: Color32 = Color32::from_rgb(0xc5, 0xe3, 0x9a);
pub const DANGER: Color32 = Color32::from_rgb(0xf0, 0x7a, 0x62);
pub const DANGER_BG: Color32 = Color32::from_rgb(0x2c, 0x14, 0x0e);
/// Lines added by Jovian (`ACCENT_BRIGHT` text); removed lines are
/// `DANGER` on `DANGER_BG`.
pub const ADDED_BG: Color32 = Color32::from_rgb(0x1a, 0x2e, 0x0a);
/// Veil laid over the window (file dragged onto it, confirmation window).
pub const VEIL: Color32 = Color32::from_rgba_unmultiplied_const(0x08, 0x0d, 0x05, 0xc8);
/// ⌘F search: every match, and the current one (brighter).
pub const FIND_MATCH: Color32 = Color32::from_rgb(0x2c, 0x4a, 0x12);
pub const FIND_CURRENT: Color32 = Color32::from_rgb(0x46, 0x70, 0x0a);
pub const SELECTION: Color32 = Color32::from_rgba_unmultiplied_const(0x8c, 0xc2, 0x1a, 0x5a);
/// Ask Jovian call screen: green tint over Jovian's picture, scan lines, and the
/// darkened edges.
pub const SCREEN_TINT: Color32 = Color32::from_rgb(190, 255, 175);
pub const SCAN_LINE: Color32 = Color32::from_black_alpha(45);
pub const VIGNETTE: Color32 = Color32::BLACK;

/// Code block highlighting (`ui/syntax.rs`), on `CODE_BG`. Text without
/// a category stays `CODE_TEXT`.
pub mod syntax {
    use super::Color32;

    /// `fn`, `if`, `return`, `import`…
    pub const KEYWORD: Color32 = super::ACCENT_BRIGHT;
    /// Strings: jade, like links.
    pub const STRING: Color32 = super::LINK;
    /// Comments: discreet.
    pub const COMMENT: Color32 = super::TEXT_FAINT;
    /// Numbers and constants (`true`, `None`…): soft amber.
    pub const NUMBER: Color32 = Color32::from_rgb(0xe3, 0xc0, 0x6e);
    /// Function names: pale lime.
    pub const FUNCTION: Color32 = Color32::from_rgb(0xd4, 0xf0, 0x9c);
    /// Types, classes, attributes and tags: blue-green.
    pub const TYPE: Color32 = Color32::from_rgb(0x7c, 0xc8, 0xd8);
    /// Operators and punctuation.
    pub const PUNCTUATION: Color32 = super::TEXT_DIM;
}

// ---------------------------------------------------------------------------
// Shapes

pub mod radius {
    pub const SM: u8 = 8;
    pub const MD: u8 = 12;
    pub const LG: u8 = 16;
    pub const XL: u8 = 22;
}

/// Drop shadow of panels and menus.
pub const SHADOW_FLOAT: Shadow = Shadow {
    offset: [0, 10],
    blur: 28,
    spread: 0,
    color: Color32::from_black_alpha(150),
};

/// Green glow (hover, active element). `strength` from 0 to 1.
pub fn glow(strength: f32) -> Shadow {
    Shadow {
        offset: [0, 0],
        blur: 18,
        spread: 1,
        color: ACCENT.gamma_multiply(0.45 * strength.clamp(0.0, 1.0)),
    }
}

// ---------------------------------------------------------------------------
// Motion

pub mod motion {
    /// Animated vapour in the background. Set to `false` if the app uses too much or lags.
    pub const AMBIENT: bool = true;
    /// Vapour frames per second (slow: no need for more).
    pub const AMBIENT_FPS: u64 = 30;
    /// Delay between two frames of an ambient animation (vapour, call screen…).
    pub const AMBIENT_FRAME: std::time::Duration =
        std::time::Duration::from_millis(1000 / AMBIENT_FPS);
    /// Durations, in seconds.
    pub const FAST: f32 = 0.12;
    pub const NORMAL: f32 = 0.22;
    pub const SLOW: f32 = 0.4;
    /// Delay between the entrance of two note cards.
    pub const STAGGER: f32 = 0.04;
    /// Mouse selection near the top or bottom of the editor: the page scrolls.
    /// Sensitive zone (px from the edge) and maximum speed (px per second).
    pub const EDGE_SCROLL_ZONE: f32 = 40.0;
    pub const EDGE_SCROLL_SPEED: f32 = 1400.0;

    pub use eframe::egui::emath::easing::{back_out, cubic_out};
}

// ---------------------------------------------------------------------------
// Typography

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

/// Applies the theme to every egui widget (buttons, menus, fields, selection…).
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
        // "Ghost" buttons: invisible at rest, tinted on hover.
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

    /// Color `top` (possibly transparent) laid over `bottom` (opaque).
    fn over(top: Color32, bottom: Color32) -> Color32 {
        let a = top.a() as f32 / 255.0;
        let [r, g, b, _] = top.to_srgba_unmultiplied();
        let mix = |t: u8, u: u8| (t as f32 * a + u as f32 * (1.0 - a)).round() as u8;
        Color32::from_rgb(mix(r, bottom.r()), mix(g, bottom.g()), mix(b, bottom.b()))
    }

    /// WCAG 2.x relative luminance.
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

    /// Lightest possible background under the text: two vapour bands at maximum.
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
            ("recherche : résultat", TEXT, FIND_MATCH, 7.0),
            ("recherche : résultat courant", TEXT, FIND_CURRENT, 4.5),
            ("texte / note ouverte", TEXT, CARD_CURRENT, 4.5),
            ("texte secondaire / panneau", TEXT_DIM, over(PANEL, bg), 4.5),
            ("icône / accent", ON_ACCENT, ACCENT, 4.5),
            ("accent / barre", ACCENT, over(BAR, bg), 4.5),
            ("glisser un fichier", ACCENT_BRIGHT, over(VEIL, bg), 4.5),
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
