//! Rigid-body physics over a `DataModel`, built on rapier3d.
//!
//! `PhysicsWorld::step` mirrors the Workspace into rapier, advances it in fixed steps and writes
//! `CFrame` / velocities back. Queries (`raycast`, `blockcast`, `parts_in_box`, ...) live in
//! `queries.rs`; welds and constraints in `joints.rs`; collision groups in `groups.rs`.
//! Tuning and material tables are data: `data/config/physics.toml`.

pub mod config;
mod convert;
mod events;
mod groups;
mod hooks;
mod joints;
mod massless;
mod part_state;
mod queries;
mod shapes;
mod world;

pub use events::TouchEvent;
pub use groups::CollisionGroups;
pub use queries::{default_params, OverlapMode, QueryParams, RayHit};
pub use world::PhysicsWorld;
