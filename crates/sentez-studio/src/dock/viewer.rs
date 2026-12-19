use super::{DockCommand, DockTab};
use crate::config;
use crate::panels::Panels;
use crate::script_editor;
use crate::session::EditorSession;
use crate::ui::widgets::{dock_tab_context, DockTabAction};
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
        let m = &config::theme().metrics;
        match tab {
            DockTab::Viewport => format!("{} {}", m.place_icon, self.session.title()).into(),
            DockTab::Script(id) => {
                let changed = self
                    .session
                    .documents
                    .baseline
                    .get(id)
                    .is_some_and(|b| *b != script_editor::source_of(self.session, *id));
                format!(
                    "{} {} {}",
                    m.script_icon,
                    self.session.dm.borrow().name(*id),
                    if changed { &m.modified_icon } else { "" }
                )
                .into()
            }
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
        let closeable = !matches!(tab, DockTab::Viewport);
        match dock_tab_context(ui, !surface.is_main(), closeable) {
            Some(DockTabAction::Dock) => self.commands.push(DockCommand::Redock(tab.clone())),
            Some(DockTabAction::Float) => self.commands.push(DockCommand::Float(tab.clone())),
            Some(DockTabAction::Close) => {
                self.on_close(tab);
                self.commands.push(DockCommand::Close(tab.clone()));
            }
            None => {}
        }
    }

    fn add_popup(
        &mut self,
        ui: &mut Ui,
        _surface: egui_dock::SurfaceIndex,
        _node: egui_dock::NodeIndex,
    ) {
        use crate::session::Tab;
        for target in std::iter::once(Tab::Viewport)
            .chain(self.session.open_scripts.iter().copied().map(Tab::Script))
        {
            let name = match target {
                Tab::Viewport => self.session.title(),
                Tab::Script(id) => self.session.dm.borrow().name(id).to_owned(),
            };
            if ui
                .selectable_label(target == self.session.tab, name)
                .clicked()
            {
                self.session.documents.focus = Some(target);
                ui.close_menu();
            }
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
