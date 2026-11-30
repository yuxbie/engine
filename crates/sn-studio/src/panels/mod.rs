//! Dockable panels. Add one: implement `Panel`, register it in `registry`, and list its key in
//! `data/ui/layout.toml` (the `panel_<key>` action then toggles it from the menus and ribbon).

mod explorer;
mod output;
mod properties;
pub mod rows;
mod viewport_panel;

use crate::session::EditorSession;
use std::collections::BTreeMap;

pub trait Panel {
    fn ui(&mut self, ui: &mut egui::Ui, session: &mut EditorSession);

    fn title(&self, _session: &EditorSession, default: &str) -> String {
        default.to_owned()
    }
}

pub fn registry() -> BTreeMap<String, Box<dyn Panel>> {
    let mut panels: BTreeMap<String, Box<dyn Panel>> = BTreeMap::new();
    panels.insert(
        "viewport".into(),
        Box::new(viewport_panel::ViewportPanel::default()),
    );
    panels.insert("explorer".into(), Box::new(explorer::Explorer::default()));
    panels.insert(
        "properties".into(),
        Box::new(properties::Properties::default()),
    );
    panels.insert("output".into(), Box::new(output::Output));
    panels
}
