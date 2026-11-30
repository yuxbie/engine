use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Clone)]
pub struct Insertable {
    pub class: String,
    pub parent: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize)]
pub struct Insertables {
    insertable: Vec<Insertable>,
}

embedded_toml!(
    insertables_raw,
    Insertables,
    "../../../../data/config/insertables.toml"
);

pub fn insertables() -> &'static [Insertable] {
    &insertables_raw().insertable
}
