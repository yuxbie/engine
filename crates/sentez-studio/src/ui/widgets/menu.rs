use super::ActionStateFn;
use crate::config::{self, MenuItem};
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, RichText, Sense, Ui};

const ROW_HEIGHT: f32 = 22.0;
const LABEL_X: f32 = 26.0;
const SHORTCUT_GAP: f32 = 28.0;

#[derive(Clone, Copy)]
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
            egui::vec2(
                sentez_render::ui_data::MENU_GLYPH_X,
                sentez_render::ui_data::MENU_GLYPH_Y,
            ),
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

pub fn menu_bar(ui: &mut Ui, state: ActionStateFn, title: &str) -> Option<String> {
    let mut action = None;
    let c = &config::theme().colors;
    egui::menu::bar(ui, |ui| {
        for menu in &config::menus().menu {
            ui.menu_button(&menu.name, |ui| items(ui, &menu.item, state, &mut action));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(title).color(rgb(c.text_dim)));
        });
    });
    action
}

fn items(ui: &mut Ui, list: &[MenuItem], state: ActionStateFn, out: &mut Option<String>) {
    let label_w = list
        .iter()
        .filter_map(|i| i.label.as_deref())
        .map(|l| text_width(ui, l))
        .fold(0.0, f32::max);
    let shortcut_w = list
        .iter()
        .filter_map(|i| i.shortcut.as_deref())
        .map(|s| text_width(ui, s))
        .fold(0.0, f32::max);
    ui.set_min_width(min_menu_width(label_w, shortcut_w));
    let style = RowStyle {
        label_width: label_w,
    };
    for item in list {
        if item.separator {
            ui.separator();
            continue;
        }
        let label = item.label.as_deref().unwrap_or("");
        if item.dynamic.as_deref() == Some("insertables") {
            ui.menu_button(label, |ui| {
                for ins in config::insertables() {
                    if ui.button(&ins.class).clicked() {
                        *out = Some(format!("insert.{}", ins.class));
                        ui.close_menu();
                    }
                }
            });
        } else if item.action.is_none() {
            if item.sub.is_empty() {
                ui.add_enabled(false, egui::Button::new(label));
            } else {
                ui.menu_button(label, |ui| items(ui, &item.sub, state, out));
            }
        } else if let Some(action) = &item.action {
            let st = state(action);
            let enabled = !item.disabled && st.enabled;
            if menu_row(
                ui,
                label,
                &ui.ctx()
                    .data(|d| {
                        d.get_temp::<std::sync::Arc<crate::shortcuts::Keys>>(egui::Id::new(
                            "shortcut_labels",
                        ))
                    })
                    .and_then(|m| m.get(action).cloned())
                    .or_else(|| item.shortcut.clone())
                    .unwrap_or_default(),
                enabled,
                st.checked,
                &style,
            ) {
                *out = Some(action.clone());
                ui.close_menu();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::min_menu_width;

    #[test]
    fn menu_width_accounts_for_shortcuts_and_studio_minimum() {
        assert!(min_menu_width(100.0, 50.0) >= 233.0);
        assert!(min_menu_width(500.0, 50.0) > 500.0);
    }
}
