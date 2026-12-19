//! Bind group layouts and render pipelines for the shadow, opaque, sky, transparent and post passes.

use super::geometry::Vertex;
use super::instances::INSTANCE_STRIDE;
use super::shaders;
use wgpu::*;

pub const HDR_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;
pub const OUTPUT_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

pub struct Layouts {
    pub scene: BindGroupLayout,
    pub shadow: BindGroupLayout,
    post: [BindGroupLayout; 2],
}

fn entry(binding: u32, visibility: ShaderStages, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility,
        ty,
        count: None,
    }
}

fn uniform() -> BindingType {
    BindingType::Buffer {
        ty: BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn texture(dimension: TextureViewDimension, sample_type: TextureSampleType) -> BindingType {
    BindingType::Texture {
        sample_type,
        view_dimension: dimension,
        multisampled: false,
    }
}

impl Layouts {
    pub fn post(&self, samples: u32) -> &BindGroupLayout {
        &self.post[usize::from(samples > 1)]
    }
    pub fn new(device: &Device) -> Self {
        let vf = ShaderStages::VERTEX_FRAGMENT;
        let f = ShaderStages::FRAGMENT;
        let float = TextureSampleType::Float { filterable: true };
        let scene = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("scene-bgl"),
            entries: &[
                entry(0, vf, uniform()),
                entry(1, f, uniform()),
                entry(
                    2,
                    f,
                    texture(TextureViewDimension::D2Array, TextureSampleType::Depth),
                ),
                entry(3, f, BindingType::Sampler(SamplerBindingType::Comparison)),
                entry(4, f, texture(TextureViewDimension::D2Array, float)),
                entry(5, f, texture(TextureViewDimension::D2Array, float)),
                entry(8, f, texture(TextureViewDimension::D2Array, float)),
                entry(7, f, texture(TextureViewDimension::D2, float)),
                entry(6, f, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let shadow = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("shadow-bgl"),
            entries: &[entry(0, ShaderStages::VERTEX, uniform())],
        });
        let post = [false, true].map(|multisampled| {
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("post-bgl"),
                entries: &[
                    entry(0, f, uniform()),
                    entry(1, f, texture(TextureViewDimension::D2, float)),
                    entry(2, f, BindingType::Sampler(SamplerBindingType::Filtering)),
                    entry(
                        3,
                        f,
                        BindingType::Texture {
                            sample_type: TextureSampleType::Float { filterable: false },
                            view_dimension: TextureViewDimension::D2,
                            multisampled,
                        },
                    ),
                ],
            })
        });
        Self {
            scene,
            shadow,
            post,
        }
    }
}

pub struct Pipelines {
    pub shadow: [RenderPipeline; 2],
    pub opaque: RenderPipeline,
    pub transparent: RenderPipeline,
    /// Selection silhouette: same geometry, depth-tested, no depth write, alpha blended.
    pub outline: RenderPipeline,
    pub sky: RenderPipeline,
    pub post: [RenderPipeline; 2],
}

const VERTEX_ATTRS: [VertexAttribute; 2] = vertex_attr_array![0 => Float32x3, 1 => Float32x3];
const INSTANCE_ATTRS: [VertexAttribute; 6] = vertex_attr_array![
    2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
];

fn buffers() -> [VertexBufferLayout<'static>; 2] {
    [
        VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &VERTEX_ATTRS,
        },
        VertexBufferLayout {
            array_stride: INSTANCE_STRIDE,
            step_mode: VertexStepMode::Instance,
            attributes: &INSTANCE_ATTRS,
        },
    ]
}

fn depth_state(write: bool, compare: CompareFunction, bias: DepthBiasState) -> DepthStencilState {
    DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: write,
        depth_compare: compare,
        stencil: StencilState::default(),
        bias,
    }
}

fn module(device: &Device, label: &str, source: String) -> ShaderModule {
    device.create_shader_module(ShaderModuleDescriptor {
        label: Some(label),
        source: ShaderSource::Wgsl(source.into()),
    })
}

