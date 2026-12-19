//! Studio Settings > Rendering. Choices and labels come from `data/config/settings.toml`; values
//! live in [`RenderSettings`] and are written to disk when the dialog closes.

use crate::app::StudioApp;
use crate::config;
use crate::settings::RenderSettings;
use egui::Align2;

impl StudioApp {
    pub fn open_settings(&mut self) {
        self.prefs = crate::studio_settings::Preferences::load();
        self.settings = Some(RenderSettings::load());
    }

    fn close_settings(&mut self) {
        let Some(s) = self.settings.take() else {
            return;
        };
        self.prefs.apply(&mut self.session);
        self.viewport.perf.show = self.prefs.stats;
        self.commands.open = self.prefs.commands;
        if let Err(e) = self.prefs.save() {
            self.session.error(e.to_string())
        }
        if s == self.applied_settings {
            return;
        }
        match s.save() {
            Ok(()) => {
                if s != self.applied_settings {
                    self.session.info(
                        "Render settings saved; quality applies on the next viewport frame, \
                         backend on restart",
                    );
                }
            }
            Err(e) => self
                .session
                .error(format!("Could not save render settings: {e}")),
        }
        self.applied_settings = s.clone();
        self.viewport.apply_render_settings(&s);
    }

    pub fn settings_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut s) = self.settings.clone() else {
            return;
        };
        let labels = config::settings_labels();
        let mut visible = true;
        let mut close = false;
        egui::Window::new("Studio Settings")
            .open(&mut visible)
            .constrain_to(ctx.screen_rect())
            .collapsible(false)
            .resizable(true)
            .vscroll(true)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                if self.prefs.show(ui) {
                    ui.heading("Rendering");
                    ui.add_space(4.0);
                    let mut changed = false;
                    ui.horizontal(|ui| {
                        ui.label(&labels.quality.label);
                        changed |= combo(ui, "quality", &mut s.quality, &labels.quality.choices);
                    });
                    ui.horizontal(|ui| {
                        ui.label(&labels.msaa.label);
                        changed |= combo(ui, "msaa", &mut s.msaa, &labels.msaa.choices);
                    });
                    ui.horizontal(|ui| {
                        ui.label(&labels.shadow_map.label);
                        changed |=
                            combo(ui, "shadow", &mut s.shadow_map, &labels.shadow_map.choices);
                    });
                    ui.horizontal(|ui| {
                        ui.label(&labels.render_scale.label);
                        let step = labels.render_scale.step;
                        changed |= ui
                            .add(
                                egui::Slider::new(
                                    &mut s.render_scale,
                                    labels.render_scale.min..=labels.render_scale.max,
                                )
                                .step_by(step as f64)
                                .show_value(true),
                            )
                            .changed();
                    });
                    changed |= ui
                        .checkbox(&mut s.dynamic_resolution, &labels.dynamic_resolution.label)
                        .changed();
                    changed |= ui.checkbox(&mut s.vsync, &labels.vsync.label).changed();
                    ui.horizontal(|ui| {
                        ui.label(&labels.max_fps.label);
                        let current = s.max_fps.to_string();
                        let choices: Vec<String> = labels
                            .max_fps
                            .choices
                            .iter()
                            .map(|v| v.to_string())
                            .collect();
                        let mut picked = current.clone();
                        if combo(ui, "fps", &mut picked, &choices) {
                            s.max_fps = picked.parse().unwrap_or(0);
                            changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(&labels.backend.label);
                        changed |= combo(ui, "backend", &mut s.backend, &labels.backend.choices);
                    });
                    ui.add_space(6.0);
                    if let Some(a) = &self.viewport.perf.adapter {
                        ui.label(format!("Adapter: {}", a.summary()));
                    }
                    if changed {
                        self.settings = Some(s.clone());
                    }
                }
                ui.add_space(8.0);
                if ui.button("Reset all settings").clicked() {
                    self.prefs = Default::default();
                    self.settings = Some(Default::default());
                }
                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.settings = None;
                    }
                });
            });
        if !visible {
            self.settings = None;
        } else if close {
            self.close_settings();
        }
    }
}

fn combo(ui: &mut egui::Ui, id: &str, value: &mut String, choices: &[String]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(value.clone())
        .show_ui(ui, |ui| {
            for c in choices {
                if ui
                    .selectable_label(value == c, c)
                    .on_hover_text(c)
                    .clicked()
                {
                    *value = c.clone();
                    changed = true;
                }
            }
        });
    changed
}
