use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{icon_button, log_lines};
use egui::{FontId, TextEdit, Ui};
use sentez_luau::{LogContext, LogKind};

const KINDS: [&str; 5] = ["All Messages", "Output", "Info", "Warnings", "Errors"];
const CONTEXTS: [&str; 4] = [
    "All Contexts",
    "Server",
    "Client",
    sentez_types::names::Studio,
];

#[derive(Default)]
pub struct Output {
    kind: usize,
    context: usize,
    filter: String,
    /// Indices into the log of the lines that pass the filters.
    view: Vec<usize>,
    view_key: Option<(u64, usize, usize, String)>,
}

fn context_shown(filter: usize, context: LogContext) -> bool {
    match filter {
        1 => context == LogContext::Server,
        2 => context == LogContext::Client,
        3 => context == LogContext::Studio,
        _ => true,
    }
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
                .selected_text(CONTEXTS[self.context])
                .show_ui(ui, |ui| {
                    for (index, context) in CONTEXTS.iter().enumerate() {
                        ui.selectable_value(&mut self.context, index, *context);
                    }
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, "trash", 18.0, "Clear output").clicked() {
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
        let key = (s.log.generation(), self.kind, self.context, needle);
        if self.view_key.as_ref() != Some(&key) {
            let (kind, context, needle) = (self.kind, self.context, &key.3);
            self.view = s.log.with_lines(|lines| {
                lines
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| shown(kind, l.kind))
                    .filter(|(_, l)| context_shown(context, l.context))
                    .filter(|(_, l)| needle.is_empty() || l.text.to_lowercase().contains(needle))
                    .map(|(i, _)| i)
                    .collect()
            });
            self.view_key = Some(key);
        }
        let mut open_request: Option<(String, usize)> = None;
        let row_h = config::theme().metrics.output_row;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show_rows(ui, row_h, self.view.len(), |ui, range| {
                let shown_lines: Vec<_> = s.log.with_lines(|lines| {
                    self.view[range].iter().map(|&i| lines[i].clone()).collect()
                });
                if let Some(request) = log_lines(ui, &shown_lines, row_h, font.clone()) {
                    open_request = Some(request);
                }
            });
        if let Some((path, line)) = open_request {
            s.open_script_at(&path, line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_and_context_filters_are_independent() {
        assert!(shown(4, LogKind::Error));
        assert!(!shown(4, LogKind::Warning));
        assert!(context_shown(1, LogContext::Server));
        assert!(!context_shown(1, LogContext::Client));
        assert!(context_shown(2, LogContext::Client));
        assert!(context_shown(3, LogContext::Studio));
        assert!(context_shown(0, LogContext::Server));
    }
}
