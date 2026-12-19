use sentez_types::{InstanceId, Variant};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Storage for one object. Behaviour lives in `DataModel`; the class schema in `sentez-reflection`.
#[derive(Clone, Debug)]
pub struct Instance {
    pub id: InstanceId,
    pub class: String,
    pub parent: Option<InstanceId>,
    pub children: Vec<InstanceId>,
    /// Only explicitly assigned values; unset properties fall back to class defaults.
    pub props: HashMap<String, Variant>,
    pub attributes: BTreeMap<String, Variant>,
    pub tags: BTreeSet<String>,
}

impl Instance {
    pub(crate) fn new(id: InstanceId, class: &str) -> Self {
        let mut props = HashMap::new();
        // Roblox names a fresh instance after its class.
        props.insert(
            sentez_types::names::Name.to_owned(),
            Variant::String(class.to_owned()),
        );
        Self {
            id,
            class: class.to_owned(),
            parent: None,
            children: Vec::new(),
            props,
            attributes: BTreeMap::new(),
            tags: BTreeSet::new(),
        }
    }

    pub fn name(&self) -> &str {
        self.props
            .get(sentez_types::names::Name)
            .and_then(Variant::as_str)
            .unwrap_or(&self.class)
    }
}
