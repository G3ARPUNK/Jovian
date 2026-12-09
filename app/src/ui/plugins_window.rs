//! Fenêtre « Plugins » : cocher / décocher les plugins puis recompiler l'app.

use std::collections::BTreeSet;

use eframe::egui::{
    self, Button, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Spinner,
    ViewportBuilder, ViewportCommand, ViewportId,
};

use super::{BAR, BG, TEXT, fonts};
use crate::plugins::{self, BuildStatus, PluginInfo, SharedBuild};

const ERROR: Color32 = Color32::from_rgb(0xe0, 0x80, 0x70);

/// Ce que la fenêtre demande à l'app.
pub enum WindowAction {
    /// La fenêtre a été fermée.
    Close,
    /// L'utilisateur a confirmé : enregistrer la note puis recompiler avec ces plugins.
    Rebuild(Vec<PluginInfo>),
    /// La compilation a réussi : relancer l'app.
    Relaunch,
}

pub struct PluginsWindow {
    available: Vec<PluginInfo>,
    /// Plugins cochés (noms de crate).
    selected: BTreeSet<String>,
    /// Plugins compilés dans ce binaire.
    compiled: BTreeSet<String>,
    build: Option<SharedBuild>,
}

impl PluginsWindow {
    pub fn open() -> Self {
        let compiled: BTreeSet<String> =
            plugins::compiled().iter().map(|s| s.to_string()).collect();
        Self {
            available: plugins::discover(&plugins::repo_dir().join("plugins")),
            selected: compiled.clone(),
            compiled,
            build: None,
        }
    }

    pub fn set_build(&mut self, build: SharedBuild) {
        self.build = Some(build);
    }

    fn status(&self) -> Option<BuildStatus> {
        self.build
            .as_ref()
            .map(|b| b.lock().unwrap().status.clone())
    }

    fn is_building(&self) -> bool {
        self.status() == Some(BuildStatus::Running)
    }

    /// Affiche la fenêtre (native, séparée de la fenêtre principale).
    pub fn show(&mut self, ctx: &egui::Context) -> Option<WindowAction> {
        let builder = ViewportBuilder::default()
            .with_title("Plugins")
            .with_inner_size([460.0, 420.0])
            .with_min_inner_size([360.0, 260.0]);
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("jovian-plugins"),
            builder,
            |ui, _| {
                let mut action = None;
                if ui.ctx().input(|i| i.viewport().close_requested()) {
                    if self.is_building() {
                        // Pas de fermeture pendant la compilation : la relance serait perdue.
                        ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    } else {
                        action = Some(WindowAction::Close);
                    }
                }
                egui::CentralPanel::no_frame()
                    .frame(Frame::new().fill(BG).inner_margin(Margin::same(16)))
                    .show(ui, |ui| {
                        if let Some(a) = self.contents(ui) {
                            action = Some(a);
                        }
                    });
                action
            },
        )
    }

    fn contents(&mut self, ui: &mut egui::Ui) -> Option<WindowAction> {
        let status = self.status();
        let building = status == Some(BuildStatus::Running);
        if status == Some(BuildStatus::Succeeded) {
            return Some(WindowAction::Relaunch);
        }

        ui.label(RichText::new("Plugins").font(egui::FontId::new(24.0, fonts::bold())));
        ui.label(
            RichText::new(
                "Coche les plugins à activer, puis confirme : l'app est recompilée et relancée.",
            )
            .color(TEXT.gamma_multiply(0.7)),
        );
        ui.add_space(10.0);

        // Bas de fenêtre : bouton Confirmer et état de la compilation.
        let mut action = None;
        egui::Panel::bottom("plugins-bottom")
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin {
                top: 10,
                ..Default::default()
            }))
            .show(ui, |ui| {
                self.build_status(ui);
                ui.horizontal(|ui| {
                    let changed = self.selected != self.compiled;
                    let confirm = Button::new(RichText::new("Confirmer").size(15.0))
                        .corner_radius(8.0)
                        .min_size(egui::vec2(110.0, 28.0));
                    if ui.add_enabled(changed && !building, confirm).clicked() {
                        let enabled = self
                            .available
                            .iter()
                            .filter(|p| self.selected.contains(&p.crate_name))
                            .cloned()
                            .collect();
                        action = Some(WindowAction::Rebuild(enabled));
                    }
                    if !changed && !building {
                        ui.label(RichText::new("Aucun changement").weak());
                    }
                });
            });

        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if self.available.is_empty() {
                ui.label(RichText::new("Aucun plugin dans le dossier plugins/.").weak());
            }
            ui.add_enabled_ui(!building, |ui| {
                for p in &self.available {
                    plugin_row(ui, p, &mut self.selected);
                }
            });
        });
        action
    }

    fn build_status(&self, ui: &mut egui::Ui) {
        let Some(build) = &self.build else { return };
        let state = build.lock().unwrap();
        match state.status {
            BuildStatus::Running => {
                ui.horizontal(|ui| {
                    ui.add(Spinner::new());
                    let last = state.log.last().map(|l| l.trim()).unwrap_or("Compilation…");
                    ui.add(egui::Label::new(RichText::new(last).weak()).truncate());
                });
                ui.add_space(6.0);
            }
            BuildStatus::Failed => {
                ui.colored_label(
                    ERROR,
                    "La compilation a échoué. L'app actuelle n'a pas changé.",
                );
                Frame::new()
                    .fill(BAR)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ScrollArea::vertical()
                            .max_height(140.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(state.log.join("\n")).monospace().size(11.0),
                                );
                            });
                    });
                ui.add_space(6.0);
            }
            BuildStatus::Succeeded => {}
        }
    }
}

fn plugin_row(ui: &mut egui::Ui, p: &PluginInfo, selected: &mut BTreeSet<String>) {
    Frame::new()
        .fill(BAR)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut checked = selected.contains(&p.crate_name);
            let title = RichText::new(&p.display_name).font(egui::FontId::new(17.0, fonts::bold()));
            if ui.checkbox(&mut checked, title).changed() {
                if checked {
                    selected.insert(p.crate_name.clone());
                } else {
                    selected.remove(&p.crate_name);
                }
            }
            if !p.description.is_empty() {
                ui.indent(&p.crate_name, |ui| {
                    ui.label(RichText::new(&p.description).color(TEXT.gamma_multiply(0.7)));
                });
            }
        });
    ui.add_space(6.0);
}
