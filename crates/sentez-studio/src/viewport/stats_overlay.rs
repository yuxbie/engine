//! Translucent text block in the viewport corner listing the frame measurements.

use crate::perf::Perf;
use egui::{Color32, FontId, Painter, Rect, Vec2};

pub fn paint(painter: &Painter, rect: Rect, perf: &Perf) {
    let font = FontId::monospace(11.0);
    let lines = perf.lines();
    let row = 15.0;
    let galleys: Vec<_> = lines
        .iter()
        .map(|l| {
            let color = if l.warn {
                sentez_render::ui_data::WARNING_COLOR
            } else {
                Color32::from_gray(230)
            };
            painter.layout_no_wrap(l.text.clone(), font.clone(), color)
        })
        .collect();
    let width = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 16.0;
    let cfg = &sentez_render::style().render;
    let height = cfg.graph_height + row * galleys.len() as f32 + 12.0;
    let panel = Rect::from_min_size(
        egui::pos2(rect.right() - width - 8.0, rect.top() + 8.0),
        Vec2::new(width, height),
    );
    painter.rect_filled(panel, 4.0, Color32::from_black_alpha(170));
    let bottom = panel.bottom() - 4.;
    let dx = (width - 16.) / perf.history.len().max(1) as f32;
    for (i, ms) in perf.history.iter().enumerate() {
        let x = panel.left() + 8. + i as f32 * dx;
        let y = bottom - cfg.graph_height * (ms / (2. * cfg.budget_ms)).min(1.);
        let color = if *ms > cfg.budget_ms {
            Color32::LIGHT_RED
        } else {
            Color32::LIGHT_GREEN
        };
        painter.line_segment(
            [egui::pos2(x, bottom), egui::pos2(x, y)],
            (dx.min(2.), color),
        );
    }
    for (i, galley) in galleys.into_iter().enumerate() {
        painter.galley(
            panel.left_top()
                + Vec2::new(
                    sentez_render::ui_data::STATS_PADDING_X,
                    sentez_render::ui_data::STATS_PADDING_Y + row * i as f32,
                ),
            galley,
            Color32::WHITE,
        );
    }
}
