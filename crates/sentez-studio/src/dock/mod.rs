//! egui_dock layout: built from `data/config/layout.toml`, kept in sync with scripts and panel toggles,
//! persisted per user, with floating windows and re-docking.

mod build;
mod commands;
pub mod documents;
pub mod persist;
mod saver;
mod sync;
mod tabs;
mod viewer;

pub use build::default_state;
pub use commands::{apply as apply_command, constrain, DockCommand};
pub use saver::LayoutSaver;
pub use sync::{panel_open, sync_scripts, toggle_panel};
pub use tabs::DockTab;
pub use viewer::Viewer;

#[cfg(test)]
mod tests;
