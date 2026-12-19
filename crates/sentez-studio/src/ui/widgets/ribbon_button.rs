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

pub fn ribbon_button(ui: &mut Ui, spec: &ButtonSpec) -> Response {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let font = FontId::proportional(m.ribbon_label_size);
    let label_w = ui.fonts(|f| {
        f.layout_no_wrap(spec.label.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
    });
    let width = (label_w + m.ribbon_pad).max(if spec.dropdown {
        m.ribbon_dropdown_width
    } else {
        m.ribbon_button_min_width
    });
    let sense = if spec.enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, m.ribbon_button_height), sense);
    let painter = ui.painter();
    let icon_rect = Rect::from_center_size(
        rect.center()
            - Vec2::new(
                if spec.dropdown { m.dropdown_shift } else { 0. },
                m.ribbon_lift,
            ),
        Vec2::splat(m.ribbon_icon_size),
    );
    if spec.active {
        painter.rect_filled(
            icon_rect.expand(if spec.dropdown {
                m.dropdown_border
            } else {
                m.tool_border
            }),
            m.dock_corner,
            rgb(c.active_tab).gamma_multiply(m.active_gain),
        );
    } else if spec.enabled && resp.hovered() {
        painter.rect_filled(rect, m.dock_corner, rgb(c.hover_bg));
    }
    let label_color = if !spec.enabled {
        rgb(c.text_dim).gamma_multiply(m.label_dim)
    } else if spec.active {
        Color32::WHITE
    } else {
        rgb(c.text)
    };
    let mut tint = rgb(config::ribbon_icon_color(spec.icon));
    if !spec.enabled {
        tint = tint.gamma_multiply(m.icon_dim);
    }
    icons::paint(painter, icon_rect, spec.icon, tint);
    if spec.dropdown {
        let arrow = Rect::from_min_size(
            rect.right_top()
                + Vec2::new(
                    sentez_render::ui_data::RIBBON_BADGE_X,
                    sentez_render::ui_data::RIBBON_BADGE_Y,
                ),
            Vec2::splat(10.0),
        );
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
