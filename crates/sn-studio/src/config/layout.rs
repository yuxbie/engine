use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct PanelSpec {
    pub key: String,
    pub title: String,
    pub spot: String,
    pub size: Option<f32>,
    pub below: Option<String>,
    pub shortcut: Option<String>,
}

#[derive(Deserialize)]
pub struct Window {
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub min_height: f32,
}

#[derive(Deserialize)]
pub struct Layout {
    pub window: Window,
    pub panel: Vec<PanelSpec>,
}

pub fn layout() -> &'static Layout {
    static C: OnceLock<Layout> = OnceLock::new();
    C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/ui/layout.toml"),
            "data/ui/layout.toml",
        )
    })
}
