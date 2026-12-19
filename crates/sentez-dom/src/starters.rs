//! Starter instance definitions shared by templates, editor and runtime.
use crate::DataModel;
use sentez_types::{names, InstanceId, Variant};
use std::sync::LazyLock;
#[derive(serde::Deserialize)]
pub struct Defaults {
    service: String,
    container: String,
    character: String,
    module: String,
    client: String,
    player_module: String,
    animate: String,
    pub insert: String,
    bootstrap: [String; 6],
}
pub static CONFIG: LazyLock<Defaults> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/gameplay/defaults.toml")).expect("starter schema")
});
macro_rules! source {
    ($file:literal) => {
        include_str!(concat!(env!("OUT_DIR"), "/", $file, ".luau"))
    };
}
pub fn bootstrap() -> impl Iterator<Item = (&'static str, &'static str)> {
    CONFIG.bootstrap.iter().map(String::as_str).zip([
        source!("players"),
        source!("avatar"),
        source!("humanoid"),
        source!("movement"),
        source!("camera"),
        source!("input"),
    ])
}
pub fn container(dm: &DataModel, character: bool) -> Option<InstanceId> {
    dm.find_first_child_of_class(
        dm.find_service(&CONFIG.service)?,
        if character {
            &CONFIG.character
        } else {
            &CONFIG.container
        },
    )
}
pub fn existing(dm: &DataModel, parent: InstanceId, name: &str) -> Option<InstanceId> {
    dm.children(parent)
        .iter()
        .rev()
        .copied()
        .find(|&id| dm.name(id) == name)
}
pub fn insert(dm: &mut DataModel, parent: InstanceId) -> Result<(), String> {
    let character = container(dm, true) == Some(parent);
    let mut add = |class: &str, name: &str, src: &str| -> Result<(), crate::DomError> {
        if existing(dm, parent, name).is_none() {
            let id = dm.create(class)?;
            dm.set_property(id, names::Name, Variant::String(name.into()))?;
            dm.set_property(id, names::Source, Variant::String(src.into()))?;
            dm.set_parent(id, Some(parent))?;
        }
        Ok(())
    };
    let cfg = &*CONFIG;
    if character {
        add(&cfg.client, &cfg.animate, source!("animate")).map_err(|e| e.to_string())?;
    } else {
        for (name, src) in bootstrap().chain([(cfg.player_module.as_str(), source!("controls"))]) {
            add(&cfg.module, name, src).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
pub fn populate(dm: &mut DataModel) -> Result<(), String> {
    let service = dm.get_service(&CONFIG.service).map_err(|e| e.to_string())?;
    for character in [false, true] {
        if container(dm, character).is_none() {
            let class = if character {
                &CONFIG.character
            } else {
                &CONFIG.container
            };
            let id = dm.create_unchecked(class).map_err(|e| e.to_string())?;
            dm.set_parent(id, Some(service))
                .map_err(|e| e.to_string())?;
        }
        if let Some(parent) = container(dm, character) {
            insert(dm, parent)?;
        }
    }
    Ok(())
}

#[test]
fn starter_symbols_are_resolved_before_editing() {
    for (_, source) in bootstrap().chain([
        ("controls", source!("controls")),
        ("animate", source!("animate")),
    ]) {
        assert!(!source.contains("@{"));
        assert!(!source.trim().is_empty());
    }
}
