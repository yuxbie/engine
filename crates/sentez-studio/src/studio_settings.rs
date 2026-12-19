use crate::{gizmo::Snap, session::EditorSession, settings::RenderSettings};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    move_on: bool,
    rotate_on: bool,
    step: f32,
    scale: f32,
    angle: f32,
    pub stats: bool,
    pub commands: bool,
    #[serde(skip)]
    query: String,
}
impl Default for Preferences {
    fn default() -> Self {
        let s = Snap::default();
        Self {
            move_on: s.move_on,
            rotate_on: s.rotate_on,
            step: s.move_step,
            scale: s.scale_step,
            angle: s.rotate_step,
            stats: false,
            commands: false,
            query: String::new(),
        }
    }
}
impl Preferences {
    pub fn load() -> Self {
        RenderSettings::path()
            .and_then(|p| std::fs::read_to_string(p.with_file_name("studio.toml")).ok())
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn apply(&self, s: &mut EditorSession) {
        s.snap = Snap {
            move_on: self.move_on,
            rotate_on: self.rotate_on,
            move_step: self.step,
            scale_step: self.scale,
            rotate_step: self.angle,
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(p) = RenderSettings::path() {
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?
            }
            std::fs::write(
                p.with_file_name("studio.toml"),
                toml::to_string(self).map_err(std::io::Error::other)?,
            )?
        }
        Ok(())
    }
    pub fn show(&mut self, ui: &mut egui::Ui) -> bool {
        ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Search settings"));
        let q = self.query.to_lowercase();
        if "studio command bar".contains(&q) {
            ui.heading(sentez_types::names::Studio);
            ui.checkbox(&mut self.commands, "Show Command Bar at startup");
        }
        if "diagnostics statistics".contains(&q) {
            ui.heading("Diagnostics");
            ui.checkbox(&mut self.stats, "Show viewport statistics");
        }
        if "selection snap move scale rotate".contains(&q) {
            ui.heading(sentez_types::names::Selection);
            ui.checkbox(&mut self.move_on, "Move and scale snap");
            ui.checkbox(&mut self.rotate_on, "Rotate snap");
            for (label, v) in [
                ("Move", &mut self.step),
                (sentez_types::names::Scale, &mut self.scale),
                (sentez_types::names::Rotate, &mut self.angle),
            ] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    ui.add(egui::DragValue::new(v).speed(0.05).range(0.01..=360.));
                });
            }
        }
        "rendering quality msaa shadow resolution scale backend fps vsync".contains(&q)
    }
}
#[test]
fn preference_roundtrip() {
    let p = Preferences {
        step: 2.5,
        ..Default::default()
    };
    let mut s = EditorSession::new();
    toml::from_str::<Preferences>(&toml::to_string(&p).unwrap())
        .unwrap()
        .apply(&mut s);
    assert_eq!(s.snap.move_step, 2.5);
}
