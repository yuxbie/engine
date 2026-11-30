use super::Tab;
use crate::config::{layout, PanelSpec};
use egui_dock::{DockState, NodeIndex};

const CENTER: &str = "center";
const DEFAULT_SIZE: f32 = 0.25;

pub fn build() -> DockState<Tab> {
    let specs = &layout().panel;
    let center = specs
        .iter()
        .find(|p| p.spot == CENTER)
        .expect("layout.toml needs a center panel");
    let mut dock = DockState::new(vec![Tab::panel(&center.key)]);
    for spec in specs.iter().filter(|p| p.spot != CENTER) {
        place(&mut dock, spec);
    }
    dock
}

pub fn place(dock: &mut DockState<Tab>, spec: &PanelSpec) {
    let tab = Tab::panel(&spec.key);
    let keep = 1.0 - spec.size.unwrap_or(DEFAULT_SIZE);
    let node_of = |key: &str| dock.find_tab(&Tab::panel(key)).map(|(_, node, _)| node);
    let below = spec.below.as_deref().and_then(node_of);
    let centre = layout()
        .panel
        .iter()
        .find(|p| p.spot == CENTER)
        .and_then(|p| node_of(&p.key));
    let tree = dock.main_surface_mut();
    match (below, spec.spot.as_str()) {
        (Some(node), _) => {
            tree.split_below(node, keep, vec![tab]);
        }
        (None, "right") => {
            tree.split_right(NodeIndex::root(), keep, vec![tab]);
        }
        (None, "left") => {
            tree.split_left(NodeIndex::root(), keep, vec![tab]);
        }
        (None, "bottom") => {
            tree.split_below(centre.unwrap_or(NodeIndex::root()), keep, vec![tab]);
        }
        _ => tree.push_to_first_leaf(tab),
    }
}

pub fn is_open(dock: &DockState<Tab>, key: &str) -> bool {
    dock.find_tab(&Tab::panel(key)).is_some()
}

pub fn toggle(dock: &mut DockState<Tab>, key: &str) {
    if let Some(loc) = dock.find_tab(&Tab::panel(key)) {
        dock.remove_tab(loc);
    } else if let Some(spec) = layout().panel.iter().find(|p| p.key == key) {
        place(dock, spec);
    }
}
