//! `Game` = a DataModel + a Luau VM in Play mode, with no window attached.

use sentez_dom::DataModel;
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

pub struct Game {
    pub dm: Rc<RefCell<DataModel>>,
    pub runtime: LuauRuntime,
    pub log: OutputLog,
    pub warnings: Vec<String>,
}

impl Game {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let (dm, warnings) = sentez_project::place::from_json(sentez_reflection::embedded(), json)
            .map_err(|e| e.to_string())?;
        let dm = Rc::new(RefCell::new(dm));
        let log = OutputLog::default();
        let runtime =
            LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).map_err(|e| e.to_string())?;
        Ok(Self {
            dm,
            runtime,
            log,
            warnings,
        })
    }

    pub fn from_path(path: &Path) -> Result<Self, String> {
        Self::from_json(
            &std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
        )
    }

    /// Starts all scripts; returns how many.
    pub fn start(&self) -> usize {
        self.runtime.run_scripts()
    }

    pub fn tick(&self, dt: f64) {
        self.runtime.step(dt);
    }
}

/// What a player executable should run: the place embedded in itself, else the path in `argv[1]`.
pub fn locate_place_json() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(bytes) = sentez_project::pack::read_payload(&exe).map_err(|e| e.to_string())? {
        return String::from_utf8(bytes).map_err(|e| e.to_string());
    }
    match std::env::args().nth(1) {
        Some(p) => std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}")),
        None => Err("no game embedded in this executable and no .snplace path given".into()),
    }
}
