use crate::ProjectError;
use sentez_dom::DataModel;
use sentez_reflection::ClassDb;
use sentez_types::{InstanceId, Variant};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

pub const FORMAT: &str = "sentez-engine-place";
pub const VERSION: u32 = 1;
pub const MODEL_FORMAT: &str = "sentez-engine-model";

#[derive(Serialize, Deserialize)]
struct PlaceFile {
    format: String,
    version: u32,
    api_version: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    metadata: BTreeMap<String, String>,
    children: Vec<Node>,
}

#[derive(Serialize, Deserialize)]
struct Node {
    class: String,
    #[serde(default)]
    props: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    attributes: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    children: Vec<Node>,
}

fn to_node(dm: &DataModel, id: InstanceId) -> Option<Node> {
    let inst = dm.instance(id)?;
    // Instance references are not stable across sessions yet (roadmap M2: path-based refs).
    let props = inst
        .props
        .iter()
        .filter(|(_, v)| !matches!(v, Variant::Ref(_) | Variant::Unsupported(_)))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    Some(Node {
        class: inst.class.clone(),
        props,
        attributes: inst.attributes.clone(),
        tags: inst.tags.iter().cloned().collect(),
        children: inst
            .children
            .iter()
            .filter_map(|c| to_node(dm, *c))
            .collect(),
    })
}

pub fn to_json(dm: &DataModel) -> Result<String, ProjectError> {
    let file = PlaceFile {
        format: FORMAT.into(),
        version: VERSION,
        api_version: dm.db().version.clone(),
        metadata: dm.all_metadata().clone(),
        children: dm
            .children(dm.root())
            .iter()
            .filter_map(|c| to_node(dm, *c))
            .collect(),
    };
    Ok(serde_json::to_string_pretty(&file)?)
}

pub fn save(dm: &DataModel, path: &std::path::Path) -> Result<(), ProjectError> {
    std::fs::write(path, to_json(dm)?)?;
    Ok(())
}

/// Serialises the given instances (with their descendants) as a reusable model file.
pub fn selection_to_json(dm: &DataModel, ids: &[InstanceId]) -> Result<String, ProjectError> {
    let file = PlaceFile {
        format: MODEL_FORMAT.into(),
        version: VERSION,
        api_version: dm.db().version.clone(),
        metadata: BTreeMap::new(),
        children: ids.iter().filter_map(|id| to_node(dm, *id)).collect(),
    };
    Ok(serde_json::to_string_pretty(&file)?)
}

/// Inserts a model file under `parent` and returns the new top-level instances.
pub fn import_model(
    dm: &mut DataModel,
    json: &str,
    parent: InstanceId,
) -> Result<(Vec<InstanceId>, Vec<String>), ProjectError> {
    let file: PlaceFile = serde_json::from_str(json)?;
    if file.format != MODEL_FORMAT {
        return Err(ProjectError::Other(format!("not a {MODEL_FORMAT} file")));
    }
    if file.version > VERSION {
        return Err(ProjectError::Version(file.version));
    }
    let before: Vec<InstanceId> = dm.children(parent).to_vec();
    let mut warnings = Vec::new();
    for node in file.children {
        build(dm, node, parent, &mut warnings);
    }
    let created = dm
        .children(parent)
        .iter()
        .copied()
        .filter(|c| !before.contains(c))
        .collect();
    Ok((created, warnings))
}

fn build(dm: &mut DataModel, node: Node, parent: InstanceId, warnings: &mut Vec<String>) {
    let created = if dm.db().is_service(&node.class) {
        dm.get_service(&node.class)
    } else {
        dm.create_unchecked(&node.class)
            .and_then(|id| dm.set_parent(id, Some(parent)).map(|_| id))
    };
    let Ok(id) = created else {
        warnings.push(format!("skipped unknown class {}", node.class));
        return;
    };
    for (k, v) in node.props {
        if let Err(e) = dm.set_property(id, &k, v) {
            warnings.push(format!("{}.{k}: {e}", node.class));
        }
    }
    for (k, v) in node.attributes {
        dm.set_attribute(id, &k, Some(v));
    }
    for t in node.tags {
        dm.add_tag(id, &t);
    }
    for child in node.children {
        build(dm, child, id, warnings);
    }
}

/// Loads a place; non-fatal problems (unknown classes/properties from newer files) are returned.
pub fn from_json(db: Arc<ClassDb>, json: &str) -> Result<(DataModel, Vec<String>), ProjectError> {
    let file: PlaceFile = serde_json::from_str(json)?;
    if file.format != FORMAT {
        return Err(ProjectError::Other(format!("not a {FORMAT} file")));
    }
    if file.version > VERSION {
        return Err(ProjectError::Version(file.version));
    }
    let mut dm = DataModel::empty(db);
    let root = dm.root();
    let mut warnings = Vec::new();
    for (k, v) in file.metadata {
        dm.set_metadata(&k, Some(v));
    }
    for node in file.children {
        build(&mut dm, node, root, &mut warnings);
    }
    dm.drain_events();
    Ok((dm, warnings))
}

pub fn load(
    db: Arc<ClassDb>,
    path: &std::path::Path,
) -> Result<(DataModel, Vec<String>), ProjectError> {
    from_json(db, &std::fs::read_to_string(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_preserves_tree_and_props() {
        let db = sentez_reflection::embedded();
        let mut dm = DataModel::new(db.clone());
        let ws = dm.get_service("Workspace").unwrap();
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
        dm.set_property(p, "Name", crate::string("Floor")).unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
        let json = to_json(&dm).unwrap();
        let (dm2, warnings) = from_json(db, &json).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        let ws2 = dm2.find_service("Workspace").unwrap();
        let f = dm2.find_first_child(ws2, "Floor", false).unwrap();
        assert_eq!(dm2.property(f, "Anchored"), Some(Variant::Bool(true)));
        assert_eq!(to_json(&dm2).unwrap(), json);
    }

    #[test]
    fn metadata_survives_a_save_and_load() {
        let db = sentez_reflection::embedded();
        let mut dm = DataModel::new(db.clone());
        dm.set_metadata("collision_groups", Some("x".into()));
        let (back, _) = from_json(db, &to_json(&dm).unwrap()).unwrap();
        assert_eq!(back.metadata("collision_groups"), Some("x"));
    }

    #[test]
    fn model_files_round_trip_a_subtree() {
        let db = sentez_reflection::embedded();
        let mut dm = DataModel::new(db);
        let ws = dm.get_service("Workspace").unwrap();
        let model = dm.create("Model").unwrap();
        let part = dm.create("Part").unwrap();
        dm.set_property(part, "Name", crate::string("Brick"))
            .unwrap();
        dm.set_parent(part, Some(model)).unwrap();
        dm.set_parent(model, Some(ws)).unwrap();
        let json = selection_to_json(&dm, &[model]).unwrap();
        let (created, warnings) = import_model(&mut dm, &json, ws).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(created.len(), 1);
        assert_eq!(dm.class(created[0]), Some("Model"));
        assert!(dm.find_first_child(created[0], "Brick", false).is_some());
        let place_json = to_json(&dm).unwrap();
        assert!(import_model(&mut dm, &place_json, ws).is_err());
    }
}
