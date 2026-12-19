use serde::Deserialize;

#[derive(Deserialize)]
pub struct Colors {
    pub bg: [u8; 3],
    pub panel: [u8; 3],
    pub panel_alt: [u8; 3],
    pub panel_dark: [u8; 3],
    pub faint: [u8; 3],
    pub menu_bar: [u8; 3],
    pub active_tab: [u8; 3],
    pub divider: [u8; 3],
    pub text: [u8; 3],
    pub text_dim: [u8; 3],
    pub accent: [u8; 3],
    pub select: [u8; 3],
    pub select_bg: [u8; 3],
    pub hover_bg: [u8; 3],
    pub warn: [u8; 3],
    pub error: [u8; 3],
    pub stop: [u8; 3],
    pub output_time: [u8; 3],
    pub output_link: [u8; 3],
}

#[derive(Deserialize)]
pub struct Metrics {
    pub rounding: f32,
    pub window_rounding: f32,
    pub item_spacing: [f32; 2],
    pub button_padding: [f32; 2],
    pub indent: f32,
    pub font_size: f32,
    pub code_font_size: f32,
    pub small_font_size: f32,
    pub menu_min_width: f32,
    pub menu_margin: [f32; 2],
    pub top_row_margin: [f32; 2],
    pub ribbon_margin: [f32; 2],
    pub top_row_height: f32,
    pub tab_width: f32,
    pub tab_font_size: f32,
    pub ribbon_button_height: f32,
    pub ribbon_button_min_width: f32,
    pub ribbon_icon_size: f32,
    pub ribbon_label_size: f32,
    pub ribbon_divider_height: f32,
    pub ribbon_spacing: f32,
    pub top_icon_size: [f32; 2],
    pub document_class: String,
    pub open_document: String,
    pub script_icon: String,
    pub place_icon: String,
    pub modified_icon: String,
    pub dock_tab_bar_height: f32,
    pub dock_separator_width: f32,
    pub dock_body_margin: f32,
    pub explorer_row_height: f32,
    pub explorer_font_size: f32,
    pub explorer_icon_size: f32,
    pub properties_row_height: f32,
    pub properties_font_size: f32,
    pub output_font_size: f32,
}

#[derive(Deserialize)]
pub struct Theme {
    pub colors: Colors,
    pub metrics: Metrics,
}

embedded_toml!(theme, Theme, "../../../../data/theme/studio_dark.toml");
