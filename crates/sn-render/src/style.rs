use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Clone)]
pub struct Sky {
    pub top: [u8; 3],
    pub bottom: [u8; 3],
}
#[derive(Deserialize, Clone)]
pub struct LightingStyle {
    pub ambient: f32,
    pub diffuse: f32,
    pub night_ambient: f32,
}
#[derive(Deserialize, Clone)]
pub struct SelectionStyle {
    pub outline: [u8; 3],
    pub outline_width: f32,
}
#[derive(Deserialize, Clone)]
pub struct CameraStyle {
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
    pub move_speed: f32,
    pub fast_multiplier: f32,
    pub look_sensitivity: f32,
    pub scroll_zoom: f32,
}
#[derive(Deserialize, Clone)]
pub struct MeshStyle {
    pub cylinder_segments: usize,
    pub sphere_rings: usize,
    pub sphere_segments: usize,
}
#[derive(Deserialize, Clone)]
pub struct RenderStyle {
    pub ssaa: usize,
    pub draft_scale: f32,
    pub shadow_map: usize,
    pub shadow_range: f32,
    pub shadow_bias: f32,
    pub normal_bias: f32,
    pub sun_color: [f32; 3],
    pub sky_ambient: [f32; 3],
    pub ground_ambient: [f32; 3],
    pub night_sky: [f32; 3],
    pub shininess: f32,
    pub specular: f32,
    pub sun_glow: f32,
}

#[derive(Deserialize, Clone)]
pub struct Style {
    pub render: RenderStyle,
    pub sky: Sky,
    pub lighting: LightingStyle,
    pub selection: SelectionStyle,
    pub camera: CameraStyle,
    pub mesh: MeshStyle,
}

pub fn style() -> &'static Style {
    static S: OnceLock<Style> = OnceLock::new();
    S.get_or_init(|| {
        toml::from_str(include_str!("../../../data/theme/viewport.toml"))
            .expect("viewport.toml is valid")
    })
}
