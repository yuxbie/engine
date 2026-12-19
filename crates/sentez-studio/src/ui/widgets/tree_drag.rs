use crate::config;
use crate::ui::rgb;
use egui::{Align2, FontId, Id, LayerId, Order, Rect, Stroke, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Above,
    Into,
    Below,
}

/// Top and bottom edges of a row mean "next to it", the middle means "into it".
pub fn zone(rect: Rect, y: f32) -> Zone {
    let edge = rect.height() * config::explorer().drop_edge_fraction;
    if y < rect.min.y + edge {
        Zone::Above
    } else if y > rect.max.y - edge {
        Zone::Below
    } else {
        Zone::Into
    }
}

pub fn drop_marker(ui: &mut Ui, rect: Rect, zone: Zone) {
    let accent = rgb(config::theme().colors.accent);
    let painter = ui.painter();
    match zone {
        Zone::Into => painter.rect_stroke(rect.shrink(0.5), 2.0, Stroke::new(1.5_f32, accent)),
        Zone::Above => painter.hline(rect.x_range(), rect.min.y, Stroke::new(2.0_f32, accent)),
        Zone::Below => painter.hline(rect.x_range(), rect.max.y, Stroke::new(2.0_f32, accent)),
    };
}

pub fn drag_label(ui: &Ui, position: egui::Pos2, label: &str, valid: bool) {
    let c = &config::theme().colors;
    let layer = LayerId::new(Order::Tooltip, Id::new("explorer_drag_label"));
    ui.ctx().layer_painter(layer).text(
        position
            + egui::vec2(
                sentez_render::ui_data::TREE_DRAG_OFFSET_X,
                sentez_render::ui_data::TREE_DRAG_OFFSET_Y,
            ),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(config::theme().metrics.explorer_font_size),
        rgb(if valid { c.text } else { c.text_dim }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn row_is_split_into_three_zones() {
        let rect = Rect::from_min_max(pos2(0.0, 100.0), pos2(200.0, 120.0));
        assert_eq!(zone(rect, 101.0), Zone::Above);
        assert_eq!(zone(rect, 110.0), Zone::Into);
        assert_eq!(zone(rect, 119.0), Zone::Below);
    }
}
