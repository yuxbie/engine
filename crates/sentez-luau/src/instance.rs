//! The `Instance` userdata. Member resolution order mirrors Roblox:
//! native API → Luau API → reflected members → child by name.

use crate::api::registry;
use crate::convert::{lua_to_variant, variant_to_lua};
use crate::shared::Shared;
use crate::signals::LSignal;
use mlua::{
    Function, Lua, MetaMethod, MultiValue, Table, UserData, UserDataFields, UserDataMethods,
    UserDataRef, Value,
};
use sentez_reflection::MemberKind;
use sentez_types::InstanceId;
use std::rc::Rc;

#[derive(Clone)]
pub struct InstanceRef {
    pub id: InstanceId,
    pub shared: Rc<Shared>,
}

/// One userdata per instance per Lua state (weak cache), so `a == b` and table keys behave.
pub fn instance_to_lua(lua: &Lua, shared: &Rc<Shared>, id: InstanceId) -> mlua::Result<Value> {
    let prelude: Table = lua.named_registry_value("sentez.prelude")?;
    let cache: Table = prelude.get("instances")?;
    let key = id.0 as f64;
    let hit: Value = cache.raw_get(key)?;
    if !matches!(hit, Value::Nil) {
        return Ok(hit);
    }
    let ud = Value::UserData(lua.create_userdata(InstanceRef {
        id,
        shared: shared.clone(),
    })?);
    cache.raw_set(key, ud.clone())?;
    Ok(ud)
}

fn luau_method(lua: &Lua, classes: &[String], key: &str) -> mlua::Result<Option<Function>> {
    let prelude: Table = lua.named_registry_value("sentez.prelude")?;
    let methods: Table = prelude.get("methods")?;
    for class in classes {
        if let Value::Table(t) = methods.raw_get::<Value>(class.as_str())? {
            if let Value::Function(f) = t.raw_get::<Value>(key)? {
                return Ok(Some(f));
            }
        }
    }
    Ok(None)
}

fn index(lua: &Lua, this: &InstanceRef, key: &str) -> mlua::Result<Value> {
    let shared = &this.shared;
    let db = &shared.db;
    let class = shared
        .dm
        .borrow()
        .class(this.id)
        .map(str::to_owned)
        .ok_or_else(|| {
            mlua::Error::runtime(format!("The Instance {} has been destroyed", this.id))
        })?;
    let chain: Vec<String> = db.ancestry(&class).map(|c| c.name.clone()).collect();

    if let Some(f) = registry().lookup(&chain, key) {
        let this = this.clone();
        let func = lua.create_function(move |lua, mut args: MultiValue| {
            args.pop_front(); // `self`
            f(lua, &this, args)
        })?;
        return Ok(Value::Function(func));
    }
    if let Some(f) = luau_method(lua, &chain, key)? {
        return Ok(Value::Function(f));
    }

    if let Some((_, member)) = db.find_member(&class, key) {
        if member.is_scriptable() {
            return match &member.kind {
                MemberKind::Property { .. } => {
                    let v = shared.dm.borrow().property(this.id, key);
                    match v {
                        Some(v) => variant_to_lua(lua, shared, &v),
                        None => Ok(Value::Nil),
                    }
                }
                MemberKind::Event { .. } => Ok(Value::UserData(lua.create_userdata(LSignal {
                    shared: shared.clone(),
                    owner: this.id,
                    name: key.to_owned(),
                })?)),
                MemberKind::Function { .. } => {
                    let label = format!("{class}.{key}");
                    let msg = format!("{label} is not implemented in Sentez Engine yet");
                    let func =
                        lua.create_function(move |_, _: MultiValue| -> mlua::Result<()> {
                            Err(mlua::Error::runtime(msg.clone()))
                        })?;
                    Ok(Value::Function(func))
                }
                MemberKind::Callback { .. } => Ok(Value::Nil),
            };
        }
    }

    let child = shared.dm.borrow().find_first_child(this.id, key, false);
    match child {
        Some(c) => instance_to_lua(lua, shared, c),
        None => Err(mlua::Error::runtime(format!(
            "{key} is not a valid member of {class} \"{}\"",
            { shared.dm.borrow().full_name(this.id) }
        ))),
    }
}

fn new_index(lua: &Lua, this: &InstanceRef, key: &str, value: Value) -> mlua::Result<()> {
    let shared = &this.shared;
    let class = shared
        .dm
        .borrow()
        .class(this.id)
        .map(str::to_owned)
        .ok_or_else(|| mlua::Error::runtime("The Instance has been destroyed"))?;
    let ty = shared.db.property_type(&class, key).cloned();
    if ty.is_none() && key != sentez_types::names::Parent {
        return Err(mlua::Error::runtime(format!(
            "{key} is not a valid member of {class}"
        )));
    }
    let variant = lua_to_variant(&value, ty.as_ref())?;
    let _ = lua;
    shared
        .dm
        .borrow_mut()
        .set_property(this.id, key, variant)
        .map_err(|e| mlua::Error::runtime(e.to_string()))
}

impl UserData for InstanceRef {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, sentez_types::names::Instance);
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |lua, this, key: String| {
            index(lua, this, &key)
        });
        methods.add_meta_method(
            MetaMethod::NewIndex,
            |lua, this, (key, v): (String, Value)| new_index(lua, this, &key, v),
        );
        methods.add_meta_function(
            MetaMethod::Eq,
            |_, (a, b): (UserDataRef<InstanceRef>, UserDataRef<InstanceRef>)| Ok(a.id == b.id),
        );
        methods.add_meta_method(MetaMethod::ToString, |_, this, ()| {
            Ok(this.shared.dm.borrow().name(this.id).to_owned())
        });
    }
}
