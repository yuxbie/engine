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

use sentez_dom::DataModel;
use sentez_render::DrawPart;
use sentez_types::glam::Mat3;
#[derive(Clone, Copy)]
struct Bounds {
    center: Vec3,
    axes: Mat3,
    half: Vec3,
}
impl Bounds {
    fn part(p: &DrawPart) -> Self {
        Self {
            center: p.cframe.position.to_glam(),
            axes: p.cframe.rotation,
            half: p.size.to_glam() * 0.5,
        }
    }
    fn union(parts: &[Self]) -> Self {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for p in parts {
            let r = p.axes;
            let e =
                r.x_axis.abs() * p.half.x + r.y_axis.abs() * p.half.y + r.z_axis.abs() * p.half.z;
            lo = lo.min(p.center - e);
            hi = hi.max(p.center + e);
        }
        Self {
            center: (lo + hi) * 0.5,
            half: (hi - lo) * 0.5,
            axes: Mat3::IDENTITY,
        }
    }
    fn draw(self, painter: &Painter, view: &View, alpha: f32) {
        let st = &style().selection;
        let eye = self.axes.transpose() * (view.camera.eye - self.center);
        let sign = |i: usize, bit: usize| if i & bit == 0 { -1. } else { 1. };
        let corners: [_; 8] = std::array::from_fn(|i| {
            view.project(
                self.center
                    + self.axes * (Vec3::new(sign(i, 1), sign(i, 2), sign(i, 4)) * self.half),
            )
        });
        for (a, b) in EDGES {
            if let (Some(pa), Some(pb)) = (corners[a], corners[b]) {
                let front = (0..3).any(|axis| {
                    let bit = 1 << axis;
                    (a ^ b) != bit && eye[axis] * sign(a, bit) > self.half[axis]
                });
                let color =
                    rgb(st.outline).gamma_multiply(alpha * if front { 1. } else { st.rear });
                painter.line_segment([pa, pb], Stroke::new(st.outline_width, color));
            }
        }
    }
}
#[derive(Default)]
pub struct Plan {
    pub ids: Vec<InstanceId>,
    boxes: Vec<Bounds>,
    total: Option<Bounds>,
}
impl Plan {
    pub fn new(dm: &DataModel, scene: &Scene, selection: &[InstanceId]) -> Self {
        let mut plan = Self::default();
        if selection.is_empty() {
            return plan;
        }
        let mut all = Vec::new();
        for id in selection {
            let mut group = Vec::new();
            let mut direct = false;
            for p in scene
                .parts
                .iter()
                .filter(|p| p.transparency < 1. && (p.id == *id || dm.is_descendant_of(p.id, *id)))
            {
                let b = Bounds::part(p);
                group.push(b);
                direct |= p.id == *id;
                if !plan.ids.contains(&p.id) {
                    plan.ids.push(p.id);
                    all.push(b);
                }
            }
            if !group.is_empty() {
                plan.boxes.push(if direct {
                    group[0]
                } else {
                    Bounds::union(&group)
                });
            }
        }
        if plan.boxes.len() > 1 {
            plan.total = Some(Bounds::union(&all));
        }
        plan
    }
    pub fn paint(&self, painter: &Painter, view: &View, scene: &Scene, hover: Option<InstanceId>) {
        if let Some(part) = hover
            .filter(|id| !self.ids.contains(id))
            .and_then(|id| scene.parts.iter().find(|p| p.id == id))
        {
            Bounds::part(part).draw(painter, view, style().selection.hover);
        }
        if let Some(b) = self.total {
            b.draw(painter, view, style().selection.aggregate);
        }
        for b in &self.boxes {
            b.draw(painter, view, 1.);
        }
    }
}
#[test]
fn model_and_parts() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(sentez_types::names::Workspace).unwrap();
    let m = dm.create(sentez_types::names::Model).unwrap();
    dm.set_parent(m, Some(ws)).unwrap();
    let ids: [_; 3] = std::array::from_fn(|_| {
        let id = dm.create(sentez_types::names::Part).unwrap();
        dm.set_parent(id, Some(m)).unwrap();
        id
    });
    dm.set_property(
        ids[2],
        sentez_types::names::Transparency,
        sentez_types::Variant::Float(1.),
    )
    .unwrap();
    let scene = sentez_render::extract(&dm);
    let model = Plan::new(&dm, &scene, &[m]);
    assert_eq!(model.boxes.len(), 1);
    assert_eq!(model.ids.len(), 2);
    assert!(model.total.is_none());
    let parts = Plan::new(&dm, &scene, &ids);
    assert_eq!(parts.boxes.len(), 2);
    assert!(parts.total.is_some());
}
