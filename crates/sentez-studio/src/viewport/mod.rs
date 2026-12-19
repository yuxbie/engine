//! The 3D view: Studio-style camera, selection, transform gizmos, drawn through `sentez-render`.

mod camera_input;
pub(crate) mod camera_sync;
mod outline;
mod stats_overlay;
mod transform_tool;

use crate::gizmo::View;
use crate::gpu_viewport::GpuViewport;
use crate::perf::Perf;
use crate::scene_texture::SceneTexture;
use crate::scene_update::SceneCache;
use crate::session::EditorSession;
use camera_sync::CameraSync;
use egui::Sense;
use sentez_render::{camera::Camera, pick::pick};
use sentez_types::glam::Vec2;
use transform_tool::TransformTool;

#[derive(Default)]
pub struct Viewport {
    pub camera: Camera,
    scene_texture: SceneTexture,
    scene_cache: SceneCache,
    gpu: Option<GpuViewport>,
    tool: TransformTool,
    camera_sync: CameraSync,
    game_view: Camera,
    pub perf: Perf,
}

impl Viewport {
    pub fn apply_render_settings(&mut self, settings: &crate::settings::RenderSettings) {
        if let Some(gpu) = &mut self.gpu {
            gpu.apply(settings);
        }
    }

    pub fn gpu_mut(&mut self) -> Option<&mut GpuViewport> {
        self.gpu.as_mut()
    }

    pub fn attach_gpu(&mut self, state: egui_wgpu::RenderState) {
        let gpu = GpuViewport::new(state);
        self.perf.adapter = Some(gpu.report().clone());
        self.gpu = Some(gpu);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let playing = s.is_playing();
        if let Some(play) = &s.play {
            let (delta, wheel) = ui.input(|i| {
                (
                    if resp.dragged_by(egui::PointerButton::Secondary) {
                        i.pointer.delta()
                    } else {
                        egui::Vec2::ZERO
                    },
                    if resp.hovered() {
                        i.raw_scroll_delta.y
                    } else {
                        0.
                    },
                )
            });
            let _ = play
                .runtime
                .viewport(rect.width(), rect.height(), delta.x, delta.y, wheel);
        }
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

        let extract_started = std::time::Instant::now();
        if self.scene_cache.refresh(&s.dm.borrow()) {
            self.perf
                .extract
                .push(extract_started.elapsed().as_secs_f32() * 1000.0);
        }
        let scene = self.scene_cache.scene();
        self.perf.parts = scene.parts.len();
        self.perf.playing = playing;
        self.perf.selected = s.selection.len();
        self.perf.gpu_path = self.gpu.is_some();
        let outline = !s.selection.is_empty();
        match &mut self.gpu {
            Some(gpu) => gpu.paint(
                &painter,
                rect,
                &self.scene_cache.view(),
                &camera,
                &s.selection,
            ),
            None => self
                .scene_texture
                .paint(&painter, rect, &self.scene_cache.view(), &camera),
        }
        let view = View {
            camera: &camera,
            rect,
        };
        if outline {
            outline::paint(&painter, &view, self.scene_cache.scene(), &s.selection);
        }
        let over_gizmo = self.tool.show(ui, &resp, &painter, &view, s, scene);

        if resp.clicked_by(egui::PointerButton::Primary) && !over_gizmo {
            if let Some(p) = resp.interact_pointer_pos() {
                let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
                let local = p - rect.min;
                let ray = camera.ray(Vec2::new(local.x, local.y), size);
                let additive = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                match pick(self.scene_cache.scene(), ray) {
                    Some((id, _)) => s.select(id, additive),
                    None if !additive => s.clear_selection(),
                    None => {}
                }
            }
        }
        if let Some(gpu) = &self.gpu {
            let stats = gpu.frame_stats().clone();
            self.perf.shadow_cached = stats.shadow_cached;
            self.perf.cull = stats.cull;
            self.perf.render = Some(stats);
        }
        self.perf.outline = outline;
        if self.perf.show {
            stats_overlay::paint(&painter, rect, &self.perf);
        }
    }
}
