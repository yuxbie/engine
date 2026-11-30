use crate::config;
use crate::ui::rgb;
use egui::{CursorIcon, Id, Rect, Sense, Stroke, Ui};

/// Draws the divider between name and value columns across `area` and lets it be dragged.
/// `fraction` is the share of the width the name column takes.
pub fn column_splitter(ui: &mut Ui, id: Id, area: Rect, fraction: &mut f32) {
    let c = &config::theme().colors;
    let x = area.min.x + area.width() * *fraction;
    let zone = Rect::from_x_y_ranges((x - 3.0)..=(x + 3.0), area.y_range());
    let resp = ui.interact(zone, id, Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() {
            *fraction = ((p.x - area.min.x) / area.width()).clamp(0.2, 0.8);
        }
    }
    let color = if resp.hovered() || resp.dragged() {
        c.select
    } else {
        c.divider
    };
    ui.painter().line_segment(
        [egui::pos2(x, area.min.y), egui::pos2(x, area.max.y)],
        Stroke::new(1.0_f32, rgb(color)),
    );
}
