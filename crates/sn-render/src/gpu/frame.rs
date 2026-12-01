//! Records one frame: sun shadow depth, MSAA scene (opaque, sky, transparent), post to the output.

use super::geometry::SHAPES;
use super::instances::Batches;
use super::resources::{QualityBound, Resources};
use super::targets::Targets;
use wgpu::*;

pub struct FramePlan<'a> {
    pub res: &'a Resources,
    pub quality: &'a QualityBound,
    pub targets: &'a Targets,
    pub batches: &'a Batches,
    pub shadows: bool,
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

fn shadow_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("sun-shadow"),
        color_attachments: &[],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &plan.quality.shadow_view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.shadow);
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
                store: StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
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
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.post);
    pass.set_bind_group(0, &plan.targets.post_bind, &[]);
    pass.draw(0..3, 0..1);
}

pub fn encode(device: &Device, plan: &FramePlan) -> CommandBuffer {
    let mut enc = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("viewport-frame"),
    });
    if plan.shadows {
        shadow_pass(&mut enc, plan);
    }
    scene_pass(&mut enc, plan);
    post_pass(&mut enc, plan);
    enc.finish()
}
