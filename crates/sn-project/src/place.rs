use crate::ProjectError;
use serde::{Deserialize, Serialize};
use sn_dom::DataModel;
use sn_reflection::ClassDb;
use sn_types::{InstanceId, Variant};
use std::collections::BTreeMap;
use std::sync::Arc;

pub const FORMAT: &str = "sentez-engine-place";
pub const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct PlaceFile {
    format: String,
    version: u32,
    api_version: String,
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
        let db = sn_reflection::embedded();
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
}
