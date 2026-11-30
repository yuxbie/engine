//! Reflection database.
//!
//! The DOM, Luau bridge, Properties panel and file loaders never hard-code a class or
//! property: they ask `ClassDb`. Updating to a newer Roblox API means replacing
//! `data/api/api-dump.json` (see `scripts/update-api-dump.sh`) and nothing else.

mod db;
mod defaults;
mod model;
mod raw;

pub use db::{ClassDb, ReflectionError};
pub use model::{
    ClassInfo, EnumInfo, EnumItemInfo, MemberInfo, MemberKind, ParamInfo, ValueCategory, ValueType,
};

use std::sync::{Arc, OnceLock};

static EMBEDDED: OnceLock<Arc<ClassDb>> = OnceLock::new();

/// The database built from the dump embedded in the binary. Parsed once, shared everywhere.
pub fn embedded() -> Arc<ClassDb> {
    EMBEDDED
        .get_or_init(|| {
            let api = include_str!("../../../data/api/api-dump.json");
            let defaults = include_str!("../../../data/api/reflection-defaults.json");
            Arc::new(ClassDb::from_json(api, defaults).expect("embedded API dump is valid"))
        })
        .clone()
}
