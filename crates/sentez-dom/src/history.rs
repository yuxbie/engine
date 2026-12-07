//! Undo / redo (Studio's ChangeHistoryService).
//!
//! Only reversible primitives are recorded. "Delete" in the editor is a re-parent to nil
//! (instances stay in memory so Undo can restore them); runtime `Destroy` is not undoable.

use crate::DataModel;
use sentez_types::{InstanceId, Variant};

#[derive(Clone, Debug)]
pub enum Op {
    SetProperty {
        id: InstanceId,
        name: String,
        old: Variant,
        new: Variant,
    },
    SetParent {
        id: InstanceId,
        old: Option<InstanceId>,
        new: Option<InstanceId>,
    },
}

impl Op {
    fn apply(&self, dm: &mut DataModel, forward: bool) {
        match self {
            Op::SetProperty { id, name, old, new } => {
                let v = if forward { new } else { old };
                let _ = dm.set_property_raw(*id, name, v.clone());
            }
            Op::SetParent { id, old, new } => {
                let p = if forward { *new } else { *old };
                let _ = dm.set_parent_raw(*id, p);
            }
        }
    }
}

struct Transaction {
    label: String,
    ops: Vec<Op>,
}

#[derive(Default)]
pub struct History {
    undo: Vec<Transaction>,
    redo: Vec<Transaction>,
}

impl History {
    /// Pushes a finished recording. Empty recordings are ignored.
    pub fn commit(&mut self, label: impl Into<String>, ops: Vec<Op>) {
        if ops.is_empty() {
            return;
        }
        self.redo.clear();
        self.undo.push(Transaction {
            label: label.into(),
            ops,
        });
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|t| t.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|t| t.label.as_str())
    }

    pub fn undo(&mut self, dm: &mut DataModel) -> bool {
        let Some(t) = self.undo.pop() else {
            return false;
        };
        for op in t.ops.iter().rev() {
            op.apply(dm, false);
        }
        self.redo.push(t);
        true
    }

    pub fn redo(&mut self, dm: &mut DataModel) -> bool {
        let Some(t) = self.redo.pop() else {
            return false;
        };
        for op in t.ops.iter() {
            op.apply(dm, true);
        }
        self.undo.push(t);
        true
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

impl History {
    /// Folds `ops` into the newest transaction (used to merge a drag into one undo step).
    pub fn extend_last(&mut self, ops: Vec<Op>) {
        match self.undo.last_mut() {
            Some(t) => t.ops.extend(ops),
            None => self.commit("Edit", ops),
        }
        self.redo.clear();
    }
}
