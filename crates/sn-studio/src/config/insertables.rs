use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone)]
pub struct Insertable {
    pub class: String,
    pub parent: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
pub struct CategoryRule {
    pub class_is_a: String,
    pub category: String,
}

#[derive(Deserialize)]
pub struct Restrict {
    pub class_is_a: String,
    pub parent_is_a: Vec<String>,
}

#[derive(Deserialize)]
pub struct Only {
    pub parent_is_a: String,
    pub class_is_a: Vec<String>,
}

#[derive(Deserialize)]
pub struct Insertables {
    insertable: Vec<Insertable>,
    #[serde(default)]
    pub category_order: Vec<String>,
    pub fallback_category: String,
    #[serde(default)]
    pub exclude_tags: Vec<String>,
    #[serde(default)]
    pub category_rule: Vec<CategoryRule>,
    #[serde(default)]
    pub restrict: Vec<Restrict>,
    #[serde(default)]
    pub only: Vec<Only>,
}

embedded_toml!(
    insertables_raw,
    Insertables,
    "../../../../data/config/insertables.toml"
);

pub fn insertables() -> &'static [Insertable] {
    &insertables_raw().insertable
}

pub fn insert_rules() -> &'static Insertables {
    insertables_raw()
}
