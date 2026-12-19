//! The DataModel — Roblox's `game` — as a plain Rust data structure.
//!
//! It knows nothing about Luau, rendering or the editor. Everything that wants to react to
//! a change reads [`DomEvent`]s from [`DataModel::drain_events`]; everything that wants an
//! undoable change goes through [`DataModel::begin_recording`] / [`History`].

mod coerce;
mod datamodel;
mod error;
mod event;
mod history;
mod instance;
mod services;
pub mod starters;
mod virtual_props;

pub use datamodel::DataModel;
pub use error::DomError;
pub use event::DomEvent;
pub use history::{History, Op};
pub use instance::Instance;
