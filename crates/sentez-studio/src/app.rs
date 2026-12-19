use crate::actions::handle_shortcuts;
use crate::chrome;
use crate::config;
use crate::dialogs::Dialog;
use crate::dock::{self, DockCommand, DockTab, LayoutSaver, Viewer};
use crate::panels::Panels;
use crate::session::EditorSession;
use crate::settings::RenderSettings;
use crate::ui::widgets::{status_bar, StatusBarState};
use crate::ui::{dock_style, rgb};
use crate::ui_state::UiState;
use crate::viewport::Viewport;
use egui::{CentralPanel, Frame, Margin, TopBottomPanel};
use egui_dock::{DockArea, DockState};
use std::path::PathBuf;

pub struct StudioApp {
    pub(crate) commands: crate::command_bar::CommandBar,
    pub(crate) bindings: crate::shortcuts::Editor,
    pub(crate) picker: crate::template_picker::Picker,
    pub(crate) prefs: crate::studio_settings::Preferences,
    pub(crate) session: EditorSession,
    pub(crate) panels: Panels,
    pub(crate) viewport: Viewport,
    pub(crate) dock: DockState<DockTab>,
    pub(crate) layout_saver: LayoutSaver,
    caption: String,
    persist_layout: bool,
    pub(crate) ui_state: UiState,
    pub(crate) dialog: Option<Dialog>,
    /// Settings being edited (open dialog) and the last applied copy.
    pub(crate) settings: Option<RenderSettings>,
    pub(crate) applied_settings: RenderSettings,
    pub(crate) pending_action: Option<String>,
    pub(crate) appearance: Option<String>,
    pub(crate) quit: bool,
    /// Stops the Play clock (headless screenshots).
    pub(crate) frozen: bool,
    fps_limit: Option<std::time::Duration>,
    last_frame: Option<std::time::Instant>,
}

impl StudioApp {
    pub fn launch(open: Option<PathBuf>) -> Self {
        let mut app = Self::from_session(crate::template_picker::empty(), None);
        app.picker.home = true;
        if let Some(p) = open {
            app.picker.load(&mut app.session, p);
        }
        app
    }
    pub fn new(open: Option<PathBuf>) -> Self {
        Self::from_session(EditorSession::new(), open)
    }
    fn from_session(mut session: EditorSession, open: Option<PathBuf>) -> Self {
        if let Some(p) = open {
            session.open(p);
        }
        session.info("Sentez Engine Studio ready");
        let prefs = crate::studio_settings::Preferences::load();
        prefs.apply(&mut session);
        let mut viewport = Viewport::default();
        viewport.perf.show = prefs.stats;
        let mut commands = crate::command_bar::CommandBar::default();
        commands.open = prefs.commands;
        Self {
            commands,
            prefs,
            picker: Default::default(),
            bindings: crate::shortcuts::Editor::load(),
            session,
            panels: Panels::default(),
            viewport,
            dock: dock::default_state(),
            layout_saver: LayoutSaver::default(),
            caption: String::new(),
            persist_layout: false,
            ui_state: UiState::default(),
            dialog: None,
            settings: None,
            applied_settings: RenderSettings::load(),
            pending_action: None,
            appearance: None,
            quit: false,
            frozen: false,
            fps_limit: crate::settings::RenderSettings::load().frame_interval(),
            last_frame: None,
        }
    }

    /// Switches the viewport from the CPU reference renderer to the wgpu one.
    pub fn attach_gpu(&mut self, state: egui_wgpu::RenderState) {
        self.viewport.attach_gpu(state);
        if let Some(a) = &self.viewport.perf.adapter {
            self.session
                .info(format!("Graphics adapter: {}", a.summary()));
            if let Some(w) = a.warning() {
                self.session.log.push(sentez_luau::LogKind::Warning, w, 0.0);
            }
        }
    }

    /// Restores the saved layout and keeps writing changes back; used by the real window only.
    pub fn with_persistent_layout(mut self) -> Self {
        if let Some(state) = dock::documents::load(&mut self.session) {
            self.dock = state;
        }
        self.layout_saver.remember(&self.dock, &self.session);
        self.persist_layout = true;
        self
    }

