//! Action ids from `data/ui/*.toml` and what they do. `run_action` returns false for an id nothing
//! handles; a test keeps every non-`planned` entry of the data files handled.

mod export;
mod query;
pub mod shortcut;

use crate::dialogs::{Dialog, DialogKind};
use crate::dock;
use crate::session::Tool;
use crate::state::StudioState;

const ZOOM_STEP: f32 = 1.1;
const DEFAULT_SAVE_NAME: &str = "MyGame.snplace";

impl StudioState {
    pub fn run_action(&mut self, id: &str) -> bool {
        if let Some(rest) = id.strip_prefix("insert:") {
            self.core.session.insert(rest);
            return true;
        }
        if let Some(rest) = id.strip_prefix("ribbon_tab:") {
            self.core.ribbon_tab = rest.parse().unwrap_or(0);
            return true;
        }
        if let Some(rest) = id.strip_prefix("run_type:") {
            self.core.run_type = rest.parse().unwrap_or(0);
            return true;
        }
        if let Some(key) = id.strip_prefix("panel_") {
            dock::toggle(&mut self.dock, key);
            return true;
        }
        let s = &mut self.core.session;
        match id {
            "new" | "close_place" => s.new_place(),
            "open" => {
                self.core.dialog = Some(Dialog {
                    kind: DialogKind::Open,
                    path: String::new(),
                })
            }
            "save" => match s.path.clone() {
                Some(p) => s.save_to(p),
                None => {
                    self.core.dialog = Some(Dialog {
                        kind: DialogKind::SaveAs,
                        path: DEFAULT_SAVE_NAME.into(),
                    })
                }
            },
            "save_as" => {
                let path = s
                    .path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| DEFAULT_SAVE_NAME.into());
                self.core.dialog = Some(Dialog {
                    kind: DialogKind::SaveAs,
                    path,
                });
            }
            "export_game" => export::export_game(s),
            "exit" => self.core.quit = true,
            "about" => {
                self.core.dialog = Some(Dialog {
                    kind: DialogKind::About,
                    path: String::new(),
                })
            }
            "undo" => s.undo(),
            "redo" => s.redo(),
            "duplicate" => s.duplicate_selection(),
            "delete" => s.delete_selection(),
            "zoom_in" => self.core.zoom *= ZOOM_STEP,
            "zoom_out" => self.core.zoom /= ZOOM_STEP,
            "reset_layout" => self.dock = dock::build(),
            "test" | "test_here" | "run" => s.play(),
            "stop" => s.stop(),
            "tool_select" => s.tool = Tool::Select,
            "tool_move" => s.tool = Tool::Move,
            _ => return false,
        }
        true
    }
}
