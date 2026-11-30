use super::menu_row::{menu_row, min_menu_width, text_width, RowStyle};
use super::StateFn;
use crate::config::{self, MenuItem};
use crate::ui::rgb;
use egui::{RichText, Ui};

pub fn menu_bar(ui: &mut Ui, state: StateFn, title: &str) -> Option<String> {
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

fn items(ui: &mut Ui, list: &[MenuItem], state: StateFn, out: &mut Option<String>) {
    let labels = list.iter().filter_map(|i| i.label.as_deref());
    let label_w = labels.map(|l| text_width(ui, l)).fold(0.0, f32::max);
    let shortcuts = list.iter().filter_map(|i| i.shortcut.as_deref());
    let shortcut_w = shortcuts.map(|s| text_width(ui, s)).fold(0.0, f32::max);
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
            let shortcut = item.shortcut.as_deref().unwrap_or("");
            if menu_row(ui, label, shortcut, enabled, st.checked, &style) {
                *out = Some(action.clone());
                ui.close_menu();
            }
        }
    }
}
