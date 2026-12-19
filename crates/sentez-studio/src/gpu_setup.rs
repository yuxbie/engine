//! Device and surface configuration handed to eframe.

use crate::settings::RenderSettings;
use egui_wgpu::WgpuConfiguration;
use std::sync::Arc;

/// Adapter choice, backend mask, vsync mode and timestamp queries from the saved settings.
/// A high-performance adapter is requested first; software is only accepted when nothing else
/// answers (wgpu falls back on its own, and `describe_adapter` warns the user).
pub fn configuration(settings: &RenderSettings) -> WgpuConfiguration {
    let base = WgpuConfiguration::default();
    let inner = base.device_descriptor.clone();
    WgpuConfiguration {
        device_descriptor: Arc::new(move |adapter| {
            let mut d = inner(adapter);
            d.required_features |= adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
            d
        }),
        supported_backends: settings.backends().unwrap_or(wgpu::Backends::all()),
        desired_maximum_frame_latency: Some(sentez_render::gpu::config().frame_latency),
        present_mode: if settings.vsync {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::AutoNoVsync
        },
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..base
    }
}