impl Pipelines {
    pub fn new(device: &Device, layouts: &Layouts, samples: u32) -> Self {
        let scene_mod = module(device, "scene", shaders::scene_source());
        let shadow_mod = module(device, "shadow", shaders::shadow_source());
        let post_mod = module(
            device,
            "post",
            if samples > 1 {
                shaders::post_source().replace(
                    "var depth_buffer: texture_2d<f32>;",
                    "var depth_buffer: texture_multisampled_2d<f32>;",
                )
            } else {
                shaders::post_source()
            },
        );
        let layout = |label: &str, bgl: &BindGroupLayout| {
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[bgl],
                push_constant_ranges: &[],
            })
        };
        let scene_layout = layout("scene-pl", &layouts.scene);
        let msaa = MultisampleState {
            count: samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        };
        let hdr_target = |blend: Option<BlendState>| {
            [Some(ColorTargetState {
                format: HDR_FORMAT,
                blend,
                write_mask: ColorWrites::ALL,
            })]
        };
        let premultiplied = BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
        };
        let part = |label: &str, blend: Option<BlendState>, write: bool| {
            let targets = hdr_target(blend);
            let bufs = buffers();
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&scene_layout),
                vertex: VertexState {
                    module: &scene_mod,
                    entry_point: "vs_part",
                    compilation_options: Default::default(),
                    buffers: &bufs,
                },
                fragment: Some(FragmentState {
                    module: &scene_mod,
                    entry_point: "fs_part",
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                primitive: PrimitiveState {
                    cull_mode: Some(Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(depth_state(
                    write,
                    CompareFunction::Greater,
                    DepthBiasState::default(),
                )),
                multisample: msaa,
                multiview: None,
                cache: None,
            })
        };
        let outline_targets = hdr_target(Some(premultiplied));
        let outline_bufs = buffers();
        let outline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("outline"),
            layout: Some(&scene_layout),
            vertex: VertexState {
                module: &scene_mod,
                entry_point: "vs_outline",
                compilation_options: Default::default(),
                buffers: &outline_bufs,
            },
            fragment: Some(FragmentState {
                module: &scene_mod,
                entry_point: "fs_outline",
                compilation_options: Default::default(),
                targets: &outline_targets,
            }),
            primitive: PrimitiveState {
                cull_mode: Some(Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(depth_state(
                false,
                CompareFunction::GreaterEqual,
                DepthBiasState::default(),
            )),
            multisample: msaa,
            multiview: None,
            cache: None,
        });
        let sky_targets = hdr_target(None);
        let sky = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("sky"),
            layout: Some(&scene_layout),
            vertex: VertexState {
                module: &scene_mod,
                entry_point: "vs_sky",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &scene_mod,
                entry_point: "fs_sky",
                compilation_options: Default::default(),
                targets: &sky_targets,
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: Some(depth_state(
                false,
                CompareFunction::GreaterEqual,
                DepthBiasState::default(),
            )),
            multisample: msaa,
            multiview: None,
            cache: None,
        });
        let shadow_bufs = buffers();
        let shadow_layout = layout("shadow-pl", &layouts.shadow);
        let shadow = ["vs_shadow", "vs_near"].map(|entry_point| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("shadow"),
                layout: Some(&shadow_layout),
                vertex: VertexState {
                    module: &shadow_mod,
                    entry_point,
                    compilation_options: Default::default(),
                    buffers: &shadow_bufs,
                },
                fragment: None,
                primitive: PrimitiveState::default(),
                depth_stencil: Some(depth_state(
                    true,
                    CompareFunction::Less,
                    DepthBiasState {
                        constant: 2,
                        slope_scale: 2.0,
                        clamp: 0.0,
                    },
                )),
                multisample: MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        });
        let post_layout = layout("post-pl", layouts.post(samples));
        let post_targets = [Some(ColorTargetState {
            format: OUTPUT_FORMAT,
            blend: None,
            write_mask: ColorWrites::ALL,
        })];
        let post = ["fs_fast", "fs_post"].map(|entry_point| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("post"),
                layout: Some(&post_layout),
                vertex: VertexState {
                    module: &post_mod,
                    entry_point: "vs_post",
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(FragmentState {
                    module: &post_mod,
                    entry_point,
                    compilation_options: Default::default(),
                    targets: &post_targets,
                }),
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        });
        Self {
            shadow,
            opaque: part("opaque", None, true),
            transparent: part("transparent", Some(premultiplied), false),
            outline,
            sky,
            post,
        }
    }
}
