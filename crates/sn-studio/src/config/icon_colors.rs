use serde::Deserialize;

#[derive(Deserialize)]
struct Group {
    color: [u8; 3],
    icons: Vec<String>,
}

#[derive(Deserialize)]
pub struct IconColors {
    default: [u8; 3],
    group: Vec<Group>,
}

embedded_toml!(
    icon_colors,
    IconColors,
    "../../../../data/theme/icon_colors.toml"
);

pub fn ribbon_icon_color(icon: &str) -> [u8; 3] {
    let cfg = icon_colors();
    cfg.group
        .iter()
        .find(|g| g.icons.iter().any(|i| i == icon))
        .map_or(cfg.default, |g| g.color)
}
