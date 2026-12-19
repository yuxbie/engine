//! `DataModel` (game) members: GetService, FindService, ...

use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{FromLuaMulti, Lua, MultiValue, Value};

type R = mlua::Result<MultiValue>;

fn get_service(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow_mut()
        .get_service(&name)
        .map_err(|_| mlua::Error::runtime(format!("'{name}' is not a valid Service name")))?;
    let v = instance_to_lua(lua, &this.shared, id)?;
    ret(lua, v)
}

fn find_service(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this.shared.dm.borrow().find_service(&name);
    match id {
        Some(id) => {
            let v = instance_to_lua(lua, &this.shared, id)?;
            ret(lua, v)
        }
        None => ret(lua, Value::Nil),
    }
}

fn is_loaded(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, true)
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::ServiceProvider,
        "GetService",
        get_service,
    );
    r.method(
        sentez_types::names::ServiceProvider,
        "FindService",
        find_service,
    );
    r.method(
        sentez_types::names::DataModel,
        sentez_types::names::IsLoaded,
        is_loaded,
    );
}
