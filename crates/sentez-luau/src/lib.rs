//! Luau scripting layer.
//!
//! Layout (add new engine API in the matching place, never in `runtime.rs`):
//!
//! * `api/`        — engine members implemented in Rust, one file per service/class, each
//!   exposing `register(&mut Registry)`. Reflection decides what *exists*;
//!   the registry decides what is *implemented*.
//! * `luau/`       — engine members implemented in Luau (`prelude.luau`: task library,
//!   WaitForChild, TweenService...). Preferred for anything that yields.
//! * `datatypes/`  — Vector3, CFrame, Color3, UDim2, Enum... as Luau userdata.
//! * `instance.rs` — the `Instance` userdata: reflection-driven `__index` / `__newindex`.
//! * `signals.rs`  — `RBXScriptSignal` / `RBXScriptConnection` and the event hub.
//! * `scheduler.rs`— the `task` scheduler (wait / spawn / delay / defer).

mod api;
mod convert;
mod datatypes;
mod error_text;
mod gameplay;
pub use gameplay::{fork_default, DEFAULTS as GAMEPLAY_DEFAULTS};
mod globals;
mod instance;
mod log;
mod number_format;
mod physics_step;
mod runtime;
mod scheduler;
mod shared;
mod signals;
mod syntax;

pub use api::coverage::{coverage_report, CoverageReport};
pub use log::{LogContext, LogKind, LogLine, OutputLog};
pub use runtime::{LuauRuntime, RunMode};
pub use syntax::{check_syntax, SyntaxIssue};
