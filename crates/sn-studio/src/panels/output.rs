use super::Panel;
use crate::config::{rgb, theme};
use crate::session::EditorSession;
use egui::{FontId, RichText};
use sn_luau::LogKind;

pub struct Output;

impl Panel for Output {
    fn ui(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let (c, m) = (&theme().colors, &theme().metrics);
        ui.horizontal(|ui| {
            if ui.small_button("Clear").clicked() {
                s.log.clear();
            }
            ui.label(RichText::new(format!("{} lines", s.log.len())).color(rgb(c.text_dim)));
        });
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for line in s.log.lines() {
                    let color = match line.kind {
                        LogKind::Print => c.text,
                        LogKind::Info => c.select,
                        LogKind::Warning => c.warn,
                        LogKind::Error => c.error,
                    };
                    ui.label(
                        RichText::new(format!("{:>7.2}  {}", line.time, line.text))
                            .font(FontId::monospace(m.prop_font))
                            .color(rgb(color)),
                    );
                }
            });
    }
}
