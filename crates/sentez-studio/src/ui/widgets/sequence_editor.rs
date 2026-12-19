use super::{property_text, swatch_picker};
use crate::config;
use crate::ui::rgb;
use egui::{DragValue, Id, PopupCloseBehavior, Rect, Sense, Ui};
use sentez_types::{ColorSequence, ColorSequenceKeypoint, NumberSequence, NumberSequenceKeypoint};

fn largest_gap(times: impl Iterator<Item = f32>) -> (usize, f32) {
    let times: Vec<f32> = times.collect();
    let mut best = (0, 0.5);
    let mut width = -1.0;
    for pair in times.windows(2) {
        if pair[1] - pair[0] > width {
            width = pair[1] - pair[0];
            best = (0, (pair[0] + pair[1]) / 2.0);
        }
    }
    best.1 = best.1.clamp(0.0, 1.0);
    best
}

fn response(ui: &mut Ui, id: Id, rect: Rect, summary: &str, enabled: bool) -> egui::Response {
    let response = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    property_text(
        ui,
        rect,
        summary,
        rgb(if enabled {
            config::theme().colors.text
        } else {
            config::theme().colors.text_dim
        }),
    );
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id.with("popup")));
    }
    response
}

pub fn number_sequence_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    sequence: &NumberSequence,
    enabled: bool,
) -> Option<NumberSequence> {
    let response = response(
        ui,
        id,
        rect,
        &format!("{} keypoints", sequence.keypoints.len()),
        enabled,
    );
    let mut edited = sequence.clone();
    let mut changed = false;
    let mut remove = None;
    let mut insert = false;
    egui::popup::popup_below_widget(
        ui,
        id.with("popup"),
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(390.0);
            ui.label("Time / Value / Envelope");
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    for index in 0..edited.keypoints.len() {
                        ui.horizontal(|ui| {
                            let interior = index > 0 && index + 1 < edited.keypoints.len();
                            let point = &mut edited.keypoints[index];
                            if !interior {
                                point.time = if index == 0 { 0.0 } else { 1.0 };
                            }
                            changed |= ui
                                .add_enabled(
                                    interior,
                                    DragValue::new(&mut point.time)
                                        .speed(0.005)
                                        .range(0.0..=1.0)
                                        .prefix("t "),
                                )
                                .changed();
                            changed |= ui
                                .add(DragValue::new(&mut point.value).speed(0.01).prefix("v "))
                                .changed();
                            changed |= ui
                                .add(
                                    DragValue::new(&mut point.envelope)
                                        .speed(0.01)
                                        .range(0.0..=f32::MAX)
                                        .prefix("e "),
                                )
                                .changed();
                            if interior && ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });
                    }
                });
            if edited.keypoints.len() < 20 && ui.button("Add keypoint at largest gap").clicked() {
                insert = true;
            }
        },
    );
    if let Some(index) = remove {
        edited.keypoints.remove(index);
        changed = true;
    }
    if insert {
        let (_, time) = largest_gap(edited.keypoints.iter().map(|p| p.time));
        let left = edited
            .keypoints
            .partition_point(|p| p.time < time)
            .saturating_sub(1)
            .min(edited.keypoints.len() - 2);
        let a = edited.keypoints[left];
        let b = edited.keypoints[left + 1];
        let alpha = (time - a.time) / (b.time - a.time).max(f32::EPSILON);
        edited.keypoints.insert(
            left + 1,
            NumberSequenceKeypoint {
                time,
                value: a.value + (b.value - a.value) * alpha,
                envelope: a.envelope + (b.envelope - a.envelope) * alpha,
            },
        );
        changed = true;
    }
    changed.then(|| edited.normalized())
}

pub fn color_sequence_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    sequence: &ColorSequence,
    enabled: bool,
) -> Option<ColorSequence> {
    let response = response(
        ui,
        id,
        rect,
        &format!("{} keypoints", sequence.keypoints.len()),
        enabled,
    );
    let mut edited = sequence.clone();
    let mut changed = false;
    let mut remove = None;
    let mut insert = false;
    egui::popup::popup_below_widget(
        ui,
        id.with("popup"),
        &response,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(310.0);
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    for index in 0..edited.keypoints.len() {
                        ui.horizontal(|ui| {
                            let interior = index > 0 && index + 1 < edited.keypoints.len();
                            let point = &mut edited.keypoints[index];
                            if !interior {
                                point.time = if index == 0 { 0.0 } else { 1.0 };
                            }
                            changed |= ui
                                .add_enabled(
                                    interior,
                                    DragValue::new(&mut point.time)
                                        .speed(0.005)
                                        .range(0.0..=1.0),
                                )
                                .changed();
                            let swatch = Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(
                                    sentez_render::ui_data::SEQUENCE_STRIP_X,
                                    sentez_render::ui_data::SEQUENCE_STRIP_Y,
                                ),
                            );
                            ui.allocate_rect(swatch, Sense::hover());
                            if let Some(color) = swatch_picker(
                                ui,
                                id.with(("color", index)),
                                swatch,
                                Some([point.color.r, point.color.g, point.color.b]),
                                enabled,
                            ) {
                                point.color =
                                    sentez_types::Color3::new(color[0], color[1], color[2]);
                                changed = true;
                            }
                            if interior && ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });
                    }
                });
            if edited.keypoints.len() < 20 && ui.button("Add keypoint at largest gap").clicked() {
                insert = true;
            }
        },
    );
    if let Some(index) = remove {
        edited.keypoints.remove(index);
        changed = true;
    }
    if insert {
        let (_, time) = largest_gap(edited.keypoints.iter().map(|p| p.time));
        let left = edited
            .keypoints
            .partition_point(|p| p.time < time)
            .saturating_sub(1)
            .min(edited.keypoints.len() - 2);
        let a = edited.keypoints[left];
        let b = edited.keypoints[left + 1];
        let alpha = (time - a.time) / (b.time - a.time).max(f32::EPSILON);
        edited.keypoints.insert(
            left + 1,
            ColorSequenceKeypoint {
                time,
                color: a.color.lerp(b.color, alpha),
            },
        );
        changed = true;
    }
    changed.then(|| edited.normalized())
}

#[cfg(test)]
mod tests {
    use super::largest_gap;

    #[test]
    fn insertion_targets_the_widest_interval() {
        assert_eq!(largest_gap([0.0, 0.1, 0.9, 1.0].into_iter()).1, 0.5);
    }
}
