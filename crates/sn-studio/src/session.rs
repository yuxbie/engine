//! Editor state that is independent of any widget: the open place, selection, undo history,
//! Play mode. Panels read and mutate this; they never touch files or the runtime directly.

use crate::config;
use sn_dom::{DataModel, History};
use sn_luau::{LuauRuntime, OutputLog, RunMode};
use sn_types::glam::Vec3;
use sn_types::{InstanceId, Variant, Vector3};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Move,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Viewport,
    Script(InstanceId),
}

pub struct PlayState {
    snapshot: DataModel,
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
    pub open_scripts: Vec<InstanceId>,
    /// Where new parts appear; the viewport keeps this in front of the camera.
    pub insert_point: Vec3,
    pub snap: f32,
    pub focus_request: bool,
    last_edit: Option<(String, Instant)>,
}

impl EditorSession {
    pub fn new() -> Self {
        let db = sn_reflection::embedded();
        let template = sn_project::templates::builtin()
            .into_iter()
            .next()
            .expect("at least one template");
        let dm = sn_project::templates::instantiate(db, &template).expect("template is valid");
        Self::with_model(dm, None)
    }

    fn with_model(dm: DataModel, path: Option<PathBuf>) -> Self {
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
            open_scripts: Vec::new(),
            insert_point: Vec3::new(0.0, 4.0, 0.0),
            snap: 1.0,
            focus_request: false,
            last_edit: None,
        }
    }

    pub fn info(&self, msg: impl Into<String>) {
        self.log.push(sn_luau::LogKind::Info, msg, 0.0);
    }
    pub fn error(&self, msg: impl Into<String>) {
        self.log.push(sn_luau::LogKind::Error, msg, 0.0);
    }

    // ---- files -------------------------------------------------------------------------

    pub fn new_place(&mut self) {
        self.stop();
        *self = Self::new();
    }

    pub fn open(&mut self, path: PathBuf) {
        match sn_project::place::load(sn_reflection::embedded(), &path) {
            Ok((dm, warnings)) => {
                self.stop();
                let log = self.log.clone();
                *self = Self::with_model(dm, Some(path.clone()));
                self.log = log;
                self.info(format!("Opened {}", path.display()));
                for w in warnings {
                    self.log.push(sn_luau::LogKind::Warning, w, 0.0);
                }
            }
            Err(e) => self.error(format!("Could not open {}: {e}", path.display())),
        }
    }

    pub fn save_to(&mut self, path: PathBuf) {
        match sn_project::place::save(&self.dm.borrow(), &path) {
            Ok(()) => {
                self.info(format!("Saved {}", path.display()));
                self.path = Some(path);
                self.dirty = false;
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
        self.open_scripts.retain(|i| dm.exists(*i));
        if let Tab::Script(s) = self.tab {
            if !dm.exists(s) {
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

    /// Inserts one of `data/config/insertables.toml`'s classes.
    pub fn insert(&mut self, class: &str) {
        let Some(entry) = config::insertables()
            .iter()
            .find(|i| i.class == class)
            .cloned()
        else {
            self.error(format!("{class} is not in the insert list"));
            return;
        };
        let point = self.insert_point;
        let snap = self.snap;
        let selected = self.primary();
        let result = self.edit(
            &format!("Insert {class}"),
            None,
            |dm| -> Result<_, String> {
                let db = dm.db().clone();
                let id = dm.create(&entry.class).map_err(|e| e.to_string())?;
                for (k, raw) in &entry.props {
                    let v = sn_project::textprops::parse(&db, &entry.class, k, raw)?;
                    dm.set_property(id, k, v).map_err(|e| e.to_string())?;
                }
                if dm.is_a(id, "BasePart") {
                    let p = Vector3::new(
                        (point.x / snap).round() * snap,
                        (point.y / snap).round() * snap,
                        (point.z / snap).round() * snap,
                    );
                    dm.set_property(id, "Position", Variant::Vector3(p))
                        .map_err(|e| e.to_string())?;
                }
                // Inserted into the selection when it is a plain container, else the default service.
                let container =
                    selected.filter(|s| matches!(dm.class(*s), Some("Model" | "Folder")));
                let parent = match container {
                    Some(c) => c,
                    None => find_container(dm, &entry.parent)
                        .ok_or_else(|| format!("no {} in this place", entry.parent))?,
                };
                dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
                Ok(id)
            },
        );
        match result {
            Ok(id) => self.selection = vec![id],
            Err(e) => self.error(e),
        }
    }

    pub fn translate_selection(&mut self, delta: Vec3) {
        let ids = self.selection.clone();
        self.edit("Move", Some("move".into()), |dm| {
            for id in ids {
                if !dm.is_a(id, "BasePart") {
                    continue;
                }
                if let Some(Variant::Vector3(p)) = dm.property(id, "Position") {
                    let _ = dm.set_property(
                        id,
                        "Position",
                        Variant::Vector3(p + Vector3::from_glam(delta)),
                    );
                }
            }
        });
    }

    // ---- scripts -----------------------------------------------------------------------

    pub fn open_script(&mut self, id: InstanceId) {
        if !self.dm.borrow().is_a(id, "LuaSourceContainer") {
            return;
        }
        if !self.open_scripts.contains(&id) {
            self.open_scripts.push(id);
        }
        self.tab = Tab::Script(id);
    }

    // ---- play --------------------------------------------------------------------------

    pub fn play(&mut self) {
        if self.play.is_some() {
            return;
        }
        let snapshot = self.dm.borrow().clone();
        match LuauRuntime::new(self.dm.clone(), self.log.clone(), RunMode::Play) {
            Ok(runtime) => {
                self.info("Play started");
                let n = runtime.run_scripts();
                self.info(format!("{n} script(s) started"));
                self.play = Some(PlayState { snapshot, runtime });
            }
            Err(e) => self.error(format!("Could not start Luau: {e}")),
        }
    }

    pub fn stop(&mut self) {
        if let Some(PlayState { snapshot, runtime }) = self.play.take() {
            runtime.shutdown();
            drop(runtime);
            *self.dm.borrow_mut() = snapshot;
            self.selection.clear();
            self.info("Play stopped");
        }
    }

    pub fn tick(&mut self, dt: f64) {
        if let Some(p) = &self.play {
            p.runtime.step(dt);
        }
    }

    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }
}

fn find_container(dm: &mut DataModel, name: &str) -> Option<InstanceId> {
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
}
