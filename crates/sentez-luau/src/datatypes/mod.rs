//! Roblox datatypes as Luau userdata. Each submodule owns one type and its constructor table.
//! To add a datatype: new file, `impl UserData`, add `install` here, add a `Variant` arm in
//! `convert.rs`.

mod cframe;
mod color3;
mod enums;
mod physics;
mod ray;
pub use ray::LRay;
mod udim;
mod vector;

pub use cframe::LCFrame;
pub use color3::LColor3;
pub use enums::LEnumItem;
pub use physics::{
    install as install_physics, LOverlapParams, LPhysicalProperties, LRaycastParams, LRaycastResult,
};
pub use udim::{LUDim, LUDim2};
pub use vector::{LVector2, LVector3};

use mlua::{Lua, Value};
use sentez_reflection::ClassDb;
use std::sync::Arc;

pub fn install(lua: &Lua, db: &Arc<ClassDb>) -> mlua::Result<()> {
    vector::install(lua)?;
    ray::install(lua)?;
    cframe::install(lua)?;
    color3::install(lua)?;
    udim::install(lua)?;
    enums::install(lua, db)?;
    Ok(())
}

/// `typeof()`-compatible number extraction used by constructors.
pub(crate) fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => Some(*n),
        Value::Integer(i) => Some(*i as f64),
        _ => None,
    }
}
