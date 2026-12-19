//! GPU objects that live as long as the device: geometry, textures, uniform buffers, layouts.
//! `QualityBound` holds what changes with the quality level.

use super::geometry::Geometry;
use super::globals::Globals;
use super::instances::INSTANCE_STRIDE;
use super::material_table::{table, MAX_MATERIALS, VEC4_PER_MATERIAL};
use super::pipelines::{Layouts, Pipelines};
use super::settings::QualityLevel;
use super::texture_pack::TexturePack;
use wgpu::*;

pub struct Resources {
    pub layouts: Layouts,
    pub geometry: Geometry,
    pub pack: TexturePack,
    pub images: super::sky_images::Images,
    pub panorama: TextureView,
    pub globals: Buffer,
    pub materials: Buffer,
    pub post_sampler: Sampler,
    pub instances: Buffer,
    pub instance_capacity: u64,
}

fn instance_buffer(device: &Device, count: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("instances"),
        size: count * INSTANCE_STRIDE,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Resources {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        use wgpu::util::DeviceExt;
        let panorama = device
            .create_texture_with_data(
                queue,
                &TextureDescriptor {
                    label: Some("panorama"),
                    size: Extent3d {
                        width: 2048,
                        height: 1024,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::R8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                wgpu::util::TextureDataOrder::LayerMajor,
                crate::ui_data::PANORAMA,
            )
            .create_view(&Default::default());
        let pack = TexturePack::load(device, queue);
        let materials = device.create_buffer(&BufferDescriptor {
            label: Some("materials"),
            size: (MAX_MATERIALS * VEC4_PER_MATERIAL * 16) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(
            &materials,
            0,
            bytemuck::cast_slice(&table().uniform_data(&pack)),
        );
        let globals = device.create_buffer(&BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            layouts: Layouts::new(device),
            geometry: Geometry::new(device),
            pack,
            images: super::sky_images::Images::new(device),
            panorama,
            globals,
            materials,
            post_sampler: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                address_mode_u: AddressMode::ClampToEdge,
                address_mode_v: AddressMode::ClampToEdge,
                ..Default::default()
            }),
            instances: instance_buffer(device, 256),
            instance_capacity: 256,
        }
    }

    pub fn ensure_instances(&mut self, device: &Device, count: usize) {
        if count as u64 > self.instance_capacity {
            self.instance_capacity = (count as u64).next_power_of_two();
            self.instances = instance_buffer(device, self.instance_capacity);
        }
    }
}

pub struct QualityBound {
    pub level: QualityLevel,
    pub samples: u32,
    pub pipelines: Pipelines,
    pub shadow_view: Vec<TextureView>,
    pub shadow_bind: BindGroup,
    pub scene_bind: BindGroup,
}

fn entry(binding: u32, resource: BindingResource<'_>) -> BindGroupEntry<'_> {
    BindGroupEntry { binding, resource }
}

impl QualityBound {
    pub fn new(device: &Device, res: &Resources, level: &QualityLevel, max_msaa: u32) -> Self {
        let samples = if level.msaa >= 4 && max_msaa >= 4 {
            4
        } else {
            1
        };
        let count = 1 + u32::from(level.near_fraction > 0.);
        let shadow = device.create_texture(&TextureDescriptor {
            label: Some("sun-shadow"),
            size: Extent3d {
                width: level.shadow_map,
                height: level.shadow_map,
                depth_or_array_layers: count,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: super::pipelines::DEPTH_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let array = shadow.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..Default::default()
        });
        let shadow_view = (0..count)
            .map(|i| {
                shadow.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: i,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let cmp = device.create_sampler(&SamplerDescriptor {
            label: Some("shadow-cmp"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::LessEqual),
            ..Default::default()
        });
        let tex_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("material-sampler"),
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            anisotropy_clamp: level.anisotropy.max(1),
            ..Default::default()
        });
        let scene_bind = device.create_bind_group(&BindGroupDescriptor {
            label: Some("scene-bind"),
            layout: &res.layouts.scene,
            entries: &[
                entry(0, res.globals.as_entire_binding()),
                entry(1, res.materials.as_entire_binding()),
                entry(2, BindingResource::TextureView(&array)),
                entry(3, BindingResource::Sampler(&cmp)),
                entry(4, BindingResource::TextureView(&res.pack.albedo)),
                entry(5, BindingResource::TextureView(&res.pack.normal)),
                entry(8, BindingResource::TextureView(&res.images.view)),
                entry(7, BindingResource::TextureView(&res.panorama)),
                entry(6, BindingResource::Sampler(&tex_sampler)),
            ],
        });
        let shadow_bind = device.create_bind_group(&BindGroupDescriptor {
            label: Some("shadow-bind"),
            layout: &res.layouts.shadow,
            entries: &[entry(0, res.globals.as_entire_binding())],
        });
        Self {
            level: level.clone(),
            samples,
            pipelines: Pipelines::new(device, &res.layouts, samples),
            shadow_view,
            shadow_bind,
            scene_bind,
        }
    }
}
