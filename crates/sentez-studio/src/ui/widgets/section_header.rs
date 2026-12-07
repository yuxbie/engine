use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense, Ui, Vec2};

/// A collapsible category bar; returns true when clicked (the caller owns the open state).
pub fn section_header(ui: &mut Ui, label: &str, open: bool) -> bool {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m.properties_row_height + 2.0),
        Sense::click(),
    );
    let fill = if resp.hovered() {
        c.hover_bg
    } else {
        c.panel_dark
    };
    ui.painter().rect_filled(rect, 0.0, rgb(fill));
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.min.x + 10.0, rect.center().y),
            Vec2::splat(12.0),
        ),
        if open {
            "chevron-down"
        } else {
            "chevron-right"
        },
        rgb(c.text_dim),
    );
    ui.painter().text(
        egui::pos2(rect.min.x + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(m.properties_font_size),
        rgb(c.text),
    );
    resp.clicked()
}
