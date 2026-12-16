use serde::Deserialize;

#[derive(Deserialize)]
pub struct FontChoice {
    pub name: String,
    pub value: String,
}

#[derive(Deserialize)]
pub struct BrickColorChoice {
    pub name: String,
    pub number: i64,
    pub rgb: [u8; 3],
}

#[derive(Deserialize)]
pub struct PropertyEditors {
    pub font: Vec<FontChoice>,
    pub brick_color: Vec<BrickColorChoice>,
}

embedded_toml!(
    property_editors,
    PropertyEditors,
    "../../../../data/config/property_editors.toml"
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn palette_numbers_and_font_values_are_unique() {
        let config = property_editors();
        let numbers: HashSet<i64> = config.brick_color.iter().map(|c| c.number).collect();
        let fonts: HashSet<&str> = config.font.iter().map(|f| f.value.as_str()).collect();
        assert_eq!(numbers.len(), config.brick_color.len());
        assert_eq!(fonts.len(), config.font.len());
        assert!(config.brick_color.len() >= 64);
        assert!(config.font.len() >= 16);
    }
}
