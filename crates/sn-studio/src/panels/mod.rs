//! Dockable panels. Add one: implement `Panel`, push it in `default_panels`.
//! The View menu entry id is `view.<panel id>` (see data/config/ribbon.toml).

mod explorer;
mod output;
mod properties;

use crate::session::EditorSession;

pub trait Panel {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn ui(&mut self, ui: &mut egui::Ui, session: &mut EditorSession);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dock {
    Right,
    Bottom,
}

pub struct PanelEntry {
    pub dock: Dock,
    pub open: bool,
    pub panel: Box<dyn Panel>,
}

pub fn default_panels() -> Vec<PanelEntry> {
    vec![
        PanelEntry {
            dock: Dock::Right,
            open: true,
            panel: Box::new(explorer::Explorer::default()),
        },
        PanelEntry {
            dock: Dock::Right,
            open: true,
            panel: Box::new(properties::Properties::default()),
        },
        PanelEntry {
            dock: Dock::Bottom,
            open: true,
            panel: Box::new(output::Output::default()),
        },
    ]
}
