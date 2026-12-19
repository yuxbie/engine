//! State shared by every Lua callback. One `Rc<Shared>` per runtime.

use crate::log::{LogContext, LogKind, OutputLog};
use crate::scheduler::Scheduler;
use crate::signals::SignalHub;
use mlua::Value;
use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_reflection::ClassDb;
use sentez_types::InstanceId;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    /// Editor: scripts do not run; the command bar can still execute code.
    Edit,
    /// Play / standalone game.
    Play,
    Server,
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
    pub physics: RefCell<PhysicsWorld>,
    /// `BindToRenderStep` callbacks: (name, priority, function), sorted by priority.
    pub render_steps: RefCell<Vec<(String, i32, mlua::Function)>>,
    /// `BasePart:SetNetworkOwner` bookkeeping until real networking exists.
    pub network_owners: RefCell<HashMap<InstanceId, Option<InstanceId>>>,
}

impl Shared {
    pub fn new(dm: Rc<RefCell<DataModel>>, log: OutputLog, mode: RunMode) -> Rc<Self> {
        let db = dm.borrow().db().clone();
        let mut world = PhysicsWorld::new();
        if let Some(data) = dm.borrow().metadata("collision_groups") {
            let _ = world.groups.load_data(data);
        }
        Rc::new(Self {
            db,
            dm,
            log,
            signals: RefCell::new(SignalHub::default()),
            scheduler: RefCell::new(Scheduler::default()),
            time: Cell::new(0.0),
            mode: Cell::new(mode),
            modules: RefCell::new(HashMap::new()),
            physics: RefCell::new(world),
            render_steps: RefCell::new(Vec::new()),
            network_owners: RefCell::new(HashMap::new()),
        })
    }

    pub fn log(&self, kind: LogKind, text: impl Into<String>) {
        let context = match self.mode.get() {
            RunMode::Play | RunMode::Server => LogContext::Server,
            RunMode::Edit => LogContext::Studio,
        };
        self.log
            .push_with_context(kind, text, self.time.get(), context);
    }
}
