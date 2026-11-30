use super::Tab;
use crate::config::layout;
use crate::script_editor;
use crate::state::Core;
use egui_dock::TabViewer;

const VIEWPORT_KEY: &str = "viewport";

pub struct Viewer<'a> {
    pub core: &'a mut Core,
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        match tab {
            Tab::Script(id) => self.core.session.dm.borrow().name(*id).to_owned().into(),
            Tab::Panel(key) if key == VIEWPORT_KEY => self.core.session.title().into(),
            Tab::Panel(key) => {
                let default = layout()
                    .panel
                    .iter()
                    .find(|p| p.key == *key)
                    .map(|p| p.title.as_str())
                    .unwrap_or(key);
                match self.core.panels.get(key) {
                    Some(panel) => panel.title(&self.core.session, default).into(),
                    None => default.into(),
                }
            }
        }
    }

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        match tab {
            Tab::Panel(key) => egui::Id::new(("panel", key.as_str())),
            Tab::Script(id) => egui::Id::new(("script", *id)),
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        match tab {
            Tab::Script(id) => script_editor::show(ui, &mut self.core.session, *id),
            Tab::Panel(key) => {
                if let Some(panel) = self.core.panels.get_mut(key) {
                    panel.ui(ui, &mut self.core.session);
                }
            }
        }
    }

    fn closeable(&mut self, tab: &mut Tab) -> bool {
        !matches!(tab, Tab::Panel(key) if key == VIEWPORT_KEY)
    }

    fn on_close(&mut self, tab: &mut Tab) -> bool {
        if let Tab::Script(id) = tab {
            self.core.session.open_scripts.retain(|s| s != id);
        }
        true
    }

    fn scroll_bars(&self, _tab: &Tab) -> [bool; 2] {
        [false, false]
    }
}
