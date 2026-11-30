//! The egui_dock layout: tabs, the default arrangement from `data/ui/layout.toml`, and the tab viewer.

mod layout;
mod tab;
mod viewer;

pub use layout::{build, is_open, place, toggle};
pub use tab::Tab;
pub use viewer::Viewer;
