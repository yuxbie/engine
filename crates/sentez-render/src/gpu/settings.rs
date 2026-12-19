//! Quality levels and atmosphere constants, all from `data/config/render_quality.toml`.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct QualityLevel {
    pub name: String,
    pub near_fraction: f32,
    pub occlusion: f32,
    pub contact: f32,
    pub msaa: u32,
    pub shadow_map: u32,
    pub pcf_radius: f32,
    pub bloom: bool,
    pub anisotropy: u16,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MeshDetail {
    pub cylinder_segments: usize,
    pub sphere_rings: usize,
    pub sphere_segments: usize,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Atmosphere {
    pub density_scale: f32,
    pub softness_scale: f32,
    pub reference_height: f32,
    pub fog_density: f32,
    pub exposure: f32,
    pub bloom_strength: f32,
    pub bloom_radius: f32,
    pub sunset_horizon: [f32; 3],
    pub sun_intensity: f32,
    pub sun_disc_cos: f32,
    pub shadow_distance: f32,
    pub normal_bias_texels: f32,
    pub depth_bias: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct RenderConfig {
    pub default: String,
    pub mesh: MeshDetail,
    pub level: Vec<QualityLevel>,
    pub atmosphere: Atmosphere,
}

pub fn config() -> &'static RenderConfig {
    static C: OnceLock<RenderConfig> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../../data/config/render_quality.toml"))
            .expect("render_quality.toml is valid")
    })
}

pub fn level(name: &str) -> Option<&'static QualityLevel> {
    config()
        .level
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(name))
}

pub fn default_level() -> &'static QualityLevel {
    let c = config();
    level(&c.default).unwrap_or(&c.level[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_level_exists_and_levels_are_ordered_by_cost() {
        assert_eq!(default_level().name, config().default);
        let l = &config().level;
        assert!(l.windows(2).all(|w| w[0].shadow_map <= w[1].shadow_map));
        assert!(l.iter().all(|q| [1, 4].contains(&q.msaa)));
    }
}
