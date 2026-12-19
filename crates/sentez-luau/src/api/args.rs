//! Argument parsing shared by native API handlers, with Roblox-style error text.

use crate::datatypes::{LCFrame, LOverlapParams, LRaycastParams, LVector3};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use mlua::{MultiValue, Table, Value};
use sentez_physics::QueryParams;
use sentez_types::{CFrame, InstanceId, Vector3};
use std::rc::Rc;

fn luau_type(v: &Value) -> &'static str {
    match v {
        Value::Integer(_) | Value::Number(_) => "number",
        other => other.type_name(),
    }
}

fn bad(n: usize, func: &str, want: &str, got: Option<&Value>) -> mlua::Error {
    mlua::Error::runtime(format!(
        "invalid argument #{} to '{func}' ({want} expected, got {})",
        n + 1,
        got.map(luau_type).unwrap_or("nil")
    ))
}

pub fn vec3(args: &MultiValue, i: usize, func: &str) -> mlua::Result<Vector3> {
    let v = args.get(i);
    v.and_then(|v| v.as_userdata())
        .and_then(|u| u.borrow::<LVector3>().ok().map(|x| x.0))
        .ok_or_else(|| bad(i, func, "Vector3", v))
}

pub fn cframe(args: &MultiValue, i: usize, func: &str) -> mlua::Result<CFrame> {
    let v = args.get(i);
    v.and_then(|v| v.as_userdata())
        .and_then(|u| u.borrow::<LCFrame>().ok().map(|x| x.0))
        .ok_or_else(|| bad(i, func, sentez_types::names::CFrame, v))
}

pub fn number(args: &MultiValue, i: usize, func: &str) -> mlua::Result<f32> {
    let v = args.get(i);
    v.and_then(crate::datatypes::num)
        .map(|n| n as f32)
        .ok_or_else(|| bad(i, func, "number", v))
}

pub fn opt_number(args: &MultiValue, i: usize, func: &str, default: f32) -> mlua::Result<f32> {
    match args.get(i) {
        None | Some(Value::Nil) => Ok(default),
        Some(_) => number(args, i, func),
    }
}

pub fn string(args: &MultiValue, i: usize, func: &str) -> mlua::Result<String> {
    match args.get(i) {
        Some(Value::String(s)) => Ok(s.to_str()?.to_string()),
        other => Err(bad(i, func, "string", other)),
    }
}

pub fn boolean(args: &MultiValue, i: usize, func: &str) -> mlua::Result<bool> {
    match args.get(i) {
        Some(Value::Boolean(b)) => Ok(*b),
        other => Err(bad(i, func, "boolean", other)),
    }
}

pub fn instance(args: &MultiValue, i: usize, func: &str) -> mlua::Result<InstanceId> {
    let v = args.get(i);
    v.and_then(|v| v.as_userdata())
        .and_then(|u| u.borrow::<InstanceRef>().ok().map(|x| x.id))
        .ok_or_else(|| bad(i, func, sentez_types::names::Instance, v))
}

pub fn instance_list(args: &MultiValue, i: usize, func: &str) -> mlua::Result<Vec<InstanceId>> {
    match args.get(i) {
        Some(Value::Table(t)) => t
            .clone()
            .sequence_values::<mlua::AnyUserData>()
            .map(|u| Ok(u?.borrow::<InstanceRef>()?.id))
            .collect(),
        other => Err(bad(i, func, "table", other)),
    }
}

pub fn instance_table(
    lua: &mlua::Lua,
    shared: &Rc<Shared>,
    ids: &[InstanceId],
) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for (i, id) in ids.iter().enumerate() {
        t.raw_set(i + 1, instance_to_lua(lua, shared, *id)?)?;
    }
    Ok(t)
}

/// `RaycastParams` / `OverlapParams` at `i`, or the defaults when absent.
pub fn query_params(shared: &Shared, args: &MultiValue, i: usize) -> mlua::Result<QueryParams> {
    if let Some(Value::UserData(u)) = args.get(i) {
        if let Ok(p) = u.borrow::<LRaycastParams>() {
            return Ok(p.0.to_query());
        }
        if let Ok(p) = u.borrow::<LOverlapParams>() {
            return Ok(p.0.to_query());
        }
    }
    Ok(sentez_physics::default_params(&shared.physics.borrow()))
}
