//! Editor state that is independent of any widget: the open place, selection, undo history,
//! Play mode. Panels read and mutate this; they never touch files or the runtime directly.

use crate::config;
use crate::gizmo::{Pivot, Snap};
use sentez_dom::{DataModel, History};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::glam::Vec3;
use sentez_types::{InstanceId, Variant};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

pub use crate::gizmo::Tool;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Viewport,
    Script(InstanceId),
}

pub struct PlayState {
    pub paused: bool,
    snapshot: DataModel,
    selection: Vec<InstanceId>,
    clipboard: Vec<(InstanceId, Option<InstanceId>)>,
    tab: Tab,
    open_scripts: Vec<InstanceId>,
    documents: crate::dock::documents::Documents,
    dirty: bool,
    history: History,
    pub runtime: LuauRuntime,
}

pub struct EditorSession {
    pub dm: Rc<RefCell<DataModel>>,
    pub history: History,
    pub selection: Vec<InstanceId>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub log: OutputLog,
    pub play: Option<PlayState>,
    pub tool: Tool,
    pub tab: Tab,
    pub documents: crate::dock::documents::Documents,
    pub open_scripts: Vec<InstanceId>,
    /// Where new parts appear; the viewport keeps this in front of the camera.
    pub insert_point: Vec3,
    pub snap: Snap,
    pub pivot: Pivot,
    pub focus_request: bool,
    /// Detached clones made by Copy / Cut, with the parent each came from.
    pub clipboard: Vec<(InstanceId, Option<InstanceId>)>,
    pub request_save_model: bool,
    /// Set by a clickable Output line; the script editor consumes it.
    pub goto_line: Option<(InstanceId, usize)>,
    last_edit: Option<(String, Instant)>,
}

impl EditorSession {
    pub fn new() -> Self {
        let db = sentez_reflection::embedded();
        let template = sentez_project::templates::builtin()
            .into_iter()
            .next()
            .expect("at least one template");
        let dm = sentez_project::templates::instantiate(db, &template).expect("template is valid");
        Self::with_model(dm, None)
    }

    pub(crate) fn with_model(dm: DataModel, path: Option<PathBuf>) -> Self {
        let log = OutputLog::default();
        Self {
            dm: Rc::new(RefCell::new(dm)),
            history: History::default(),
            selection: Vec::new(),
            path,
            dirty: false,
            log,
            play: None,
            tool: Tool::Select,
            tab: Tab::Viewport,
            documents: Default::default(),
            open_scripts: Vec::new(),
            insert_point: Vec3::new(0.0, 4.0, 0.0),
            snap: Snap::default(),
            pivot: Pivot::parse(&config::gizmo().defaults.pivot),
            focus_request: false,
            clipboard: Vec::new(),
            request_save_model: false,
            goto_line: None,
            last_edit: None,
        }
    }

    pub fn info(&self, msg: impl Into<String>) {
        self.log.push(sentez_luau::LogKind::Info, msg, 0.0);
    }
    pub fn error(&self, msg: impl Into<String>) {
        self.log.push(sentez_luau::LogKind::Error, msg, 0.0);
    }

    // ---- files -------------------------------------------------------------------------

    #[cfg(test)]
    pub fn new_place(&mut self, t: &sentez_project::templates::Template) {
        match sentez_project::templates::instantiate(sentez_reflection::embedded(), t) {
            Ok(dm) => {
                self.stop();
                let snap = self.snap;
                *self = Self::with_model(dm, None);
                self.snap = snap
            }
            Err(e) => self.error(e),
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        match sentez_project::place::load(sentez_reflection::embedded(), &path) {
            Ok((dm, warnings)) => {
                self.stop();
                let log = self.log.clone();
                *self = Self::with_model(dm, Some(path.clone()));
                self.log = log;
                self.info(format!("Opened {}", path.display()));
                for w in warnings {
                    self.log.push(sentez_luau::LogKind::Warning, w, 0.0);
                }
            }
            Err(e) => self.error(format!("Could not open {}: {e}", path.display())),
        }
    }

    pub fn save_to(&mut self, path: PathBuf) {
        if self.is_playing() {
            self.error("Stop Play before saving");
            return;
        }
        match sentez_project::place::save(&self.dm.borrow(), &path) {
            Ok(()) => {
                self.info(format!("Saved {}", path.display()));
                self.path = Some(path);
                self.dirty = false;
                self.documents.baseline.clear();
            }
            Err(e) => self.error(format!("Save failed: {e}")),
        }
    }

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".into());
        format!("{name}{}", if self.dirty { " *" } else { "" })
    }

