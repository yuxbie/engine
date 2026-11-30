use crate::actions::parse_shortcut;
use crate::config::{self, MenuItem};
use crate::panels::{default_panels, Dock, PanelEntry};
use crate::script_editor;
use crate::session::{EditorSession, Tab, Tool};
use crate::viewport::Viewport;
use egui::{Color32, RichText};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
enum DialogKind {
    Open,
    SaveAs,
    About,
}

struct Dialog {
    kind: DialogKind,
    path: String,
}

pub struct StudioApp {
    session: EditorSession,
    panels: Vec<PanelEntry>,
    viewport: Viewport,
    dialog: Option<Dialog>,
    quit: bool,
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn apply_theme(ctx: &egui::Context) {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let mut v = egui::Visuals::dark();
    v.panel_fill = rgb(c.panel);
    v.window_fill = rgb(c.window);
    v.extreme_bg_color = rgb(c.window);
    v.faint_bg_color = rgb(c.header);
    v.override_text_color = Some(rgb(c.text));
    v.selection.bg_fill = rgb(c.selection);
    v.hyperlink_color = rgb(c.accent);
    v.widgets.inactive.bg_fill = rgb(c.widget);
    v.widgets.inactive.weak_bg_fill = rgb(c.widget);
    v.widgets.hovered.bg_fill = rgb(c.widget_hover);
    v.widgets.hovered.weak_bg_fill = rgb(c.widget_hover);
    let r = egui::Rounding::same(m.rounding);
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.rounding = r;
    v.widgets.active.rounding = r;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(m.item_spacing[0], m.item_spacing[1]);
        s.spacing.indent = m.indent;
        for (_, f) in s.text_styles.iter_mut() {
            if f.size > m.default_font_size - 1.0 && f.size < m.default_font_size + 2.0 {
                f.size = m.default_font_size;
            }
        }
    });
}

