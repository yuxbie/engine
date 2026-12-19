//! wgpu backend. Same `Scene` + `Camera` contract as the CPU reference backend (`depth`).
//!
//! Pass order: sun shadow depth -> MSAA HDR scene (opaque, sky, transparent) -> post (bloom,
//! tonemap, sRGB) into an `Rgba8Unorm` texture that egui shows as an image.

pub mod adapter;
mod frame;
pub mod geometry;
pub mod globals;
pub mod headless;
pub mod instances;
pub mod material_table;
mod pipelines;
pub mod renderer;
mod resources;
pub mod settings;
pub mod shaders;
pub mod shadow_fit;
mod sky_images;
pub mod stats;
mod targets;
pub mod texture_pack;

pub use adapter::{describe as describe_adapter, AdapterReport};
pub use headless::Headless;
pub use renderer::{max_msaa, GpuRenderer};
pub use settings::{config, default_level, level, QualityLevel};
pub use stats::{FrameStats, PassMillis};
