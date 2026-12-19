use serde::Deserialize;

#[derive(Deserialize)]
pub struct ExplorerConfig {
    pub indent: f32,
    pub auto_expand_seconds: f32,
    pub auto_scroll_edge: f32,
    pub drop_edge_fraction: f32,
    pub child_order: Vec<String>,
    pub service_order: Vec<String>,
}

embedded_toml!(
    explorer,
    ExplorerConfig,
    "../../../../data/config/explorer.toml"
);
