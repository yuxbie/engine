//! Shows the wgpu renderer's output in the viewport: the scene is drawn into an offscreen texture
//! that is registered with egui_wgpu and painted as an image.

use crate::scene_texture::view_key;
use crate::scene_update::SceneView;
use egui::{Color32, Painter, Rect};
use egui_wgpu::RenderState;
use sentez_render::gpu::{
    default_level, describe_adapter, level, max_msaa, AdapterReport, FrameStats, GpuRenderer,
};
use sentez_render::Camera;

pub struct GpuViewport {
    state: RenderState,
    renderer: GpuRenderer,
    texture: Option<egui::TextureId>,
    generation: u64,
    drawn: Option<(u64, u64)>,
    report: AdapterReport,
}

impl GpuViewport {
    pub fn new(state: RenderState) -> Self {
        let wanted = std::env::var("SENTEZ_RENDER_QUALITY")
            .ok()
            .and_then(|n| level(&n))
            .unwrap_or_else(default_level);
        let renderer = GpuRenderer::new(
            state.device.clone(),
            state.queue.clone(),
            wanted,
            max_msaa(&state.adapter),
        );
        let report = describe_adapter(&state.adapter.get_info());
        Self {
            state,
            renderer,
            texture: None,
            generation: u64::MAX,
            drawn: None,
            report,
        }
    }

    pub fn report(&self) -> &AdapterReport {
        &self.report
    }

    pub fn frame_stats(&self) -> &FrameStats {
        self.renderer.stats()
    }

    pub fn quality_name(&self) -> &str {
        &self.renderer.level().name
    }

    pub fn set_quality(&mut self, name: &str) -> bool {
        match level(name) {
            Some(l) => {
                self.renderer.set_quality(l);
                self.drawn = None;
                true
            }
            None => false,
        }
    }

    fn register(&mut self) {
        let Some(view) = self.renderer.output_view() else {
            return;
        };
        let mut egui_renderer = self.state.renderer.write();
        if let Some(old) = self.texture.take() {
            egui_renderer.free_texture(&old);
        }
        self.texture = Some(egui_renderer.register_native_texture(
            &self.state.device,
            view,
            wgpu::FilterMode::Linear,
        ));
        self.generation = self.renderer.generation();
    }

    pub fn paint(&mut self, painter: &Painter, rect: Rect, scene: &SceneView, camera: &Camera) {
        let ppp = painter.ctx().pixels_per_point();
        let size = [
            ((rect.width() * ppp).round() as u32).max(1),
            ((rect.height() * ppp).round() as u32).max(1),
        ];
        let key = (
            scene.key,
            view_key(camera, [size[0] as usize, size[1] as usize]),
        );
        if self.drawn != Some(key) || self.texture.is_none() {
            self.renderer.render(scene.scene, camera, size[0], size[1]);
            self.drawn = Some(key);
        }
        if self.texture.is_none() || self.generation != self.renderer.generation() {
            self.register();
        }
        if let Some(id) = self.texture {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(id, rect, uv, Color32::WHITE);
        }
    }
}
