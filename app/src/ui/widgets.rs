//! Composants du thème : boutons, cartes de note, indicateur d'enregistrement, lignes
//! dégradées. Ils ne lisent leurs couleurs et durées que dans `theme`.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Id, Mesh, Painter, Pos2, Rect, Role,
    Sense, Stroke, StrokeKind, TextWrapMode, Vec2, WidgetInfo, WidgetText,
};
use egui_phosphor::regular as icons;

use super::fonts;
use super::theme::{self, motion, radius};

fn now(ui: &egui::Ui) -> f64 {
    ui.input(|i| i.time)
}

/// Onde de vapeur qui s'élargit et s'efface depuis le point cliqué.
/// À appeler à chaque image pour le widget, avec sa réponse.
fn ripple(ui: &egui::Ui, response: &egui::Response, clip: Rect, rounding: u8) {
    let id = response.id.with("ripple");
    if response.clicked() {
        let origin = response.interact_pointer_pos().unwrap_or(clip.center());
        // Lire l'heure AVANT `data_mut` : le verrou du contexte egui n'est pas réentrant,
        // appeler `ui.input` dans la fermeture bloquerait l'app pour toujours.
        let start = now(ui);
        ui.data_mut(|d| d.insert_temp(id, (start, origin)));
    }
    let Some((start, origin)) = ui.data(|d| d.get_temp::<(f64, Pos2)>(id)) else {
        return;
    };
    let t = ((now(ui) - start) as f32 / motion::SLOW).clamp(0.0, 1.0);
    if t >= 1.0 {
        ui.data_mut(|d| d.remove::<(f64, Pos2)>(id));
        return;
    }
    let max_radius = clip.size().length();
    let radius = max_radius * motion::cubic_out(t);
    let color = theme::ACCENT_BRIGHT.gamma_multiply(0.35 * (1.0 - t));
    let painter = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
    painter.circle_filled(origin, radius, color);
    // Garde les coins arrondis propres : on redessine le bord par-dessus.
    painter.rect_stroke(
        clip,
        CornerRadius::same(rounding),
        Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.6 * (1.0 - t))),
        StrokeKind::Inside,
    );
    ui.ctx().request_repaint();
}

/// Bouton carré de la barre du haut. `label` est une icône Phosphor, ou un texte court
/// (« MD »). Survol : fond teinté et lueur verte ; clic : enfoncement et onde ;
/// actif : pastille lime et icône pleine.
pub fn icon_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(36.0, 28.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let ctx = ui.ctx();
    let hover = ctx.animate_bool_with_time(response.id.with("h"), response.hovered(), motion::FAST);
    let active = ctx.animate_bool_with_time_and_easing(
        response.id.with("s"),
        selected,
        motion::NORMAL,
        motion::back_out,
    );
    let pressed = ctx.animate_bool_with_time(
        response.id.with("p"),
        response.is_pointer_button_down_on(),
        motion::FAST / 2.0,
    );
    // Enfoncement au clic ; la pastille active « gonfle » légèrement en apparaissant.
    let rect = rect.shrink(1.5 * pressed);
    let r = CornerRadius::same(radius::SM + 2);
    let painter = ui.painter();

    if hover > 0.0 || active > 0.0 {
        painter.add(theme::glow(hover.max(active * 0.6)).as_shape(rect, r));
    }
    let base = Color32::TRANSPARENT.lerp_to_gamma(theme::CARD_HOVER, hover);
    painter.rect_filled(rect, r, base);
    if active > 0.0 {
        let pill = Rect::from_center_size(rect.center(), rect.size() * active.min(1.08));
        painter.rect_filled(pill, r, theme::ACCENT.gamma_multiply(active.min(1.0)));
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            r,
            Stroke::new(2.0, theme::ACCENT_BRIGHT),
            StrokeKind::Outside,
        );
    }

    let color = theme::TEXT_DIM
        .lerp_to_gamma(theme::TEXT, hover)
        .lerp_to_gamma(theme::ON_ACCENT, active.min(1.0));
    let font = if label.is_ascii() {
        FontId::new(13.0, fonts::heavy())
    } else if selected {
        FontId::new(17.0, fonts::icons_fill())
    } else {
        FontId::proportional(17.0)
    };
    // L'icône se soulève d'un pixel au survol.
    let pos = rect.center() - Vec2::new(0.0, hover - pressed);
    painter.text(pos, Align2::CENTER_CENTER, label, font, color);

    ripple(ui, &response, rect, radius::SM + 2);
    response
}

