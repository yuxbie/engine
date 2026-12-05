//! Device and surface configuration handed to eframe.

use egui_wgpu::WgpuConfiguration;
use std::sync::Arc;

/// Requests timestamp queries when the adapter has them, so the Stats overlay can show GPU pass times.
pub fn configuration() -> WgpuConfiguration {
    let base = WgpuConfiguration::default();
    let inner = base.device_descriptor.clone();
    WgpuConfiguration {
        device_descriptor: Arc::new(move |adapter| {
            let mut d = inner(adapter);
            d.required_features |= adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
            d
        }),
        ..base
    }
}