impl StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> Self {
        apply_theme(&cc.egui_ctx);
        let mut session = EditorSession::new();
        if let Some(p) = open {
            session.open(p);
        }
        session.info("Sentez Engine Studio ready");
        Self {
            session,
            panels: default_panels(),
            viewport: Viewport::default(),
            dialog: None,
            quit: false,
        }
    }

    fn run_action(&mut self, id: &str) {
        let s = &mut self.session;
        match id {
            "file.new" => s.new_place(),
            "file.open" => {
                self.dialog = Some(Dialog {
                    kind: DialogKind::Open,
                    path: String::new(),
                })
            }
            "file.save" => match s.path.clone() {
                Some(p) => s.save_to(p),
                None => {
                    self.dialog = Some(Dialog {
                        kind: DialogKind::SaveAs,
                        path: "MyGame.snplace".into(),
                    })
                }
            },
            "file.save_as" => {
                self.dialog = Some(Dialog {
                    kind: DialogKind::SaveAs,
                    path: s
                        .path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "MyGame.snplace".into()),
                })
            }
            "file.export" => self.export(),
            "app.quit" => self.quit = true,
            "edit.undo" => s.undo(),
            "edit.redo" => s.redo(),
            "edit.duplicate" => s.duplicate_selection(),
            "edit.delete" => s.delete_selection(),
            "edit.focus" => s.focus_request = true,
            "test.play" => s.play(),
            "test.stop" => s.stop(),
            "help.about" => {
                self.dialog = Some(Dialog {
                    kind: DialogKind::About,
                    path: String::new(),
                })
            }
            "tool.select" => s.tool = Tool::Select,
            "tool.move" => s.tool = Tool::Move,
            other if other.starts_with("insert.") => s.insert(&other["insert.".len()..]),
            other if other.starts_with("view.") => {
                let key = &other["view.".len()..];
                if let Some(p) = self.panels.iter_mut().find(|p| p.panel.id() == key) {
                    p.open = !p.open;
                }
            }
            other => s.error(format!("Unknown action: {other}")),
        }
    }

    /// File > Export: next to the place, `exports/<name><exe suffix>` = this executable + embedded place.
    fn export(&mut self) {
        let s = &mut self.session;
        let Some(place) = s.path.clone() else {
            s.error("Save the place before exporting.");
            return;
        };
        s.save_to(place.clone());
        let Some(player) = std::env::current_exe().ok() else {
            s.error("Cannot locate the running executable.");
            return;
        };
        let out_dir = place
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("exports");
        let stem = place
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "game".into());
        let out = out_dir.join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
        let result = sn_project::place::to_json(&s.dm.borrow())
            .map_err(|e| e.to_string())
            .and_then(|json| {
                std::fs::create_dir_all(&out_dir)
                    .map_err(|e| e.to_string())
                    .map(|_| json)
            })
            .and_then(|json| {
                sn_project::pack::build_executable(&player, json.as_bytes(), &out)
                    .map_err(|e| e.to_string())
            });
        match result {
            Ok(()) => s.info(format!("Exported standalone game: {}", out.display())),
            Err(e) => s.error(format!("Export failed: {e}")),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused().is_some()) && ctx.wants_keyboard_input() {
            return;
        }
        let mut fired = None;
        for menu in &config::ribbon().menu {
            for item in &menu.items {
                if let (Some(id), Some(sc)) =
                    (&item.id, item.shortcut.as_deref().and_then(parse_shortcut))
                {
                    // Check most specific shortcuts first would matter; consume_shortcut ignores extra modifiers.
                    if ctx.input_mut(|i| i.consume_shortcut(&sc)) {
                        fired = Some(id.clone());
                    }
                }
            }
        }
        if let Some(id) = fired {
            self.run_action(&id);
        }
    }

    fn menu_item(&self, ui: &mut egui::Ui, item: &MenuItem) -> Option<String> {
        if item.separator {
            ui.separator();
            return None;
        }
        let (id, label) = (item.id.as_ref()?, item.label.as_ref()?);
        let enabled = match id.as_str() {
            "edit.undo" => self.session.history.can_undo() && !self.session.is_playing(),
            "edit.redo" => self.session.history.can_redo() && !self.session.is_playing(),
            "test.play" => !self.session.is_playing(),
            "test.stop" => self.session.is_playing(),
            _ => true,
        };
        let mut b = egui::Button::new(label.as_str());
        if let Some(sc) = &item.shortcut {
            b = b.shortcut_text(sc.as_str());
        }
        let clicked = ui.add_enabled(enabled, b).clicked();
        if clicked {
            ui.close_menu();
        }
        clicked.then(|| id.clone())
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt) as f64;
        self.session.tick(dt);
        self.session.prune();
        if self.session.is_playing() {
            ctx.request_repaint();
        }
        self.handle_shortcuts(ctx);
        let mut triggered: Vec<String> = Vec::new();
        let accent = rgb(config::theme().colors.accent);

        egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                for menu in &config::ribbon().menu {
                    ui.menu_button(&menu.name, |ui| {
                        for item in &menu.items {
                            if let Some(id) = self.menu_item(ui, item) {
                                triggered.push(id);
                            }
                        }
                        if menu.name == "View" {
                            ui.separator();
                            ui.menu_button("Insert Object", |ui| {
                                for ins in config::insertables() {
                                    if ui
                                        .button(format!("{}  ·  {}", ins.class, ins.category))
                                        .clicked()
                                    {
                                        triggered.push(format!("insert.{}", ins.class));
                                        ui.close_menu();
                                    }
                                }
                            });
                        }
                    });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(self.session.title()).weak());
                });
            });
        });

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for item in &config::ribbon().toolbar {
                    if item.separator {
                        ui.separator();
                        continue;
                    }
                    let (Some(id), Some(label)) = (&item.id, &item.label) else {
                        continue;
                    };
                    let active = (id == "tool.select" && self.session.tool == Tool::Select)
                        || (id == "tool.move" && self.session.tool == Tool::Move);
                    let text = if active {
                        RichText::new(label).color(accent).strong()
                    } else {
                        RichText::new(label)
                    };
                    if ui.add(egui::Button::new(text).selected(active)).clicked() {
                        triggered.push(id.clone());
                    }
                }
                ui.separator();
                let playing = self.session.is_playing();
                if ui
                    .add_enabled(
                        !playing,
                        egui::Button::new(
                            RichText::new("▶ Play").color(Color32::from_rgb(110, 220, 120)),
                        ),
                    )
                    .clicked()
                {
                    triggered.push("test.play".into());
                }
                if ui
                    .add_enabled(
                        playing,
                        egui::Button::new(
                            RichText::new("■ Stop").color(Color32::from_rgb(240, 100, 100)),
                        ),
                    )
                    .clicked()
                {
                    triggered.push("test.stop".into());
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mode = if self.session.is_playing() {
                    "Playing"
                } else {
                    "Editing"
                };
                ui.label(RichText::new(mode).strong());
                ui.separator();
                ui.label(format!("{} selected", self.session.selection.len()));
                ui.separator();
                ui.label(format!("{} instances", self.session.dm.borrow().len()));
                ui.separator();
                ui.label(format!(
                    "{:.0} fps",
                    1.0 / ctx.input(|i| i.stable_dt).max(1e-4)
                ));
            });
        });

        // Dock: bottom panels first so they take height before the side panel.
        let bottom: Vec<usize> = (0..self.panels.len())
            .filter(|i| self.panels[*i].dock == Dock::Bottom && self.panels[*i].open)
            .collect();
        if !bottom.is_empty() {
            egui::TopBottomPanel::bottom("dock_bottom")
                .resizable(true)
                .default_height(170.0)
                .show(ctx, |ui| {
                    for i in bottom {
                        let entry = &mut self.panels[i];
                        ui.label(RichText::new(entry.panel.title()).strong());
                        entry.panel.ui(ui, &mut self.session);
                    }
                });
        }
        let right: Vec<usize> = (0..self.panels.len())
            .filter(|i| self.panels[*i].dock == Dock::Right && self.panels[*i].open)
            .collect();
        if !right.is_empty() {
            egui::SidePanel::right("dock_right")
                .resizable(true)
                .default_width(300.0)
                .show(ctx, |ui| {
                    let share = ui.available_height() / right.len() as f32;
                    for i in right {
                        let entry = &mut self.panels[i];
                        ui.push_id(entry.panel.id(), |ui| {
                            ui.label(RichText::new(entry.panel.title()).strong());
                            egui::ScrollArea::vertical()
                                .id_salt(entry.panel.id())
                                .max_height(share - 28.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    entry.panel.ui(ui, &mut self.session);
                                });
                            ui.separator();
                        });
                    }
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.session.tab == Tab::Viewport, "Viewport")
                        .clicked()
                    {
                        self.session.tab = Tab::Viewport;
                    }
                    let scripts = self.session.open_scripts.clone();
                    for id in scripts {
                        let name = self.session.dm.borrow().name(id).to_owned();
                        if ui
                            .selectable_label(self.session.tab == Tab::Script(id), name)
                            .clicked()
                        {
                            self.session.tab = Tab::Script(id);
                        }
                        if ui.small_button("×").clicked() {
                            self.session.open_scripts.retain(|s| *s != id);
                            if self.session.tab == Tab::Script(id) {
                                self.session.tab = Tab::Viewport;
                            }
                        }
                    }
                });
                match self.session.tab {
                    Tab::Viewport => self.viewport.show(ui, &mut self.session),
                    Tab::Script(id) => script_editor::show(ui, &mut self.session, id),
                }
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

