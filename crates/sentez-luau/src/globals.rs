//! Global functions and tables: print, warn, game, workspace, Instance, require, time...

use crate::instance::{instance_to_lua, InstanceRef};
use crate::log::LogKind;
use crate::runtime::run_module;
use crate::shared::Shared;
use mlua::{Function, Lua, MultiValue, Table, UserDataRef, Value};
use std::rc::Rc;

fn stringify(tostring: &Function, args: MultiValue) -> mlua::Result<String> {
    let mut parts = Vec::new();
    for a in args {
        parts.push(tostring.call::<String>(a)?);
    }
    Ok(parts.join(" "))
}

pub fn install(lua: &Lua, shared: &Rc<Shared>, prelude: &Table) -> mlua::Result<()> {
    let g = lua.globals();
    let tostring: Function = g.get("tostring")?;

    let (s, ts) = (shared.clone(), tostring.clone());
    g.set(
        "print",
        lua.create_function(move |_, args: MultiValue| {
            s.log(LogKind::Print, stringify(&ts, args)?);
            Ok(())
        })?,
    )?;
    let (s, ts) = (shared.clone(), tostring);
    g.set(
        "warn",
        lua.create_function(move |_, args: MultiValue| {
            s.log(LogKind::Warning, stringify(&ts, args)?);
            Ok(())
        })?,
    )?;

    // Services and the game root.
    let root = shared.dm.borrow().root();
    g.set("game", instance_to_lua(lua, shared, root)?)?;
    let ws = shared
        .dm
        .borrow_mut()
        .get_service(sentez_types::names::Workspace)
        .map_err(mlua::Error::external)?;
    g.set("workspace", instance_to_lua(lua, shared, ws)?)?;

    // Instance.new(className [, parent])
    let instance = lua.create_table()?;
    let s = shared.clone();
    instance.set(
        "new",
        lua.create_function(
            move |lua, (class, parent): (String, Option<UserDataRef<InstanceRef>>)| {
                let id =
                    s.dm.borrow_mut()
                        .create(&class)
                        .map_err(|e| mlua::Error::runtime(e.to_string()))?;
                if let Some(p) = parent {
                    s.dm.borrow_mut()
                        .set_parent(id, Some(p.id))
                        .map_err(|e| mlua::Error::runtime(e.to_string()))?;
                }
                instance_to_lua(lua, &s, id)
            },
        )?,
    )?;
    g.set(sentez_types::names::Instance, instance)?;

    // require(ModuleScript)
    let s = shared.clone();
    g.set(
        "require",
        lua.create_function(move |lua, module: UserDataRef<InstanceRef>| {
            run_module(lua, &s, module.id)
        })?,
    )?;

    // time()
    let s = shared.clone();
    let time = lua.create_function(move |_, ()| Ok(s.time.get()))?;
    g.set("time", time.clone())?;
    g.set("elapsedTime", time.clone())?;
    g.set("tick", time)?;

    // task library & friends, implemented in Luau.
    for name in ["task", "wait", "spawn", "delay", "pcall", "xpcall"] {
        g.set(name, prelude.get::<Value>(name)?)?;
    }
    Ok(())
}
