//! `GpuRenderer`: consumes the same `Scene` and `Camera` as the CPU reference backend and keeps an
//! LDR output texture up to date.

use super::frame::{encode, tally, FramePlan};
use super::globals::{build as build_globals, FrameInputs};
use super::instances::Scratch;
use super::resources::{QualityBound, Resources};
use super::settings::{config, default_level, QualityLevel};

fn outline_color() -> [f32; 3] {
    let c = crate::style::style().selection.outline;
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}

use super::shadow_fit::fit;
use super::stats::{FrameStats, GpuTimer};
use super::targets::Targets;
use crate::camera::Camera;
use crate::cull::{self, Frustum};
use crate::scene::Scene;
use sentez_types::glam::{Mat4, Vec3};
use std::sync::Arc;

pub struct GpuRenderer {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    max_msaa: u32,
    res: Resources,
    quality: QualityBound,
    targets: Option<Targets>,
    generation: u64,
    timer: Option<GpuTimer>,
    stats: FrameStats,
    /// Signature of the last shadow map: scene content, sun direction, quality and framing.
    scratch: Scratch,
    visible: Vec<usize>,
    uploaded: Vec<u8>,
    shadow_signature: u64,
    /// Bumped whenever `render` submits work, so the UI knows when to repaint.
    frame_serial: u64,
    scale: f32,
}

/// Everything that makes the shadow map valid for reuse.
fn shadow_signature(
    scene: &Scene,
    to_sun: Vec3,
    level: &QualityLevel,
    light_matrix: [Mat4; 2],
    bounds: &[(Vec3, f32)],
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    scene.parts.len().hash(&mut h);
    for p in &scene.parts {
        p.id.0.hash(&mut h);
        let c = p.cframe.position;
        let s = p.size;
        for v in [c.x, c.y, c.z, s.x, s.y, s.z, p.transparency, p.reflectance] {
            v.to_bits().hash(&mut h);
        }
        (p.shape as u8).hash(&mut h);
        p.cframe
            .rotation
            .to_cols_array()
            .map(f32::to_bits)
            .hash(&mut h);
        p.material.hash(&mut h);
    }
    for v in to_sun.to_array() {
        v.to_bits().hash(&mut h);
    }
    level.shadow_map.hash(&mut h);
    level.pcf_radius.to_bits().hash(&mut h);
    for v in light_matrix.iter().flat_map(Mat4::to_cols_array) {
        v.to_bits().hash(&mut h);
    }
    for (c, r) in bounds {
        for v in [c.x, c.y, c.z, *r] {
            v.to_bits().hash(&mut h);
        }
    }
    h.finish()
}

/// Highest MSAA sample count (1 or 4; 2 is not guaranteed by WebGPU) for the HDR colour format.
pub fn max_msaa(adapter: &wgpu::Adapter) -> u32 {
    let flags = adapter
        .get_texture_format_features(super::pipelines::HDR_FORMAT)
        .flags;
    if flags.sample_count_supported(4) {
        4
    } else {
        1
    }
}

