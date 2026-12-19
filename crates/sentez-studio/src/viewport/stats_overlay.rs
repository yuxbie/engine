//! Translucent text block in the viewport corner listing the frame measurements.

use crate::perf::Perf;
use egui::{Color32, FontId, Painter, Rect, Vec2};

pub fn paint(painter: &Painter, rect: Rect, perf: &Perf) {
    let font = FontId::monospace(11.0);
    let lines = perf.lines();
    let max_width = (rect.width() - 32.).max(1.);
    let galleys: Vec<_> = lines
        .iter()
        .map(|l| {
            let color = if l.warn {
                Color32::from_rgb(255, 120, 100)
            } else {
                Color32::from_gray(230)
            };
            painter.layout(l.text.clone(), font.clone(), color, max_width)
        })
        .collect();
    let width = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 16.0;
    let height = galleys.iter().map(|g| g.size().y).sum::<f32>() + 12.0;
    let panel = Rect::from_min_size(
        egui::pos2(rect.right() - width - 8.0, rect.top() + 8.0),
        Vec2::new(width, height),
    );
    painter.rect_filled(panel, 4.0, Color32::from_black_alpha(170));
    let mut pos = panel.left_top() + Vec2::new(8., 6.);
    for galley in galleys {
        let h = galley.size().y;
        painter.galley(pos, galley, Color32::WHITE);
        pos.y += h;
    }
}
