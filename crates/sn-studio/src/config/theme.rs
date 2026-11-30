use egui::Color32;
use serde::Deserialize;
use std::sync::OnceLock;

pub type Rgb = [u8; 3];

pub fn rgb(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

#[derive(Deserialize)]
pub struct Colors {
    pub bg: Rgb,
    pub panel: Rgb,
    pub panel_alt: Rgb,
    pub panel_dark: Rgb,
    pub faint: Rgb,
    pub menu_bar: Rgb,
    pub active_tab: Rgb,
    pub divider: Rgb,
    pub text: Rgb,
    pub text_dim: Rgb,
    pub accent: Rgb,
    pub select: Rgb,
    pub select_bg: Rgb,
    pub hover_bg: Rgb,
    pub warn: Rgb,
    pub error: Rgb,
    pub stop: Rgb,
    pub prop_text: Rgb,
    pub prop_read_only: Rgb,
    pub prop_band: Rgb,
    pub prop_box: Rgb,
    pub prop_select: Rgb,
}

#[derive(Deserialize)]
pub struct Metrics {
    pub window_rounding: f32,
    pub widget_rounding: f32,
    pub item_spacing: [f32; 2],
    pub button_padding: [f32; 2],
    pub tab_bar_height: f32,
    pub separator_width: f32,
    pub dock_body_margin: f32,
    pub menu_font: f32,
    pub body_font: f32,
    pub code_font_size: f32,
    pub top_row_margin: [f32; 2],
    pub ribbon_margin: [f32; 2],
    pub status_margin: [f32; 2],
    pub run_type_width: f32,
    pub top_icon_size: [f32; 2],
    pub ribbon_button_height: f32,
    pub ribbon_button_min_width: f32,
    pub ribbon_icon_size: f32,
    pub ribbon_label_size: f32,
    pub ribbon_divider_height: f32,
    pub menu_min_width: f32,
    pub menu_check_column: f32,
    pub explorer_row_height: f32,
    pub explorer_indent: f32,
    pub explorer_icon_size: f32,
    pub prop_row_height: f32,
    pub prop_category_height: f32,
    pub prop_indent: f32,
    pub prop_divider: f32,
    pub prop_font: f32,
}

#[derive(Deserialize)]
pub struct Tint {
    pub color: Rgb,
    pub icons: Vec<String>,
}

#[derive(Deserialize)]
pub struct RibbonIcons {
    pub neutral: Rgb,
    pub disabled_fade: f32,
    pub tint: Vec<Tint>,
}

impl RibbonIcons {
    pub fn color_of(&self, icon: &str) -> Color32 {
        let found = self.tint.iter().find(|t| t.icons.iter().any(|i| i == icon));
        rgb(found.map(|t| t.color).unwrap_or(self.neutral))
    }
}

#[derive(Deserialize)]
pub struct Theme {
    pub colors: Colors,
    pub metrics: Metrics,
    pub ribbon_icons: RibbonIcons,
}

pub fn theme() -> &'static Theme {
    static C: OnceLock<Theme> = OnceLock::new();
    C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/ui/theme.toml"),
            "data/ui/theme.toml",
        )
    })
}
