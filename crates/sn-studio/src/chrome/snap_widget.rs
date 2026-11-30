use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Rect, Sense, Ui, Vec2};

/// Studio's "Geometric" mode button with the move / rotate snap fields beside it.
pub fn snap_widget(ui: &mut Ui) {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let snap = &config::ribbon().snap;
    super::ribbon_button::ribbon_button(
        ui,
        &super::ribbon_button::ButtonSpec {
            icon: &snap.mode_icon,
            label: &snap.mode_label,
            active: false,
            enabled: false,
            dropdown: true,
        },
    )
    .on_hover_text("Geometric: not in Sentez Engine yet");
    let (rect, _) = ui.allocate_exact_size(Vec2::new(86.0, m.ribbon_button_height), Sense::hover());
    let font = FontId::proportional(m.ribbon_label_size);
    for (row, (icon, label)) in [
        ("arrows-move", &snap.move_label),
        ("rotate-clockwise-2", &snap.rotate_label),
    ]
    .into_iter()
    .enumerate()
    {
        let top = rect.min.y + 4.0 + row as f32 * 22.0;
        let check = Rect::from_min_size(egui::pos2(rect.min.x + 2.0, top + 4.0), Vec2::splat(10.0));
        ui.painter().rect_filled(check, 2.0, rgb(c.panel_alt));
        icons::paint(
            ui.painter(),
            Rect::from_min_size(egui::pos2(rect.min.x + 18.0, top + 3.0), Vec2::splat(12.0)),
            icon,
            rgb(c.text_dim),
        );
        let field = Rect::from_min_size(
            egui::pos2(rect.min.x + 34.0, top + 1.0),
            Vec2::new(50.0, 18.0),
        );
        ui.painter().rect_filled(field, 3.0, rgb(c.panel_alt));
        ui.painter().text(
            egui::pos2(field.min.x + 5.0, field.center().y),
            Align2::LEFT_CENTER,
            label,
            font.clone(),
            rgb(c.text),
        );
    }
}
