use crate::config;
use sentez_dom::DataModel;
use sentez_types::InstanceId;
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct Row {
    pub id: InstanceId,
    pub depth: usize,
    pub parent: Option<InstanceId>,
    pub has_children: bool,
    pub open: bool,
}

/// Studio's sibling order: services in the configured order, then by name A-Z.
pub fn sorted_children(dm: &DataModel, id: InstanceId) -> Vec<InstanceId> {
    let order = &config::explorer().service_order;
    let at_root = id == dm.root();
    let mut kids = dm.children(id).to_vec();
    kids.sort_by_cached_key(|k| {
        let rank = if at_root {
            dm.class(*k)
                .and_then(|c| order.iter().position(|o| o == c))
                .unwrap_or(order.len())
        } else {
            0
        };
        (rank, dm.name(*k).to_lowercase())
    });
    kids
}

fn matches(dm: &DataModel, id: InstanceId, needle: &str) -> bool {
    dm.name(id).to_lowercase().contains(needle)
        || dm
            .class(id)
            .is_some_and(|c| c.to_lowercase().contains(needle))
}

fn collect(
    dm: &DataModel,
    expanded: &HashSet<InstanceId>,
    id: InstanceId,
    parent: Option<InstanceId>,
    depth: usize,
    needle: &str,
    out: &mut Vec<Row>,
) -> bool {
    let children = sorted_children(dm, id);
    let filtering = !needle.is_empty();
    let start = out.len();
    let open = filtering || expanded.contains(&id);
    out.push(Row {
        id,
        depth,
        parent,
        has_children: !children.is_empty(),
        open,
    });
    let mut any_child = false;
    if open {
        for c in children {
            any_child |= collect(dm, expanded, c, Some(id), depth + 1, needle, out);
        }
    }
    let keep = !filtering || any_child || matches(dm, id, needle);
    if !keep {
        out.truncate(start);
    }
    keep
}

pub fn rows(dm: &DataModel, expanded: &HashSet<InstanceId>, filter: &str) -> Vec<Row> {
    let needle = filter.trim().to_lowercase();
    let mut out = Vec::new();
    for c in sorted_children(dm, dm.root()) {
        collect(dm, expanded, c, None, 0, &needle, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::EditorSession;

    fn workspace(s: &EditorSession) -> InstanceId {
        s.dm.borrow().find_service("Workspace").unwrap()
    }

    #[test]
    fn services_start_collapsed_and_expand_on_demand() {
        let s = EditorSession::new();
        let mut expanded = HashSet::new();
        let collapsed = rows(&s.dm.borrow(), &expanded, "");
        assert!(collapsed.iter().all(|r| r.depth == 0));
        expanded.insert(workspace(&s));
        assert!(rows(&s.dm.borrow(), &expanded, "").len() > collapsed.len());
    }

    #[test]
    fn workspace_is_listed_before_other_services() {
        let s = EditorSession::new();
        let dm = s.dm.borrow();
        let first = rows(&dm, &HashSet::new(), "")[0].id;
        assert_eq!(dm.class(first), Some("Workspace"));
    }

    #[test]
    fn search_keeps_matches_with_their_ancestors() {
        let s = EditorSession::new();
        let dm = s.dm.borrow();
        let found = rows(&dm, &HashSet::new(), "baseplate");
        let names: Vec<&str> = found.iter().map(|r| dm.name(r.id)).collect();
        assert_eq!(names, ["Workspace", "Baseplate"]);
        assert_eq!(found[1].parent, Some(found[0].id));
    }

    #[test]
    fn children_sort_by_name_ignoring_case() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        for n in ["b", "A", "c"] {
            let id = s.insert_into("Folder", ws).unwrap();
            s.rename(id, n);
        }
        let dm = s.dm.borrow();
        let names: Vec<&str> = sorted_children(&dm, ws)
            .into_iter()
            .map(|i| dm.name(i))
            .filter(|n| ["A", "b", "c"].contains(n))
            .collect();
        assert_eq!(names, ["A", "b", "c"]);
    }
}
