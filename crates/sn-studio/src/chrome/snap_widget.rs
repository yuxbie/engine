use crate::config;
use crate::gizmo::{Pivot, Snap};
use crate::ui::widgets::{cell, checkbox, CellEvent, CheckState};
use crate::ui::{icons, rgb};
use egui::{Rect, Sense, Ui, Vec2};

/// What the ribbon edits directly: gizmo pivot mode and snap increments.
pub struct RibbonControls<'a> {
    pub pivot: &'a mut Pivot,
    pub snap: &'a mut Snap,
}

fn leading_number(text: &str) -> Option<f32> {
    let end = text
        .trim()
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-')))
        .unwrap_or(text.trim().len());
    text.trim()[..end].parse().ok().filter(|v: &f32| *v > 0.0)
}

fn pivot_button(ui: &mut Ui, pivot: &mut Pivot) {
    let snap = &config::ribbon().snap;
    let resp = super::ribbon_button::ribbon_button(
        ui,
        &super::ribbon_button::ButtonSpec {
            icon: &snap.mode_icon,
            label: pivot.label(),
            active: false,
            enabled: true,
            dropdown: true,
        },
    )
    .on_hover_text("Pivot: which axes and origin the gizmo uses");
    let popup = ui.id().with("pivot_popup");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    egui::popup::popup_below_widget(
        ui,
        popup,
        &resp,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(110.0);
            for p in Pivot::ALL {
                if ui.selectable_label(*pivot == p, p.label()).clicked() {
                    *pivot = p;
                }
            }
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn step_row(
    ui: &mut Ui,
    top: Rect,
    icon: &str,
    on: &mut bool,
    value: &mut f32,
    suffix: &str,
    decimals: usize,
    id: &str,
) {
    let t = config::theme();
    let c = &t.colors;
    let check = Rect::from_min_size(top.min + Vec2::new(2.0, 4.0), Vec2::new(14.0, 14.0));
    let state = if *on { CheckState::On } else { CheckState::Off };
    if checkbox(ui, check, state, true).clicked() {
        *on = !*on;
    }
    icons::paint(
        ui.painter(),
        Rect::from_min_size(top.min + Vec2::new(20.0, 4.0), Vec2::splat(14.0)),
        icon,
        rgb(c.text_dim),
    );
    let field = Rect::from_min_size(top.min + Vec2::new(38.0, 2.0), Vec2::new(64.0, 18.0));
    ui.painter().rect_filled(field, 3.0, rgb(c.panel_alt));
    let text = format!("{:.*}{}", decimals, value, suffix);
    match cell(ui, ui.id().with(id), field, &text, rgb(c.text), true, true) {
        CellEvent::Commit(t) => {
            if let Some(v) = leading_number(&t) {
                *value = v;
            }
        }
        CellEvent::Scrub(dx) => {
            *value = ((*value + dx * 0.05 * (*value).max(0.1)).max(0.01) * 100.0).round() / 100.0
        }
        CellEvent::Idle => {}
    }
}

/// The pivot drop-down with the move / rotate snap fields beside it.
pub fn snap_widget(ui: &mut Ui, controls: &mut RibbonControls) {
    let cfg = &config::ribbon().snap;
    pivot_button(ui, controls.pivot);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(108.0, config::theme().metrics.ribbon_button_height),
        Sense::hover(),
    );
    let row = |n: f32| {
        Rect::from_min_size(
            rect.min + Vec2::new(0.0, 2.0 + n * 23.0),
            Vec2::new(108.0, 22.0),
        )
    };
    let snap = &mut *controls.snap;
    step_row(
        ui,
        row(0.0),
        "arrows-move",
        &mut snap.move_on,
        &mut snap.move_step,
        &cfg.move_suffix,
        1,
        "snap_move",
    );
    step_row(
        ui,
        row(1.0),
        "rotate-clockwise-2",
        &mut snap.rotate_on,
        &mut snap.rotate_step,
        &cfg.rotate_suffix,
        1,
        "snap_rotate",
    );
}

#[cfg(test)]
mod tests {
    use super::leading_number;

    #[test]
    fn parses_numbers_with_unit_suffixes() {
        assert_eq!(leading_number("2.5 studs"), Some(2.5));
        assert_eq!(leading_number("45°"), Some(45.0));
        assert_eq!(leading_number("abc"), None);
        assert_eq!(leading_number("0"), None);
    }
}
