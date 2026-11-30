use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize, Clone)]
pub struct Insertable {
    pub class: String,
    pub category: String,
    pub parent: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
struct File {
    insertable: Vec<Insertable>,
}

pub fn insertables() -> &'static [Insertable] {
    static C: OnceLock<File> = OnceLock::new();
    &C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/config/insertables.toml"),
            "data/config/insertables.toml",
        )
    })
    .insertable
}
