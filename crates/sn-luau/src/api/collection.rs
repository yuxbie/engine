//! `CollectionService`.

use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{FromLuaMulti, Lua, MultiValue, UserDataRef};

type R = mlua::Result<MultiValue>;

fn get_tagged(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let ids = this.shared.dm.borrow().tagged(&tag);
    let t = lua.create_table()?;
    for (i, id) in ids.into_iter().enumerate() {
        t.raw_set(i + 1, instance_to_lua(lua, &this.shared, id)?)?;
    }
    ret(lua, t)
}

fn add_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (inst, tag): (UserDataRef<InstanceRef>, String) = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().add_tag(inst.id, &tag);
    ret(lua, ())
}

fn remove_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (inst, tag): (UserDataRef<InstanceRef>, String) = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().remove_tag(inst.id, &tag);
    ret(lua, ())
}

fn has_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (inst, tag): (UserDataRef<InstanceRef>, String) = FromLuaMulti::from_lua_multi(args, lua)?;
    let r = this.shared.dm.borrow().has_tag(inst.id, &tag);
    ret(lua, r)
}

pub fn register(r: &mut Registry) {
    r.method("CollectionService", "GetTagged", get_tagged);
    r.method("CollectionService", "AddTag", add_tag);
    r.method("CollectionService", "RemoveTag", remove_tag);
    r.method("CollectionService", "HasTag", has_tag);
}
