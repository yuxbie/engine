//! `BindableEvent`: the in-process event object. `.Event` is a reflected signal; `Fire` emits it.

use super::{ret, Registry};
use crate::instance::InstanceRef;
use crate::signals;
use mlua::{Lua, MultiValue};

fn fire(lua: &Lua, this: &InstanceRef, args: MultiValue) -> mlua::Result<MultiValue> {
    signals::fire(lua, &this.shared, this.id, "Event", args);
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::BindableEvent,
        sentez_types::names::Fire,
        fire,
    );
}