    // ---- editing -----------------------------------------------------------------------

    /// Runs `f` as one undoable step. With a `merge_key`, repeated calls within 600 ms
    /// (a drag, typing in a field) collapse into a single undo entry.
    pub fn edit<R>(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        f: impl FnOnce(&mut DataModel) -> R,
    ) -> R {
        if self.play.is_some() {
            return f(&mut self.dm.borrow_mut());
        }
        let (r, ops) = {
            let mut dm = self.dm.borrow_mut();
            dm.begin_recording();
            let r = f(&mut dm);
            (r, dm.end_recording())
        };
        if ops.is_empty() {
            return r;
        }
        self.dirty = true;
        let merge = match (&merge_key, &self.last_edit) {
            (Some(k), Some((lk, t))) => k == lk && t.elapsed().as_millis() < 600,
            _ => false,
        };
        if merge {
            self.history.extend_last(ops);
        } else {
            self.history.commit(label, ops);
        }
        self.last_edit = merge_key.map(|k| (k, Instant::now()));
        r
    }

    pub fn set_property(&mut self, id: InstanceId, name: &str, value: Variant) {
        let key = format!("{id}.{name}");
        let result = self.edit(&format!("Set {name}"), Some(key), |dm| {
            dm.set_property(id, name, value)
        });
        if let Err(e) = result {
            self.error(e.to_string());
        }
    }

