use super::StateFn;
use crate::config;
use crate::ui::rgb;
use crate::ui::widgets::{ribbon_tabs, tinted_icon_button};
use crate::ui_state::UiState;
use egui::{Ui, Vec2};

/// Run-type selector, Play / Pause / Stop, and the centred ribbon tabs.
pub fn top_row(ui: &mut Ui, ui_state: &mut UiState, state: StateFn) -> Option<String> {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let rb = config::ribbon();
    let mut action = None;
    let full = ui.max_rect();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(
            sentez_render::ui_data::TOP_ROW_SPACING_X,
            sentez_render::ui_data::TOP_ROW_SPACING_Y,
        );
        ui.spacing_mut().interact_size.y = m.top_row_height;
        let run_types = &rb.top_row.run_types;
        egui::ComboBox::from_id_salt("run_type")
            .width(80.0)
            .selected_text(&run_types[ui_state.run_type].label)
            .show_ui(ui, |ui| {
                for (i, rt) in run_types.iter().enumerate() {
                    let item = egui::SelectableLabel::new(ui_state.run_type == i, &rt.label);
                    if ui.add_enabled(!rt.disabled, item).clicked() {
                        ui_state.run_type = i;
                    }
                }
            });
        let play = state("test.play");
        let tip = run_types[ui_state.run_type].label.clone();
        let resp = tinted_icon_button(ui, "player-play-filled", rgb(c.accent), play.enabled)
            .on_hover_text(tip);
        if play.enabled && resp.clicked() {
            action = Some(run_types[ui_state.run_type].action.clone());
        }
        if tinted_icon_button(
            ui,
            "player-pause-filled",
            rgb(c.text),
            state("test.pause").enabled,
        )
        .on_hover_text("Pause / Resume")
        .clicked()
        {
            action = Some("test.pause".into());
        }
        let stop = state("test.stop");
        let resp = tinted_icon_button(ui, "player-stop-filled", rgb(c.stop), stop.enabled)
            .on_hover_text("Stop (Shift+F5)");
        if stop.enabled && resp.clicked() {
            action = Some("test.stop".into());
        }
        let labels: Vec<String> = rb.tab.iter().map(|tab| tab.name.clone()).collect();
        if let Some(tab) = ribbon_tabs(ui, full, &labels, ui_state.tab) {
            ui_state.tab = tab;
        }
    });
    action
}
