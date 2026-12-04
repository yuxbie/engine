//! The 3D view: Studio-style camera, selection, transform gizmos, drawn through `sn-render`.

mod camera_input;
mod camera_sync;
mod outline;
mod transform_tool;

use crate::gizmo::View;
use crate::gpu_viewport::GpuViewport;
use crate::scene_texture::SceneTexture;
use crate::session::EditorSession;
use camera_sync::CameraSync;
use egui::{Color32, Sense};
use sn_render::{camera::Camera, pick::pick};
use sn_types::glam::Vec2;
use transform_tool::TransformTool;

#[derive(Default)]
pub struct Viewport {
    pub camera: Camera,
    scene_texture: SceneTexture,
    gpu: Option<GpuViewport>,
    tool: TransformTool,
    camera_sync: CameraSync,
    game_view: Camera,
}

impl Viewport {
    pub fn attach_gpu(&mut self, state: egui_wgpu::RenderState) {
        self.gpu = Some(GpuViewport::new(state));
    }

    pub fn gpu_mut(&mut self) -> Option<&mut GpuViewport> {
        self.gpu.as_mut()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let playing = s.is_playing();
        if playing {
            if let Some(cam) = camera_sync::game_camera(&s.dm.borrow()) {
                self.game_view = cam;
            }
        } else {
            camera_input::update(ui, &resp, &mut self.camera, s);
            self.camera_sync
                .sync(&mut s.dm.borrow_mut(), &mut self.camera);
        }
        let camera = if playing {
            self.game_view.clone()
        } else {
            self.camera.clone()
        };

        let scene = sn_render::extract(&s.dm.borrow());
        match &mut self.gpu {
            Some(gpu) => gpu.paint(&painter, rect, &scene, &camera),
            None => self.scene_texture.paint(&painter, rect, &scene, &camera),
        }

        let view = View {
            camera: &camera,
            rect,
        };
        outline::paint(&painter, &view, &scene, &s.selection);
        let over_gizmo = self.tool.show(ui, &resp, &painter, &view, s);

        if resp.clicked_by(egui::PointerButton::Primary) && !over_gizmo {
            if let Some(p) = resp.interact_pointer_pos() {
                let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
                let local = p - rect.min;
                let ray = camera.ray(Vec2::new(local.x, local.y), size);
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
