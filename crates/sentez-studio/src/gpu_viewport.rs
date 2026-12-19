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
    drawn: Option<(u64, u64, u64, u64)>,
    report: AdapterReport,
    /// Render scale below 1.0 while the user is dragging the camera (dynamic resolution).
    drag_scale: f32,
    dynamic: bool,
    base_scale: f32,
    motion: Motion,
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
            drawn: None,
            report,
            drag_scale: settings.render_scale,
            dynamic: settings.dynamic_resolution,
            base_scale: settings.render_scale,
            motion: Motion::default(),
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
            self.drag_scale = self.base_scale;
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

    fn update_scale(&mut self, camera: &Camera, ctx: &egui::Context) {
        let cfg = sentez_render::gpu::config();
        let factor = if self.report.software {
            cfg.software_motion_scale
        } else {
            cfg.motion_scale
        };
        let active = self.motion.update(camera, ctx);
        self.drag_scale = if active && self.dynamic {
            self.base_scale * factor
        } else {
            self.base_scale
        };
        self.renderer.set_scale(self.drag_scale);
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
        self.update_scale(camera, painter.ctx());
        let key = (
            scene.key,
            view_key(camera, [size[0] as usize, size[1] as usize]),
            selection.len() as u64,
            selection_key(selection),
        );
        let scale = self.renderer.scale();
        if self.drawn != Some(key) || self.texture.is_none() || scale != self.drawn_scale {
            self.renderer
                .render_selection(scene.scene, camera, size[0], size[1], selection);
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

fn selection_key(ids: &[sentez_types::InstanceId]) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    ids.hash(&mut h);
    h.finish()
}
#[test]
fn changed_secondary_selection() {
    use sentez_types::InstanceId as Id;
    assert_ne!(
        selection_key(&[Id(1), Id(2)]),
        selection_key(&[Id(1), Id(3)])
    );
}

use std::time::{Duration, Instant};
#[derive(Default)]
pub(crate) struct Motion {
    pose: Option<u64>,
    last: Option<Instant>,
    switched: Option<Instant>,
    draft: bool,
}
impl Motion {
    pub fn update(&mut self, cam: &Camera, ctx: &egui::Context) -> bool {
        let key = view_key(cam, [0, 0]);
        let moving = self.pose.replace(key).is_some_and(|old| old != key);
        if let Some(delay) = self.tick(Instant::now(), moving) {
            ctx.request_repaint_after(delay);
        }
        self.draft
    }
    fn tick(&mut self, now: Instant, moving: bool) -> Option<Duration> {
        let c = sentez_render::gpu::config();
        if moving {
            self.last = Some(now);
        }
        let expires = self.last? + Duration::from_millis(c.settle_ms);
        let desired = now < expires;
        if desired != self.draft {
            if let Some(last) = self.switched {
                let ready = last + Duration::from_millis(c.switch_ms);
                if ready > now {
                    return Some(ready - now);
                }
            }
            self.switched = Some(now);
            self.draft = desired;
        }
        desired.then(|| expires - now)
    }
}
#[test]
fn motion_hysteresis() {
    let mut m = Motion::default();
    let t = Instant::now();
    assert_eq!(m.tick(t, false), None);
    let delay = m.tick(t, true).unwrap();
    assert!(m.draft);
    m.tick(t + delay / 2, false);
    assert!(m.draft);
    assert_eq!(m.tick(t + delay, false), None);
    assert!(!m.draft);
    assert!(m.tick(t + delay, true).is_some());
    assert!(!m.draft);
}
