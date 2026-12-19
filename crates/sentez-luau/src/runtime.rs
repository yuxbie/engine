use crate::api::registry;
use crate::globals;
use crate::log::{LogKind, OutputLog};
use crate::scheduler::{self, Scheduled, Wake};
pub use crate::shared::RunMode;
use crate::shared::Shared;
use crate::{datatypes, physics_step, signals};
use mlua::{Function, Lua, MultiValue, Table, Value};
use sentez_dom::DataModel;
use sentez_types::{InstanceId, Variant};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

const PRELUDE: &str = include_str!("luau/prelude.luau");

#[derive(Deserialize)]
struct ContainerRule {
    script_class: String,
    containers: Vec<String>,
}

#[derive(Deserialize)]
struct ContainerConfig {
    server: ContainerRule,
    client: ContainerRule,
}

fn container_config() -> ContainerConfig {
    toml::from_str(include_str!("../../../data/config/script_containers.toml"))
        .expect("script_containers.toml is valid")
}

/// A Luau VM bound to one DataModel. Single-threaded by design (Roblox scripts are too).
pub struct LuauRuntime {
    lua: Lua,
    shared: Rc<Shared>,
}

impl LuauRuntime {
    pub fn new(dm: Rc<RefCell<DataModel>>, log: OutputLog, mode: RunMode) -> mlua::Result<Self> {
        let lua = Lua::new();
        let shared = Shared::new(dm, log, mode);
        datatypes::install(&lua, &shared.db)?;
        datatypes::install_physics(&lua, &shared)?;

        let native = lua.create_table()?;
        let s = shared.clone();
        native.set(
            "spawn",
            lua.create_function(move |lua, (target, args): (Value, MultiValue)| {
                let thread = match target {
                    Value::Thread(t) => t,
                    Value::Function(f) => lua.create_thread(f)?,
                    other => {
                        return Err(mlua::Error::runtime(format!(
                            "task.spawn expects a function or thread, got {}",
                            other.type_name()
                        )))
                    }
                };
                scheduler::resume(lua, &s, thread.clone(), args);
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        native.set(
            "defer",
            lua.create_function(move |lua, (f, args): (Function, MultiValue)| {
                let thread = lua.create_thread(f)?;
                let at = s.time.get();
                s.scheduler.borrow_mut().push(Scheduled {
                    thread: thread.clone(),
                    at,
                    wake: Wake::Call(args),
                });
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        native.set(
            "delay",
            lua.create_function(move |lua, (secs, f, args): (f64, Function, MultiValue)| {
                let thread = lua.create_thread(f)?;
                let at = s.time.get() + secs.max(0.0);
                s.scheduler.borrow_mut().push(Scheduled {
                    thread: thread.clone(),
                    at,
                    wake: Wake::Call(args),
                });
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        native.set(
            "cancel",
            lua.create_function(move |_, t: mlua::Thread| {
                s.scheduler.borrow_mut().cancel(&t);
                Ok(())
            })?,
        )?;
        let s = shared.clone();
        native.set("time", lua.create_function(move |_, ()| Ok(s.time.get()))?)?;

        let prelude: Table = lua.load(PRELUDE).set_name("=prelude").call(native)?;
        lua.set_named_registry_value("sentez.prelude", prelude.clone())?;
        globals::install(&lua, &shared, &prelude)?;
        crate::gameplay::install(&lua, &shared, &prelude)?;
        Ok(Self { lua, shared })
    }

    pub fn mode(&self) -> RunMode {
        self.shared.mode.get()
    }
    pub fn set_mode(&self, mode: RunMode) {
        self.shared.mode.set(mode);
    }
    pub fn input(
        &self,
        kind: &str,
        name: &str,
        phase: &str,
        x: f32,
        y: f32,
        z: f32,
    ) -> mlua::Result<()> {
        self.lua
            .named_registry_value::<Table>("gameplay")?
            .get::<Function>("input")?
            .call((kind, name, phase, x, y, z))
    }
    pub fn cursor(&self) -> mlua::Result<(bool, String)> {
        self.lua
            .named_registry_value::<Table>("gameplay")?
            .get::<Function>("cursor")?
            .call(())
    }
    pub fn viewport(&self, w: f32, h: f32, dx: f32, dy: f32, wheel: f32) -> mlua::Result<()> {
        self.lua
            .named_registry_value::<Table>("gameplay")?
            .get::<Function>("view")?
            .call((w, h, dx, dy, wheel))
    }
    pub fn time(&self) -> f64 {
        self.shared.time.get()
    }
    pub fn log(&self) -> &OutputLog {
        &self.shared.log
    }
    pub fn data_model(&self) -> &Rc<RefCell<DataModel>> {
        &self.shared.dm
    }

    /// Compiles `source` and runs it as a coroutine (so `task.wait` works at top level).
    /// `script` becomes the chunk's `script` global.
    pub fn run_source(
        &self,
        source: &str,
        chunk_name: &str,
        script: Option<InstanceId>,
    ) -> Result<(), String> {
        let func = compile(&self.lua, &self.shared, source, chunk_name, script).map_err(|e| {
            let msg = crate::error_text::roblox_message(&e);
            self.shared.log(LogKind::Error, msg.clone());
            msg
        })?;
        let thread = self.lua.create_thread(func).map_err(|e| e.to_string())?;
        scheduler::resume(&self.lua, &self.shared, thread, ());
        self.pump();
        Ok(())
    }

    /// Starts every enabled Script / LocalScript according to `data/config/script_containers.toml`.
    /// Returns how many were started.
    pub fn run_scripts(&self) -> usize {
        let cfg = container_config();
        let jobs: Vec<(InstanceId, String, String)> = {
            let dm = self.shared.dm.borrow();
            dm.descendants(dm.root())
                .into_iter()
                .filter_map(|id| {
                    let class = dm.class(id)?;
                    let rule = if class == cfg.server.script_class {
                        &cfg.server
                    } else if self.mode() != RunMode::Server && class == cfg.client.script_class {
                        &cfg.client
                    } else {
                        return None;
                    };
                    if dm
                        .property(id, sentez_types::names::Disabled)
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        return None;
                    }
                    let mut cur = dm.parent(id);
                    let mut inside = false;
                    while let Some(p) = cur {
                        if dm
                            .class(p)
                            .is_some_and(|c| rule.containers.iter().any(|r| r == c))
                        {
                            inside = true;
                            break;
                        }
                        cur = dm.parent(p);
                    }
                    if !inside {
                        return None;
                    }
                    let src = dm
                        .property(id, sentez_types::names::Source)
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .unwrap_or_default();
                    Some((id, dm.full_name(id), src))
                })
                .collect()
        };
        let n = jobs.len();
        for (id, name, src) in jobs {
            let _ = self.run_source(&src, &name, Some(id));
        }
        if self.mode() == RunMode::Play {
            crate::gameplay::invoke(&self.lua, &self.shared, "join");
            self.pump();
        }
        n
    }

    /// One frame: RunService signals around the physics step, due tasks, then DOM-event signals.
    pub fn step(&self, dt: f64) {
        let rs = self
            .shared
            .dm
            .borrow()
            .find_service(sentez_types::names::RunService);
        let t = self.shared.time.get();
        let fire = |name: &str, args: Vec<f64>| {
            let Some(rs) = rs else { return };
            if signals::has_listeners(&self.shared, rs, name) {
                let args: MultiValue = args.into_iter().map(Value::Number).collect();
                signals::fire(&self.lua, &self.shared, rs, name, args);
            }
        };
        fire("Stepped", vec![t, dt]);
        fire("PreSimulation", vec![dt]);
        if self.shared.mode.get() != RunMode::Edit {
            physics_step::advance(&self.lua, &self.shared, dt);
        }
        fire("Heartbeat", vec![dt]);
        fire("PostSimulation", vec![dt]);
        if self.mode() != RunMode::Server {
            crate::api::render_step::run(&self.lua, &self.shared, dt);
            fire("RenderStepped", vec![dt]);
        }
        scheduler::step(&self.lua, &self.shared, dt);
        self.pump();
    }

    /// Delivers pending DOM changes to script signals.
    pub fn pump(&self) {
        signals::pump_dom_events(&self.lua, &self.shared);
    }

    /// Drops every pending task and connection. Call when Play stops.
    pub fn shutdown(&self) {
        crate::gameplay::invoke(&self.lua, &self.shared, "leave");
        self.shared.scheduler.borrow_mut().clear();
        self.shared.render_steps.borrow_mut().clear();
        self.shared.signals.borrow_mut().clear();
        self.shared.modules.borrow_mut().clear();
    }

    /// `(class, member)` pairs with an implementation, Rust or Luau.
    pub fn implemented_members() -> HashSet<(String, String)> {
        let mut out: HashSet<(String, String)> = registry()
            .implemented()
            .map(|(c, m)| (c.to_owned(), m.to_owned()))
            .collect();
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        if let Ok(rt) = LuauRuntime::new(dm, OutputLog::default(), RunMode::Edit) {
            if let Ok(prelude) = rt.lua.named_registry_value::<Table>("sentez.prelude") {
                if let Ok(methods) = prelude.get::<Table>("methods") {
                    for pair in methods.pairs::<String, Table>().flatten() {
                        for m in pair.1.pairs::<String, Value>().flatten() {
                            out.insert((pair.0.clone(), m.0));
                        }
                    }
                }
            }
        }
        out
    }
}

impl Drop for LuauRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn compile(
    lua: &Lua,
    shared: &Rc<Shared>,
    source: &str,
    name: &str,
    script: Option<InstanceId>,
) -> mlua::Result<Function> {
    let env = lua.create_table()?;
    if let Some(id) = script {
        env.set("script", crate::instance::instance_to_lua(lua, shared, id)?)?;
    }
    let meta = lua.create_table()?;
    meta.set("__index", lua.globals())?;
    env.set_metatable(Some(meta));
    lua.load(source)
        .set_name(format!("={name}"))
        .set_environment(env)
        .into_function()
}

/// `require(module)`: runs the module once and caches its return value.
pub fn run_module(lua: &Lua, shared: &Rc<Shared>, id: InstanceId) -> mlua::Result<Value> {
    if let Some(v) = shared.modules.borrow().get(&id) {
        return Ok(v.clone());
    }
    let (is_module, name, src) = {
        let dm = shared.dm.borrow();
        let src = match dm.property(id, sentez_types::names::Source) {
            Some(Variant::String(s)) => s,
            _ => String::new(),
        };
        (
            dm.is_a(id, sentez_types::names::ModuleScript),
            dm.full_name(id),
            src,
        )
    };
    if !is_module {
        return Err(mlua::Error::runtime(
            "Attempted to call require with invalid argument(s).",
        ));
    }
    let f = compile(lua, shared, &src, &name, Some(id))?;
    let v: Value = f.call(())?;
    if matches!(v, Value::Nil) {
        return Err(mlua::Error::runtime(format!(
            "Module code did not return exactly one value ({name})"
        )));
    }
    shared.modules.borrow_mut().insert(id, v.clone());
    Ok(v)
}
