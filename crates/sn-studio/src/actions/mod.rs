//! Action ids referenced by `data/config/*.toml`, their enabled/checked state and their behaviour.

mod dispatch;
mod export;
mod shortcuts;
mod state;

pub use shortcuts::handle_shortcuts;
pub use state::{ActionContext, ActionState};
