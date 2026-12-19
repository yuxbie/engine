use crate::defaults;
use crate::model::*;
use crate::raw::*;
use sentez_types::Variant;
use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum ReflectionError {
    #[error("invalid API dump: {0}")]
    Parse(#[from] serde_json::Error),
}

pub struct ClassDb {
    pub version: String,
    classes: HashMap<String, ClassInfo>,
    enums: HashMap<String, EnumInfo>,
    /// class -> property -> default (only what the defaults file records).
    defaults: HashMap<String, HashMap<String, Variant>>,
}

fn value_type(raw: &RawValueType) -> ValueType {
    let category = match raw.category.as_str() {
        "Class" => ValueCategory::Class,
        "Enum" => ValueCategory::Enum,
        "DataType" => ValueCategory::DataType,
        "Group" => ValueCategory::Group,
        _ => ValueCategory::Primitive,
    };
    ValueType {
        category,
        name: raw.name.clone(),
    }
}

fn params(raw: &[RawParam]) -> Vec<ParamInfo> {
    raw.iter()
        .map(|p| ParamInfo {
            name: p.name.clone(),
            ty: value_type(&p.ty),
            default: p.default.clone(),
        })
        .collect()
}

fn void() -> ValueType {
    ValueType {
        category: ValueCategory::Primitive,
        name: "void".into(),
    }
}

fn member(raw: RawMember) -> Option<MemberInfo> {
    let kind = match raw.member_type.as_str() {
        "Property" => MemberKind::Property {
            ty: value_type(raw.value_type.as_ref()?),
            read_only: raw.tags.iter().any(|t| t == "ReadOnly"),
            studio_readable: matches!(
                raw.security["Read"].as_str(),
                None | Some("None" | "PluginSecurity")
            ),
            can_save: raw
                .serialization
                .as_ref()
                .map(|s| s.can_save)
                .unwrap_or(false),
            category: raw
                .category
                .clone()
                .unwrap_or_else(|| sentez_types::names::Data.into()),
        },
        "Function" => MemberKind::Function {
            params: params(&raw.parameters),
            returns: raw
                .return_type
                .as_ref()
                .and_then(|r| r.first())
                .map(value_type)
                .unwrap_or_else(void),
        },
        "Event" => MemberKind::Event {
            params: params(&raw.parameters),
        },
        "Callback" => MemberKind::Callback {
            params: params(&raw.parameters),
            returns: raw
                .return_type
                .as_ref()
                .and_then(|r| r.first())
                .map(value_type)
                .unwrap_or_else(void),
        },
        _ => return None,
    };
    Some(MemberInfo {
        name: raw.name,
        kind,
        tags: raw.tags,
    })
}

impl ClassDb {
    pub fn from_json(api_dump: &str, defaults_json: &str) -> Result<Self, ReflectionError> {
        let raw: RawDump = serde_json::from_str(api_dump)?;
        let version = raw.version.to_string();

        let classes: HashMap<_, _> = raw
            .classes
            .into_iter()
            .map(|c| {
                let info = ClassInfo {
                    name: c.name.clone(),
                    superclass: c.superclass.filter(|s| s != "<<<ROOT>>>"),
                    tags: c.tags,
                    members: c.members.into_iter().filter_map(member).collect(),
                };
                (c.name, info)
            })
            .collect();

        let enums = raw
            .enums
            .into_iter()
            .map(|e| {
                let info = EnumInfo {
                    name: e.name.clone(),
                    items: e
                        .items
                        .into_iter()
                        .map(|i| EnumItemInfo {
                            name: i.name,
                            value: i.value,
                        })
                        .collect(),
                };
                (e.name, info)
            })
            .collect();

        let mut db = Self {
            version,
            classes,
            enums,
            defaults: HashMap::new(),
        };
        db.load_defaults(defaults_json)?;
        Ok(db)
    }

    fn load_defaults(&mut self, json: &str) -> Result<(), ReflectionError> {
        let file: RawDefaultsFile = serde_json::from_str(json)?;
        let mut table: HashMap<String, HashMap<String, Variant>> = HashMap::new();
        for (class, data) in file.classes {
            let mut props = HashMap::new();
            for (prop, raw) in data.defaults {
                let Some((_, m)) = self.find_member(&class, &prop) else {
                    continue;
                };
                if let MemberKind::Property { ty, .. } = &m.kind {
                    if let Some(v) = defaults::convert(&raw, ty) {
                        props.insert(prop, v);
                    }
                }
            }
            table.insert(class, props);
        }
        let overrides: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/api/default-overrides.json"))?;
        for (class, props) in overrides.as_object().into_iter().flatten() {
            for (prop, value) in props.as_object().into_iter().flatten() {
                let ty = match self.find_member(class, prop).map(|(_, m)| &m.kind) {
                    Some(MemberKind::Property { ty, .. }) => ty.name.as_str(),
                    _ => continue,
                };
                let variant = match value {
                    serde_json::Value::String(s)
                        if matches!(ty, "Content" | sentez_types::names::ContentId) =>
                    {
                        Variant::Content(s.clone())
                    }
                    serde_json::Value::Number(n) if ty == "int" => {
                        Variant::Int(n.as_i64().unwrap_or_default())
                    }
                    serde_json::Value::Bool(b) => Variant::Bool(*b),
                    serde_json::Value::Number(n) => Variant::Float(n.as_f64().unwrap_or(0.0)),
                    serde_json::Value::String(s) => Variant::String(s.clone()),
                    _ => continue,
                };
                if self.find_member(class, prop).is_some() {
                    table
                        .entry(class.clone())
                        .or_default()
                        .insert(prop.clone(), variant);
                }
            }
        }
        self.defaults = table;
        Ok(())
    }

    pub fn class(&self, name: &str) -> Option<&ClassInfo> {
        self.classes.get(name)
    }
    pub fn classes(&self) -> impl Iterator<Item = &ClassInfo> {
        self.classes.values()
    }
    pub fn enum_info(&self, name: &str) -> Option<&EnumInfo> {
        self.enums.get(name)
    }
    pub fn enums(&self) -> impl Iterator<Item = &EnumInfo> {
        self.enums.values()
    }

    /// `class`, then each superclass up to `Instance`.
    pub fn ancestry<'a>(&'a self, class: &str) -> impl Iterator<Item = &'a ClassInfo> + 'a {
        let mut cur = self.classes.get(class);
        std::iter::from_fn(move || {
            let c = cur?;
            cur = c.superclass.as_deref().and_then(|s| self.classes.get(s));
            Some(c)
        })
    }

    pub fn is_a(&self, class: &str, base: &str) -> bool {
        self.ancestry(class).any(|c| c.name == base)
    }

    pub fn is_creatable(&self, class: &str) -> bool {
        self.class(class)
            .is_some_and(|c| !c.has_tag("NotCreatable"))
    }

    pub fn is_service(&self, class: &str) -> bool {
        self.class(class).is_some_and(|c| c.has_tag("Service"))
    }

    pub fn find_member(&self, class: &str, name: &str) -> Option<(&ClassInfo, &MemberInfo)> {
        self.ancestry(class)
            .find_map(|c| c.member(name).map(|m| (c, m)))
    }

    /// Declared type of a property, searched up the inheritance chain.
    pub fn property_type(&self, class: &str, name: &str) -> Option<&ValueType> {
        match &self.find_member(class, name)?.1.kind {
            MemberKind::Property { ty, .. } => Some(ty),
            _ => None,
        }
    }

    /// All properties (own and inherited), base classes first, as shown in Properties.
    pub fn properties(&self, class: &str) -> Vec<&MemberInfo> {
        let chain: Vec<_> = self.ancestry(class).collect();
        chain
            .into_iter()
            .rev()
            .flat_map(|c| c.members.iter())
            .filter(|m| m.is_property())
            .collect()
    }

    pub fn default_value(&self, class: &str, prop: &str) -> Option<Variant> {
        for c in self.ancestry(class) {
            if let Some(v) = self.defaults.get(&c.name).and_then(|d| d.get(prop)) {
                return Some(v.clone());
            }
        }
        let ty = self.property_type(class, prop)?;
        Some(defaults::zero_value(ty))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_inherits_instance_name() {
        let db = crate::embedded();
        assert!(db.is_a("Part", "BasePart"));
        assert!(db.is_a("Part", "Instance"));
        assert!(db.find_member("Part", "Name").is_some());
        assert!(db.is_service("Workspace"));
        assert!(db.is_creatable("Part"));
        assert!(!db.is_creatable("Workspace"));
    }

    #[test]
    fn part_defaults_match_studio() {
        let db = crate::embedded();
        assert_eq!(
            db.default_value("Part", "Anchored"),
            Some(Variant::Bool(false))
        );
        assert_eq!(
            db.default_value("Part", "CanCollide"),
            Some(Variant::Bool(true))
        );
        assert!(db
            .enum_info("Material")
            .unwrap()
            .by_name("Plastic")
            .is_some());
    }
}
