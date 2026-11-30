//! Turns `data/ui/theme.toml` into egui visuals and the egui_dock style.

use crate::config::{rgb, theme};
use egui::{epaint::Shadow, style::ScrollStyle, Color32, FontId, Rounding, Stroke, TextStyle};

pub fn apply(ctx: &egui::Context) {
    let (c, m) = (&theme().colors, &theme().metrics);
    let mut v = egui::Visuals::dark();
    v.panel_fill = rgb(c.panel);
    v.window_fill = rgb(c.panel);
    v.extreme_bg_color = rgb(c.panel_dark);
    v.faint_bg_color = rgb(c.faint);
    v.override_text_color = Some(rgb(c.text));
    v.selection.bg_fill = rgb(c.select_bg);
    v.selection.stroke = Stroke::new(1.0, rgb(c.select));
    v.hyperlink_color = rgb(c.accent);
    v.window_rounding = Rounding::same(m.window_rounding);
    v.menu_rounding = Rounding::same(m.window_rounding);
    v.popup_shadow = Shadow::NONE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, rgb(c.divider));
    v.widgets.inactive.bg_fill = rgb(c.panel_alt);
    v.widgets.inactive.weak_bg_fill = rgb(c.panel_alt);
    v.widgets.hovered.weak_bg_fill = rgb(c.hover_bg);
    v.widgets.active.weak_bg_fill = rgb(c.select_bg);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::same(m.widget_rounding);
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(m.item_spacing[0], m.item_spacing[1]);
        s.spacing.button_padding = egui::vec2(m.button_padding[0], m.button_padding[1]);
        s.spacing.scroll = ScrollStyle::solid();
        s.animation_time = 0.0;
        for style in [TextStyle::Body, TextStyle::Button] {
            s.text_styles
                .insert(style, FontId::proportional(m.body_font));
        }
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(m.prop_font));
    });
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let (c, m) = (&theme().colors, &theme().metrics);
    let mut s = egui_dock::Style::from_egui(style);
    s.tab_bar.bg_fill = rgb(c.panel_dark);
    s.tab_bar.hline_color = rgb(c.divider);
    s.tab_bar.height = m.tab_bar_height;
    s.tab_bar.fill_tab_bar = true;
    s.tab.active.bg_fill = rgb(c.panel_dark);
    s.tab.active.text_color = rgb(c.text);
    s.tab.focused.bg_fill = rgb(c.panel_dark);
    s.tab.focused.text_color = rgb(c.text);
    s.tab.inactive.bg_fill = rgb(c.panel_dark);
    s.tab.inactive.text_color = rgb(c.text_dim);
    s.tab.hovered.bg_fill = rgb(c.hover_bg);
    s.tab.tab_body.bg_fill = rgb(c.panel);
    s.tab.tab_body.inner_margin = egui::Margin::same(m.dock_body_margin);
    s.separator.width = m.separator_width;
    s.separator.color_idle = rgb(c.divider);
    s.separator.color_hovered = rgb(c.accent);
    s.separator.color_dragged = rgb(c.select);
    s.overlay.selection_color =
        Color32::from_rgba_unmultiplied(c.accent[0], c.accent[1], c.accent[2], 100);
    s
}
