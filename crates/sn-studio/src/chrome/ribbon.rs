use super::ribbon_button::ribbon_button;
use crate::config::{insertables, rgb, ribbon, theme, Button};
use crate::state::StudioState;
use egui::{PopupCloseBehavior, Sense, Vec2};

const PLANNED_HINT: &str = "Not in Sentez Engine yet";
const DIVIDER_GAP: f32 = 4.0;
const DROPDOWN_MIN_WIDTH: f32 = 160.0;

fn divider(ui: &mut egui::Ui) {
    ui.add_space(DIVIDER_GAP);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(1.0, theme().metrics.ribbon_divider_height),
        Sense::hover(),
    );
    ui.painter()
        .rect_filled(rect, 0.0, rgb(theme().colors.divider));
    ui.add_space(DIVIDER_GAP);
}

pub fn show(ui: &mut egui::Ui, st: &StudioState, out: &mut Vec<String>) {
    let Some(tab) = ribbon().tabs.get(st.core.ribbon_tab) else {
        return;
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for (i, group) in tab.groups.iter().enumerate() {
            if i > 0 {
                divider(ui);
            }
            for button in group {
                show_button(ui, st, button, out);
            }
        }
    });
}

fn show_button(ui: &mut egui::Ui, st: &StudioState, b: &Button, out: &mut Vec<String>) {
    let enabled = !b.planned && st.enabled(&b.action);
    let active = b.active.as_deref().is_some_and(|key| st.active(key));
    let mut resp = ribbon_button(ui, &b.icon, &b.label, active, enabled);
    if b.planned {
        resp = resp.on_hover_text(PLANNED_HINT);
    }
    match &b.classes {
        Some(classes) => dropdown(ui, &resp, &b.action, classes, out),
        None if enabled && resp.clicked() => out.push(b.action.clone()),
        None => {}
    }
}

fn dropdown(
    ui: &mut egui::Ui,
    anchor: &egui::Response,
    id: &str,
    classes: &[String],
    out: &mut Vec<String>,
) {
    let popup_id = ui.make_persistent_id(("ribbon_dropdown", id));
    if anchor.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }
    egui::popup::popup_below_widget(
        ui,
        popup_id,
        anchor,
        PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(DROPDOWN_MIN_WIDTH);
            for class in classes {
                let insertable = insertables().iter().any(|i| i.class == *class);
                if ui
                    .add_enabled(insertable, egui::Button::new(class.as_str()).frame(false))
                    .clicked()
                {
                    out.push(format!("insert:{class}"));
                }
            }
        },
    );
}