/// Carte d'une note dans le panneau. Survol : s'éclaircit, monte et brille ;
/// note ouverte : fond vert et liseré lime à gauche.
pub fn note_card(ui: &mut egui::Ui, title: &str, is_current: bool, height: f32) -> egui::Response {
    let size = Vec2::new(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, title));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let ctx = ui.ctx();
    let hover =
        ctx.animate_bool_with_time(response.id.with("h"), response.hovered(), motion::NORMAL);
    let current = ctx.animate_bool_with_time(response.id.with("c"), is_current, motion::SLOW);
    let pressed = ctx.animate_bool_with_time(
        response.id.with("p"),
        response.is_pointer_button_down_on(),
        motion::FAST / 2.0,
    );
    let rect = rect
        .translate(Vec2::new(0.0, -2.0 * hover + pressed))
        .shrink(1.5 * pressed);
    let r = CornerRadius::same(radius::LG);
    let painter = ui.painter();

    painter.add(theme::glow(hover.max(current * 0.5)).as_shape(rect, r));
    let fill = theme::CARD
        .lerp_to_gamma(theme::CARD_CURRENT, current)
        .lerp_to_gamma(theme::CARD_HOVER, hover * (1.0 - current * 0.6));
    painter.rect_filled(rect, r, fill);
    let border = theme::BORDER.lerp_to_gamma(theme::ACCENT_DEEP, hover.max(current));
    painter.rect_stroke(rect, r, Stroke::new(1.0, border), StrokeKind::Inside);
    if current > 0.0 {
        // Liseré lime qui pousse depuis le centre.
        let h = (rect.height() - 20.0) * current;
        let bar = Rect::from_center_size(
            Pos2::new(rect.left() + 7.0, rect.center().y),
            Vec2::new(4.0, h),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.shrink(1.0),
            r,
            Stroke::new(2.0, theme::ACCENT_BRIGHT),
            StrokeKind::Inside,
        );
    }

    // Titre centré, tronqué avec « … » s'il est trop long.
    let text = WidgetText::from(
        egui::RichText::new(title)
            .font(FontId::new(16.5, fonts::bold()))
            .color(theme::TEXT),
    );
    let galley = text.into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        rect.width() - 32.0,
        egui::TextStyle::Body,
    );
    let pos = Align2::CENTER_CENTER
        .align_size_within_rect(galley.size(), rect)
        .min;
    ui.painter().galley(pos, galley, theme::TEXT);

    ripple(ui, &response, rect, radius::LG);
    response
}

/// Champ de renommage, à la place de la carte d'une note : même taille, liseré vert.
pub fn rename_field(ui: &mut egui::Ui, text: &mut String, height: f32) -> egui::Response {
    let r = CornerRadius::same(radius::LG);
    egui::Frame::new()
        .fill(theme::CARD_HOVER)
        .stroke(Stroke::new(1.5, theme::ACCENT))
        .corner_radius(r)
        .inner_margin(egui::Margin::symmetric(14, 0))
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(ui.available_width(), height));
            ui.centered_and_justified(|ui| {
                ui.add(
                    egui::TextEdit::singleline(text)
                        .frame(egui::Frame::NONE)
                        .font(FontId::new(16.5, fonts::bold()))
                        .text_color(theme::TEXT)
                        .align(Align2::CENTER_CENTER),
                )
            })
            .inner
        })
        .inner
}

/// Croix de suppression d'une note : au survol, une pastille rouge apparaît sous une
/// croix plus épaisse.
/// `failed` : la dernière suppression a échoué, un avertissement remplace la croix.
pub fn delete_button(ui: &mut egui::Ui, failed: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Supprimer la note"));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    let hot = response.hovered() || response.has_focus();
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("h"), hot, motion::FAST);
    let painter = ui.painter();
    if t > 0.0 {
        painter.circle_filled(rect.center(), 13.0 * t, theme::DANGER_BG);
    }
    let color = if failed {
        theme::DANGER
    } else {
        theme::TEXT_FAINT.lerp_to_gamma(theme::DANGER, t)
    };
    let icon = if failed { icons::WARNING } else { icons::X };
    let font = if t > 0.5 && !failed {
        FontId::new(17.0, fonts::icons_fill())
    } else {
        FontId::proportional(17.0)
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, icon, font, color);
    response
}

