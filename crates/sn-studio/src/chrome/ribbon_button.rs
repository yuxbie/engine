use crate::config::{rgb, theme};
use crate::icons;
use egui::{Align2, Color32, FontId, Rect, Sense, Vec2};

/// Studio's ribbon button: a 24-px icon over a small label.
pub fn ribbon_button(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    active: bool,
    enabled: bool,
) -> egui::Response {
    let t = theme();
    let (c, m) = (&t.colors, &t.metrics);
    let font = FontId::proportional(m.ribbon_label_size);
    let text_w = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), font.clone(), rgb(c.text))
            .size()
            .x
    });
    let width = (text_w + 10.0).max(m.ribbon_button_min_width);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, m.ribbon_button_height), sense);
    let p = ui.painter();
    let icon_rect = Rect::from_center_size(
        rect.center() - Vec2::new(0.0, 8.0),
        Vec2::splat(m.ribbon_icon_size),
    );
    if active {
        p.rect_filled(
            icon_rect.expand(5.0),
            4.0,
            rgb(c.active_tab).gamma_multiply(1.5),
        );
    } else if enabled && resp.hovered() {
        p.rect_filled(rect, 4.0, rgb(c.hover_bg));
    }
    let text_color = match (enabled, active) {
        (false, _) => rgb(c.text_dim).gamma_multiply(0.8),
        (true, true) => Color32::WHITE,
        (true, false) => rgb(c.text),
    };
    let tint = t.ribbon_icons.color_of(icon);
    let icon_color = if enabled {
        tint
    } else {
        tint.gamma_multiply(t.ribbon_icons.disabled_fade)
    };
    icons::paint(p, icon_rect, icon, icon_color);
    p.text(
        egui::pos2(rect.center().x, rect.max.y - 7.0),
        Align2::CENTER_CENTER,
        label,
        font,
        text_color,
    );
    resp
}
