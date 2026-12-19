//! `Instance` members that need the reflection database: modified / reset properties, debug id.

use super::args::*;
use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{Lua, MultiValue, Value};

type R = mlua::Result<MultiValue>;

fn find_first_descendant(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "FindFirstDescendant")?;
    let found = {
        let dm = this.shared.dm.borrow();
        dm.descendants(this.id)
            .into_iter()
            .find(|d| dm.name(*d) == name.as_str())
    };
    match found {
        Some(id) => ret(lua, instance_to_lua(lua, &this.shared, id)?),
        None => ret(lua, Value::Nil),
    }
}

fn get_debug_id(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, format!("SN{:X}", this.id.0))
}

fn get_actor(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, Value::Nil)
}

fn class_of(this: &InstanceRef) -> mlua::Result<String> {
    this.shared
        .dm
        .borrow()
        .class(this.id)
        .map(str::to_owned)
        .ok_or_else(|| mlua::Error::runtime("The Instance has been destroyed"))
}

fn is_property_modified(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "IsPropertyModified")?;
    let class = class_of(this)?;
    let default = this
        .shared
        .db
        .default_value(&class, &name)
        .ok_or_else(|| mlua::Error::runtime(format!("{name} is not a valid property name.")))?;
    let now = this.shared.dm.borrow().property(this.id, &name);
    ret(lua, now.is_some_and(|v| v != default))
}

fn reset_property(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "ResetPropertyToDefault")?;
    let class = class_of(this)?;
    let default = this
        .shared
        .db
        .default_value(&class, &name)
        .ok_or_else(|| mlua::Error::runtime(format!("{name} is not a valid property name.")))?;
    this.shared
        .dm
        .borrow_mut()
        .set_property(this.id, &name, default)
        .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::Instance,
        "FindFirstDescendant",
        find_first_descendant,
    );
    r.method(sentez_types::names::Instance, "GetDebugId", get_debug_id);
    r.method(sentez_types::names::Instance, "GetActor", get_actor);
    r.method(
        sentez_types::names::Instance,
        "IsPropertyModified",
        is_property_modified,
    );
    r.method(
        sentez_types::names::Instance,
        "ResetPropertyToDefault",
        reset_property,
    );
}
