//! Vapeur jovienne : de larges bandes vertes floues, en diagonale comme sur l'icône,
//! qui ondulent et dérivent lentement derrière toute l'interface.
//!
//! Chaque bande est un maillage (`Mesh`) dont les couleurs de sommet passent du
//! transparent au vert puis au transparent : le GPU interpole, ce qui donne un dégradé
//! doux sans shader. Environ 1 500 sommets en tout, négligeable.

use std::time::Duration;

use eframe::egui::{Color32, Context, LayerId, Mesh, Pos2, Rect, Vec2};

use super::theme::{CLOUD_DARK, CLOUD_LIGHT, CLOUD_MID, motion};

/// Opacité maximale d'une bande (le test de contraste de `theme` s'en sert).
pub const MAX_ALPHA: f32 = 0.16;

struct Band {
    color: Color32,
    alpha: f32,
    /// Position de départ en travers de la diagonale (fraction de la diagonale).
    offset: f32,
    /// Demi-épaisseur, en fraction de la diagonale.
    half_width: f32,
    /// Vitesse de dérive (fraction de la diagonale par seconde).
    speed: f32,
    /// Ondulation : amplitude (fraction), longueur d'onde (fraction), phase.
    wave: f32,
    wavelength: f32,
    phase: f32,
}

const BANDS: [Band; 9] = [
    band(CLOUD_DARK, 0.16, 0.00, 0.16, 0.006, 0.020, 0.9, 0.0),
    band(CLOUD_MID, 0.12, 0.13, 0.07, 0.009, 0.015, 0.6, 1.3),
    band(CLOUD_LIGHT, 0.10, 0.27, 0.05, 0.012, 0.012, 0.5, 2.1),
    band(CLOUD_DARK, 0.14, 0.40, 0.12, 0.007, 0.025, 1.1, 0.7),
    band(CLOUD_MID, 0.11, 0.55, 0.06, 0.010, 0.014, 0.7, 3.4),
    band(CLOUD_LIGHT, 0.08, 0.66, 0.04, 0.014, 0.010, 0.45, 4.2),
    band(CLOUD_DARK, 0.15, 0.78, 0.14, 0.005, 0.022, 1.0, 5.0),
    band(CLOUD_MID, 0.10, 0.90, 0.05, 0.011, 0.016, 0.55, 0.4),
    band(CLOUD_LIGHT, 0.07, 1.02, 0.035, 0.013, 0.011, 0.4, 2.8),
];

#[allow(clippy::too_many_arguments)]
const fn band(
    color: Color32,
    alpha: f32,
    offset: f32,
    half_width: f32,
    speed: f32,
    wave: f32,
    wavelength: f32,
    phase: f32,
) -> Band {
    Band {
        color,
        alpha,
        offset,
        half_width,
        speed,
        wave,
        wavelength,
        phase,
    }
}

/// Profil en travers d'une bande : (position de -1 à 1, opacité relative).
const PROFILE: [(f32, f32); 7] = [
    (-1.0, 0.0),
    (-0.6, 0.25),
    (-0.25, 0.75),
    (0.0, 1.0),
    (0.25, 0.75),
    (0.6, 0.25),
    (1.0, 0.0),
];
/// Découpage dans la longueur (pour l'ondulation).
const SEGMENTS: usize = 28;

/// Dessine la vapeur sous toute l'interface. À appeler au début de chaque image.
pub fn paint(ctx: &Context) {
    let rect = ctx.content_rect();
    let time = if motion::AMBIENT {
        ctx.input(|i| i.time) as f32
    } else {
        0.0
    };
    let mut mesh = Mesh::default();
    for band in &BANDS {
        add_band(&mut mesh, rect, band, time);
    }
    ctx.layer_painter(LayerId::background()).add(mesh);

    // Inutile d'animer une fenêtre en arrière-plan : la vapeur se fige.
    if motion::AMBIENT && ctx.input(|i| i.focused) {
        ctx.request_repaint_after(Duration::from_millis(1000 / motion::AMBIENT_FPS));
    }
}

fn add_band(mesh: &mut Mesh, rect: Rect, band: &Band, time: f32) {
    // Diagonale du bas à gauche vers le haut à droite, comme sur l'icône.
    let along = Vec2::new(1.0, -0.62).normalized();
    let across = along.rot90();
    let diag = rect.size().length();
    let center = rect.center();

    // Dérive continue en travers ; la bande réapparaît de l'autre côté une fois sortie.
    let span = 1.0 + 2.0 * band.half_width;
    let pos = (band.offset + band.speed * time).rem_euclid(span) - span / 2.0;
    let breathing = 1.0 + 0.15 * (time * 0.21 + band.phase).sin();
    let half_width = band.half_width * diag * breathing;
    let alpha = band.alpha.min(MAX_ALPHA);

    let first = mesh.vertices.len() as u32;
    let rows = PROFILE.len() as u32;
    for s in 0..=SEGMENTS {
        let u = (s as f32 / SEGMENTS as f32 - 0.5) * diag * 1.2;
        let wave = band.wave
            * diag
            * (u / (band.wavelength * diag) * std::f32::consts::TAU + time * 0.35 + band.phase)
                .sin();
        let mid: Pos2 = center + along * u + across * (pos * diag + wave);
        for (offset, weight) in PROFILE {
            let color = band.color.gamma_multiply(alpha * weight);
            mesh.colored_vertex(mid + across * (offset * half_width), color);
        }
    }
    for s in 0..SEGMENTS as u32 {
        for r in 0..rows - 1 {
            let a = first + s * rows + r;
            let b = a + rows;
            mesh.add_triangle(a, b, a + 1);
            mesh.add_triangle(a + 1, b, b + 1);
        }
    }
}

/// Opacité de la vapeur à un instant donné : utile pour vérifier qu'elle reste discrète.
#[cfg(test)]
fn max_alpha_used() -> f32 {
    BANDS.iter().map(|b| b.alpha).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::super::theme;
    use super::*;

    #[test]
    fn bands_stay_subtle() {
        assert!(max_alpha_used() <= MAX_ALPHA);
        // Les couleurs de la vapeur viennent bien du thème.
        assert!(
            BANDS.iter().all(
                |b| [theme::CLOUD_LIGHT, theme::CLOUD_MID, theme::CLOUD_DARK].contains(&b.color)
            )
        );
    }
}
