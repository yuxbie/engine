use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, Color32, FontId, Rect, Response, Sense, Ui, Vec2};
use sentez_types::InstanceId;

pub struct TreeRowSpec<'a> {
    pub id: InstanceId,
    pub label: &'a str,
    pub icon: &'a str,
    pub icon_color: [u8; 3],
    pub depth: usize,
    pub has_children: bool,
    pub open: bool,
    pub selected: bool,
    pub dragging: bool,
    pub renaming: bool,
}

pub struct TreeRowResponse {
    pub rect: Rect,
    pub response: Response,
    pub arrow: Rect,
    pub text_x: f32,
    pub insert: Option<Response>,
    pub insert_position: egui::Pos2,
}

pub fn tree_row(ui: &mut Ui, spec: &TreeRowSpec) -> TreeRowResponse {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), m.explorer_row_height),
        Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);
    if spec.selected {
        painter.rect_filled(rect, 0.0, rgb(c.select_bg));
    } else if response.hovered() && !spec.dragging {
        painter.rect_filled(rect, 0.0, rgb(c.hover_bg));
    }
    let x = rect.min.x + 4.0 + spec.depth as f32 * config::explorer().indent;
    let arrow = Rect::from_min_size(
        egui::pos2(x, rect.min.y),
        Vec2::new(sentez_render::ui_data::TREE_EXPANDER_X, rect.height()),
    );
    if spec.has_children {
        icons::paint(
            &painter,
            arrow.shrink(2.0),
            if spec.open {
                "chevron-down"
            } else {
                "chevron-right"
            },
            rgb(c.text_dim),
        );
    }
    let icon_rect = Rect::from_center_size(
        egui::pos2(x + 14.0 + m.explorer_icon_size / 2.0, rect.center().y),
        Vec2::splat(m.explorer_icon_size),
    );
    icons::paint(&painter, icon_rect, spec.icon, rgb(spec.icon_color));
    let text_x = icon_rect.max.x + 4.0;
    let font = FontId::proportional(m.explorer_font_size);
    if !spec.renaming {
        painter.text(
            egui::pos2(text_x, rect.center().y),
            Align2::LEFT_CENTER,
            spec.label,
            font.clone(),
            rgb(c.text),
        );
    }
    let name_w = ui.fonts(|f| {
        f.layout_no_wrap(spec.label.to_owned(), font, Color32::WHITE)
            .size()
            .x
    });
    let plus_x = (text_x + name_w + 14.0).min(rect.max.x - 10.0);
    let plus = Rect::from_center_size(egui::pos2(plus_x, rect.center().y), Vec2::splat(16.0));
    let hot = ui.rect_contains_pointer(rect) && !spec.dragging && !spec.renaming;
    let insert = hot.then(|| {
        ui.interact(
            plus,
            egui::Id::new(("explorer_plus", spec.id)),
            Sense::click(),
        )
    });
    if let Some(r) = &insert {
        if r.hovered() {
            painter.rect_filled(plus.expand(1.0), 3.0, rgb(c.panel_alt));
        }
        icons::paint(
            &painter,
            plus.shrink(1.0),
            "plus",
            rgb(if r.hovered() { c.text } else { c.text_dim }),
        );
    }
    TreeRowResponse {
        rect,
        response,
        arrow,
        text_x,
        insert,
        insert_position: plus.left_bottom(),
    }
}
