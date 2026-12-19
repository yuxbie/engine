use crate::config;
use crate::ui::{icons, rgb};
use egui::{Color32, Rect, Response, Sense, Ui, Vec2};

/// A square Tabler icon button with hover background and tooltip.
pub fn icon_button(ui: &mut Ui, icon: &str, side: f32, tip: &str) -> Response {
    let c = &config::theme().colors;
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, rgb(c.hover_bg));
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(side - 8.0)),
        icon,
        rgb(if resp.hovered() { c.text } else { c.text_dim }),
    );
    resp.on_hover_text(tip)
}

pub fn tinted_icon_button(ui: &mut Ui, icon: &str, color: Color32, enabled: bool) -> Response {
    let m = &config::theme().metrics;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::from(m.top_icon_size), sense);
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 3.0, rgb(config::theme().colors.hover_bg));
    }
    let tint = if enabled {
        color
    } else {
        color.gamma_multiply(0.35)
    };
    icons::paint(
        ui.painter(),
        rect.shrink2(Vec2::new(
            sentez_render::ui_data::ICON_INSET_X,
            sentez_render::ui_data::ICON_INSET_Y,
        )),
        icon,
        tint,
    );
    resp
}
