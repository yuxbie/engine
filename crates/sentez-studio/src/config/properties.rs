use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct SliderSpec {
    pub property: String,
    pub min: f64,
    pub max: f64,
    #[serde(default = "default_step")]
    pub step: f64,
}

fn default_step() -> f64 {
    0.01
}

#[derive(Deserialize)]
pub struct PropertiesLayout {
    pub category_order: Vec<String>,
    pub collapsed: Vec<String>,
    pub hidden: Vec<String>,
    pub priority: Vec<String>,
    pub name_column_fraction: f32,
    pub category_override: HashMap<String, String>,
    #[serde(default)]
    pub slider: Vec<SliderSpec>,
}

impl PropertiesLayout {
    pub fn slider(&self, property: &str) -> Option<&SliderSpec> {
        self.slider.iter().find(|s| s.property == property)
    }
}

embedded_toml!(
    properties_layout,
    PropertiesLayout,
    "../../../../data/config/properties.toml"
);
