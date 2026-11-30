use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense, Ui};

const ROW_HEIGHT: f32 = 22.0;
const LABEL_X: f32 = 26.0;
const SHORTCUT_GAP: f32 = 28.0;

pub struct RowStyle {
    pub label_width: f32,
}

pub fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = FontId::proportional(config::theme().metrics.font_size);
    ui.fonts(|f| {
        f.layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
            .size()
            .x
    })
}

pub fn menu_row(
    ui: &mut Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    checked: bool,
    style: &RowStyle,
) -> bool {
    let c = &config::theme().colors;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW_HEIGHT), sense);
    let painter = ui.painter();
    if enabled && resp.hovered() {
        painter.rect_filled(rect, 2.0, rgb(c.hover_bg));
    }
    let color = if enabled {
        rgb(c.text)
    } else {
        rgb(c.text_dim).gamma_multiply(0.8)
    };
    if checked {
        let icon = egui::Rect::from_center_size(
            egui::pos2(rect.min.x + 12.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        );
        icons::paint(painter, icon, "check", color);
    }
    let font = FontId::proportional(config::theme().metrics.font_size);
    painter.text(
        egui::pos2(rect.min.x + LABEL_X, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font.clone(),
        color,
    );
    if !shortcut.is_empty() {
        painter.text(
            egui::pos2(
                rect.min.x + LABEL_X + style.label_width + SHORTCUT_GAP,
                rect.center().y,
            ),
            Align2::LEFT_CENTER,
            shortcut,
            font,
            rgb(c.text_dim),
        );
    }
    enabled && resp.clicked()
}

pub fn min_menu_width(label_width: f32, shortcut_width: f32) -> f32 {
    let m = config::theme().metrics.menu_min_width;
    let shortcut = if shortcut_width > 0.0 {
        SHORTCUT_GAP + shortcut_width
    } else {
        0.0
    };
    m.max(LABEL_X + label_width + shortcut + 14.0)
}
