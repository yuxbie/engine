//! "New place" templates. Add one by dropping a `.toml` in `data/templates/` and listing it
//! in `BUILTIN` below.

use crate::textprops;
use serde::Deserialize;
use sn_dom::DataModel;
use sn_reflection::ClassDb;
use std::collections::BTreeMap;
use std::sync::Arc;

const BUILTIN: &[&str] = &[
    include_str!("../../../data/templates/baseplate.toml"),
    include_str!("../../../data/templates/empty.toml"),
];

#[derive(Deserialize, Clone)]
pub struct Template {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub instance: Vec<TemplateInstance>,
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

pub fn instantiate(db: Arc<ClassDb>, t: &Template) -> Result<DataModel, String> {
    let mut dm = DataModel::new(db.clone());
    for inst in &t.instance {
        let mut parent = dm.root();
        for part in inst.parent.split('.') {
            parent = dm
                .find_first_child(parent, part, false)
                .ok_or_else(|| format!("template parent {} not found", inst.parent))?;
        }
        let id = dm.create(&inst.class).map_err(|e| e.to_string())?;
        for (k, raw) in &inst.props {
            let v = textprops::parse(&db, &inst.class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
        dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    }
    dm.drain_events();
    Ok(dm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_template_instantiates() {
        let db = sn_reflection::embedded();
        for t in builtin() {
            instantiate(db.clone(), &t).unwrap_or_else(|e| panic!("{}: {e}", t.name));
        }
    }
}
