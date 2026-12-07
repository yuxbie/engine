//! Native engine API. One file per service or class family.
//!
//! To implement a member from Roblox's API: find (or create) the file for its class, write a
//! `fn(&Lua, &InstanceRef, MultiValue) -> Result<MultiValue>` and register it in that file's
//! `register`. `cargo run -p sentez-cli -- parity` then shows it as implemented.

mod args;
mod bindable;
mod collection;
pub mod coverage;
mod datamodel;
mod http_service;
mod instance_api;
mod instance_extra;
mod model;
mod physics_part;
mod physics_world;
mod pivot;
pub(crate) mod render_step;
mod runservice;

use crate::instance::InstanceRef;
use mlua::{IntoLuaMulti, Lua, MultiValue};
use std::collections::HashMap;
use std::sync::OnceLock;

pub type MethodFn = fn(&Lua, &InstanceRef, MultiValue) -> mlua::Result<MultiValue>;

#[derive(Default)]
pub struct Registry {
    methods: HashMap<&'static str, HashMap<&'static str, MethodFn>>,
}

impl Registry {
    pub fn method(&mut self, class: &'static str, name: &'static str, f: MethodFn) {
        self.methods.entry(class).or_default().insert(name, f);
    }

    /// `chain` is the class followed by its superclasses.
    pub fn lookup(&self, chain: &[String], name: &str) -> Option<MethodFn> {
        chain
            .iter()
            .find_map(|c| self.methods.get(c.as_str())?.get(name).copied())
    }

    pub fn implemented(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        self.methods
            .iter()
            .flat_map(|(c, m)| m.keys().map(move |n| (*c, *n)))
    }
}

pub fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut r = Registry::default();
        instance_api::register(&mut r);
        datamodel::register(&mut r);
        runservice::register(&mut r);
        collection::register(&mut r);
        bindable::register(&mut r);
        physics_world::register(&mut r);
        physics_part::register(&mut r);
        pivot::register(&mut r);
        instance_extra::register(&mut r);
        model::register(&mut r);
        http_service::register(&mut r);
        render_step::register(&mut r);
        r
    })
}

/// Shorthand for handlers: convert a Rust value into the multi-value return.
pub(crate) fn ret<T: IntoLuaMulti>(lua: &Lua, v: T) -> mlua::Result<MultiValue> {
    v.into_lua_multi(lua)
}
