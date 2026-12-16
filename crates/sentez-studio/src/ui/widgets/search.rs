use crate::config;
use crate::ui::{icons, rgb};
use egui::{Id, Rect, Response, Sense, Ui, Vec2};

pub fn search_clear(ui: &mut Ui, text_response: &Response, id: Id) -> bool {
    let c = &config::theme().colors;
    let rect = Rect::from_center_size(
        egui::pos2(
            text_response.rect.max.x - 10.0,
            text_response.rect.center().y,
        ),
        Vec2::splat(14.0),
    );
    let click = ui.interact(rect, id, Sense::click());
    icons::paint(
        ui.painter(),
        rect,
        "x",
        rgb(if click.hovered() { c.text } else { c.text_dim }),
    );
    click.on_hover_text("Clear search").clicked()
}
