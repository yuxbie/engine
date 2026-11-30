use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Global {
    pub name: String,
    pub ty: String,
}

#[derive(Deserialize)]
pub struct StringArg {
    pub method: String,
    #[serde(default)]
    pub receiver: String,
    pub set: String,
}

#[derive(Deserialize)]
pub struct Function {
    pub name: String,
    pub sig: String,
}

#[derive(Deserialize)]
pub struct ScriptTypes {
    pub class_from_string_arg: Vec<String>,
    pub same_type_methods: Vec<String>,
    pub indent_openers: Vec<String>,
    pub global: Vec<Global>,
    pub string_arg: Vec<StringArg>,
    pub function: Vec<Function>,
    pub lib: BTreeMap<String, Vec<String>>,
}

embedded_toml!(
    script_types,
    ScriptTypes,
    "../../../../data/config/script_types.toml"
);
