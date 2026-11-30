use super::Panel;
use crate::config;
use crate::session::EditorSession;
use egui::{Color32, RichText};
use sn_luau::LogKind;

#[derive(Default)]
pub struct Output;

impl Panel for Output {
    fn id(&self) -> &'static str {
        "output"
    }
    fn title(&self) -> &'static str {
        "Output"
    }
    fn ui(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let c = &config::theme().colors;
        ui.horizontal(|ui| {
            if ui.small_button("Clear").clicked() {
                s.log.clear();
            }
            ui.label(RichText::new(format!("{} lines", s.log.len())).weak());
        });
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for line in s.log.lines() {
                    let col = match line.kind {
                        LogKind::Print => c.text,
                        LogKind::Info => c.info,
                        LogKind::Warning => c.warning,
                        LogKind::Error => c.error,
                    };
                    ui.label(
                        RichText::new(format!("{:>7.2}  {}", line.time, line.text))
                            .monospace()
                            .color(Color32::from_rgb(col[0], col[1], col[2])),
                    );
                }
            });
    }
}
