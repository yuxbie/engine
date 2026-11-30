//! Shared row painting for two-column panels (Properties): category bands, name column, value cell.

use crate::config::{rgb, theme};
use crate::icons;
use egui::{Align2, FontId, Pos2, Rect, Stroke, Ui, Vec2};

pub fn row_height() -> f32 {
    theme().metrics.prop_row_height
}

pub fn category_height() -> f32 {
    theme().metrics.prop_category_height
}

fn divider_x(row: Rect) -> f32 {
    row.min.x + (row.width() * theme().metrics.prop_divider).round()
}

pub fn paint_row_frame(ui: &Ui, row: Rect) {
    let band = Stroke::new(1.0, rgb(theme().colors.prop_band));
    let p = ui.painter();
    p.line_segment(
        [
            Pos2::new(row.min.x, row.max.y - 0.5),
            Pos2::new(row.max.x, row.max.y - 0.5),
        ],
        band,
    );
    let x = divider_x(row);
    p.line_segment([Pos2::new(x, row.min.y), Pos2::new(x, row.max.y)], band);
}

pub fn paint_name(ui: &Ui, row: Rect, name: &str, read_only: bool) {
    let (c, m) = (&theme().colors, &theme().metrics);
    let clip = Rect::from_min_max(row.min, Pos2::new(divider_x(row) - 2.0, row.max.y));
    let color = if read_only {
        rgb(c.prop_text).gamma_multiply(0.75)
    } else {
        rgb(c.prop_text)
    };
    ui.painter_at(clip).text(
        Pos2::new(row.min.x + m.prop_indent, row.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(m.prop_font),
        color,
    );
}

pub fn value_rect(row: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(divider_x(row) + 5.0, row.min.y),
        Pos2::new(row.max.x - 4.0, row.max.y - 1.0),
    )
}

pub fn paint_category(ui: &Ui, row: Rect, name: &str, folded: bool) {
    let (c, m) = (&theme().colors, &theme().metrics);
    let p = ui.painter();
    p.rect_filled(row, 0.0, rgb(c.prop_band));
    let caret = if folded {
        "caret-right-filled"
    } else {
        "caret-down-filled"
    };
    icons::paint(
        p,
        Rect::from_center_size(
            Pos2::new(row.min.x + 10.0, row.center().y),
            Vec2::splat(12.0),
        ),
        caret,
        rgb(c.text),
    );
    p.text(
        Pos2::new(row.min.x + m.prop_indent, row.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(m.prop_font),
        rgb(c.text),
    );
}
