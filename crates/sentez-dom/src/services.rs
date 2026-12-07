//! Which services a new place contains. Data-driven: edit `data/config/default_services.toml`.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct ServiceEntry {
    pub class: String,
    #[serde(default)]
    pub children: Vec<String>,
    /// Numeric properties set on the service in a new place (Studio's template values).
    #[serde(default)]
    pub props: BTreeMap<String, f64>,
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

#[cfg(test)]
mod tests {
    use crate::DataModel;
    use sentez_types::Variant;

    #[test]
    fn new_place_lighting_starts_at_studios_clock_time() {
        let dm = DataModel::new(sentez_reflection::embedded());
        let lighting = dm.find_service("Lighting").expect("Lighting exists");
        assert_eq!(
            dm.property(lighting, "ClockTime"),
            Some(Variant::Float(14.0))
        );
    }
}
