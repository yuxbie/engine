//! The 3D view: Studio-style camera, selection, Move tool, drawn through `sn-render`.

use crate::scene_texture::SceneTexture;
use crate::session::{EditorSession, Tool};
use egui::{Color32, Pos2, Sense, Stroke};
use sn_render::{camera::Camera, pick::pick, style};
use sn_types::glam::{Vec2, Vec3};

struct AxisDrag {
    axis: Vec3,
    last: Pos2,
}

pub struct Viewport {
    pub camera: Camera,
    scene_texture: SceneTexture,
    drag: Option<AxisDrag>,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            camera: Camera::default(),
            scene_texture: SceneTexture::default(),
            drag: None,
        }
    }
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn to_vec2(p: Pos2, origin: Pos2) -> Vec2 {
    Vec2::new(p.x - origin.x, p.y - origin.y)
}

impl Viewport {
    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
        let st = style();

        // ---- camera ----
        if resp.dragged_by(egui::PointerButton::Secondary) {
            let d = resp.drag_delta();
            self.camera.look(d.x, d.y);
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll != 0.0 {
                self.camera.dolly(scroll);
            }
        }
        let flying = resp.dragged_by(egui::PointerButton::Secondary) || resp.hovered();
        if flying && !ui.memory(|m| m.focused().is_some()) {
            let (dt, fwd, right, up, fast) = ui.input(|i| {
                let ax = |p: egui::Key, n: egui::Key| {
                    (i.key_down(p) as i32 - i.key_down(n) as i32) as f32
                };
                (
                    i.stable_dt,
                    ax(egui::Key::W, egui::Key::S),
                    ax(egui::Key::D, egui::Key::A),
                    ax(egui::Key::E, egui::Key::Q),
                    i.modifiers.shift,
                )
            });
            if fwd != 0.0 || right != 0.0 || up != 0.0 {
                self.camera.fly(Vec3::new(right, up, fwd), dt, fast);
                ui.ctx().request_repaint();
            }
        }
        if std::mem::take(&mut s.focus_request) {
            let dm = s.dm.borrow();
            if let Some(p) = s
                .primary()
                .and_then(|id| dm.property(id, "Position"))
                .and_then(|v| v.as_vector3())
            {
                let radius = s
                    .primary()
                    .and_then(|id| dm.property(id, "Size"))
                    .and_then(|v| v.as_vector3())
                    .map(|v| v.magnitude() * 0.5)
                    .unwrap_or(2.0);
                self.camera.focus_on(p.to_glam(), radius);
            }
        }
        s.insert_point = self.camera.eye + self.camera.forward() * 16.0;

        // ---- draw ----
        let scene = sn_render::extract(&s.dm.borrow());
        self.scene_texture
            .paint(&painter, rect, &scene, &self.camera);

        // ---- selection outline ----
        let outline = Stroke::new(st.selection.outline_width, rgb(st.selection.outline));
        for part in scene.parts.iter().filter(|p| s.selection.contains(&p.id)) {
            let h = part.size.to_glam() * 0.5;
            let corner = |sx: f32, sy: f32, sz: f32| {
                part.cframe
                    .to_affine()
                    .transform_point3(Vec3::new(sx, sy, sz) * h)
            };
            let c: Vec<Option<Pos2>> = (0..8)
                .map(|i| {
                    let p = corner(
                        if i & 1 == 0 { -1.0 } else { 1.0 },
                        if i & 2 == 0 { -1.0 } else { 1.0 },
                        if i & 4 == 0 { -1.0 } else { 1.0 },
                    );
                    self.camera
                        .world_to_screen(p, size)
                        .map(|v| rect.min + egui::vec2(v.x, v.y))
                })
                .collect();
            for (a, b) in [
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
            ] {
                if let (Some(pa), Some(pb)) = (c[a], c[b]) {
                    painter.line_segment([pa, pb], outline);
                }
            }
        }

        // ---- Move tool ----
        let center = {
            let pts: Vec<Vec3> = scene
                .parts
                .iter()
                .filter(|p| s.selection.contains(&p.id))
                .map(|p| p.cframe.position.to_glam())
                .collect();
            (!pts.is_empty()).then(|| pts.iter().copied().sum::<Vec3>() / pts.len() as f32)
        };
        let mut gizmo_hit = None;
        if let (Tool::Move, Some(c)) = (s.tool, center) {
            let len = ((c - self.camera.eye).length() * 0.18).max(1.0);
            for (axis, color) in [
                (Vec3::X, Color32::from_rgb(235, 80, 80)),
                (Vec3::Y, Color32::from_rgb(90, 220, 90)),
                (Vec3::Z, Color32::from_rgb(80, 130, 240)),
            ] {
                let (Some(a), Some(b)) = (
                    self.camera.world_to_screen(c, size),
                    self.camera.world_to_screen(c + axis * len, size),
                ) else {
                    continue;
                };
                let (pa, pb) = (
                    rect.min + egui::vec2(a.x, a.y),
                    rect.min + egui::vec2(b.x, b.y),
                );
                painter.line_segment([pa, pb], Stroke::new(3.0_f32, color));
                painter.circle_filled(pb, 6.0, color);
                if let Some(m) = resp.hover_pos().or(resp.interact_pointer_pos()) {
                    if dist_to_segment(m, pa, pb) < 8.0 {
                        gizmo_hit = Some((axis, pa, pb));
                    }
                }
            }
        }

        // ---- interaction ----
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let (Some((axis, ..)), Some(p)) = (gizmo_hit, resp.interact_pointer_pos()) {
                self.drag = Some(AxisDrag { axis, last: p });
            }
        }
        if let (Some(d), Some(p)) = (&mut self.drag, resp.interact_pointer_pos()) {
            if resp.dragged_by(egui::PointerButton::Primary) {
                if let Some(c) = center {
                    let (a, b) = (
                        self.camera.world_to_screen(c, size),
                        self.camera.world_to_screen(c + d.axis, size),
                    );
                    if let (Some(a), Some(b)) = (a, b) {
                        let screen_axis = egui::vec2(b.x - a.x, b.y - a.y);
                        let px_per_stud = screen_axis.length().max(1e-3);
                        let amount = (p - d.last).dot(screen_axis / px_per_stud) / px_per_stud;
                        let snapped = (amount / s.snap).round() * s.snap;
                        if snapped != 0.0 {
                            s.translate_selection(d.axis * snapped);
                            // Keep the sub-snap remainder so slow drags still accumulate.
                            d.last += screen_axis / px_per_stud * snapped * px_per_stud;
                        }
                    }
                }
            }
        }
        if resp.drag_stopped() {
            self.drag = None;
        }
        if resp.clicked_by(egui::PointerButton::Primary)
            && self.drag.is_none()
            && gizmo_hit.is_none()
        {
            if let Some(p) = resp.interact_pointer_pos() {
                let ray = self.camera.ray(to_vec2(p, rect.min), size);
                let additive = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                match pick(&scene, ray) {
                    Some((id, _)) => s.select(id, additive),
                    None if !additive => s.clear_selection(),
                    None => {}
                }
            }
        }
        painter.text(
            rect.left_top() + egui::vec2(8.0, 6.0),
            egui::Align2::LEFT_TOP,
            format!("{} parts", scene.parts.len()),
            egui::FontId::proportional(11.0),
            Color32::from_black_alpha(140),
        );
    }
}

fn dist_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = if ab.length_sq() == 0.0 {
        0.0
    } else {
        ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0)
    };
    (p - (a + ab * t)).length()
}
