//! egui_dock layout: built from `data/config/layout.toml`, kept in sync with scripts and panel toggles.

mod build;
mod sync;
mod tabs;
mod viewer;

pub use build::default_state;
pub use sync::{panel_open, sync_scripts, toggle_panel};
pub use tabs::DockTab;
pub use viewer::Viewer;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;

    #[test]
    fn default_layout_holds_viewport_and_every_panel() {
        let state = default_state();
        assert!(state.find_tab(&DockTab::Viewport).is_some());
        for p in config::layout() {
            assert!(panel_open(&state, &p.id), "{} missing", p.id);
        }
    }

    #[test]
    fn toggling_a_panel_closes_and_reopens_it() {
        let mut state = default_state();
        toggle_panel(&mut state, "output");
        assert!(!panel_open(&state, "output"));
        toggle_panel(&mut state, "output");
        assert!(panel_open(&state, "output"));
    }
}
