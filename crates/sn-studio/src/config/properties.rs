use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct PropertiesLayout {
    pub category_order: Vec<String>,
    pub collapsed: Vec<String>,
    pub hidden: Vec<String>,
    pub priority: Vec<String>,
    pub name_column_fraction: f32,
    pub category_override: HashMap<String, String>,
}

embedded_toml!(
    properties_layout,
    PropertiesLayout,
    "../../../../data/config/properties.toml"
);
