use crate::actions::handle_shortcuts;
use crate::chrome;
use crate::config;
use crate::dialogs::Dialog;
use crate::dock::{self, DockTab, Viewer};
use crate::panels::Panels;
use crate::session::EditorSession;
use crate::ui::{dock_style, rgb};
use crate::ui_state::UiState;
use crate::viewport::Viewport;
use egui::{CentralPanel, Frame, Margin, TopBottomPanel};
use egui_dock::{DockArea, DockState};
use std::path::PathBuf;

pub struct StudioApp {
    pub(crate) session: EditorSession,
    pub(crate) panels: Panels,
    viewport: Viewport,
    pub(crate) dock: DockState<DockTab>,
    pub(crate) ui_state: UiState,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) quit: bool,
    /// Stops the Play clock (headless screenshots).
    pub(crate) frozen: bool,
}

impl StudioApp {
    pub fn new(open: Option<PathBuf>) -> Self {
        let mut session = EditorSession::new();
        if let Some(p) = open {
            session.open(p);
        }
        session.info("Sentez Engine Studio ready");
        Self {
            session,
            panels: Panels::default(),
            viewport: Viewport::default(),
            dock: dock::default_state(),
            ui_state: UiState::default(),
            dialog: None,
            quit: false,
            frozen: false,
        }
    }

    /// One editor frame: chrome, docked panels, dialogs, then the actions they requested.
    pub fn ui(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt) as f64;
        if !self.frozen {
            self.session.tick(dt);
        }
        self.session.prune();
        if self.session.is_playing() {
            ctx.request_repaint();
        }
        dock::sync_scripts(&mut self.dock, &self.session.open_scripts);
        let mut triggered: Vec<String> = Vec::new();
        let actions = self.action_context();
        triggered.extend(handle_shortcuts(ctx, &actions));
        let state = |id: &str| actions.state(id);
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let margin = |v: [f32; 2]| Margin::symmetric(v[0], v[1]);
        let title = self.session.title();

        TopBottomPanel::top("menu")
            .frame(
                Frame::none()
                    .fill(rgb(c.menu_bar))
                    .inner_margin(margin(m.menu_margin)),
            )
            .show(ctx, |ui| {
                triggered.extend(chrome::menu_bar(ui, &state, &title))
            });
        TopBottomPanel::top("top_row")
            .frame(
                Frame::none()
                    .fill(rgb(c.panel))
                    .inner_margin(margin(m.top_row_margin)),
            )
            .show(ctx, |ui| {
                triggered.extend(chrome::top_row(ui, &mut self.ui_state, &state))
            });
        TopBottomPanel::top("ribbon")
            .frame(
                Frame::none()
                    .fill(rgb(c.panel))
                    .inner_margin(margin(m.ribbon_margin)),
            )
            .show(ctx, |ui| {
                let mut controls = chrome::RibbonControls {
                    pivot: &mut self.session.pivot,
                    snap: &mut self.session.snap,
                };
                triggered.extend(chrome::ribbon(ui, self.ui_state.tab, &state, &mut controls))
            });

        CentralPanel::default()
            .frame(Frame::none().fill(rgb(c.bg)))
            .show(ctx, |ui| {
                let style = dock_style(ui.style());
                let mut viewer = Viewer {
                    session: &mut self.session,
                    panels: &mut self.panels,
                    viewport: &mut self.viewport,
                };
                DockArea::new(&mut self.dock)
                    .style(style)
                    .show_close_buttons(true)
                    .show_inside(ui, &mut viewer);
            });

        self.dialogs(ctx);
        for id in triggered {
            self.run_action(&id);
        }
        if self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}
