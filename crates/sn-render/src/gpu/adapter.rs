//! Human-readable adapter description and software-rasterizer detection.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct AdapterConfig {
    software_names: Vec<String>,
}

fn config() -> &'static AdapterConfig {
    static C: OnceLock<AdapterConfig> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../../data/config/adapters.toml"))
            .expect("adapters.toml is valid")
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterReport {
    pub name: String,
    pub backend: &'static str,
    pub kind: &'static str,
    pub software: bool,
}

pub fn backend_name(backend: wgpu::Backend) -> &'static str {
    match backend {
        wgpu::Backend::Vulkan => "Vulkan",
        wgpu::Backend::Dx12 => "DX12",
        wgpu::Backend::Metal => "Metal",
        wgpu::Backend::Gl => "GL",
        wgpu::Backend::BrowserWebGpu => "WebGPU",
        wgpu::Backend::Empty => "None",
    }
}

fn kind_name(kind: wgpu::DeviceType) -> &'static str {
    match kind {
        wgpu::DeviceType::DiscreteGpu => "Discrete",
        wgpu::DeviceType::IntegratedGpu => "Integrated",
        wgpu::DeviceType::VirtualGpu => "Virtual",
        wgpu::DeviceType::Cpu => "Software",
        wgpu::DeviceType::Other => "Other",
    }
}

pub fn describe(info: &wgpu::AdapterInfo) -> AdapterReport {
    let lower = info.name.to_lowercase();
    let software = info.device_type == wgpu::DeviceType::Cpu
        || config()
            .software_names
            .iter()
            .any(|n| lower.contains(n.as_str()));
    AdapterReport {
        name: info.name.clone(),
        backend: backend_name(info.backend),
        kind: if software {
            "Software"
        } else {
            kind_name(info.device_type)
        },
        software,
    }
}

impl AdapterReport {
    pub fn summary(&self) -> String {
        format!("{} ({}, {})", self.name, self.backend, self.kind)
    }

    pub fn warning(&self) -> Option<String> {
        self.software.then(|| {
            format!(
                "Rendering runs on a software adapter ({}): the viewport will be slow. Install or enable a GPU driver.",
                self.name
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, kind: wgpu::DeviceType, backend: wgpu::Backend) -> wgpu::AdapterInfo {
        wgpu::AdapterInfo {
            name: name.into(),
            vendor: 0,
            device: 0,
            device_type: kind,
            driver: String::new(),
            driver_info: String::new(),
            backend,
        }
    }

    #[test]
    fn software_adapters_are_flagged_by_type_or_name() {
        let cpu = describe(&info(
            "anything",
            wgpu::DeviceType::Cpu,
            wgpu::Backend::Vulkan,
        ));
        assert!(cpu.software && cpu.warning().is_some());
        let lvp = describe(&info(
            "llvmpipe (LLVM 15)",
            wgpu::DeviceType::Other,
            wgpu::Backend::Vulkan,
        ));
        assert!(lvp.software && lvp.kind == "Software");
        let warp = describe(&info(
            "Microsoft Basic Render Driver",
            wgpu::DeviceType::Other,
            wgpu::Backend::Dx12,
        ));
        assert!(warp.software);
    }

    #[test]
    fn hardware_adapters_are_not_flagged() {
        let gpu = describe(&info(
            "NVIDIA GeForce RTX",
            wgpu::DeviceType::DiscreteGpu,
            wgpu::Backend::Dx12,
        ));
        assert!(!gpu.software && gpu.warning().is_none());
        assert_eq!(gpu.summary(), "NVIDIA GeForce RTX (DX12, Discrete)");
    }
}
