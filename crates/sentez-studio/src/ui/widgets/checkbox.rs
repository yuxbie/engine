use crate::config;
use crate::ui::rgb;
use egui::{Rect, Response, Sense, Stroke, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Off,
    On,
    /// Several selected objects disagree.
    Mixed,
}

/// A box with a tick; `Mixed` shows a dash. Drawn in `rect`, left aligned and centred vertically.
pub fn checkbox(ui: &mut Ui, rect: Rect, state: CheckState, enabled: bool) -> Response {
    let c = &config::theme().colors;
    let side = 14.0;
    let boxed = Rect::from_min_size(
        egui::pos2(rect.min.x, rect.center().y - side * 0.5),
        Vec2::splat(side),
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(
        boxed.expand(2.0),
        ui.id()
            .with(("checkbox", rect.min.x as i32, rect.min.y as i32)),
        sense,
    );
    let border = if resp.hovered() && enabled {
        c.select
    } else {
        c.divider
    };
    let p = ui.painter();
    p.rect_filled(boxed, 2.0, rgb(c.panel_alt));
    p.rect_stroke(boxed, 2.0, Stroke::new(1.0_f32, rgb(border)));
    let ink = if enabled {
        rgb(c.text)
    } else {
        rgb(c.text_dim)
    };
    let m = boxed.center();
    match state {
        CheckState::On => {
            let pts = [
                m + Vec2::new(
                    sentez_render::ui_data::CHECK_START_X,
                    sentez_render::ui_data::CHECK_START_Y,
                ),
                m + Vec2::new(
                    sentez_render::ui_data::CHECK_JOINT_X,
                    sentez_render::ui_data::CHECK_JOINT_Y,
                ),
                m + Vec2::new(
                    sentez_render::ui_data::CHECK_END_X,
                    sentez_render::ui_data::CHECK_END_Y,
                ),
            ];
            p.line_segment([pts[0], pts[1]], Stroke::new(1.8_f32, ink));
            p.line_segment([pts[1], pts[2]], Stroke::new(1.8_f32, ink));
        }
        CheckState::Mixed => {
            p.line_segment(
                [
                    m + Vec2::new(
                        sentez_render::ui_data::MIXED_LEFT_X,
                        sentez_render::ui_data::MIXED_LEFT_Y,
                    ),
                    m + Vec2::new(
                        sentez_render::ui_data::MIXED_RIGHT_X,
                        sentez_render::ui_data::MIXED_RIGHT_Y,
                    ),
                ],
                Stroke::new(1.8_f32, ink),
            );
        }
        CheckState::Off => {}
    }
    resp
}
