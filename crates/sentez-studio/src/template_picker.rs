use crate::{project_folder as folder, session::EditorSession};
use std::path::PathBuf;
pub fn empty() -> EditorSession {
    EditorSession::with_model(
        sentez_dom::DataModel::empty(sentez_reflection::embedded()),
        None,
    )
}
#[derive(Default)]
pub struct Picker {
    pub open: bool,
    pub home: bool,
    mode: String,
    confirmed: bool,
    name: String,
    parent: PathBuf,
    template: usize,
    error: String,
    history: Option<Vec<PathBuf>>,
}
fn history_file() -> Option<PathBuf> {
    crate::dock::persist::config_dir().map(|p| p.join("recent.json"))
}
impl Picker {
    pub fn begin(&mut self, id: &str, s: &mut EditorSession) {
        *self = Self {
            open: true,
            mode: id.into(),
            ..Default::default()
        };
        if s.is_playing() {
            s.stop();
        }
    }
    pub fn load(&mut self, s: &mut EditorSession, path: PathBuf) {
        let file = match folder::resolve(&path) {
            Ok(v) => v,
            Err(e) => {
                self.error = format!("{}: {e}", path.display());
                return;
            }
        };
        match sentez_project::place::load(sentez_reflection::embedded(), &file) {
            Ok((dm, warnings)) => {
                let snap = s.snap;
                s.stop();
                *s = EditorSession::with_model(dm, Some(file));
                s.snap = snap;
                for w in warnings {
                    s.log.push(sentez_luau::LogKind::Warning, w, 0.0);
                }
                if let Some(f) = history_file() {
                    if let Err(e) = folder::remember(&f, path) {
                        s.error(e.to_string());
                    }
                }
                *self = Self::default();
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if self.home {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("Sentez Engine Studio");
                    ui.separator();
                });
                egui::ScrollArea::vertical().show(ui, |ui| self.body(ui, s));
            });
        } else if self.open {
            let mut visible = true;
            egui::Window::new("Projects")
                .open(&mut visible)
                .collapsible(false)
                .vscroll(true)
                .show(ctx, |ui| self.body(ui, s));
            if !visible {
                self.open = false;
            }
        }
    }
    fn body(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        if s.dirty && !self.confirmed && self.mode != "file.save_as" {
            ui.label("Discard unsaved changes when switching projects?");
            if ui.button("Discard").clicked() {
                self.confirmed = true;
            }
            if ui.button("Cancel").clicked() {
                self.open = false;
            }
            return;
        }
        if self.mode == "file.open" || self.mode == "file.open_folder" {
            let path = if self.mode == "file.open" {
                rfd::FileDialog::new()
                    .add_filter("Place", &["snplace"])
                    .pick_file()
            } else {
                rfd::FileDialog::new().pick_folder()
            };
            self.mode.clear();
            if let Some(p) = path {
                self.load(s, p);
            } else {
                self.open = false;
            }
            return;
        }
        if self.mode == "file.close" {
            *s = empty();
            *self = Self {
                home: true,
                ..Default::default()
            };
            return;
        }
        if !self.error.is_empty() {
            ui.label(&self.error);
        }
        let save = self.mode == "file.save_as";
        if !save {
            ui.horizontal(|ui| {
                if ui.button("New Project").clicked() {
                    self.mode = "file.new".into();
                }
                if ui.button("Open Project…").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.load(s, p);
                    }
                }
                if ui.button("Open .snplace…").clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Place", &["snplace"])
                        .pick_file()
                    {
                        self.load(s, p);
                    }
                }
            });
            if !self.home && !self.open {
                return;
            }
            ui.heading("Recent Projects");
            let list = self.history.get_or_insert_with(|| {
                history_file()
                    .map(|p| folder::recent(&p))
                    .unwrap_or_default()
            });
            if list.is_empty() {
                ui.label("No recent projects");
            }
            for p in list.iter() {
                if ui.link(p.display().to_string()).clicked() {
                    let p = p.clone();
                    self.load(s, p);
                    return;
                }
            }
        }
        let templates = sentez_project::templates::builtin();
        if !save {
            ui.heading("Templates");
            for (i, t) in templates.iter().enumerate() {
                ui.selectable_value(&mut self.template, i, &t.name)
                    .on_hover_text(&t.description);
            }
        }
        ui.heading(if save {
            "Save Project As"
        } else {
            "New Project"
        });
        ui.label("Project name");
        ui.text_edit_singleline(&mut self.name);
        if ui.button("Choose location…").clicked() {
            if let Some(p) = rfd::FileDialog::new().pick_folder() {
                self.parent = p;
            }
        }
        ui.label(self.parent.display().to_string());
        if ui
            .button(if save { "Save As" } else { "Create Project" })
            .clicked()
        {
            let result = if save {
                folder::create(&self.parent, &self.name, &s.dm.borrow(), s.path.as_deref())
            } else {
                sentez_project::templates::instantiate(
                    sentez_reflection::embedded(),
                    &templates[self.template],
                )
                .map_err(std::io::Error::other)
                .and_then(|dm| folder::create(&self.parent, &self.name, &dm, None))
            };
            match result {
                Ok(p) => self.load(s, p),
                Err(e) => self.error = e.to_string(),
            }
        }
    }
}
#[test]
fn home_has_no_place() {
    let a = crate::app::StudioApp::launch(None);
    assert!(
        a.picker.home
            && a.session.path.is_none()
            && a.session
                .dm
                .borrow()
                .find_service(sentez_types::names::Workspace)
                .is_none()
    );
}
#[test]
fn creates_each_local_place() {
    let mut s = EditorSession::new();
    for t in sentez_project::templates::builtin() {
        s.dirty = true;
        s.new_place(&t);
        assert!(!s.dirty && s.path.is_none() && s.selection.is_empty());
    }
}
#[test]
fn close_returns_to_empty_home() {
    let mut app = crate::app::StudioApp::new(None);
    app.run_action("file.close");
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        app.picker.show(ctx, &mut app.session)
    });
    assert!(app.picker.home);
    assert!(app
        .session
        .dm
        .borrow()
        .find_service(sentez_types::names::Workspace)
        .is_none());
}
#[test]
fn legacy_open_respects_unsaved_edits() {
    let mut a = crate::app::StudioApp::new(None);
    a.session.dirty = true;
    a.run_action("file.open");
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| a.picker.show(ctx, &mut a.session));
    assert!(a.picker.open && !a.picker.confirmed && a.session.dirty);
}
