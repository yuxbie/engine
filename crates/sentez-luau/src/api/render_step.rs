//! `RunService:BindToRenderStep` / `UnbindFromRenderStep` and their per-frame dispatch.

use super::args::*;
use super::{ret, Registry};
use crate::instance::InstanceRef;
use crate::scheduler;
use crate::shared::Shared;
use mlua::{Lua, MultiValue, Value};
use std::rc::Rc;

type R = mlua::Result<MultiValue>;

fn bind(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "BindToRenderStep")?;
    let priority = number(&args, 1, "BindToRenderStep")? as i32;
    let Some(Value::Function(f)) = args.get(2) else {
        return Err(mlua::Error::runtime(
            "invalid argument #3 to 'BindToRenderStep' (function expected)",
        ));
    };
    let mut steps = this.shared.render_steps.borrow_mut();
    if steps.iter().any(|(n, _, _)| *n == name) {
        return Err(mlua::Error::runtime(format!(
            "{name} is already bound to RenderStep"
        )));
    }
    steps.push((name, priority, f.clone()));
    steps.sort_by_key(|(_, p, _)| *p);
    ret(lua, ())
}

fn unbind(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "UnbindFromRenderStep")?;
    this.shared
        .render_steps
        .borrow_mut()
        .retain(|(n, _, _)| *n != name);
    ret(lua, ())
}

fn step_id(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().steps_taken() as i64)
}

fn always_false(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, false)
}

/// Calls every bound function in priority order, each in its own coroutine.
pub fn run(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    let bound: Vec<_> = shared
        .render_steps
        .borrow()
        .iter()
        .map(|(_, _, f)| f.clone())
        .collect();
    for f in bound {
        if let Ok(t) = lua.create_thread(f) {
            scheduler::resume(lua, shared, t, MultiValue::from_iter([Value::Number(dt)]));
        }
    }
}

pub fn register(r: &mut Registry) {
    r.method(sentez_types::names::RunService, "BindToRenderStep", bind);
    r.method(
        sentez_types::names::RunService,
        "UnbindFromRenderStep",
        unbind,
    );
    r.method(sentez_types::names::RunService, "GetPhysicsStepId", step_id);
    r.method(
        sentez_types::names::RunService,
        "IsResimulating",
        always_false,
    );
    r.method(sentez_types::names::RunService, "IsRunMode", always_false);
    r.method(sentez_types::names::RunService, "IsTeamTest", always_false);
}
