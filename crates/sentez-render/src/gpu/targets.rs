//! Size-dependent render targets: MSAA colour + depth, resolved HDR, and the final LDR output.

use super::pipelines::{DEPTH_FORMAT, HDR_FORMAT, OUTPUT_FORMAT};
use wgpu::*;

pub struct Targets {
    pub size: (u32, u32),
    pub samples: u32,
    pub msaa_color: Option<TextureView>,
    pub hdr: TextureView,
    pub depth: TextureView,
    pub output: Texture,
    pub output_view: TextureView,
    pub post_bind: BindGroup,
}

fn texture(
    device: &Device,
    label: &str,
    size: (u32, u32),
    samples: u32,
    format: TextureFormat,
    usage: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

impl Targets {
    pub fn new(
        device: &Device,
        post_layout: &BindGroupLayout,
        globals: &Buffer,
        sampler: &Sampler,
        size: (u32, u32),
        samples: u32,
    ) -> Self {
        let attach = TextureUsages::RENDER_ATTACHMENT;
        let msaa_color = (samples > 1).then(|| {
            texture(device, "msaa-color", size, samples, HDR_FORMAT, attach)
                .create_view(&Default::default())
        });
        let hdr = texture(
            device,
            "hdr",
            size,
            1,
            HDR_FORMAT,
            attach | TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let depth = texture(
            device,
            "depth",
            size,
            samples,
            DEPTH_FORMAT,
            attach | TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let output = texture(
            device,
            "viewport-output",
            size,
            1,
            OUTPUT_FORMAT,
            attach | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC,
        );
        let output_view = output.create_view(&Default::default());
        let post_bind = device.create_bind_group(&BindGroupDescriptor {
            label: Some("post-bind"),
            layout: post_layout,
            entries: &[
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(&depth),
                },
                BindGroupEntry {
                    binding: 0,
                    resource: globals.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&hdr),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            size,
            samples,
            msaa_color,
            hdr,
            depth,
            output,
            output_view,
            post_bind,
        }
    }
}
