//! Shows the wgpu renderer's output in the viewport: the scene is drawn into an offscreen texture
//! that is registered with egui_wgpu and painted as an image.

use crate::scene_texture::view_key;
use crate::scene_update::SceneView;
use crate::settings::RenderSettings;
use egui::{Color32, Painter, Rect};
use egui_wgpu::RenderState;
use sentez_render::gpu::{
    default_level, describe_adapter, max_msaa, AdapterReport, FrameStats, GpuRenderer,
};
use sentez_render::Camera;

pub struct GpuViewport {
    state: RenderState,
    renderer: GpuRenderer,
    texture: Option<egui::TextureId>,
    generation: u64,
    selected: Vec<sentez_types::InstanceId>,
    drawn: Option<(u64, u64)>,
    report: AdapterReport,
    pose: Option<u64>,
    dynamic: bool,
    base_scale: f32,
    last_motion: Option<std::time::Instant>,
    drawn_scale: f32,
}

impl GpuViewport {
    pub fn new(state: RenderState) -> Self {
        let report = describe_adapter(&state.adapter.get_info());
        let settings = RenderSettings::load();
        let wanted = settings.level(default_level(), report.software);
        let mut renderer = GpuRenderer::new(
            state.device.clone(),
            state.queue.clone(),
            &wanted,
            max_msaa(&state.adapter),
        );
        renderer.set_scale(settings.render_scale);
        Self {
            state,
            renderer,
            texture: None,
            generation: u64::MAX,
            selected: Vec::new(),
            drawn: None,
            report,
            pose: None,
            dynamic: settings.dynamic_resolution,
            base_scale: settings.render_scale,
            last_motion: None,
            drawn_scale: settings.render_scale,
        }
    }

    /// Applies quality / MSAA / shadow / scale changes from the Settings dialog, live.
    pub fn apply(&mut self, settings: &RenderSettings) {
        let level = settings.level(default_level(), self.report.software);
        if &level != self.renderer.level() {
            self.renderer.set_quality(&level);
            self.drawn = None;
        }
        self.base_scale = settings.render_scale;
        self.dynamic = settings.dynamic_resolution;
        if !self.dynamic {
            self.last_motion = None;
            self.renderer.set_scale(self.base_scale);
            self.drawn = None;
        }
    }

    pub fn report(&self) -> &AdapterReport {
        &self.report
    }

    pub fn frame_stats(&self) -> &FrameStats {
        self.renderer.stats()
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

    fn update_scale(&mut self, moving: bool, ctx: &egui::Context) {
        let style = &sentez_render::style().render;
        let settle = std::time::Duration::from_millis(style.settle_ms);
        if moving && self.dynamic {
            self.last_motion = Some(std::time::Instant::now());
        }
        let remaining = self
            .last_motion
            .and_then(|t| settle.checked_sub(t.elapsed()));
        let factor = match remaining.filter(|_| self.dynamic) {
            Some(wait) => {
                ctx.request_repaint_after(wait);
                style.draft_scale
            }
            None => 1.,
        };
        self.renderer.set_scale(self.base_scale * factor);
    }

    /// Resolves so the next paint draws even if nothing changed (Play mode, animation).
    pub fn invalidate(&mut self) {
        self.drawn = None;
    }

    pub fn paint(
        &mut self,
        painter: &Painter,
        rect: Rect,
        scene: &SceneView,
        camera: &Camera,
        selection: &[sentez_types::InstanceId],
    ) {
        let ppp = painter.ctx().pixels_per_point();
        let size = [
            ((rect.width() * ppp).round() as u32).max(1),
            ((rect.height() * ppp).round() as u32).max(1),
        ];
        let pose = view_key(camera, [0, 0]);
        let moving = self.pose.replace(pose).is_some_and(|old| old != pose);
        self.update_scale(moving, painter.ctx());
        let key = (
            scene.key,
            view_key(camera, [size[0] as usize, size[1] as usize]),
        );
        let scale = self.renderer.scale();
        if selection != self.selected
            || self.drawn != Some(key)
            || self.texture.is_none()
            || scale != self.drawn_scale
        {
            self.renderer
                .render_selection(scene.scene, camera, size[0], size[1], selection);
            self.selected.clear();
            self.selected.extend_from_slice(selection);
            self.drawn = Some(key);
            self.drawn_scale = scale;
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
