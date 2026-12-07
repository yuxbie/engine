use crate::gizmo::View;
use crate::ui::rgb;
use egui::{Painter, Stroke};
use sentez_render::{style, Scene};
use sentez_types::glam::Vec3;
use sentez_types::InstanceId;

const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// Selection-blue wireframe around each selected part.
pub fn paint(painter: &Painter, view: &View, scene: &Scene, selection: &[InstanceId]) {
    let st = style();
    let stroke = Stroke::new(st.selection.outline_width, rgb(st.selection.outline));
    for part in scene.parts.iter().filter(|p| selection.contains(&p.id)) {
        let h = part.size.to_glam() * 0.5;
        let affine = part.cframe.to_affine();
        let corners: Vec<_> = (0..8)
            .map(|i| {
                let sign = |bit: usize| if i & bit == 0 { -1.0 } else { 1.0 };
                view.project(affine.transform_point3(Vec3::new(sign(1), sign(2), sign(4)) * h))
            })
            .collect();
        for (a, b) in EDGES {
            if let (Some(pa), Some(pb)) = (corners[a], corners[b]) {
                painter.line_segment([pa, pb], stroke);
            }
        }
    }
}