    pub fn undo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        if self.history.undo(&mut dm) {
            self.dirty = true;
        }
    }
    pub fn redo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        if self.history.redo(&mut dm) {
            self.dirty = true;
        }
    }

    // ---- selection ---------------------------------------------------------------------

    pub fn select(&mut self, id: InstanceId, additive: bool) {
        if additive {
            if let Some(pos) = self.selection.iter().position(|s| *s == id) {
                self.selection.remove(pos);
            } else {
                self.selection.push(id);
            }
        } else {
            self.selection = vec![id];
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn primary(&self) -> Option<InstanceId> {
        self.selection.last().copied()
    }

    /// Drops selected / open-script ids whose instances were deleted.
    pub fn prune(&mut self) {
        let dm = self.dm.borrow();
        self.selection
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        self.open_scripts
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        if let Tab::Script(s) = self.tab {
            if !self.open_scripts.contains(&s) {
                self.tab = Tab::Viewport;
            }
        }
    }

    pub fn delete_selection(&mut self) {
        let ids = std::mem::take(&mut self.selection);
        self.edit("Delete", None, |dm| {
            for id in ids {
                let _ = dm.set_parent(id, None);
            }
        });
    }

    pub fn duplicate_selection(&mut self) {
        let ids = self.selection.clone();
        let created = self.edit("Duplicate", None, |dm| {
            let mut out = Vec::new();
            for id in ids {
                if let Some(c) = dm.clone_instance(id) {
                    let parent = dm.parent(id);
                    let _ = dm.set_parent(c, parent);
                    out.push(c);
                }
            }
            out
        });
        if !created.is_empty() {
            self.selection = created;
        }
    }

    // ---- scripts -----------------------------------------------------------------------

    pub fn open_script(&mut self, id: InstanceId) {
        if !self
            .dm
            .borrow()
            .is_a(id, &config::theme().metrics.document_class)
        {
            return;
        }
        if !self.open_scripts.contains(&id) {
            self.open_scripts.push(id);
        }
        self.documents.focus = Some(Tab::Script(id));
        self.tab = Tab::Script(id);
    }

    // ---- play --------------------------------------------------------------------------

    pub fn play(&mut self) {
        self.start(RunMode::Play);
    }
    pub fn start(&mut self, mode: RunMode) {
        if self.play.is_some() {
            return;
        }
        let snapshot = self.dm.borrow().clone();
        match LuauRuntime::new(self.dm.clone(), self.log.clone(), mode) {
            Ok(runtime) => {
                self.info(if mode == RunMode::Server {
                    "Run started"
                } else {
                    "Play started"
                });
                let n = runtime.run_scripts();
                self.info(format!("{n} script(s) started"));
                self.play = Some(PlayState {
                    paused: false,
                    snapshot,
                    runtime,
                    selection: self.selection.clone(),
                    clipboard: self.clipboard.clone(),
                    tab: self.tab,
                    open_scripts: self.open_scripts.clone(),
                    documents: self.documents.clone(),
                    dirty: self.dirty,
                    history: std::mem::take(&mut self.history),
                });
            }
            Err(e) => {
                *self.dm.borrow_mut() = snapshot;
                self.error(format!("Could not start Luau: {e}"));
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(PlayState {
            snapshot,
            runtime,
            selection,
            clipboard,
            tab,
            open_scripts,
            documents,
            dirty,
            history,
            ..
        }) = self.play.take()
        {
            runtime.shutdown();
            drop(runtime);
            *self.dm.borrow_mut() = snapshot;
            self.selection = selection;
            self.clipboard = clipboard;
            self.tab = tab;
            self.open_scripts = open_scripts;
            self.documents = documents;
            self.dirty = dirty;
            self.history = history;
            self.goto_line = None;
            self.last_edit = None;
            self.request_save_model = false;
            self.info("Play stopped");
        }
    }

    pub fn tick(&mut self, dt: f64) {
        if let Some(p) = &self.play {
            if !p.paused {
                p.runtime.step(dt);
            }
        }
    }

    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }
}

pub(crate) fn find_container(dm: &mut DataModel, name: &str) -> Option<InstanceId> {
    if let Ok(id) = dm.get_service(name) {
        return Some(id);
    }
    // Not a service (e.g. StarterPlayerScripts): search the tree.
    let root = dm.root();
    dm.descendants(root)
        .into_iter()
        .find(|i| dm.class(*i) == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_undo_and_script_source() {
        let mut s = EditorSession::new();
        let before = s.dm.borrow().len();
        s.insert("Part");
        s.insert("Script");
        assert_eq!(s.dm.borrow().len(), before + 2);
        let script = s.primary().unwrap();
        let src = s.dm.borrow().property(script, "Source");
        assert_eq!(src, Some(Variant::String("print(\"Hello world!\")".into())));
        s.set_property(script, "Source", Variant::String("print(1)".into()));
        s.undo();
        s.undo();
        s.undo();
        s.prune();
        assert!(s.dm.borrow().find_service("Workspace").is_some());
    }

    #[test]
    fn play_runs_scripts_and_stop_restores() {
        let mut s = EditorSession::new();
        s.insert("Script");
        let script = s.primary().unwrap();
        s.set_property(
            script,
            "Source",
            Variant::String("local p = Instance.new('Part'); p.Name='Spawned'; p.Parent = workspace; print('hi')".into()),
        );
        let n = s.dm.borrow().len();
        s.play();
        s.tick(0.016);
        assert!(s.dm.borrow().len() > n);
        assert!(s.log.lines().iter().any(|l| l.text == "hi"));
        s.stop();
        assert_eq!(s.dm.borrow().len(), n);
    }

    #[test]
    fn play_simulates_physics_and_stop_restores_the_scene() {
        let mut s = EditorSession::new();
        s.insert("Part");
        let part = s.primary().unwrap();
        let start = Variant::CFrame(sentez_types::CFrame::from_position(
            sentez_types::Vector3::new(0.0, 50.0, 0.0),
        ));
        s.set_property(part, "CFrame", start.clone());
        s.set_property(part, "Anchored", Variant::Bool(false));
        s.tick(1.0);
        assert_eq!(
            s.dm.borrow().property(part, "CFrame"),
            Some(start.clone()),
            "no physics in edit mode"
        );
        s.play();
        for _ in 0..30 {
            s.tick(1.0 / 60.0);
        }
        let fallen =
            s.dm.borrow()
                .property(part, "CFrame")
                .unwrap()
                .as_cframe()
                .unwrap()
                .position
                .y;
        assert!(fallen < 45.0, "part fell during play, y = {fallen}");
        s.stop();
        assert_eq!(s.dm.borrow().property(part, "CFrame"), Some(start));
    }
}

#[test]
fn gameplay_overrides_and_stop_isolation() {
    let mut s = EditorSession::new();
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let id = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    sentez_dom::starters::insert(&mut s.dm.borrow_mut(), folder).unwrap();
    assert_eq!(
        Some(id),
        sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule")
    );
    s.set_property(
        id,
        "Source",
        Variant::String("print('custom controls'); return {}".into()),
    );
    s.select(id, false);
    s.open_script(id);
    let before = s.dm.borrow().len();
    s.play();
    assert!(s.is_playing());
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("custom controls")));
    s.selection.clear();
    s.open_scripts.clear();
    assert!(!s.history.can_undo());
    s.stop();
    assert_eq!(before, s.dm.borrow().len());
    assert_eq!(s.selection, [id]);
    assert_eq!(s.open_scripts, [id]);
    assert!(s.history.can_undo());
}
