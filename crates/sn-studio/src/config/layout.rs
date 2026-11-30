use serde::Deserialize;

#[derive(Deserialize)]
pub struct PanelSpec {
    pub id: String,
    pub title: String,
    pub spot: String,
    pub size: Option<f32>,
    pub below: Option<String>,
    pub fraction: Option<f32>,
}

#[derive(Deserialize)]
pub struct Layout {
    panel: Vec<PanelSpec>,
}

embedded_toml!(layout_raw, Layout, "../../../../data/config/layout.toml");

pub fn layout() -> &'static [PanelSpec] {
    &layout_raw().panel
}
