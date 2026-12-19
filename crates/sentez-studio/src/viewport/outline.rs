use crate::{gizmo::View, session::EditorSession, ui::rgb};
use egui::{Painter, Pos2, Stroke};
use sentez_render::{pick::pick, style, Scene};
use sentez_types::{glam::Vec3, names, InstanceId, Variant};

#[derive(Default)]
pub struct Highlight {
    key: Option<(u64, u64, u64)>,
    roots: Vec<InstanceId>,
    pub ids: Vec<InstanceId>,
    indices: Vec<usize>,
    bounds: Option<[Vec3; 8]>,
    hovered: Option<usize>,
    pointer: Option<(Pos2, u64)>,
}
fn corners(center: Vec3, half: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let sign = |bit| if i & bit == 0 { -1. } else { 1. };
        center + Vec3::new(sign(1usize), sign(2usize), sign(4usize)) * half
    })
}
fn points(p: &sentez_render::scene::DrawPart) -> [Vec3; 8] {
    let xf = p.cframe.to_affine();
    corners(Vec3::ZERO, p.size.to_glam() * 0.5).map(|v| xf.transform_point3(v))
}
fn draw(
    painter: &Painter,
    view: &View,
    points: [Vec3; 8],
    stroke: Stroke,
    corner: Option<egui::Color32>,
) {
    let projected = points.map(|p| view.project(p));
    for (i, a) in projected.iter().enumerate() {
        let Some(a) = a else { continue };
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                if let Some(b) = projected[i | bit] {
                    painter.line_segment([*a, b], stroke);
                }
            }
        }
        if let Some(color) = corner {
            painter.circle_filled(*a, style().selection.corner_radius, color);
        }
    }
}
impl Highlight {
    pub fn sync(&mut self, s: &EditorSession, scene: &Scene, key: u64) {
        let dm = s.dm.borrow();
        let stamp = Some((s.documents.epoch, dm.revision(), key));
        if self.key == stamp && self.roots == s.selection {
            return;
        }
        self.key = stamp;
        self.pointer = None;
        self.hovered = None;
        self.roots.clone_from(&s.selection);
        self.ids.clear();
        self.indices.clear();
        self.bounds = None;
        if self.roots.is_empty() {
            return;
        }
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        let aggregate =
            self.roots.len() > 1 || self.roots.iter().any(|&id| dm.is_a(id, names::Model));
        for (index, p) in scene.parts.iter().enumerate() {
            if !self.roots.iter().any(|&id| {
                id == p.id || (dm.is_a(id, names::Model) && dm.is_descendant_of(p.id, id))
            }) {
                continue;
            }
            self.ids.push(p.id);
            self.indices.push(index);
            if aggregate {
                for q in points(p) {
                    lo = lo.min(q);
                    hi = hi.max(q);
                }
            }
        }
        if aggregate && !self.ids.is_empty() {
            self.bounds = Some(corners((lo + hi) * 0.5, (hi - lo) * 0.5));
        }
    }
    pub fn hover(&mut self, scene: &Scene, view: &View, at: Option<Pos2>) {
        let key = at.map(|p| {
            (
                p,
                crate::scene_texture::view_key(
                    view.camera,
                    [view.rect.width() as usize, view.rect.height() as usize],
                ),
            )
        });
        if key == self.pointer {
            return;
        }
        self.pointer = key;
        self.hovered = at
            .and_then(|p| pick(scene, view.ray(p)))
            .filter(|(id, _)| !self.ids.contains(id))
            .and_then(|(id, _)| scene.parts.iter().position(|p| p.id == id));
    }
    pub fn paint(
        &self,
        painter: &Painter,
        view: &View,
        scene: &Scene,
        s: &EditorSession,
        gpu: bool,
    ) {
        let cfg = &style().selection;
        let color = rgb(cfg.outline);
        if let Some(i) = self.hovered {
            draw(
                painter,
                view,
                points(&scene.parts[i]),
                Stroke::new(
                    cfg.hover_width,
                    rgb(cfg.hover).gamma_multiply(cfg.hover_opacity),
                ),
                None,
            );
        }
        let dm = s.dm.borrow();
        for &i in &self.indices {
            let p = &scene.parts[i];
            let flag = |name: &str| matches!(dm.property(p.id, name), Some(Variant::Bool(true)));
            let corner = if flag(names::Locked) {
                rgb(cfg.locked)
            } else if flag(names::Anchored) {
                rgb(cfg.anchored)
            } else {
                color
            };
            let stroke = if gpu {
                Stroke::new(
                    cfg.outline_width * 0.5,
                    color.gamma_multiply(cfg.hidden_opacity),
                )
            } else {
                Stroke::new(cfg.outline_width, color)
            };
            draw(painter, view, points(p), stroke, Some(corner));
        }
        if let Some(bounds) = self.bounds {
            draw(
                painter,
                view,
                bounds,
                Stroke::new(cfg.outline_width * 0.5, color),
                None,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_multi_replace_and_invisible() {
        let mut s = EditorSession::new();
        let (model, a, b, c) = {
            let mut dm = s.dm.borrow_mut();
            let ws = dm.find_service(names::Workspace).unwrap();
            let m = dm.create(names::Model).unwrap();
            dm.set_parent(m, Some(ws)).unwrap();
            let mut add = || {
                let p = dm.create(names::Part).unwrap();
                dm.set_parent(p, Some(m)).unwrap();
                p
            };
            (m, add(), add(), add())
        };
        let scene = sentez_render::extract(&s.dm.borrow());
        let mut h = Highlight::default();
        s.selection = vec![a, b];
        h.sync(&s, &scene, 0);
        assert_eq!(h.ids.len(), 2);
        assert!(h.bounds.is_some());
        s.selection = vec![a, c];
        h.sync(&s, &scene, 0);
        assert!(h.ids.contains(&c) && !h.ids.contains(&b));
        s.selection = vec![a];
        h.sync(&s, &scene, 0);
        assert!(h.bounds.is_none());
        s.selection = vec![model];
        h.sync(&s, &scene, 0);
        assert_eq!(h.ids.len(), 3);
        assert!(h.bounds.is_some());
        h.sync(&s, &Scene::default(), 1);
        assert!(h.ids.is_empty() && h.bounds.is_none());
    }
}
