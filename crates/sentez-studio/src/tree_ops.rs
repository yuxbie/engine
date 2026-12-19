//! Explorer-level edits on the session: insert, clipboard, group, reparent, rename, save selection.
//! Every operation is one undo step.

use crate::config;
use crate::parenting;
use crate::session::{find_container, EditorSession};
use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{InstanceId, Variant, Vector3};

impl EditorSession {
    pub fn insert(&mut self, class: &str) {
        self.insert_at(class, None);
    }

    pub fn insert_into(&mut self, class: &str, parent: InstanceId) -> Option<InstanceId> {
        self.insert_at(class, Some(parent))
    }

    fn insert_at(&mut self, class: &str, explicit: Option<InstanceId>) -> Option<InstanceId> {
        let entry = config::insertables()
            .iter()
            .find(|i| i.class == class)
            .cloned();
        if entry.is_none() && explicit.is_none() {
            self.error(format!("{class} is not in the insert list"));
            return None;
        }
        let point: Vec3 = self.insert_point;
        let snap = self.snap.move_step;
        let selected = self.primary();
        let result = self.edit(
            &format!("Insert {class}"),
            None,
            |dm| -> Result<InstanceId, String> {
                let db = dm.db().clone();
                let parent = match explicit {
                    Some(p) => p,
                    None => {
                        let default = entry.as_ref().map(|e| e.parent.as_str()).unwrap_or("");
                        let container = selected.filter(|s| {
                            matches!(
                                dm.class(*s),
                                Some(sentez_types::names::Model | sentez_types::names::Folder)
                            )
                        });
                        match container {
                            Some(c) => c,
                            None => find_container(dm, default)
                                .ok_or_else(|| format!("no {default} in this place"))?,
                        }
                    }
                };
                let parent_class = dm.class(parent).unwrap_or("").to_owned();
                if !parenting::allowed(&db, class, &parent_class) {
                    return Err(format!("Unable to insert {class} into {parent_class}"));
                }
                let id = dm.create(class).map_err(|e| e.to_string())?;
                if let Some(entry) = &entry {
                    for (k, raw) in &entry.props {
                        let v = sentez_project::textprops::parse(&db, class, k, raw)?;
                        dm.set_property(id, k, v).map_err(|e| e.to_string())?;
                    }
                }
                if dm.is_a(id, sentez_types::names::BasePart) {
                    let p = Vector3::new(
                        (point.x / snap).round() * snap,
                        (point.y / snap).round() * snap,
                        (point.z / snap).round() * snap,
                    );
                    dm.set_property(id, sentez_types::names::Position, Variant::Vector3(p))
                        .map_err(|e| e.to_string())?;
                }
                dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
                Ok(id)
            },
        );
        match result {
            Ok(id) => {
                self.selection = vec![id];
                Some(id)
            }
            Err(e) => {
                self.error(e);
                None
            }
        }
    }

    fn movable_selection(&self) -> Vec<InstanceId> {
        let dm = self.dm.borrow();
        self.selection
            .iter()
            .copied()
            .filter(|i| dm.exists(*i) && dm.class(*i).is_some_and(|c| !dm.db().is_service(c)))
            .collect()
    }

    pub fn copy_selection(&mut self) {
        let ids = self.movable_selection();
        if ids.is_empty() {
            return;
        }
        let mut dm = self.dm.borrow_mut();
        for (old, _) in std::mem::take(&mut self.clipboard) {
            if dm.exists(old) {
                dm.destroy(old);
            }
        }
        for id in ids {
            let origin = dm.parent(id);
            if let Some(copy) = dm.clone_instance(id) {
                self.clipboard.push((copy, origin));
            }
        }
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        let keep = self.movable_selection();
        self.selection = keep;
        self.delete_selection();
    }

