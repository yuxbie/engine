//! The 3D view: Studio-style camera, selection, transform gizmos, drawn through `sentez-render`.

mod camera_input;
pub(crate) mod camera_sync;
mod capture;
mod outline;
mod play_input;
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
    pub flag: Option<&'static str>,
    pub grid: bool,
    pub camera: Camera,
    pub(crate) capture: capture::Capture,
    motion: camera_input::Motion,
    scene_texture: SceneTexture,
    scene_cache: SceneCache,
    gpu: Option<GpuViewport>,
    tool: TransformTool,
    highlight: outline::Highlight,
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
        let client = s
            .play
            .as_ref()
            .filter(|play| play.runtime.mode() == sentez_luau::RunMode::Play);
        if let Some(play) = client.filter(|p| !p.paused) {
            let (visible, mode) = play.runtime.cursor().unwrap_or((true, String::new()));
            let drag = self.capture.update(&resp, Some(&mode));
            if !visible && resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::None);
            }
            play_input::update(
                ui,
                &resp,
                &play.runtime,
                self.capture.active() || drag.is_some(),
            );
        }
        let game_view = client.is_some();
        if game_view {
            if let Some(cam) = camera_sync::game_camera(&s.dm.borrow()) {
                self.game_view = cam;
            }
        } else {
            let drag = self.capture.update(&resp, None);
            self.motion.update(ui, &resp, &mut self.camera, s, drag);
            self.camera_sync
                .sync(&mut s.dm.borrow_mut(), &mut self.camera);
        }
        let camera = if game_view {
            self.game_view.clone()
        } else {
            self.camera.clone()
        };

        let extract_started = std::time::Instant::now();
        self.scene_cache
            .project(s.documents.epoch, s.path.as_deref());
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
        self.highlight.sync(s, scene, self.scene_cache.view().key);
        let view = View {
            camera: &camera,
            rect,
        };
        let pointer = resp
            .hover_pos()
            .filter(|_| !playing && !ui.input(|i| i.pointer.any_down()));
        self.highlight.hover(scene, &view, pointer);
        match &mut self.gpu {
            Some(gpu) => gpu.paint(
                &painter,
                rect,
                &self.scene_cache.view(),
                &camera,
                &self.highlight.ids,
            ),
            None => self
                .scene_texture
                .paint(&painter, rect, &self.scene_cache.view(), &camera),
        }
        if self.grid && !playing {
            grid(
                &camera,
                rect,
                &painter,
                s.snap.move_step,
                ui.visuals().weak_text_color(),
            );
        }
        if self.flag.is_some()
            && ui.input(|i| i.key_pressed(sentez_render::ui_data::VIEWPORT_CANCEL))
        {
            self.flag = None;
        }
        if let Some(prop) = self.flag {
            painter.text(
                rect.left_top(),
                egui::Align2::LEFT_TOP,
                format!("{prop} · Esc"),
                egui::FontId::default(),
                ui.visuals().strong_text_color(),
            );
        }
        self.highlight
            .paint(&painter, &view, scene, s, self.gpu.is_some());
        let over_gizmo =
            self.flag.is_none() && self.tool.show(ui, &resp, &painter, &view, s, scene);

        if resp.clicked_by(egui::PointerButton::Primary) && !over_gizmo {
            if let Some(p) = resp.interact_pointer_pos() {
                let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
                let local = p - rect.min;
                let ray = camera.ray(Vec2::new(local.x, local.y), size);
                let additive = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                match pick(self.scene_cache.scene(), ray) {
                    Some((id, _)) => {
                        s.select(id, additive && self.flag.is_none());
                        if let Some(prop) = self.flag.filter(|_| !playing) {
                            s.toggle_flag_on_selection(prop);
                        }
                    }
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
fn grid(cam: &Camera, r: egui::Rect, p: &egui::Painter, step: f32, color: egui::Color32) {
    use sentez_types::glam::Vec3;
    if !step.is_finite() || step <= 0. {
        return;
    }
    let size = Vec2::new(r.width(), r.height());
    let center = (cam.eye / step).round() * step;
    let origin = Vec3::new(center.x, 0., center.z);
    #[derive(serde::Deserialize)]
    struct Grid {
        extent: i32,
        stroke: f32,
        opacity: f32,
    }
    static STYLE: std::sync::LazyLock<Grid> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!("../../../../data/theme/grid.toml")).unwrap()
    });
    let extent = STYLE.extent;
    for axis in [Vec3::X, Vec3::Z] {
        let across = Vec3::ONE - Vec3::Y - axis;
        for j in -extent..=extent {
            let a = origin + axis * j as f32 * step;
            let mut last = None;
            for i in -extent..=extent {
                let point = cam
                    .world_to_screen(a + across * i as f32 * step, size)
                    .map(|v| r.min + egui::vec2(v.x, v.y));
                if let (Some(u), Some(v)) = (last, point) {
                    p.line_segment(
                        [u, v],
                        egui::Stroke::new(STYLE.stroke, color.gamma_multiply(STYLE.opacity)),
                    );
                }
                last = point;
            }
        }
    }
}
