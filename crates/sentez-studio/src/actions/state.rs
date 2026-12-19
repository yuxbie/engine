use crate::config;
use crate::session::Tool;
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub struct ActionState {
    pub enabled: bool,
    pub checked: bool,
}

/// Owned snapshot of what menus and ribbon need to know, so drawing never borrows the app.
pub struct ActionContext {
    pub can_undo: bool,
    pub can_redo: bool,
    pub playing: bool,
    pub has_selection: bool,
    pub has_clipboard: bool,
    pub stats_shown: bool,
    pub tool: Tool,
    pub open_panels: HashSet<String>,
}

impl ActionContext {
    pub fn state(&self, id: &str) -> ActionState {
        let on = |enabled: bool| ActionState {
            enabled,
            checked: false,
        };
        match id {
            "edit.anchor_tool" | "edit.lock_tool" | "edit.format" | "edit.all" | "file.import" => {
                on(!self.playing)
            }
            cmd if cmd.starts_with("model.") => on(self.has_selection && !self.playing),
            "edit.undo" => on(self.can_undo && !self.playing),
            "edit.redo" => on(self.can_redo && !self.playing),
            "test.play" | "test.run" | "file.save" | "file.save_as" | "file.export"
            | "file.as_project" => on(!self.playing),
            "test.pause" => on(self.playing),
            "test.stop" => on(self.playing),
            "edit.duplicate" | "edit.delete" | "edit.anchor" | "edit.lock" | "edit.cut"
            | "edit.copy" | "edit.group" | "edit.group_folder" | "edit.ungroup" => {
                on(self.has_selection && !self.playing)
            }
            "window.command_bar" => ActionState {
                enabled: true,
                checked: self.open_panels.contains("command_bar"),
            },
            "view.stats" => ActionState {
                enabled: true,
                checked: self.stats_shown,
            },
            "edit.paste" | "edit.paste_into" => on(self.has_clipboard && !self.playing),
            "tool.select" | "tool.move" | "tool.scale" | "tool.rotate" | "tool.transform" => {
                ActionState {
                    enabled: true,
                    checked: Tool::from_action(id) == Some(self.tool),
                }
            }
            other => {
                let panel = other
                    .strip_prefix("window.")
                    .filter(|p| config::layout().iter().any(|l| l.id == *p));
                ActionState {
                    enabled: true,
                    checked: panel.is_some_and(|p| self.open_panels.contains(p)),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(playing: bool) -> ActionContext {
        ActionContext {
            can_undo: false,
            can_redo: false,
            playing,
            has_selection: false,
            has_clipboard: false,
            stats_shown: false,
            tool: Tool::Select,
            open_panels: ["explorer".to_owned()].into(),
        }
    }

    #[test]
    fn play_and_stop_follow_the_session() {
        assert!(context(false).state("test.play").enabled);
        assert!(!context(false).state("test.stop").enabled);
        assert!(context(true).state("test.stop").enabled);
    }

    #[test]
    fn panel_actions_are_checked_when_open() {
        assert!(context(false).state("window.explorer").checked);
        assert!(!context(false).state("window.output").checked);
        assert!(!context(false).state("edit.undo").enabled);
    }

    #[test]
    fn active_tool_is_checked() {
        assert!(context(false).state("tool.select").checked);
        assert!(!context(false).state("tool.move").checked);
    }
}
