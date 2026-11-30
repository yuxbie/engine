//! State shared by every Lua callback. One `Rc<Shared>` per runtime.

use crate::log::{LogKind, OutputLog};
use crate::scheduler::Scheduler;
use crate::signals::SignalHub;
use bf_dom::DataModel;
use bf_reflection::ClassDb;
use std::sync::Arc;
use bf_types::InstanceId;
use mlua::Value;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    /// Editor: scripts do not run; the command bar can still execute code.
    Edit,
    /// Play / standalone game.
    Play,
}

pub struct Shared {
    pub db: Arc<ClassDb>,
    pub dm: Rc<RefCell<DataModel>>,
    pub log: OutputLog,
    pub signals: RefCell<SignalHub>,
    pub scheduler: RefCell<Scheduler>,
    pub time: Cell<f64>,
    pub mode: Cell<RunMode>,
    /// Results of already-required ModuleScripts.
    pub modules: RefCell<HashMap<InstanceId, Value>>,
}

impl Shared {
    pub fn new(dm: Rc<RefCell<DataModel>>, log: OutputLog, mode: RunMode) -> Rc<Self> {
        let db = dm.borrow().db().clone();
        Rc::new(Self {
            db,
            dm,
            log,
            signals: RefCell::new(SignalHub::default()),
            scheduler: RefCell::new(Scheduler::default()),
            time: Cell::new(0.0),
            mode: Cell::new(mode),
            modules: RefCell::new(HashMap::new()),
        })
    }

    pub fn log(&self, kind: LogKind, text: impl Into<String>) {
        self.log.push(kind, text, self.time.get());
    }
}
