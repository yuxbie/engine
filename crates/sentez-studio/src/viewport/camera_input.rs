use crate::{
    gizmo::{apply::selected_starts, frame::frame, Pivot, Tool},
    session::EditorSession,
};
use egui::{PointerButton, Response, Ui};
use sentez_render::{camera::Camera, style};
use sentez_types::glam::{Vec2, Vec3};

#[derive(Default)]
pub struct Motion {
    velocity: Vec3,
    pending: Vec3,
}

impl Motion {
    fn advance(&mut self, camera: &mut Camera, target: Vec3, dt: f32) -> bool {
        let cfg = &style().camera;
        let dt = dt.clamp(0., cfg.max_step);
        let rate = if target == Vec3::ZERO {
            cfg.damping
        } else {
            cfg.acceleration
        };
        let blend = -(-rate * dt).exp_m1();
        let change = (target - self.velocity) * blend;
        camera.eye += target * dt - change / rate;
        self.velocity += change;
        let step = self.pending * (-(-cfg.transition * dt).exp_m1());
        self.pending -= step;
        camera.eye += step;
        if self.pending.length_squared() < 1e-8 {
            camera.eye += self.pending;
            self.pending = Vec3::ZERO;
        }
        if target == Vec3::ZERO && self.velocity.length_squared() < 1e-8 {
            self.velocity = Vec3::ZERO;
        }
        self.pending != Vec3::ZERO || self.velocity != Vec3::ZERO || target != Vec3::ZERO
    }
    pub fn update(
        &mut self,
        ui: &Ui,
        resp: &Response,
        camera: &mut Camera,
        s: &mut EditorSession,
        drag: Option<PointerButton>,
    ) {
        let cfg = &style().camera;
        let active =
            ui.input(|i| i.focused) && !ui.memory(|m| m.focused().is_some_and(|id| id != resp.id));
        if !active {
            *self = Self::default();
        }
        let middle = drag == Some(PointerButton::Middle);
        let dragging = active && drag.is_some();
        let mut target = Vec3::ZERO;
        if dragging {
            let (d, shift) = ui.input(|i| {
                (
                    i.pointer.motion().unwrap_or_else(|| i.pointer.delta()),
                    i.modifiers.shift,
                )
            });
            if middle || shift {
                let right = camera.right();
                camera.eye += (right.cross(camera.forward()) * d.y - right * d.x) * cfg.pan_speed;
            } else {
                camera.look(d.x, d.y);
            }
            ui.ctx().request_repaint();
        }
        if active && (resp.hovered() || dragging) {
            ui.input(|i| {
                let held = |n: usize| {
                    egui::Key::from_name(&cfg.fly_keys[n]).is_some_and(|k| i.key_down(k)) as i32
                        as f32
                };
                let axis = |n| held(n) - held(n + 1);
                let dir = camera.right() * axis(0) + Vec3::Y * axis(2) + camera.forward() * axis(4);
                target = dir.normalize_or_zero()
                    * cfg.move_speed
                    * if i.modifiers.shift {
                        cfg.fast_multiplier
                    } else {
                        1.
                    };
                if i.raw_scroll_delta.y != 0. && resp.rect.is_positive() {
                    let local = i.pointer.hover_pos().unwrap_or(resp.rect.center()) - resp.rect.min;
                    let ray = camera.ray(
                        Vec2::new(local.x, local.y),
                        Vec2::new(resp.rect.width(), resp.rect.height()),
                    );
                    self.pending +=
                        ray.dir * (i.raw_scroll_delta.y * cfg.scroll_zoom * cfg.wheel_gain);
                }
            });
        }
        if std::mem::take(&mut s.focus_request) {
            let parts: Vec<_> = selected_starts(s).into_iter().map(|p| p.xf).collect();
            if let Some(bounds) = frame(&parts, Pivot::World, Tool::Move) {
                let mut dest = camera.clone();
                dest.focus_on(bounds.origin, bounds.half.length());
                self.velocity = Vec3::ZERO;
                self.pending = dest.eye - camera.eye;
            }
        }
        if self.advance(camera, target, ui.input(|i| i.stable_dt)) {
            ui.ctx().request_repaint();
        }
        s.insert_point = camera.eye + camera.forward() * cfg.insert_distance;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(schedule: &[f32]) -> Camera {
        let mut camera = Camera::default();
        let mut motion = Motion {
            pending: Vec3::X * 10.,
            ..Default::default()
        };
        for &dt in schedule {
            camera.look(80. * dt, -20. * dt);
            motion.advance(&mut camera, Vec3::Z * 32., dt);
        }
        camera
    }
    #[test]
    fn equal_duration_and_mouse_travel_match() {
        let a = run(&[0.02; 50]);
        let b = run(&[0.01, 0.03].repeat(25));
        assert!((a.eye - b.eye).length() < 0.0001);
        assert!((a.forward() - b.forward()).length() < 0.00001);
    }
    #[test]
    fn stall_does_not_teleport() {
        let mut cam = Camera::default();
        let start = cam.eye;
        Motion::default().advance(&mut cam, Vec3::X * 32., 5.);
        assert!(cam.eye.distance(start) <= 32. * style().camera.max_step);
    }
}