    /// `into_selection` is Paste Into; otherwise each item returns to its original parent (Workspace if gone).
    pub fn paste(&mut self, into_selection: bool) {
        let items: Vec<(InstanceId, Option<InstanceId>)> = {
            let dm = self.dm.borrow();
            self.clipboard
                .iter()
                .copied()
                .filter(|(c, _)| dm.exists(*c))
                .collect()
        };
        if items.is_empty() {
            return;
        }
        let target = self.primary();
        let created = self.edit("Paste", None, |dm| {
            let mut out = Vec::new();
            for (clip, origin) in items {
                let parent = if into_selection {
                    target
                } else {
                    origin
                        .filter(|o| dm.exists(*o) && dm.is_in_game(*o))
                        .or_else(|| dm.get_service(sentez_types::names::Workspace).ok())
                };
                let Some(parent) = parent else { continue };
                let class = dm.class(clip).unwrap_or("").to_owned();
                let parent_class = dm.class(parent).unwrap_or("").to_owned();
                if !parenting::allowed(&dm.db().clone(), &class, &parent_class) {
                    continue;
                }
                if let Some(copy) = dm.clone_instance(clip) {
                    if dm.set_parent(copy, Some(parent)).is_ok() {
                        out.push(copy);
                    }
                }
            }
            out
        });
        if created.is_empty() {
            self.error("Unable to paste into the selected object");
        } else {
            self.selection = created;
        }
    }

    /// Groups the selection under a new `class` (Model or Folder) next to the first selected item.
    pub fn group_selection(&mut self, class: &str) {
        let ids = self.movable_selection();
        let Some(first) = ids.first().copied() else {
            return;
        };
        let created = self.edit(&format!("Group as {class}"), None, |dm| {
            let parent = dm.parent(first)?;
            let group = dm.create(class).ok()?;
            dm.set_parent(group, Some(parent)).ok()?;
            for id in ids {
                let _ = dm.set_parent(id, Some(group));
            }
            Some(group)
        });
        if let Some(g) = created {
            self.selection = vec![g];
        }
    }

    pub fn ungroup_selection(&mut self) {
        let groups: Vec<InstanceId> = {
            let dm = self.dm.borrow();
            self.movable_selection()
                .into_iter()
                .filter(|i| {
                    dm.is_a(*i, sentez_types::names::Model)
                        || dm.is_a(*i, sentez_types::names::Folder)
                })
                .collect()
        };
        if groups.is_empty() {
            return;
        }
        let freed = self.edit("Ungroup", None, |dm| {
            let mut out = Vec::new();
            for g in groups {
                let Some(parent) = dm.parent(g) else { continue };
                for child in dm.children(g).to_vec() {
                    if dm.set_parent(child, Some(parent)).is_ok() {
                        out.push(child);
                    }
                }
                let _ = dm.set_parent(g, None);
            }
            out
        });
        if !freed.is_empty() {
            self.selection = freed;
        }
    }

    pub fn can_drop(&self, ids: &[InstanceId], parent: InstanceId) -> bool {
        can_drop(&self.dm.borrow(), ids, parent)
    }

    pub fn reparent(&mut self, ids: &[InstanceId], parent: InstanceId) {
        if !self.can_drop(ids, parent) {
            return;
        }
        let ids = ids.to_vec();
        self.edit("Reparent", None, |dm| {
            for id in &ids {
                let _ = dm.set_parent(*id, Some(parent));
            }
        });
    }

    pub fn rename(&mut self, id: InstanceId, name: &str) {
        if self.dm.borrow().name(id) != name {
            self.set_property(
                id,
                sentez_types::names::Name,
                Variant::String(name.to_owned()),
            );
        }
    }

    pub fn save_selection_to(&mut self, path: std::path::PathBuf) {
        let ids = self.movable_selection();
        let json = sentez_project::place::selection_to_json(&self.dm.borrow(), &ids);
        match json
            .map_err(|e| e.to_string())
            .and_then(|j| std::fs::write(&path, j).map_err(|e| e.to_string()))
        {
            Ok(()) => self.info(format!("Saved {}", path.display())),
            Err(e) => self.error(format!("Could not save {}: {e}", path.display())),
        }
    }
}

