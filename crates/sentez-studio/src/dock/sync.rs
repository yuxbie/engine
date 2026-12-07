use super::DockTab;
use egui_dock::DockState;
use sentez_types::InstanceId;

pub fn panel_open(state: &DockState<DockTab>, id: &str) -> bool {
    state.find_tab(&DockTab::Panel(id.to_owned())).is_some()
}

pub fn toggle_panel(state: &mut DockState<DockTab>, id: &str) {
    let tab = DockTab::Panel(id.to_owned());
    match state.find_tab(&tab) {
        Some(location) => {
            state.remove_tab(location);
        }
        None => state.push_to_focused_leaf(tab),
    }
}

/// Opens a document tab for each open script and drops the ones that were closed elsewhere.
pub fn sync_scripts(state: &mut DockState<DockTab>, open: &[InstanceId]) {
    let stale: Vec<DockTab> = state
        .iter_all_tabs()
        .filter_map(|(_, t)| match t {
            DockTab::Script(id) if !open.contains(id) => Some(t.clone()),
            _ => None,
        })
        .collect();
    for tab in stale {
        if let Some(location) = state.find_tab(&tab) {
            state.remove_tab(location);
        }
    }
    for id in open {
        let tab = DockTab::Script(*id);
        if state.find_tab(&tab).is_some() {
            continue;
        }
        if let Some((surface, node, _)) = state.find_tab(&DockTab::Viewport) {
            state.set_focused_node_and_surface((surface, node));
        }
        state.push_to_focused_leaf(tab);
    }
}
