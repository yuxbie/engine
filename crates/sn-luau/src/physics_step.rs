//! Advances the physics world and delivers `Touched` / `TouchEnded`.

use crate::instance::instance_to_lua;
use crate::shared::Shared;
use crate::signals;
use mlua::{Lua, MultiValue};
use std::rc::Rc;

pub fn advance(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    let events = {
        let mut dm = shared.dm.borrow_mut();
        shared.physics.borrow_mut().step(&mut dm, dt)
    };
    for e in events {
        let signal = if e.began { "Touched" } else { "TouchEnded" };
        for (owner, other) in [(e.a, e.b), (e.b, e.a)] {
            if !signals::has_listeners(shared, owner, signal) {
                continue;
            }
            if let Ok(v) = instance_to_lua(lua, shared, other) {
                signals::fire(lua, shared, owner, signal, MultiValue::from_iter([v]));
            }
        }
    }
}
