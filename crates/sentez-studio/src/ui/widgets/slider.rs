use egui::{Id, Rect, Slider, Ui};

#[allow(clippy::too_many_arguments)]
pub fn number_slider(
    ui: &mut Ui,
    _id: Id,
    rect: Rect,
    current: f64,
    min: f64,
    max: f64,
    step: f64,
    mixed: bool,
    enabled: bool,
) -> Option<f64> {
    let mut value = current.clamp(min, max);
    let slider = Slider::new(&mut value, min..=max)
        .step_by(step)
        .show_value(!mixed)
        .text(if mixed { "Mixed" } else { "" });
    let response = ui.add_enabled_ui(enabled, |ui| {
        let width = (rect.width()
            - crate::config::theme().metrics.number_field
            - ui.spacing().item_spacing.x)
            .max(0.);
        ui.spacing_mut().slider_width = width;
        ui.put(rect, slider)
            .on_hover_text("Drag to change; double-click the reset arrow to restore the default")
    });
    response.inner.changed().then_some(value)
}

#[cfg(test)]
mod tests {
    #[test]
    fn slider_configuration_is_ordered() {
        for slider in &crate::config::properties_layout().slider {
            assert!(slider.min < slider.max, "{}", slider.property);
            assert!(slider.step > 0.0, "{}", slider.property);
        }
    }
}
