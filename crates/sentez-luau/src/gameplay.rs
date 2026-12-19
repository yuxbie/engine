//! Private bindings shared only with embedded gameplay modules.
use crate::{
    convert::lua_to_variant,
    instance::{instance_to_lua, InstanceRef},
    shared::Shared,
    signals,
};
use mlua::{Function, Lua, MultiValue, Table, UserDataRef, Value};
use std::rc::Rc;

pub fn install(lua: &Lua, shared: &Rc<Shared>, prelude: &Table) -> mlua::Result<()> {
    let engine = lua.create_table()?;
    let s = shared.clone();
    engine.set(
        "create",
        lua.create_function(move |lua, class: String| {
            let id =
                s.dm.borrow_mut()
                    .create_unchecked(&class)
                    .map_err(mlua::Error::external)?;
            instance_to_lua(lua, &s, id)
        })?,
    )?;
    engine.set(
        "fire",
        lua.create_function(
            |lua, (o, name, args): (UserDataRef<InstanceRef>, String, MultiValue)| {
                signals::fire(lua, &o.shared, o.id, &name, args);
                Ok(())
            },
        )?,
    )?;
    engine.set(
        "set",
        lua.create_function(
            |_, (o, name, val): (UserDataRef<InstanceRef>, String, Value)| {
                let v = lua_to_variant(&val, None)?;
                o.shared
                    .dm
                    .borrow_mut()
                    .set_runtime_property(o.id, &name, v)
                    .map_err(mlua::Error::external)
            },
        )?,
    )?;
    engine.set(
        "run",
        lua.create_function(|lua, (o, source): (UserDataRef<InstanceRef>, String)| {
            let name = o.shared.dm.borrow().full_name(o.id);
            let f = crate::runtime::compile(lua, &o.shared, &source, &name, Some(o.id))?;
            crate::scheduler::resume(lua, &o.shared, lua.create_thread(f)?, ());
            Ok(())
        })?,
    )?;
    engine.set(
        "assigned",
        lua.create_function(|_, (o, key): (UserDataRef<InstanceRef>, String)| {
            Ok(o.shared
                .dm
                .borrow()
                .instance(o.id)
                .is_some_and(|i| i.props.contains_key(&key)))
        })?,
    )?;
    let methods = prelude.get::<Table>("methods")?;
    use sentez_dom::starters;
    let play = shared.mode.get() == crate::RunMode::Play;
    if play {
        starters::populate(&mut shared.dm.borrow_mut()).map_err(mlua::Error::runtime)?;
    }
    for (name, original) in starters::bootstrap() {
        let binding = if play {
            let dm = shared.dm.borrow();
            starters::container(&dm, false)
                .and_then(|p| starters::existing(&dm, p, name))
                .and_then(|id| {
                    dm.property(id, sentez_types::names::Source)
                        .and_then(|v| v.as_str().map(|s| (id, s.to_owned())))
                })
        } else {
            None
        };
        let (id, src) = binding
            .as_ref()
            .map_or((None, original), |(id, s)| (Some(*id), s.as_str()));
        crate::runtime::compile(lua, shared, src, name, id)?
            .call::<()>((engine.clone(), methods.clone()))?;
    }
    lua.set_named_registry_value("gameplay", engine)
}
pub fn invoke(lua: &Lua, shared: &Shared, name: &str) {
    let result = lua
        .named_registry_value::<Table>("gameplay")
        .and_then(|t| t.get::<Function>(name))
        .and_then(|f| f.call::<()>(()));
    if let Err(e) = result {
        shared.log(crate::LogKind::Error, e.to_string());
    }
}