impl StudioApp {
    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.dialog else { return };
        let mut close = false;
        let mut submit: Option<(DialogKind, String)> = None;
        let title = match d.kind {
            DialogKind::Open => "Open place",
            DialogKind::SaveAs => "Save place as",
            DialogKind::About => "About Sentez Engine",
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                if d.kind == DialogKind::About {
                    ui.label("Sentez Engine Studio — an open, Roblox-API-compatible game engine.");
                    ui.label("No Roblox servers. Games ship as standalone executables.");
                    ui.label("API dump: Roblox public API; defaults: rojo-rbx/rbx-dom (MIT).");
                } else {
                    ui.label("Path to a .snplace file:");
                    let r = ui.add(egui::TextEdit::singleline(&mut d.path).desired_width(360.0));
                    r.request_focus();
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit = Some((d.kind, d.path.clone()));
                    }
                }
                ui.horizontal(|ui| {
                    if d.kind != DialogKind::About && ui.button("OK").clicked() {
                        submit = Some((d.kind, d.path.clone()));
                    }
                    if ui
                        .button(if d.kind == DialogKind::About {
                            "Close"
                        } else {
                            "Cancel"
                        })
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        if let Some((kind, path)) = submit {
            let p = PathBuf::from(path.trim());
            match kind {
                DialogKind::Open => self.session.open(p),
                DialogKind::SaveAs => self.session.save_to(p),
                DialogKind::About => {}
            }
            close = true;
        }
        if close {
            self.dialog = None;
        }
    }
}
