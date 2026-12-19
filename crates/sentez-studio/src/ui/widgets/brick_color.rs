use super::dropdown;
use crate::config;
use crate::ui::rgb;
use egui::{Id, Rect, Stroke, Ui, Vec2};

pub fn brick_color_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    current: i64,
    mixed: bool,
    enabled: bool,
) -> Option<i64> {
    let palette = &config::property_editors().brick_color;
    let selected = palette.iter().position(|c| c.number == current);
    let names: Vec<String> = palette
        .iter()
        .map(|c| format!("{} — {}", c.number, c.name))
        .collect();
    let shown = if mixed {
        String::new()
    } else {
        selected.map_or_else(|| current.to_string(), |i| names[i].clone())
    };
    let side = rect.height().min(14.0);
    let swatch = Rect::from_min_size(
        egui::pos2(rect.min.x + 4.0, rect.center().y - side / 2.0),
        Vec2::splat(side),
    );
    let color = selected.map_or(rgb(config::theme().colors.panel_alt), |i| {
        rgb(palette[i].rgb)
    });
    ui.painter().rect_filled(swatch, 1.0, color);
    ui.painter().rect_stroke(
        swatch,
        1.0,
        Stroke::new(1.0_f32, rgb(config::theme().colors.divider)),
    );
    let field = Rect::from_min_max(
        rect.min
            + egui::vec2(
                sentez_render::ui_data::BRICK_LABEL_X,
                sentez_render::ui_data::BRICK_LABEL_Y,
            ),
        rect.max,
    );
    dropdown(
        ui,
        id,
        field,
        &shown,
        &names,
        selected.filter(|_| !mixed),
        enabled,
    )
    .map(|index| palette[index].number)
}
