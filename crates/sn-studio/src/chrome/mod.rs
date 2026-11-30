//! Window chrome: menu bar, run controls with the ribbon tab strip, and the ribbon itself.
//! Each function only reads state and pushes action ids; `StudioState::run_action` acts on them.

pub mod menu_bar;
pub mod ribbon;
mod ribbon_button;
pub mod top_row;
