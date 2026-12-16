use super::property_text;
use crate::config;
use crate::ui::rgb;
use egui::{Id, PopupCloseBehavior, Rect, Sense, Ui};

pub fn bitset_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    names: &[&str],
    bits: u8,
    mixed: bool,
    enabled: bool,
) -> Option<u8> {
    let summary = if mixed {
        String::new()
    } else {
        let selected: Vec<&str> = names
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .map(|(_, name)| *name)
            .collect();
        if selected.is_empty() {
            "None".to_owned()
        } else {
            selected.join(", ")
        }
    };
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    property_text(
        ui,
        rect,
        &summary,
        rgb(if enabled {
            config::theme().colors.text
        } else {
            config::theme().colors.text_dim
        }),
    );
    let popup = id.with("bits");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let mut next = bits;
    let mut changed = false;
    egui::popup::popup_below_widget(
        ui,
        popup,
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(170.0);
            for (index, name) in names.iter().enumerate() {
                let mut on = next & (1 << index) != 0;
                if ui.checkbox(&mut on, *name).changed() {
                    next = if on {
                        next | (1 << index)
                    } else {
                        next & !(1 << index)
                    };
                    changed = true;
                }
            }
        },
    );
    changed.then_some(next)
}
