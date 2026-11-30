//! Which services a new place contains. Data-driven: edit `data/config/default_services.toml`.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct ServiceEntry {
    pub class: String,
    #[serde(default)]
    pub children: Vec<String>,
}

#[derive(Deserialize)]
struct File {
    service: Vec<ServiceEntry>,
}

pub fn default_services() -> Vec<ServiceEntry> {
    let text = include_str!("../../../data/config/default_services.toml");
    toml::from_str::<File>(text)
        .expect("default_services.toml is valid")
        .service
}
