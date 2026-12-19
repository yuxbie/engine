//! Rendering, split so the GPU backend can replace the reference one without touching callers.
//!
//! * `scene`   — DataModel → `Scene` (what to draw). Backend-agnostic.
//! * `camera`  — Studio-style fly camera, projection, picking rays.
//! * `mesh`    — unit meshes for Block / Ball / Cylinder / Wedge.
//! * `raster`  — reference backend: `Scene` + `Camera` → depth-sorted screen polygons that any
//!   2D painter (egui today) can draw. The wgpu backend (roadmap M1) consumes the
//!   same `Scene` and `Camera`.
//! * `depth`  — reference backend with a depth buffer, shadow map, sky and supersampling; renders
//!   a `Scene` to an RGBA image on the CPU (headless, deterministic, used for screenshots).
//! * `gpu`    — (feature `gpu`) the wgpu backend: depth, PBR materials, sun shadow, sky, MSAA,
//!   transparency, Neon / Glass behaviour. Same `Scene` and `Camera`.
//! * `pick`    — ray / oriented-box tests for selection.
//! * `egui_paint` — (feature `egui`) draws a rasterized scene with an egui `Painter`.
//! * `style`   — viewport look loaded from `data/theme/viewport.toml`.

pub mod camera;
pub mod cull;
pub mod depth;
#[cfg(feature = "egui")]
pub mod egui_paint;
#[cfg(feature = "gpu")]
pub mod gpu;
pub mod lighting;
pub mod mesh;
pub mod pick;
pub mod raster;
pub mod scene;
pub mod sky;
pub mod style;

pub use camera::Camera;
pub use raster::{rasterize, ScreenPoly};
pub use scene::{extract, DrawPart, Scene, Shape};
pub use style::{style, Style};

pub static BUILTINS: &[(&str, &str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// Compile-time bindings, dimensions, palette and embedded previews.
pub mod ui_data {
    include!(concat!(env!("OUT_DIR"), "/ui_tokens.rs"));
}
