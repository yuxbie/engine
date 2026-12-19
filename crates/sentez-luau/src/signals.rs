//! `RBXScriptSignal` and `RBXScriptConnection`.
//!
//! Signals are identified by `(owner instance, event name)`; any Rust code can fire one with
//! [`fire`]. The DOM pump in `runtime.rs` uses this for ChildAdded, Changed, etc.

use crate::scheduler;
use crate::shared::Shared;
use mlua::{
    Function, Lua, MetaMethod, MultiValue, UserData, UserDataFields, UserDataMethods, Value,
};
use sentez_types::InstanceId;
use std::collections::HashMap;
use std::rc::Rc;

struct Connection {
    id: u64,
    func: Function,
    once: bool,
}

#[derive(Default)]
pub struct SignalHub {
    next_id: u64,
    handlers: HashMap<(InstanceId, String), Vec<Connection>>,
}

impl SignalHub {
    fn connect(&mut self, owner: InstanceId, name: &str, func: Function, once: bool) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.handlers
            .entry((owner, name.to_owned()))
            .or_default()
            .push(Connection { id, func, once });
        id
    }
    fn disconnect(&mut self, id: u64) {
        for list in self.handlers.values_mut() {
            list.retain(|c| c.id != id);
        }
    }
    fn is_connected(&self, id: u64) -> bool {
        self.handlers.values().any(|l| l.iter().any(|c| c.id == id))
    }
    fn has_listeners(&self, owner: InstanceId, name: &str) -> bool {
        self.handlers
            .get(&(owner, name.to_owned()))
            .is_some_and(|l| !l.is_empty())
    }
    /// Snapshot of handlers; `Once` handlers are removed so they cannot fire twice.
    fn take_for_fire(&mut self, owner: InstanceId, name: &str) -> Vec<Function> {
        let Some(list) = self.handlers.get_mut(&(owner, name.to_owned())) else {
            return Vec::new();
        };
        let funcs = list.iter().map(|c| c.func.clone()).collect();
        list.retain(|c| !c.once);
        funcs
    }
    pub fn clear(&mut self) {
        self.handlers.clear();
    }
    pub fn forget_owner(&mut self, owner: InstanceId) {
        self.handlers.retain(|(o, _), _| *o != owner);
    }
}

pub fn has_listeners(shared: &Shared, owner: InstanceId, name: &str) -> bool {
    shared.signals.borrow().has_listeners(owner, name)
}

/// Runs every handler of `(owner, name)` in its own coroutine, like Roblox does.
pub fn fire(lua: &Lua, shared: &Rc<Shared>, owner: InstanceId, name: &str, args: MultiValue) {
    let funcs = shared.signals.borrow_mut().take_for_fire(owner, name);
    for f in funcs {
        match lua.create_thread(f) {
            Ok(t) => scheduler::resume(lua, shared, t, args.clone()),
            Err(e) => shared.log(crate::log::LogKind::Error, e.to_string()),
        }
    }
}

pub struct LSignal {
    pub shared: Rc<Shared>,
    pub owner: InstanceId,
    pub name: String,
}

impl UserData for LSignal {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "RBXScriptSignal");
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        for alias in ["Connect", "ConnectParallel"] {
            methods.add_method(alias, |lua, this, f: Function| connect(lua, this, f, false));
        }
        methods.add_method("Once", |lua, this, f: Function| connect(lua, this, f, true));
        // `Wait` yields, so it lives in Luau; see `luau/prelude.luau` (`signal_wait`).
        methods.add_meta_method(
            MetaMethod::Index,
            |lua, _this, key: String| -> mlua::Result<Value> {
                if key == "Wait" {
                    let prelude: mlua::Table = lua.named_registry_value("sentez.prelude")?;
                    return Ok(Value::Function(prelude.get("signal_wait")?));
                }
                Ok(Value::Nil)
            },
        );
    }
}

