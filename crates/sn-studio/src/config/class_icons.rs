use egui::Color32;
use serde::Deserialize;
use sn_reflection::ClassDb;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Icon {
    class: String,
    glyph: String,
    color: [u8; 3],
}

#[derive(Deserialize)]
struct Fallback {
    glyph: String,
    color: [u8; 3],
}

#[derive(Deserialize)]
struct File {
    icon: Vec<Icon>,
    fallback: Fallback,
}

pub struct ClassIcon<'a> {
    pub glyph: &'a str,
    pub color: Color32,
}

fn file() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/theme/class_icons.toml"),
            "data/theme/class_icons.toml",
        )
    })
}

fn by_class() -> &'static HashMap<&'static str, &'static Icon> {
    static C: OnceLock<HashMap<&'static str, &'static Icon>> = OnceLock::new();
    C.get_or_init(|| file().icon.iter().map(|i| (i.class.as_str(), i)).collect())
}

/// The icon of `class`, or of its nearest ancestor that has one.
pub fn class_icon(db: &ClassDb, class: &str) -> ClassIcon<'static> {
    let table = by_class();
    let found = db
        .ancestry(class)
        .find_map(|c| table.get(c.name.as_str()).copied());
    match found {
        Some(i) => ClassIcon {
            glyph: &i.glyph,
            color: super::rgb(i.color),
        },
        None => ClassIcon {
            glyph: &file().fallback.glyph,
            color: super::rgb(file().fallback.color),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_icon_names_a_real_class_and_glyph() {
        let db = sn_reflection::embedded();
        for icon in &file().icon {
            assert!(
                db.class(&icon.class).is_some(),
                "{} is not in the API dump",
                icon.class
            );
            assert!(
                crate::icons::glyph(&icon.glyph).is_some(),
                "unknown glyph {}",
                icon.glyph
            );
        }
    }

    #[test]
    fn parts_inherit_the_base_part_icon() {
        let db = sn_reflection::embedded();
        assert_eq!(
            class_icon(&db, "Part").glyph,
            class_icon(&db, "BasePart").glyph
        );
    }
}
