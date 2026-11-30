use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, Color32, FontId, Rect, Response, Sense, Ui, Vec2};

pub struct ButtonSpec<'a> {
    pub icon: &'a str,
    pub label: &'a str,
    pub active: bool,
    pub enabled: bool,
    pub dropdown: bool,
}

/// A 24px icon over an 11.5px label, as in Studio's ribbon.
pub fn ribbon_button(ui: &mut Ui, spec: &ButtonSpec) -> Response {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let font = FontId::proportional(m.ribbon_label_size);
    let label_w = ui.fonts(|f| {
        f.layout_no_wrap(spec.label.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    });
    let width = (label_w + 10.0).max(m.ribbon_button_min_width);
    let sense = if spec.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, m.ribbon_button_height), sense);
    let painter = ui.painter();
    let icon_rect = Rect::from_center_size(
        rect.center() - Vec2::new(0.0, 8.0),
        Vec2::splat(m.ribbon_icon_size),
    );
    if spec.active {
        painter.rect_filled(
            icon_rect.expand(5.0),
            4.0,
            rgb(c.active_tab).gamma_multiply(1.5),
        );
    } else if spec.enabled && resp.hovered() {
        painter.rect_filled(rect, 4.0, rgb(c.hover_bg));
    }
    let label_color = if !spec.enabled {
        rgb(c.text_dim).gamma_multiply(0.8)
    } else if spec.active {
        Color32::WHITE
    } else {
        rgb(c.text)
    };
    let tint = rgb(config::ribbon_icon_color(spec.icon));
    let tint = if spec.enabled {
        tint
    } else {
        tint.gamma_multiply(0.55)
    };
    icons::paint(painter, icon_rect, spec.icon, tint);
    if spec.dropdown {
        let arrow =
            Rect::from_min_size(rect.right_top() + Vec2::new(-13.0, 18.0), Vec2::splat(10.0));
        icons::paint(painter, arrow, "chevron-down", rgb(c.text_dim));
    }
    painter.text(
        egui::pos2(rect.center().x, rect.max.y - 7.0),
        Align2::CENTER_CENTER,
        spec.label,
        font,
        label_color,
    );
    resp
}
