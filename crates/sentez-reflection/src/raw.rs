//! Serde mirror of Roblox's `API-Dump.json` (only the fields we use).

use serde::{Deserialize, Deserializer};

/// Tags are strings, except for a few object-shaped ones (`{"PreferredDescriptorName": ..}`)
/// that carry data we do not need: keep only the plain string tags.
fn tags<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let raw = Vec::<serde_json::Value>::deserialize(d)?;
    Ok(raw
        .into_iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect())
}

#[derive(Deserialize)]
pub struct RawDump {
    #[serde(rename = "Classes")]
    pub classes: Vec<RawClass>,
    #[serde(rename = "Enums")]
    pub enums: Vec<RawEnum>,
    #[serde(rename = "Version", default)]
    pub version: serde_json::Value,
}

#[derive(Deserialize)]
pub struct RawClass {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Superclass")]
    pub superclass: Option<String>,
    #[serde(rename = "Tags", default, deserialize_with = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "Members", default)]
    pub members: Vec<RawMember>,
}

#[derive(Deserialize)]
pub struct RawValueType {
    #[serde(rename = "Category")]
    pub category: String,
    #[serde(rename = "Name")]
    pub name: String,
}

#[derive(Deserialize)]
pub struct RawParam {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Type")]
    pub ty: RawValueType,
    #[serde(rename = "Default")]
    pub default: Option<String>,
}

#[derive(Deserialize)]
pub struct RawSerialization {
    #[serde(rename = "CanSave", default)]
    pub can_save: bool,
}

#[derive(Deserialize)]
pub struct RawMember {
    #[serde(rename = "Security", default)]
    pub security: serde_json::Value,
    #[serde(rename = "MemberType")]
    pub member_type: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Tags", default, deserialize_with = "tags")]
    pub tags: Vec<String>,
    #[serde(rename = "ValueType")]
    pub value_type: Option<RawValueType>,
    #[serde(rename = "ReturnType")]
    pub return_type: Option<RawReturn>,
    #[serde(rename = "Parameters", default)]
    pub parameters: Vec<RawParam>,
    #[serde(rename = "Category")]
    pub category: Option<String>,
    #[serde(rename = "Serialization")]
    pub serialization: Option<RawSerialization>,
}

#[derive(Deserialize)]
pub struct RawEnum {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Items")]
    pub items: Vec<RawEnumItem>,
}

#[derive(Deserialize)]
pub struct RawEnumItem {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Value")]
    pub value: i32,
}

/// `reflection-defaults.json` (rojo-rbx/rbx-dom, MIT).
#[derive(Deserialize)]
pub struct RawDefaultsFile {
    #[serde(rename = "Classes")]
    pub classes: std::collections::HashMap<String, RawDefaultsClass>,
}

#[derive(Deserialize, Default)]
pub struct RawDefaultsClass {
    #[serde(rename = "Defaults", default)]
    pub defaults: std::collections::HashMap<String, serde_json::Value>,
}

/// Functions with several results list `ReturnType` as an array.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum RawReturn {
    One(RawValueType),
    Many(Vec<RawValueType>),
}

impl RawReturn {
    pub fn first(&self) -> Option<&RawValueType> {
        match self {
            RawReturn::One(v) => Some(v),
            RawReturn::Many(v) => v.first(),
        }
    }
}
