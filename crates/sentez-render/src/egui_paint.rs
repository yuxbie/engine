//! Shared by the editor viewport and the standalone player so both look identical.

use crate::{rasterize, style, Camera, Scene};
use egui::{epaint::Vertex, Color32, Painter, Rect, Shape, Stroke};
use sentez_types::glam::Vec2;

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Sky gradient + all parts. Returns nothing; selection / gizmos are the caller's business.
pub fn paint(painter: &Painter, rect: Rect, scene: &Scene, camera: &Camera) {
    let st = style();
    let (top, bottom) = (rgb(st.sky.top), rgb(st.sky.bottom));
    let v = |pos, color| Vertex {
        pos,
        uv: egui::epaint::WHITE_UV,
        color,
    };
    let mesh = egui::Mesh {
        vertices: vec![
            v(rect.left_top(), top),
            v(rect.right_top(), top),
            v(rect.right_bottom(), bottom),
            v(rect.left_bottom(), bottom),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        ..Default::default()
    };
    painter.add(Shape::mesh(mesh));

    let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
    for poly in rasterize(scene, camera, size) {
        let pts = poly
            .points
            .iter()
            .map(|p| rect.min + egui::vec2(p.x, p.y))
            .collect();
        let [r, g, b, a] = poly.rgba;
        let fill = Color32::from_rgba_unmultiplied(r, g, b, a);
        // A hairline in the fill colour hides anti-aliasing seams between neighbouring faces.
        painter.add(Shape::convex_polygon(pts, fill, Stroke::new(0.6_f32, fill)));
    }
}
