use crate::session::EditorSession;
use egui::{PointerButton, Response, Ui};
use sentez_render::camera::Camera;
use sentez_types::glam::Vec3;

/// Right-drag look, WASD/QE fly, wheel dolly, and focus requests from the Explorer.
pub fn update(ui: &Ui, resp: &Response, camera: &mut Camera, s: &mut EditorSession) {
    if resp.dragged_by(PointerButton::Secondary) {
        let d = resp.drag_delta();
        camera.look(d.x, d.y);
    }
    if resp.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll != 0.0 {
            camera.dolly(scroll);
        }
    }
    let flying = resp.dragged_by(PointerButton::Secondary) || resp.hovered();
    if flying && !ui.memory(|m| m.focused().is_some()) {
        let (dt, fwd, right, up, fast) = ui.input(|i| {
            let ax =
                |p: egui::Key, n: egui::Key| (i.key_down(p) as i32 - i.key_down(n) as i32) as f32;
            (
                i.stable_dt,
                ax(egui::Key::W, egui::Key::S),
                ax(egui::Key::D, egui::Key::A),
                ax(egui::Key::E, egui::Key::Q),
                i.modifiers.shift,
            )
        });
        if fwd != 0.0 || right != 0.0 || up != 0.0 {
            camera.fly(Vec3::new(right, up, fwd), dt, fast);
            ui.ctx().request_repaint();
        }
    }
    if std::mem::take(&mut s.focus_request) {
        let dm = s.dm.borrow();
        if let Some(p) = s
            .primary()
            .and_then(|id| dm.property(id, sentez_types::names::Position))
            .and_then(|v| v.as_vector3())
        {
            let radius = s
                .primary()
                .and_then(|id| dm.property(id, sentez_types::names::Size))
                .and_then(|v| v.as_vector3())
                .map(|v| v.magnitude() * 0.5)
                .unwrap_or(2.0);
            camera.focus_on(p.to_glam(), radius);
        }
    }
    s.insert_point = camera.eye + camera.forward() * 16.0;
}