impl GpuRenderer {
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        level: &QualityLevel,
        max_msaa: u32,
    ) -> Self {
        let res = Resources::new(&device, &queue);
        let quality = QualityBound::new(&device, &res, level, max_msaa);
        let timer = GpuTimer::new(&device, &queue);
        Self {
            device,
            queue,
            max_msaa,
            timer,
            stats: FrameStats::default(),
            res,
            quality,
            targets: None,
            generation: 0,
            scratch: Scratch::default(),
            visible: Vec::new(),
            uploaded: Vec::new(),
            shadow_signature: u64::MAX,
            frame_serial: 0,
            scale: 1.0,
        }
    }

    pub fn with_default_quality(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        max_msaa: u32,
    ) -> Self {
        Self::new(device, queue, default_level(), max_msaa)
    }

    pub fn stats(&self) -> &FrameStats {
        &self.stats
    }

    pub fn level(&self) -> &QualityLevel {
        &self.quality.level
    }

    pub fn samples(&self) -> u32 {
        self.quality.samples
    }

    pub fn set_quality(&mut self, level: &QualityLevel) {
        if &self.quality.level == level {
            return;
        }
        self.quality = QualityBound::new(&self.device, &self.res, level, self.max_msaa);
        self.shadow_signature = u64::MAX;
        self.targets = None;
        self.generation += 1;
    }

    /// Bumps whenever the output texture is recreated, so a UI cache knows to re-register it.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Bumps on every submitted frame.
    pub fn frame_serial(&self) -> u64 {
        self.frame_serial
    }

    /// Render scale below 1.0 renders fewer pixels than the viewport shows (dynamic resolution).
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale.clamp(0.35, 1.0);
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn output_texture(&self) -> Option<&wgpu::Texture> {
        self.targets.as_ref().map(|t| &t.output)
    }

    pub fn output_view(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref().map(|t| &t.output_view)
    }

    fn ensure_targets(&mut self, size: (u32, u32)) {
        let stale = self
            .targets
            .as_ref()
            .is_none_or(|t| t.size != size || t.samples != self.quality.samples);
        if stale {
            self.targets = Some(Targets::new(
                &self.device,
                self.res.layouts.post(self.quality.samples),
                &self.res.globals,
                &self.res.post_sampler,
                size,
                self.quality.samples,
            ));
            self.generation += 1;
        }
    }

    pub fn render(&mut self, scene: &Scene, camera: &Camera, width: u32, height: u32) {
        self.render_selection(scene, camera, width, height, &[]);
    }

    /// `selection` non-empty adds the silhouette pass for those parts; empty skips it entirely.
    pub fn render_selection(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        width: u32,
        height: u32,
        selection: &[sentez_types::InstanceId],
    ) {
        let started = std::time::Instant::now();
        if let Some(t) = &mut self.timer {
            t.poll(&self.device);
        }
        let size = (
            ((width as f32 * self.scale).round() as u32).max(1),
            ((height as f32 * self.scale).round() as u32).max(1),
        );
        self.ensure_targets(size);
        let aspect = size.0 as f32 / size.1 as f32;
        let frustum = Frustum::for_camera(camera, aspect);
        let proj_scale = (size.1 as f32 * 0.5) / (camera.fov_degrees.to_radians() * 0.5).tan();
        let cull_stats = cull::visible_into(
            &scene.parts,
            &frustum,
            camera.eye,
            proj_scale,
            &mut self.visible,
        );
        let batches = self
            .scratch
            .prepare(scene, camera.eye, Some(&self.visible), selection);
        self.res
            .ensure_instances(&self.device, batches.instances.len());
        let bytes = bytemuck::cast_slice(&batches.instances);
        if let Some(offset) = dirty_offset(&self.uploaded, bytes) {
            self.queue
                .write_buffer(&self.res.instances, offset as u64, &bytes[offset..]);
            self.uploaded.truncate(offset);
            self.uploaded.extend_from_slice(&bytes[offset..]);
        }
        let to_sun = (-scene.light_dir).normalize();
        let distance = config().atmosphere.shadow_distance;
        let shadows = scene.sky_settings.lighting.shadows.unwrap_or(true)
            && to_sun.y > 0.02
            && !batches.instances.is_empty();
        let (light_matrix, texel_world) = if shadows {
            let focus: Vec3 = camera.eye + camera.forward() * (distance * 0.4);
            let f = fit(
                to_sun,
                focus,
                distance,
                self.quality.level.shadow_map,
                &batches.bounds,
            );
            (f.matrix, f.texel_world)
        } else {
            (Mat4::IDENTITY, 1.0)
        };
        let near = distance * self.quality.level.near_fraction;
        let near_matrix = if shadows && near > 0. {
            fit(
                to_sun,
                camera.eye + camera.forward() * (near * 0.4),
                near,
                self.quality.level.shadow_map,
                &batches.bounds,
            )
            .matrix
        } else {
            light_matrix
        };
        let signature = if shadows {
            shadow_signature(
                scene,
                to_sun,
                &self.quality.level,
                [light_matrix, near_matrix],
                &batches.bounds,
            )
        } else {
            u64::MAX
        };
        let draw_shadows = shadows && signature != self.shadow_signature;
        self.shadow_signature = signature;
        self.res.images.sync(&self.queue, &scene.sky_settings);
        let globals = build_globals(&FrameInputs {
            scene,
            camera,
            size,
            level: &self.quality.level,
            light_matrix,
            near_matrix,
            texel_world,
            shadows,
            outline: (!selection.is_empty()).then_some(outline_color()),
        });
        self.queue
            .write_buffer(&self.res.globals, 0, bytemuck::bytes_of(&globals));
        let build_ms = started.elapsed().as_secs_f32() * 1000.0;
        let recording = std::time::Instant::now();
        let targets = self.targets.as_ref().expect("targets were just created");
        let plan = FramePlan {
            effects: globals.post[3] > 0.
                || globals.screen[1] > 0.
                || globals.rays[0] > 0.
                || globals.dof[2] > 0.
                || globals.dof[3] > 0.,
            res: &self.res,
            quality: &self.quality,
            targets,
            batches,
            shadows,
            draw_shadows,
            outline: !selection.is_empty(),
            timer: self.timer.as_ref().filter(|t| t.armed()),
        };
        let timed = plan.timer.is_some();
        let (draw_calls, triangles) = tally(&plan);
        let commands = encode(&self.device, &plan);
        self.queue.submit([commands]);
        if timed {
            if let Some(t) = &self.timer {
                t.after_submit();
            }
        }
        self.frame_serial += 1;
        self.stats = FrameStats {
            draw_calls,
            instances: batches.instances.len() as u32,
            triangles,
            build_ms,
            record_ms: recording.elapsed().as_secs_f32() * 1000.0,
            shadow_drawn: shadows,
            shadow_cached: shadows && !draw_shadows,
            cull: cull_stats,
            gpu: self.timer.as_ref().and_then(|t| t.last()),
        };
    }
}

fn dirty_offset(old: &[u8], new: &[u8]) -> Option<usize> {
    if old.starts_with(new) {
        return None;
    }
    // Growth can replace the entire GPU buffer.
    if new.len() > old.len() {
        return Some(0);
    }
    let stride = super::instances::INSTANCE_STRIDE as usize;
    old.chunks_exact(stride)
        .zip(new.chunks_exact(stride))
        .position(|(a, b)| a != b)
        .map(|n| n * stride)
}
#[test]
fn unchanged_instance_prefix_is_not_uploaded() {
    let n = super::instances::INSTANCE_STRIDE as usize;
    let mut bytes = vec![0; n * 2];
    let prior = bytes.clone();
    assert_eq!(dirty_offset(&prior, &bytes), None);
    assert_eq!(dirty_offset(&prior, &bytes[..n]), None);
    bytes[n + 1] = 1;
    assert_eq!(dirty_offset(&prior, &bytes), Some(n));
    assert_eq!(dirty_offset(&prior[..n], &bytes), Some(0));
}