/// Indicateur d'enregistrement de la barre du haut : un point lime qui pulse tant que
/// la note a des changements, puis une coche qui apparaît et s'efface après ⌘S.
pub fn save_indicator(ui: &mut egui::Ui, dirty: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 28.0), Sense::hover());
    let id = Id::unique("save-indicator");
    let was_dirty = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let time = now(ui);
    if was_dirty && !dirty {
        ui.data_mut(|d| d.insert_temp(id.with("saved"), time));
    }
    ui.data_mut(|d| d.insert_temp(id, dirty));

    let painter = ui.painter();
    if dirty {
        let pulse = 0.5 + 0.5 * (time as f32 * 3.0).sin();
        painter.circle_filled(
            rect.center(),
            6.0 + 2.5 * pulse,
            theme::ACCENT.gamma_multiply(0.18 * pulse),
        );
        painter.circle_filled(rect.center(), 4.0, theme::ACCENT);
        // Pulsation lente : 30 images par seconde suffisent (la note reste souvent non
        // enregistrée longtemps, inutile de redessiner à pleine vitesse).
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(1000 / motion::AMBIENT_FPS));
        return;
    }
    let Some(saved) = ui.data(|d| d.get_temp::<f64>(id.with("saved"))) else {
        return;
    };
    let t = ((time - saved) as f32 / 1.2).clamp(0.0, 1.0);
    if t >= 1.0 {
        return;
    }
    let scale = motion::back_out((t * 4.0).min(1.0));
    let fade = 1.0 - ((t - 0.6) / 0.4).clamp(0.0, 1.0);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        icons::CHECK,
        FontId::new(16.0 * scale.max(0.01), fonts::icons_fill()),
        theme::ACCENT_BRIGHT.gamma_multiply(fade),
    );
    ui.ctx().request_repaint();
}

/// Ligne horizontale dégradée (`stops` : opacités réparties de gauche à droite).
pub fn fade_line(painter: &Painter, rect: Rect, color: Color32, stops: &[f32]) {
    fade_rect(painter, rect, color, stops, false);
}

/// Rectangle dégradé : `stops` sont les opacités réparties de gauche à droite, ou de
/// haut en bas si `vertical`.
pub fn fade_rect(painter: &Painter, rect: Rect, color: Color32, stops: &[f32], vertical: bool) {
    if stops.len() < 2 {
        return;
    }
    let mut mesh = Mesh::default();
    let n = stops.len() - 1;
    for (i, alpha) in stops.iter().enumerate() {
        let f = i as f32 / n as f32;
        let c = color.gamma_multiply(*alpha);
        let (a, b) = if vertical {
            let y = rect.top() + rect.height() * f;
            (Pos2::new(rect.left(), y), Pos2::new(rect.right(), y))
        } else {
            let x = rect.left() + rect.width() * f;
            (Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom()))
        };
        mesh.colored_vertex(a, c);
        mesh.colored_vertex(b, c);
    }
    for i in 0..n as u32 {
        let a = 2 * i;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    painter.add(mesh);
}

/// Progression (0 → 1, adoucie) d'une apparition qui a commencé à `since`,
/// après `delay` secondes. Redemande une image tant qu'elle n'est pas finie.
pub fn appear(ui: &egui::Ui, since: f64, delay: f32, duration: f32) -> f32 {
    let t = ((now(ui) - since) as f32 - delay) / duration;
    if t < 1.0 {
        ui.ctx().request_repaint();
    }
    motion::cubic_out(t.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput};

    use super::*;

    /// Simule un vrai clic sur un bouton de la barre et sur une carte de note.
    /// Régression : un verrou egui pris deux fois dans `ripple` figeait l'app au clic.
    #[test]
    fn click_does_not_freeze() {
        let (done, wait) = mpsc::channel();
        std::thread::spawn(move || {
            let ctx = Context::default();
            ctx.set_fonts(super::super::fonts::definitions());
            // Une image : retourne la place des deux widgets et s'ils ont été cliqués.
            let pass = |events: Vec<Event>| {
                let input = RawInput {
                    events,
                    ..Default::default()
                };
                let mut result = ((Rect::NOTHING, Rect::NOTHING), (0, 0));
                let mut output = ctx.run_ui(input, |ui| {
                    let button = icon_button(ui, icons::FOLDER_OPEN, false);
                    let card = note_card(ui, "Une note", false, 52.0);
                    result = (
                        (button.rect, card.rect),
                        (button.clicked() as u32, card.clicked() as u32),
                    );
                });
                output.textures_delta.clear();
                result
            };
            pass(vec![]);
            let (rects, _) = pass(vec![]);
            let mut clicks = (0, 0);
            for target in [rects.0.center(), rects.1.center()] {
                let press = |pressed| Event::PointerButton {
                    pos: target,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                };
                let events = [
                    vec![Event::PointerMoved(target)],
                    vec![press(true)],
                    vec![press(false)],
                    // Quelques images de plus : l'onde est en cours d'animation.
                    vec![],
                    vec![],
                ];
                for events in events {
                    let (_, (button, card)) = pass(events);
                    clicks.0 += button;
                    clicks.1 += card;
                }
            }
            done.send(clicks).unwrap();
        });
        let clicks = wait
            .recv_timeout(Duration::from_secs(10))
            .expect("l'interface s'est figée pendant un clic");
        assert_eq!(clicks, (1, 1));
    }
}