fn connect(lua: &Lua, sig: &LSignal, f: Function, once: bool) -> mlua::Result<mlua::AnyUserData> {
    let id = sig
        .shared
        .signals
        .borrow_mut()
        .connect(sig.owner, &sig.name, f, once);
    lua.create_userdata(LConnection {
        shared: sig.shared.clone(),
        id,
    })
}

pub struct LConnection {
    shared: Rc<Shared>,
    id: u64,
}

impl UserData for LConnection {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "RBXScriptConnection");
        fields.add_field_method_get(sentez_types::names::Connected, |_, this| {
            Ok(this.shared.signals.borrow().is_connected(this.id))
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Disconnect", |_, this, ()| {
            this.shared.signals.borrow_mut().disconnect(this.id);
            Ok(())
        });
    }
}

/// Translates queued `DomEvent`s into script-visible signals. Loops because handlers may
/// themselves change the tree; the cap protects against runaway feedback.
pub fn pump_dom_events(lua: &Lua, shared: &Rc<Shared>) {
    use crate::instance::instance_to_lua;
    use sentez_dom::DomEvent;

    for _ in 0..64 {
        let events = shared.dm.borrow_mut().drain_events();
        if events.is_empty() {
            return;
        }
        let inst = |id: InstanceId| instance_to_lua(lua, shared, id);
        let one = |v: Value| MultiValue::from_iter([v]);
        for ev in events {
            let _ = (|| -> mlua::Result<()> {
                match ev {
                    DomEvent::ChildAdded { parent, child } => {
                        if has_listeners(shared, parent, "ChildAdded") {
                            fire(lua, shared, parent, "ChildAdded", one(inst(child)?));
                        }
                        let mut cur = Some(parent);
                        while let Some(a) = cur {
                            if has_listeners(shared, a, "DescendantAdded") {
                                fire(lua, shared, a, "DescendantAdded", one(inst(child)?));
                            }
                            cur = shared.dm.borrow().parent(a);
                        }
                    }
                    DomEvent::ChildRemoved { parent, child } => {
                        if has_listeners(shared, parent, "ChildRemoved") {
                            fire(lua, shared, parent, "ChildRemoved", one(inst(child)?));
                        }
                        let mut cur = Some(parent);
                        while let Some(a) = cur {
                            if has_listeners(shared, a, "DescendantRemoving") {
                                fire(lua, shared, a, "DescendantRemoving", one(inst(child)?));
                            }
                            cur = shared.dm.borrow().parent(a);
                        }
                    }
                    DomEvent::AncestryChanged { id, new_parent } => {
                        if has_listeners(shared, id, "AncestryChanged") {
                            let p = match new_parent {
                                Some(p) => inst(p)?,
                                None => Value::Nil,
                            };
                            fire(
                                lua,
                                shared,
                                id,
                                "AncestryChanged",
                                MultiValue::from_iter([inst(id)?, p]),
                            );
                        }
                    }
                    DomEvent::PropertyChanged { id, name } => {
                        if has_listeners(shared, id, "Changed") {
                            fire(
                                lua,
                                shared,
                                id,
                                "Changed",
                                one(Value::String(lua.create_string(&name)?)),
                            );
                        }
                        let key = format!("PropertyChanged:{name}");
                        if has_listeners(shared, id, &key) {
                            fire(lua, shared, id, &key, MultiValue::new());
                        }
                    }
                    DomEvent::AttributeChanged { id, name } => {
                        if has_listeners(shared, id, "AttributeChanged") {
                            fire(
                                lua,
                                shared,
                                id,
                                "AttributeChanged",
                                one(Value::String(lua.create_string(&name)?)),
                            );
                        }
                        let key = format!("AttributeChanged:{name}");
                        if has_listeners(shared, id, &key) {
                            fire(lua, shared, id, &key, MultiValue::new());
                        }
                    }
                    DomEvent::Destroying { id } => {
                        if has_listeners(shared, id, "Destroying") {
                            fire(lua, shared, id, "Destroying", MultiValue::new());
                        }
                        shared.signals.borrow_mut().forget_owner(id);
                    }
                }
                Ok(())
            })();
        }
    }
}
