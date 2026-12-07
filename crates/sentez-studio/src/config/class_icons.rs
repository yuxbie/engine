use sentez_reflection::ClassDb;
use serde::Deserialize;

#[derive(Deserialize)]
struct IconRule {
    class: String,
    icon: String,
    color: [u8; 3],
}

#[derive(Deserialize)]
struct FamilyRule {
    base: String,
    icon: String,
    color: [u8; 3],
}

#[derive(Deserialize)]
struct Fallback {
    icon: String,
    color: [u8; 3],
}

#[derive(Deserialize)]
pub struct ClassIcons {
    icon: Vec<IconRule>,
    family: Vec<FamilyRule>,
    service: Fallback,
    fallback: Fallback,
}

embedded_toml!(
    class_icons,
    ClassIcons,
    "../../../../data/theme/class_icons.toml"
);

/// Icon name and colour for a class: its own entry, else its family, else the service/default glyph.
pub fn class_icon(db: &ClassDb, class: &str) -> (&'static str, [u8; 3]) {
    let cfg = class_icons();
    if let Some(r) = cfg.icon.iter().find(|r| r.class == class) {
        return (&r.icon, r.color);
    }
    let ancestors: Vec<&str> = db.ancestry(class).map(|c| c.name.as_str()).collect();
    if let Some(r) = cfg
        .family
        .iter()
        .find(|r| ancestors.contains(&r.base.as_str()))
    {
        return (&r.icon, r.color);
    }
    if db.is_service(class) {
        return (&cfg.service.icon, cfg.service.color);
    }
    (&cfg.fallback.icon, cfg.fallback.color)
}

#[cfg(test)]
pub fn all_icon_names() -> Vec<&'static str> {
    let cfg = class_icons();
    cfg.icon
        .iter()
        .map(|r| r.icon.as_str())
        .chain(cfg.family.iter().map(|r| r.icon.as_str()))
        .chain([cfg.service.icon.as_str(), cfg.fallback.icon.as_str()])
        .collect()
}
