//! Dockable panels. Add one: a file here with a `show` function, a field in `Panels`, an arm in
//! `show`, and a `[[panel]]` entry in `data/config/layout.toml`.

mod assets;
mod explorer;
mod output;
pub(crate) mod properties;

pub use explorer::Explorer;
use output::Output;
use properties::Properties;

use crate::config;
use crate::session::EditorSession;

#[derive(Default)]
pub struct Panels {
    pub explorer: Explorer,
    properties: Properties,
    output: Output,
    assets: assets::Assets,
}

#[cfg(test)]
pub fn is_known(id: &str) -> bool {
    matches!(id, "assets" | "explorer" | "properties" | "output")
}

impl Panels {
    pub fn import(&mut self, s: &mut EditorSession) {
        self.assets.import_file(s);
    }
    pub fn show(&mut self, id: &str, ui: &mut egui::Ui, s: &mut EditorSession) {
        match id {
            "explorer" => self.explorer.show(ui, s),
            "properties" => self.properties.show(ui, s),
            "assets" => self.assets.show(ui, s),
            "output" => self.output.show(ui, s),
            other => {
                ui.weak(format!("Unknown panel: {other}"));
            }
        }
    }

    pub fn title(&self, id: &str, s: &EditorSession) -> String {
        if id == "properties" {
            return self.properties.title(s);
        }
        config::layout()
            .iter()
            .find(|p| p.id == id)
            .map_or_else(|| id.to_owned(), |p| p.title.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_panel_has_an_implementation() {
        for p in config::layout() {
            assert!(is_known(&p.id), "layout panel {} has no code", p.id);
        }
    }
}
