//! Records one frame: sun shadow depth, MSAA scene (opaque, sky, transparent), post to the output.

use super::geometry::SHAPES;
use super::instances::Batches;
use super::resources::{QualityBound, Resources};
use super::stats::{GpuTimer, PASS_POST, PASS_SCENE, PASS_SHADOW};
use super::targets::Targets;
use wgpu::*;

pub struct FramePlan<'a> {
    pub res: &'a Resources,
    pub quality: &'a QualityBound,
    pub targets: &'a Targets,
    pub batches: &'a Batches,
    pub shadows: bool,
    /// False when the shadow map from the previous frame is still valid.
    pub draw_shadows: bool,
    /// Selection outline; only when something is selected.
    pub outline: bool,
    pub effects: bool,
    pub timer: Option<&'a GpuTimer>,
}

fn bind_geometry<'a>(pass: &mut RenderPass<'a>, res: &'a Resources) {
    pass.set_vertex_buffer(0, res.geometry.vertices.slice(..));
    pass.set_vertex_buffer(1, res.instances.slice(..));
    pass.set_index_buffer(res.geometry.indices.slice(..), IndexFormat::Uint32);
}

fn draw_opaque(pass: &mut RenderPass<'_>, plan: &FramePlan) {
    for i in 0..SHAPES.len() {
        let instances = plan.batches.opaque[i].clone();
        if !instances.is_empty() {
            pass.draw_indexed(plan.res.geometry.ranges[i].clone(), 0, instances);
        }
    }
}

fn shadow_pass(enc: &mut CommandEncoder, plan: &FramePlan, layer: usize) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("sun-shadow"),
        color_attachments: &[],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &plan.quality.shadow_view[layer],
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: plan.timer.map(|t| {
            let mut writes = t.writes(PASS_SHADOW);
            if layer > 0 {
                writes.beginning_of_pass_write_index = None;
            }
            if layer + 1 < plan.quality.shadow_view.len() {
                writes.end_of_pass_write_index = None;
            }
            writes
        }),
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.shadow[layer]);
    pass.set_bind_group(0, &plan.quality.shadow_bind, &[]);
    bind_geometry(&mut pass, plan.res);
    draw_opaque(&mut pass, plan);
    for &i in &plan.batches.transparent_casters {
        let (instance, shape) = plan.batches.transparent[i];
        pass.draw_indexed(
            plan.res.geometry.ranges[shape].clone(),
            0,
            instance..instance + 1,
        );
    }
}

fn scene_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let t = plan.targets;
    let (view, resolve) = match &t.msaa_color {
        Some(msaa) => (msaa, Some(&t.hdr)),
        None => (&t.hdr, None),
    };
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            resolve_target: resolve,
            ops: Operations {
                load: LoadOp::Clear(Color::BLACK),
                store: if resolve.is_some() {
                    StoreOp::Discard
                } else {
                    StoreOp::Store
                },
            },
        })],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &t.depth,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(0.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: plan.timer.map(|t| t.writes(PASS_SCENE)),
        occlusion_query_set: None,
    });
    pass.set_bind_group(0, &plan.quality.scene_bind, &[]);
    pass.set_pipeline(&plan.quality.pipelines.opaque);
    bind_geometry(&mut pass, plan.res);
    draw_opaque(&mut pass, plan);
    pass.set_pipeline(&plan.quality.pipelines.sky);
    pass.draw(0..3, 0..1);
    if !plan.batches.transparent.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.transparent);
        bind_geometry(&mut pass, plan.res);
        for &(instance, shape) in &plan.batches.transparent {
            pass.draw_indexed(
                plan.res.geometry.ranges[shape].clone(),
                0,
                instance..instance + 1,
            );
        }
    }
    if plan.outline && !plan.batches.selected.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.outline);
        bind_geometry(&mut pass, plan.res);
        for &(instance, shape) in &plan.batches.selected {
            pass.draw_indexed(
                plan.res.geometry.ranges[shape].clone(),
                0,
                instance..instance + 1,
            );
        }
    }
}

fn post_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("post"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: &plan.targets.output_view,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color::BLACK),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: plan.timer.map(|t| t.writes(PASS_POST)),
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.post[usize::from(plan.effects)]);
    pass.set_bind_group(0, &plan.targets.post_bind, &[]);
    pass.draw(0..3, 0..1);
}

pub fn encode(device: &Device, plan: &FramePlan) -> CommandBuffer {
    let mut enc = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("viewport-frame"),
    });
    if plan.shadows && plan.draw_shadows {
        for i in 0..plan.quality.shadow_view.len() {
            shadow_pass(&mut enc, plan, i);
        }
    }
    scene_pass(&mut enc, plan);
    post_pass(&mut enc, plan);
    if let Some(timer) = plan.timer {
        timer.resolve(&mut enc, [plan.shadows && plan.draw_shadows, true, true]);
    }
    enc.finish()
}

/// Draw calls and triangles the plan issues.
pub fn tally(plan: &FramePlan) -> (u32, u64) {
    let b = plan.batches;
    let tris = |shape: usize, n: u64| (plan.res.geometry.ranges[shape].len() as u64 / 3) * n;
    // Full-screen triangle for the sky, full-screen triangle for post.
    let mut draws = 2u32;
    draws += plan.batches.selected.len() as u32;
    let mut triangles = 0u64;
    for (i, opaque) in b.opaque.iter().enumerate() {
        let n = opaque.len() as u64;
        if n > 0 {
            let passes = if plan.shadows && plan.draw_shadows {
                1 + plan.quality.shadow_view.len() as u32
            } else {
                1
            };
            draws += passes;
            triangles += tris(i, n) * passes as u64;
        }
    }
    for &(_, shape) in &b.transparent {
        draws += 1;
        triangles += tris(shape, 1);
    }
    if plan.shadows && plan.draw_shadows {
        for &i in &b.transparent_casters {
            draws += plan.quality.shadow_view.len() as u32;
            triangles += tris(b.transparent[i].1, plan.quality.shadow_view.len() as u64);
        }
    }
    (draws, triangles)
}
