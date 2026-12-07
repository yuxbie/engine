use crate::config;
use crate::session::EditorSession;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense, TextEdit, Ui};
use sentez_luau::LogKind;

const KINDS: [&str; 5] = ["All Messages", "Output", "Info", "Warnings", "Errors"];

#[derive(Default)]
pub struct Output {
    kind: usize,
    filter: String,
}

fn shown(kind: usize, line: LogKind) -> bool {
    match kind {
        1 => line == LogKind::Print,
        2 => line == LogKind::Info,
        3 => line == LogKind::Warning,
        4 => line == LogKind::Error,
        _ => true,
    }
}

impl Output {
    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let c = &config::theme().colors;
        ui.horizontal(|ui| {
            ui.spacing_mut().interact_size.y = 20.0;
            egui::ComboBox::from_id_salt("output_kind")
                .selected_text(KINDS[self.kind])
                .show_ui(ui, |ui| {
                    for (i, k) in KINDS.iter().enumerate() {
                        ui.selectable_value(&mut self.kind, i, *k);
                    }
                });
            egui::ComboBox::from_id_salt("output_context")
                .selected_text("All Contexts")
                .show_ui(ui, |ui| {
                    let _ = ui.selectable_label(true, "All Contexts");
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                icons::paint(ui.painter(), rect.shrink(2.0), "settings", rgb(c.text_dim));
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
                icons::paint(ui.painter(), rect.shrink(2.0), "trash", rgb(c.text_dim));
                if resp.on_hover_text("Clear output").clicked() {
                    s.log.clear();
                }
                ui.add(
                    TextEdit::singleline(&mut self.filter)
                        .hint_text("Filter...")
                        .desired_width(170.0),
                );
            });
        });
        ui.add_space(2.0);
        let needle = self.filter.to_lowercase();
        let font = FontId::monospace(config::theme().metrics.output_font_size);
        let lines: Vec<_> = s
            .log
            .lines()
            .into_iter()
            .filter(|l| shown(self.kind, l.kind))
            .filter(|l| needle.is_empty() || l.text.to_lowercase().contains(&needle))
            .collect();
        let mut open_request: Option<(String, usize)> = None;
        let row_h = ui.fonts(|f| f.row_height(&font)) + 1.0;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show_rows(ui, row_h, lines.len(), |ui, range| {
                for line in &lines[range] {
                    let link = crate::script_links::parse_location(&line.text);
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), row_h),
                        if link.is_some() {
                            Sense::click()
                        } else {
                            Sense::hover()
                        },
                    );
                    if let Some((path, n)) = &link {
                        if resp.hovered() {
                            ui.painter().rect_filled(rect, 0.0, rgb(c.hover_bg));
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            open_request = Some((path.clone(), *n));
                        }
                    }
                    let color = match line.kind {
                        LogKind::Print => c.text,
                        LogKind::Info => c.output_link,
                        LogKind::Warning => c.warn,
                        LogKind::Error => c.error,
                    };
                    let stamp = format!("{:>9.3}", line.time);
                    let painter = ui.painter_at(rect);
                    let stamp_w = ui.fonts(|f| {
                        f.layout_no_wrap(stamp.clone(), font.clone(), egui::Color32::WHITE)
                            .size()
                            .x
                    });
                    painter.text(
                        rect.left_center() + egui::vec2(6.0, 0.0),
                        Align2::LEFT_CENTER,
                        stamp,
                        font.clone(),
                        rgb(c.output_time),
                    );
                    painter.text(
                        rect.left_center() + egui::vec2(16.0 + stamp_w, 0.0),
                        Align2::LEFT_CENTER,
                        &line.text,
                        font.clone(),
                        rgb(color),
                    );
                }
            });
        if let Some((path, line)) = open_request {
            s.open_script_at(&path, line);
        }
    }
}
