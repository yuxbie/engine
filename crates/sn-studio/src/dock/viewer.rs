use super::{DockCommand, DockTab};
use crate::config;
use crate::panels::Panels;
use crate::script_editor;
use crate::session::EditorSession;
use crate::viewport::Viewport;
use egui::{Frame, Margin, Ui, WidgetText};

pub struct Viewer<'a> {
    pub session: &'a mut EditorSession,
    pub panels: &'a mut Panels,
    pub viewport: &'a mut Viewport,
    pub commands: &'a mut Vec<DockCommand>,
}

impl egui_dock::TabViewer for Viewer<'_> {
    type Tab = DockTab;

    fn title(&mut self, tab: &mut DockTab) -> WidgetText {
        match tab {
            DockTab::Viewport => self.session.title().into(),
            DockTab::Script(id) => self.session.dm.borrow().name(*id).to_owned().into(),
            DockTab::Panel(id) => self.panels.title(id, self.session).into(),
        }
    }

    fn id(&mut self, tab: &mut DockTab) -> egui::Id {
        egui::Id::new(&*tab)
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut DockTab) {
        match tab {
            DockTab::Viewport => self.viewport.show(ui, self.session),
            DockTab::Script(id) => script_editor::show(ui, self.session, *id),
            DockTab::Panel(id) => {
                let margin = Margin::same(config::theme().metrics.dock_body_margin);
                Frame::none()
                    .inner_margin(margin)
                    .show(ui, |ui| self.panels.show(id, ui, self.session));
            }
        }
    }

    fn context_menu(
        &mut self,
        ui: &mut Ui,
        tab: &mut DockTab,
        surface: egui_dock::SurfaceIndex,
        _node: egui_dock::NodeIndex,
    ) {
        let floating = !surface.is_main();
        if floating {
            if ui.button("Dock").clicked() {
                self.commands.push(DockCommand::Redock(tab.clone()));
                ui.close_menu();
            }
        } else if !matches!(tab, DockTab::Viewport) && ui.button("Float").clicked() {
            self.commands.push(DockCommand::Float(tab.clone()));
            ui.close_menu();
        }
        if !matches!(tab, DockTab::Viewport) && ui.button("Close").clicked() {
            self.on_close(tab);
            self.commands.push(DockCommand::Close(tab.clone()));
            ui.close_menu();
        }
    }

    fn allowed_in_windows(&self, tab: &mut DockTab) -> bool {
        !matches!(tab, DockTab::Viewport)
    }

    fn closeable(&mut self, tab: &mut DockTab) -> bool {
        !matches!(tab, DockTab::Viewport)
    }

    fn on_close(&mut self, tab: &mut DockTab) -> bool {
        if let DockTab::Script(id) = tab {
            self.session.open_scripts.retain(|s| s != id);
        }
        true
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        [false, false]
    }
}
