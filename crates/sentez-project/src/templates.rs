//! "New place" templates. Add one by dropping a `.toml` in `data/templates/` and listing it
//! in `BUILTIN` below.

use crate::textprops;
use sentez_dom::DataModel;
use sentez_reflection::ClassDb;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

const BUILTIN: &[&str] = &[
    include_str!("../../../data/templates/baseplate.toml"),
    include_str!("../../../data/templates/classic_baseplate.toml"),
    include_str!("../../../data/templates/flat_terrain.toml"),
    include_str!("../../../data/templates/empty.toml"),
];

#[derive(Deserialize, Clone)]
pub struct Template {
    pub name: String,
    pub description: String,
    /// Property overrides on instances a new place already has (Camera, Terrain, services).
    #[serde(default)]
    pub set: Vec<TemplateSet>,
    #[serde(default)]
    pub instance: Vec<TemplateInstance>,
}

#[derive(Deserialize, Clone)]
pub struct TemplateSet {
    /// Dotted path from `game`, e.g. `Workspace.Camera`.
    pub path: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize, Clone)]
pub struct TemplateInstance {
    /// Dotted path from `game`, e.g. `Workspace` or `Workspace.Map`.
    pub parent: String,
    pub class: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

pub fn builtin() -> Vec<Template> {
    BUILTIN
        .iter()
        .map(|t| toml::from_str(t).expect("built-in template is valid"))
        .collect()
}

fn resolve(dm: &DataModel, path: &str) -> Option<sentez_types::InstanceId> {
    path.split('.')
        .try_fold(dm.root(), |at, part| dm.find_first_child(at, part, false))
}

pub fn instantiate(db: Arc<ClassDb>, t: &Template) -> Result<DataModel, String> {
    let mut dm = DataModel::new(db.clone());
    for set in &t.set {
        let id = resolve(&dm, &set.path)
            .ok_or_else(|| format!("template path {} not found", set.path))?;
        let class = dm.class(id).unwrap_or_default().to_owned();
        for (k, raw) in &set.props {
            let v = textprops::parse(&db, &class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
    }
    for inst in &t.instance {
        let mut parent = dm.root();
        for part in inst.parent.split('.') {
            parent = dm
                .find_first_child(parent, part, false)
                .ok_or_else(|| format!("template parent {} not found", inst.parent))?;
        }
        let id = dm
            .create_unchecked(&inst.class)
            .map_err(|e| e.to_string())?;
        for (k, raw) in &inst.props {
            let v = textprops::parse(&db, &inst.class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
        dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    }
    sentez_dom::starters::populate(&mut dm)?;
    dm.drain_events();
    Ok(dm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_template_instantiates() {
        let db = sentez_reflection::embedded();
        for t in builtin() {
            instantiate(db.clone(), &t).unwrap_or_else(|e| panic!("{}: {e}", t.name));
        }
    }

    fn place(name: &str) -> DataModel {
        let t = builtin().into_iter().find(|t| t.name == name).unwrap();
        instantiate(sentez_reflection::embedded(), &t).unwrap()
    }

    #[test]
    fn every_template_has_camera_terrain_and_current_camera() {
        for t in builtin() {
            let dm = place(&t.name);
            let ws = dm.find_service("Workspace").unwrap();
            let cam = dm.find_first_child_of_class(ws, "Camera");
            assert!(cam.is_some(), "{}: Camera", t.name);
            assert!(
                dm.find_first_child_of_class(ws, "Terrain").is_some(),
                "{}: Terrain",
                t.name
            );
            assert_eq!(
                dm.property(ws, "CurrentCamera"),
                Some(sentez_types::Variant::Ref(cam)),
                "{}",
                t.name
            );
        }
    }

    #[test]
    fn baseplate_matches_studio_defaults() {
        let dm = place("Baseplate");
        let ws = dm.find_service("Workspace").unwrap();
        let bp = dm.find_first_child(ws, "Baseplate", false).unwrap();
        assert_eq!(
            dm.property(bp, "Size").unwrap().as_vector3().unwrap(),
            sentez_types::Vector3::new(2048.0, 16.0, 2048.0)
        );
        let lighting = dm.find_service("Lighting").unwrap();
        for child in ["Sky", "Atmosphere", "SunRays", "Bloom", "DepthOfField"] {
            assert!(
                dm.find_first_child(lighting, child, false).is_some(),
                "{child}"
            );
        }
        let spawn = dm.find_first_child(ws, "SpawnLocation", false).unwrap();
        assert!(dm.find_first_child_of_class(spawn, "Decal").is_some());
    }

    #[test]
    fn classic_baseplate_has_no_spawn_and_no_lighting_children() {
        let dm = place("Classic Baseplate");
        let ws = dm.find_service("Workspace").unwrap();
        assert!(dm.find_first_child(ws, "SpawnLocation", false).is_none());
        let lighting = dm.find_service("Lighting").unwrap();
        assert!(dm.children(lighting).is_empty());
    }

    #[test]
    fn flat_terrain_has_no_baseplate() {
        let dm = place("Flat Terrain");
        let ws = dm.find_service("Workspace").unwrap();
        assert!(dm.find_first_child(ws, "Baseplate", false).is_none());
    }
}
