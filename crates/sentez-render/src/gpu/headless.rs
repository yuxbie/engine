//! Device creation without a window and pixel read-back: used by tests and screenshots.

use super::renderer::{max_msaa, GpuRenderer};
use super::settings::QualityLevel;
use crate::camera::Camera;
use crate::depth::Image;
use crate::scene::Scene;
use std::sync::Arc;

pub struct Headless {
    pub renderer: GpuRenderer,
    pub adapter_name: String,
    pub backend: wgpu::Backend,
    pub report: super::adapter::AdapterReport,
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
}

async fn request_adapter(instance: &wgpu::Instance) -> Option<wgpu::Adapter> {
    for fallback in [false, true] {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: fallback,
                compatible_surface: None,
            })
            .await;
        if adapter.is_some() {
            return adapter;
        }
    }
    None
}

impl Headless {
    /// `None` when no Vulkan / GL / Metal / DX12 adapter (software ones included) is available.
    pub fn new(level: &QualityLevel) -> Option<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        let adapter = pollster::block_on(request_adapter(&instance))?;
        let info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("sentez-headless"),
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                required_limits:
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .ok()?;
        let (device, queue) = (Arc::new(device), Arc::new(queue));
        let renderer = GpuRenderer::new(device.clone(), queue.clone(), level, max_msaa(&adapter));
        Some(Self {
            renderer,
            adapter_name: info.name.clone(),
            backend: info.backend,
            report: super::adapter::describe(&info),
            device,
            queue,
        })
    }

    /// Renders and waits for the GPU to finish (frame timing).
    pub fn render_blocking(&mut self, scene: &Scene, camera: &Camera, width: u32, height: u32) {
        self.renderer.render(scene, camera, width, height);
        self.device.poll(wgpu::Maintain::Wait);
    }

    pub fn render_image(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        width: u32,
        height: u32,
    ) -> Image {
        self.selection_image(scene, camera, width, height, &[])
    }
    pub fn selection_image(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        width: u32,
        height: u32,
        ids: &[sentez_types::InstanceId],
    ) -> Image {
        self.renderer
            .render_selection(scene, camera, width, height, ids);
        let texture = self.renderer.output_texture().expect("rendered");
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        enc.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::ImageCopyBuffer {
                buffer: &buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([enc.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map readback"));
        self.device.poll(wgpu::Maintain::Wait);
        let data = slice.get_mapped_range();
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height as usize {
            let start = y * row as usize;
            rgba.extend_from_slice(&data[start..start + width as usize * 4]);
        }
        Image {
            width: width as usize,
            height: height as usize,
            rgba,
        }
    }
}