/// A drop is valid when nothing is a service, nothing moves into itself or its own subtree,
/// and the class rules accept every item under the new parent.
pub fn can_drop(dm: &DataModel, ids: &[InstanceId], parent: InstanceId) -> bool {
    if ids.is_empty() || parent == dm.root() || !dm.exists(parent) {
        return false;
    }
    let db = dm.db();
    let parent_class = dm.class(parent).unwrap_or("");
    ids.iter().all(|id| {
        *id != parent
            && !dm.is_descendant_of(parent, *id)
            && dm
                .class(*id)
                .is_some_and(|c| parenting::allowed(db, c, parent_class))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(s: &EditorSession) -> InstanceId {
        s.dm.borrow().find_service("Workspace").unwrap()
    }

    fn count(s: &EditorSession) -> usize {
        s.dm.borrow().children(workspace(s)).len()
    }

    #[test]
    fn insert_into_obeys_parenting_rules_and_undoes() {
        let mut s = EditorSession::new();
        let lighting = s.dm.borrow_mut().get_service("Lighting").unwrap();
        assert!(s.insert_into("Part", lighting).is_none());
        let ws = workspace(&s);
        let before = count(&s);
        let part = s.insert_into("Part", ws).unwrap();
        assert_eq!(s.primary(), Some(part));
        assert_eq!(count(&s), before + 1);
        s.undo();
        assert_eq!(count(&s), before);
    }

    #[test]
    fn copy_paste_cut_and_paste_into() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let part = s.insert_into("Part", ws).unwrap();
        let before = count(&s);
        s.selection = vec![part];
        s.copy_selection();
        s.paste(false);
        assert_eq!(count(&s), before + 1);
        s.paste(false);
        assert_eq!(count(&s), before + 2);
        let model = s.insert_into("Model", ws).unwrap();
        s.selection = vec![model];
        s.paste(true);
        assert_eq!(s.dm.borrow().children(model).len(), 1);
        s.selection = vec![part];
        s.cut_selection();
        assert!(!s.dm.borrow().children(ws).contains(&part));
        s.paste(false);
        assert!(s.dm.borrow().children(ws).len() >= before + 2);
    }

    #[test]
    fn group_and_ungroup_round_trip_with_undo() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let a = s.insert_into("Part", ws).unwrap();
        let b = s.insert_into("Part", ws).unwrap();
        s.selection = vec![a, b];
        s.group_selection("Model");
        let group = s.primary().unwrap();
        assert_eq!(s.dm.borrow().class(group), Some("Model"));
        assert_eq!(s.dm.borrow().children(group).len(), 2);
        s.ungroup_selection();
        assert_eq!(s.dm.borrow().parent(a), Some(ws));
        assert!(!s.dm.borrow().children(ws).contains(&group));
        s.undo();
        assert_eq!(s.dm.borrow().parent(a), Some(group));
    }

    #[test]
    fn reparent_rejects_cycles_services_and_bad_parents() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let outer = s.insert_into("Model", ws).unwrap();
        let inner = s.insert_into("Model", outer).unwrap();
        assert!(!s.can_drop(&[outer], inner));
        assert!(!s.can_drop(&[outer], outer));
        assert!(!s.can_drop(&[ws], outer));
        let root = s.dm.borrow().root();
        assert!(!s.can_drop(&[outer], root));
        assert!(s.can_drop(&[inner], ws));
        s.reparent(&[inner], ws);
        assert_eq!(s.dm.borrow().parent(inner), Some(ws));
        s.undo();
        assert_eq!(s.dm.borrow().parent(inner), Some(outer));
    }

    #[test]
    fn rename_is_undoable() {
        let mut s = EditorSession::new();
        let part = s.insert_into("Part", workspace(&s)).unwrap();
        s.rename(part, "Floor");
        assert_eq!(s.dm.borrow().name(part), "Floor");
        s.undo();
        assert_eq!(s.dm.borrow().name(part), "Part");
    }
}
