use super::class_row;
use crate::config;
use crate::panels::properties::Candidate;
use egui::{Context, TextEdit};
use sentez_types::InstanceId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceChoice {
    Clear,
    Set(InstanceId),
}

pub fn reference_picker(
    ctx: &Context,
    open: &mut bool,
    expected_class: &str,
    query: &mut String,
    candidates: &[Candidate],
) -> Option<ReferenceChoice> {
    if ctx.input_mut(|i| {
        i.consume_key(
            egui::Modifiers::NONE,
            sentez_render::ui_data::REFERENCE_PICKER_CANCEL,
        )
    }) {
        *open = false;
        return None;
    }
    let mut choice = None;
    egui::Window::new(format!("Select {expected_class}"))
        .open(open)
        .constrain_to(ctx.screen_rect())
        .collapsible(false)
        .resizable(true)
        .default_size([360.0, 420.0])
        .show(ctx, |ui| {
            ui.add(
                TextEdit::singleline(query)
                    .hint_text("Filter by name or class")
                    .desired_width(f32::INFINITY),
            );
            if ui.button("nil (clear reference)").clicked() {
                choice = Some(ReferenceChoice::Clear);
            }
            ui.separator();
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for candidate in candidates {
                        let (icon, color) =
                            config::class_icon(&sentez_reflection::embedded(), &candidate.class);
                        let label = format!("{}  —  {}", candidate.name, candidate.class);
                        if class_row(ui, &label, icon, color).clicked() {
                            choice = Some(ReferenceChoice::Set(candidate.id));
                        }
                    }
                    if candidates.is_empty() {
                        ui.weak("No matching instances");
                    }
                });
        });
    choice
}