    /// One editor frame: chrome, docked panels, dialogs, then the actions they requested.
    pub fn ui(&mut self, ctx: &egui::Context) {
        if self.picker.home {
            self.picker.show(ctx, &mut self.session);
            return;
        }
        if let Some(cmd) = self.pending_action.take() {
            match cmd.as_str() {
                "view.full" => ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                    !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)),
                )),
                "file.import" => self.panels.import(&mut self.session),
                "file.obj" | "file.gltf" => {
                    crate::actions::geometry::save(&self.session, &cmd[5..])
                }
                _ => (),
            }
        }
        crate::actions::model::appearance(ctx, &mut self.session, &mut self.appearance);
        let frame_started = std::time::Instant::now();
        let since_last = self
            .last_frame
            .replace(frame_started)
            .map(|t| frame_started.duration_since(t).as_secs_f32());
        let dt = ctx.input(|i| i.stable_dt) as f64;
        if !self.frozen {
            let stepped = std::time::Instant::now();
            self.session.tick(dt);
            if self.session.is_playing() {
                self.viewport
                    .perf
                    .step
                    .push(stepped.elapsed().as_secs_f32() * 1000.0);
            }
        }
        self.session.prune();
        dock::sync_scripts(&mut self.dock, &self.session.open_scripts);
        let modal = self.dialog.is_some()
            || self.settings.is_some()
            || self.picker.open
            || self.bindings.is_open();
        if modal
            && !ctx.memory(|m| m.any_popup_open())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            if self.picker.open {
                self.picker.open = false;
            } else if self.bindings.is_open() {
                self.bindings.cancel();
            } else if self.settings.is_some() {
                self.settings = None;
            } else {
                self.dialog = None;
            }
        }
        dock::documents::navigate(ctx, &mut self.dock, &mut self.session, !modal);
        // Idle costs nothing: Play, the Stats overlay and live pointers ask for repaints; a still
        // frame renders once and then waits for input.
        if self.session.is_playing() {
            if let Some(limit) = self.fps_limit {
                ctx.request_repaint_after(limit);
            } else {
                ctx.request_repaint();
            }
            if self.session.tab == crate::session::Tab::Viewport {
                if let Some(gpu) = self.viewport.gpu_mut() {
                    gpu.invalidate();
                }
            }
        }

        let mut triggered: Vec<String> = Vec::new();
        let mut dock_commands: Vec<DockCommand> = Vec::new();
        let actions = self.action_context();
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("shortcut_labels"), self.bindings.keys.clone())
        });
        if !modal {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F9)) {
                self.viewport.graph.show ^= true;
            }
            triggered.extend(handle_shortcuts(ctx, &actions, &self.bindings.keys));
        }
        let state = |id: &str| actions.state(id);
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let margin = |v: [f32; 2]| Margin::symmetric(v[0], v[1]);
        let title = self.session.title();
        if self.persist_layout {
            let caption = format!("{title} — {}", crate::WINDOW_TITLE);
            if self.caption != caption {
                self.caption.clone_from(&caption);
                ctx.send_viewport_cmd(egui::ViewportCommand::Title(caption));
            }
        }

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

        TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::none()
                    .fill(rgb(c.menu_bar))
                    .inner_margin(margin(m.menu_margin)),
            )
            .show(ctx, |ui| {
                let tool = format!("{:?}", self.session.tool);
                let snap = if self.session.snap.move_on {
                    format!(
                        "{} st / {}°",
                        self.session.snap.move_step, self.session.snap.rotate_step
                    )
                } else {
                    "Off".to_owned()
                };
                status_bar(
                    ui,
                    &StatusBarState {
                        mode: if self.session.is_playing() {
                            "Play"
                        } else {
                            "Edit"
                        },
                        tool: &tool,
                        selection: self.session.selection.len(),
                        snap: &snap,
                        pivot: self.session.pivot.label(),
                        parts: (self.session.tab == crate::session::Tab::Viewport)
                            .then_some(self.viewport.perf.parts),
                        eye: self.viewport.camera.eye.to_array(),
                    },
                );
            });

        self.commands.show(ctx, &mut self.session);
        dock::constrain(&mut self.dock, ctx.screen_rect());
        CentralPanel::default()
            .frame(Frame::none().fill(rgb(c.bg)))
            .show(ctx, |ui| {
                let style = dock_style(ui.style());
                let mut viewer = Viewer {
                    session: &mut self.session,
                    panels: &mut self.panels,
                    viewport: &mut self.viewport,
                    commands: &mut dock_commands,
                };
                DockArea::new(&mut self.dock)
                    .style(style)
                    .show_close_buttons(true)
                    .show_tab_name_on_hover(true)
                    .show_window_close_buttons(true)
                    .show_window_collapse_buttons(true)
                    .window_bounds(ui.ctx().screen_rect())
                    .show_inside(ui, &mut viewer);
                dock::documents::menu(ui, &self.dock, &mut self.session);
            });
        let screen = ctx.screen_rect();
        for command in dock_commands {
            dock::apply_command(&mut self.dock, command, screen);
        }
        if self.persist_layout {
            self.layout_saver.tick(ctx, &self.dock, &self.session);
        }

        if std::mem::take(&mut self.session.request_save_model) {
            self.dialog = Some(Dialog::save_model());
        }
        self.dialogs(ctx);
        self.settings_dialog(ctx);
        self.bindings.show(ctx);
        self.picker.show(ctx, &mut self.session);
        for id in triggered {
            self.run_action(&id);
        }
        if self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(dt) = since_last {
            self.viewport.graph.sample(dt * 1000.);
        }
        let perf = &mut self.viewport.perf;
        perf.ui.push(frame_started.elapsed().as_secs_f32() * 1000.0);
        if let Some(gap) = since_last.filter(|g| *g < 0.25) {
            perf.frame.push(gap * 1000.0);
        }
        if perf.show {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.viewport.controls.seen = false;
        self.ui(ctx);
        if !self.viewport.controls.seen {
            self.viewport.controls.release(ctx);
        }
    }
}
