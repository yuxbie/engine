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
    for &(name, original) in DEFAULTS {
        let custom = if shared.mode.get() == crate::RunMode::Play {
            override_source(&shared.dm.borrow(), name)
        } else {
            None
        };
        let src = custom.as_deref().unwrap_or(original);

        lua.load(src)
            .set_name(format!("={name}"))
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

pub const DEFAULTS: &[(&str, &str)] = &[
    (
        "players",
        include_str!("../../../data/gameplay/players.luau"),
    ),
    ("avatar", include_str!("../../../data/gameplay/avatar.luau")),
    (
        "humanoid",
        include_str!("../../../data/gameplay/humanoid.luau"),
    ),
    (
        "movement",
        include_str!("../../../data/gameplay/movement.luau"),
    ),
    ("camera", include_str!("../../../data/gameplay/camera.luau")),
    ("input", include_str!("../../../data/gameplay/input.luau")),
    (
        "controls",
        include_str!("../../../data/gameplay/controls.luau"),
    ),
];
#[derive(serde::Deserialize)]
struct Keys {
    service: String,
    container: String,
    class: String,
    source: String,
    name: String,
    prefix: String,
}
static KEYS: std::sync::LazyLock<Keys> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/gameplay/defaults.toml")).expect("gameplay keys")
});
use sentez_dom::DataModel;
use sentez_types::{InstanceId, Variant};
fn container(dm: &DataModel) -> Option<InstanceId> {
    dm.find_first_child_of_class(dm.find_service(&KEYS.service)?, &KEYS.container)
}
fn existing(dm: &DataModel, name: &str) -> Option<InstanceId> {
    dm.find_first_child(container(dm)?, &format!("{}{name}", KEYS.prefix), false)
}
fn override_source(dm: &DataModel, name: &str) -> Option<String> {
    let id = existing(dm, name)?;
    if !dm.is_a(id, &KEYS.class) {
        return None;
    }
    match dm.property(id, &KEYS.source)? {
        Variant::String(v) => Some(v),
        _ => None,
    }
}
pub fn fork_default(dm: &mut DataModel, name: &str) -> Result<InstanceId, String> {
    let (_, src) = DEFAULTS
        .iter()
        .find(|(n, _)| *n == name)
        .ok_or("Unknown built-in module")?;
    if let Some(id) = existing(dm, name) {
        return if dm.is_a(id, &KEYS.class) {
            Ok(id)
        } else {
            Err("A different object already has this name".into())
        };
    }
    let parent = container(dm).ok_or("Missing starter script container")?;
    let id = dm.create(&KEYS.class).map_err(|e| e.to_string())?;
    dm.set_property(
        id,
        &KEYS.name,
        Variant::String(format!("{}{name}", KEYS.prefix)),
    )
    .map_err(|e| e.to_string())?;
    dm.set_property(id, &KEYS.source, Variant::String((*src).into()))
        .map_err(|e| e.to_string())?;
    dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    Ok(id)
}
