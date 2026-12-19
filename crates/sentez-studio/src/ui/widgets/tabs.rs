use crate::config;
use crate::ui::rgb;
use egui::{Align2, Color32, FontId, Rect, Sense, Ui, Vec2};

pub fn ribbon_tabs(ui: &mut Ui, full: Rect, labels: &[String], selected: usize) -> Option<usize> {
    let m = &config::theme().metrics;
    let c = &config::theme().colors;
    let left = ui.next_widget_position().x;
    let (x0, width) = geometry(full, left, labels.len());
    let y = ui.min_rect().min.y;
    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let rect = Rect::from_min_size(
            egui::pos2(x0 + i as f32 * width, y),
            Vec2::new((width - m.tab_gap).max(0.), m.top_row_height),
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
        ui.painter().rect_filled(rect, m.dock_corner, bg);
        let color = if active {
            rgb(c.text)
        } else {
            rgb(c.text).gamma_multiply(m.inactive_alpha)
        };
        ui.painter().with_clip_rect(rect).text(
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
    let plus = Rect::from_min_size(
        egui::pos2(x0 + width * labels.len() as f32 + m.plus_gap, y),
        Vec2::splat(m.top_row_height),
    );
    if plus.right() <= full.right() {
        ui.painter().text(
            plus.center(),
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(m.tab_font_size),
            rgb(c.text_dim),
        );
    }
    clicked
}
fn geometry(rect: Rect, left: f32, count: usize) -> (f32, f32) {
    let m = &config::theme().metrics;
    let n = count.max(1) as f32;
    let room = (rect.right() - left - m.plus_gap - m.top_row_height).max(0.);
    let width = m.tab_width.min(room / n);
    let x = (rect.center().x - (width * n + m.plus_gap + m.top_row_height) / 2.).max(left);
    (x, width)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs_clear_run_controls() {
        for right in [400., 900., 1280.] {
            let (x, w) = geometry(
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(right, 24.)),
                200.,
                6,
            );
            assert!(x >= 200.);
            assert!(x + 6. * w <= right);
        }
    }
}
