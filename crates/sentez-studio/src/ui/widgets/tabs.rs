use crate::config;
use crate::ui::rgb;
use egui::{Align2, Color32, FontId, Rect, Sense, Ui, Vec2};

pub fn ribbon_tabs(ui: &mut Ui, full: Rect, labels: &[String], selected: usize) -> Option<usize> {
    let m = &config::theme().metrics;
    let c = &config::theme().colors;
    let x0 = full.center().x - m.tab_width * labels.len() as f32 / 2.0;
    let y = ui.min_rect().min.y;
    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let rect = Rect::from_min_size(
            egui::pos2(x0 + i as f32 * m.tab_width, y),
            Vec2::new(m.tab_width - 4.0, m.top_row_height),
        );
        let resp = ui.interact(rect, egui::Id::new(("ribbon_tab", i)), Sense::click());
        let active = selected == i;
        let bg = if active {
            rgb(c.active_tab)
        } else if resp.hovered() {
            rgb(c.hover_bg)
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, bg);
        let color = if active {
            rgb(c.text)
        } else {
            rgb(c.text).gamma_multiply(0.75)
        };
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(m.tab_font_size),
            color,
        );
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}
