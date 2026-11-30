//! `RunService`. Heartbeat / Stepped / RenderStepped are fired by `LuauRuntime::step`.

use super::{ret, Registry};
use crate::instance::InstanceRef;
use crate::shared::RunMode;
use mlua::{Lua, MultiValue};

type R = mlua::Result<MultiValue>;

fn is_running(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.mode.get() == RunMode::Play)
}
fn is_edit(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.mode.get() == RunMode::Edit)
}
fn is_studio(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, cfg!(feature = "studio"))
}
// Single-process games are both client and server (see docs/ARCHITECTURE.md, "Networking").
fn yes(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, true)
}

pub fn register(r: &mut Registry) {
    r.method("RunService", "IsRunning", is_running);
    r.method("RunService", "IsEdit", is_edit);
    r.method("RunService", "IsStudio", is_studio);
    r.method("RunService", "IsServer", yes);
    r.method("RunService", "IsClient", yes);
}
