//! Everything the editor window owns. The dock is separate from `Core` so the tab viewer can borrow
//! the session while egui_dock borrows the layout.

use crate::dialogs::Dialog;
use crate::dock::{self, Tab};
use crate::panels::{self, Panel};
use crate::session::EditorSession;
use egui_dock::DockState;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct Core {
    pub session: EditorSession,
    pub panels: BTreeMap<String, Box<dyn Panel>>,
    pub ribbon_tab: usize,
    pub run_type: usize,
    pub dialog: Option<Dialog>,
    pub quit: bool,
    pub zoom: f32,
}

pub struct StudioState {
    pub dock: DockState<Tab>,
    pub core: Core,
}

impl StudioState {
    pub fn new(open: Option<PathBuf>) -> Self {
        let mut session = EditorSession::new();
        if let Some(path) = open {
            session.open(path);
        }
        session.info("Sentez Engine Studio ready");
        let core = Core {
            session,
            panels: panels::registry(),
            ribbon_tab: 0,
            run_type: 0,
            dialog: None,
            quit: false,
            zoom: 1.0,
        };
        StudioState {
            dock: dock::build(),
            core,
        }
    }

    pub fn select_by_name(&mut self, name: &str) -> bool {
        let found = {
            let dm = self.core.session.dm.borrow();
            let mut stack = vec![dm.root()];
            let mut hit = None;
            while let Some(id) = stack.pop() {
                if id != dm.root() && dm.name(id) == name {
                    hit = Some(id);
                    break;
                }
                stack.extend(dm.children(id).iter().rev());
            }
            hit
        };
        if let Some(id) = found {
            self.core.session.select(id, false);
        }
        found.is_some()
    }
}
