use crate::config;
use crate::ui::rgb;
use egui::{Align2, FontId, Sense, Ui};
use sentez_luau::{LogContext, LogKind, LogLine};

pub fn log_lines(
    ui: &mut Ui,
    lines: &[LogLine],
    row_h: f32,
    font: FontId,
) -> Option<(String, usize)> {
    let c = &config::theme().colors;
    let mut open_request = None;
    for line in lines {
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
            rect.left_center()
                + egui::vec2(
                    sentez_render::ui_data::LOG_ICON_X,
                    sentez_render::ui_data::LOG_ICON_Y,
                ),
            Align2::LEFT_CENTER,
            stamp,
            font.clone(),
            rgb(c.output_time),
        );
        let context = match line.context {
            LogContext::Server => "Server",
            LogContext::Client => "Client",
            LogContext::Studio => sentez_types::names::Studio,
        };
        painter.text(
            rect.left_center()
                + egui::vec2(
                    sentez_render::ui_data::LOG_TIMESTAMP_X + stamp_w,
                    sentez_render::ui_data::LOG_TIMESTAMP_Y,
                ),
            Align2::LEFT_CENTER,
            format!("{context:<7} {}", line.text),
            font.clone(),
            rgb(color),
        );
    }
    open_request
}
