use crate::config::{rgb, ribbon, theme};
use crate::icons;
use crate::state::StudioState;
use egui::{Align, Align2, Color32, FontId, Layout, Rect, Sense, Vec2};

const TAB_PADDING: f32 = 28.0;
const TAB_GAP: f32 = 2.0;
const TAB_HEIGHT: f32 = 24.0;
const TAB_ROUNDING: f32 = 4.0;
const ICON_INSET: Vec2 = Vec2::new(6.0, 4.0);

pub fn show(ui: &mut egui::Ui, st: &StudioState, out: &mut Vec<String>) {
    tabs(ui, st, out);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        run_controls(ui, st, out);
    });
}

fn run_controls(ui: &mut egui::Ui, st: &StudioState, out: &mut Vec<String>) {
    let (c, m) = (&theme().colors, &theme().metrics);
    let playing = st.core.session.is_playing();
    let types = &ribbon().run_types;
    let current = &types[st.core.run_type.min(types.len() - 1)];
    egui::ComboBox::from_id_salt("run_type")
        .width(m.run_type_width)
        .selected_text(&current.label)
        .show_ui(ui, |ui| {
            for (i, t) in types.iter().enumerate() {
                let chosen = ui.add_enabled(
                    !t.planned,
                    egui::SelectableLabel::new(i == st.core.run_type, &t.label),
                );
                if chosen.clicked() {
                    out.push(format!("run_type:{i}"));
                }
            }
        });
    let hint = match &current.key {
        Some(k) => format!("{} ({k})", current.label),
        None => current.label.clone(),
    };
    if icon_button(ui, "player-play-filled", rgb(c.accent), !playing)
        .on_hover_text(hint)
        .clicked()
        && !playing
    {
        out.push(current.action.clone());
    }
    icon_button(ui, "player-pause-filled", rgb(c.text), false)
        .on_hover_text("Pause: not in Sentez Engine yet");
    if icon_button(ui, "player-stop-filled", rgb(c.stop), playing)
        .on_hover_text("Stop (Shift+F5)")
        .clicked()
        && playing
    {
        out.push("stop".into());
    }
}

fn icon_button(ui: &mut egui::Ui, icon: &str, color: Color32, enabled: bool) -> egui::Response {
    let c = &theme().colors;
    let size = theme().metrics.top_icon_size;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size[0], size[1]), sense);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 3.0, rgb(c.hover_bg));
    }
    let color = if enabled {
        color
    } else {
        color.gamma_multiply(0.35)
    };
    icons::paint(ui.painter(), rect.shrink2(ICON_INSET), icon, color);
    resp
}

/// The ribbon tab strip, centred in the row without taking layout space from the run controls.
fn tabs(ui: &mut egui::Ui, st: &StudioState, out: &mut Vec<String>) {
    let (c, m) = (&theme().colors, &theme().metrics);
    let font = FontId::proportional(m.menu_font);
    let all = &ribbon().tabs;
    let widths: Vec<f32> = all
        .iter()
        .map(|t| {
            ui.fonts(|f| {
                f.layout_no_wrap(t.name.clone(), font.clone(), rgb(c.text))
                    .size()
                    .x
            }) + TAB_PADDING
        })
        .collect();
    let total = widths.iter().sum::<f32>() + TAB_GAP * (all.len().saturating_sub(1)) as f32;
    let row = ui.max_rect();
    let strip = Rect::from_center_size(
        egui::pos2(row.center().x, row.min.y + TAB_HEIGHT * 0.5),
        Vec2::new(total, TAB_HEIGHT),
    );
    let mut child = ui.child_ui(strip, Layout::left_to_right(Align::Center), None);
    child.spacing_mut().item_spacing.x = TAB_GAP;
    for (i, (tab, width)) in all.iter().zip(&widths).enumerate() {
        let (rect, resp) = child.allocate_exact_size(Vec2::new(*width, TAB_HEIGHT), Sense::click());
        let selected = i == st.core.ribbon_tab;
        if selected {
            child
                .painter()
                .rect_filled(rect, TAB_ROUNDING, rgb(c.active_tab));
        } else if resp.hovered() {
            child
                .painter()
                .rect_filled(rect, TAB_ROUNDING, rgb(c.hover_bg));
        }
        let color = if selected {
            Color32::WHITE
        } else {
            rgb(c.text)
        };
        child.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            &tab.name,
            font.clone(),
            color,
        );
        if resp.clicked() {
            out.push(format!("ribbon_tab:{i}"));
        }
    }
}
