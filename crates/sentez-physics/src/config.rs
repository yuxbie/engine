//! Physics tuning loaded from `data/config/physics.toml`.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct MaterialProps {
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub step_hz: f64,
    pub max_substeps_per_frame: u32,
    pub max_collision_groups: usize,
    pub default_group: String,
    pub terrain_class: String,
    pub wedge_classes: Vec<String>,
    pub no_collision_classes: Vec<String>,
    pub shape_enum: String,
    pub material_enum: String,
    pub default_material: MaterialProps,
    pub joint_classes: HashMap<String, String>,
    pub material: HashMap<String, MaterialProps>,
}

impl Config {
    pub fn load() -> Self {
        toml::from_str(include_str!("../../../data/config/physics.toml"))
            .expect("physics.toml is valid")
    }

    pub fn material_props(&self, name: &str) -> MaterialProps {
        self.material
            .get(name)
            .copied()
            .unwrap_or(self.default_material)
    }
}
