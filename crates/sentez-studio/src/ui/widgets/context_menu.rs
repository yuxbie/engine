use super::{menu_row, text_width, RowStyle};
use egui::Ui;

pub fn context_menu_entry(ui: &mut Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    let style = RowStyle {
        label_width: text_width(ui, label),
    };
    let clicked = menu_row(ui, label, shortcut, enabled, false, &style);
    if clicked {
        ui.close_menu();
    }
    clicked
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockTabAction {
    Dock,
    Float,
    Close,
}

pub fn dock_tab_context(ui: &mut Ui, floating: bool, closeable: bool) -> Option<DockTabAction> {
    ui.set_min_width(160.0);
    let mut action = None;
    if floating {
        if context_menu_entry(ui, "Dock", "", true) {
            action = Some(DockTabAction::Dock);
        }
    } else if closeable && context_menu_entry(ui, "Float", "", true) {
        action = Some(DockTabAction::Float);
    }
    if closeable && context_menu_entry(ui, "Close", "", true) {
        action = Some(DockTabAction::Close);
    }
    action
}
