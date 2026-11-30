use super::StateFn;
use crate::config;
use crate::ui::{icons, rgb};
use crate::ui_state::UiState;
use egui::{Align2, Color32, FontId, Rect, Response, Sense, Ui, Vec2};

fn top_icon(ui: &mut Ui, icon: &str, color: Color32, enabled: bool) -> Response {
    let m = &config::theme().metrics;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::from(m.top_icon_size), sense);
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 3.0, rgb(config::theme().colors.hover_bg));
    }
    let tint = if enabled {
        color
    } else {
        color.gamma_multiply(0.35)
    };
    icons::paint(ui.painter(), rect.shrink2(Vec2::new(6.0, 4.0)), icon, tint);
    resp
}

/// Run-type selector, Play / Pause / Stop, and the centred ribbon tabs.
pub fn top_row(ui: &mut Ui, ui_state: &mut UiState, state: StateFn) -> Option<String> {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let rb = config::ribbon();
    let mut action = None;
    let full = ui.max_rect();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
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
        let resp =
            top_icon(ui, "player-play-filled", rgb(c.accent), play.enabled).on_hover_text(tip);
        if play.enabled && resp.clicked() {
            action = Some(run_types[ui_state.run_type].action.clone());
        }
        top_icon(ui, "player-pause-filled", rgb(c.text), false)
            .on_hover_text("Pause: not in Sentez Engine yet");
        let stop = state("test.stop");
        let resp = top_icon(ui, "player-stop-filled", rgb(c.stop), stop.enabled)
            .on_hover_text("Stop (Shift+F5)");
        if stop.enabled && resp.clicked() {
            action = Some("test.stop".into());
        }

        let tabs = &rb.tab;
        let x0 = full.center().x - m.tab_width * tabs.len() as f32 / 2.0;
        let y = ui.min_rect().min.y;
        for (i, tab) in tabs.iter().enumerate() {
            let rect = Rect::from_min_size(
                egui::pos2(x0 + i as f32 * m.tab_width, y),
                Vec2::new(m.tab_width - 4.0, m.top_row_height),
            );
            let resp = ui.interact(rect, egui::Id::new(("ribbon_tab", i)), Sense::click());
            let active = ui_state.tab == i;
            let bg = if active {
                rgb(c.active_tab)
            } else if resp.hovered() {
                rgb(c.hover_bg)
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 4.0, bg);
            let color = if active {
                rgb(c.text)
            } else {
                rgb(c.text).gamma_multiply(0.75)
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                &tab.name,
                FontId::proportional(m.tab_font_size),
                color,
            );
            if resp.clicked() {
                ui_state.tab = i;
            }
        }
    });
    action
}
