//! `GpuRenderer`: consumes the same `Scene` and `Camera` as the CPU reference backend and keeps an
//! LDR output texture up to date.

use super::frame::{encode, tally, FramePlan};
use super::globals::{build as build_globals, FrameInputs};
use super::instances::build as build_batches;
use super::resources::{QualityBound, Resources};
use super::settings::{config, default_level, QualityLevel};
use super::shadow_fit::fit;
use super::stats::{FrameStats, GpuTimer};
use super::targets::Targets;
use crate::camera::Camera;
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
        self.targets = None;
        self.generation += 1;
    }

    /// Bumps whenever the output texture is recreated, so a UI cache knows to re-register it.
    pub fn generation(&self) -> u64 {
        self.generation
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
                &self.res.layouts.post,
                &self.res.globals,
                &self.res.post_sampler,
                size,
                self.quality.samples,
            ));
            self.generation += 1;
        }
    }

    pub fn render(&mut self, scene: &Scene, camera: &Camera, width: u32, height: u32) {
        let started = std::time::Instant::now();
        if let Some(t) = &mut self.timer {
            t.poll(&self.device);
        }
        let size = (width.max(1), height.max(1));
        self.ensure_targets(size);
        let batches = build_batches(scene, camera.eye);
        self.res
            .ensure_instances(&self.device, batches.instances.len());
        if !batches.instances.is_empty() {
            self.queue.write_buffer(
                &self.res.instances,
                0,
                bytemuck::cast_slice(&batches.instances),
            );
        }
        let to_sun = (-scene.light_dir).normalize();
        let distance = config().atmosphere.shadow_distance;
        let shadows = to_sun.y > 0.02 && !scene.parts.is_empty();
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
        let globals = build_globals(&FrameInputs {
            scene,
            camera,
            size,
            level: &self.quality.level,
            light_matrix,
            texel_world,
            shadows,
        });
        self.queue
            .write_buffer(&self.res.globals, 0, bytemuck::bytes_of(&globals));
        let build_ms = started.elapsed().as_secs_f32() * 1000.0;
        let recording = std::time::Instant::now();
        let targets = self.targets.as_ref().expect("targets were just created");
        let plan = FramePlan {
            res: &self.res,
            quality: &self.quality,
            targets,
            batches: &batches,
            shadows,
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
        self.stats = FrameStats {
            draw_calls,
            instances: batches.instances.len() as u32,
            triangles,
            build_ms,
            record_ms: recording.elapsed().as_secs_f32() * 1000.0,
            shadow_drawn: shadows,
            gpu: self.timer.as_ref().and_then(|t| t.last()),
        };
    }
}
