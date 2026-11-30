//! Live state the menus and ribbon reflect: enabled, checked, active.

use crate::dock;
use crate::session::Tool;
use crate::state::StudioState;

impl StudioState {
    pub fn enabled(&self, action: &str) -> bool {
        let s = &self.core.session;
        match action {
            "undo" => s.history.can_undo() && !s.is_playing(),
            "redo" => s.history.can_redo() && !s.is_playing(),
            "test" | "test_here" | "run" => !s.is_playing(),
            "stop" => s.is_playing(),
            _ => true,
        }
    }

    pub fn checked(&self, action: &str) -> Option<bool> {
        action
            .strip_prefix("panel_")
            .map(|key| dock::is_open(&self.dock, key))
    }

    /// `tool:Move` / `panel:explorer` keys used by `active` in `data/ui/ribbon.toml`.
    pub fn active(&self, key: &str) -> bool {
        match key.split_once(':') {
            Some(("tool", name)) => match self.core.session.tool {
                Tool::Select => name == "Select",
                Tool::Move => name == "Move",
            },
            Some(("panel", panel)) => dock::is_open(&self.dock, panel),
            _ => false,
        }
    }
}
