use super::DockTab;
use crate::config::{self, PanelSpec};
use egui_dock::{DockState, NodeIndex};
use std::collections::HashMap;

/// Viewport in the centre; every `[[panel]]` in the layout file split off its side.
pub fn build(panels: &[PanelSpec]) -> DockState<DockTab> {
    let mut state = DockState::new(vec![DockTab::Viewport]);
    let tree = state.main_surface_mut();
    let mut center = NodeIndex::root();
    let mut placed: HashMap<&str, NodeIndex> = HashMap::new();
    for p in panels {
        let tab = vec![DockTab::Panel(p.id.clone())];
        if let Some(node) = p.spot.strip_prefix("tab:").and_then(|id| placed.get(id)) {
            tree[*node].append_tab(tab[0].clone());
            if let egui_dock::Node::Leaf { active, .. } = &mut tree[*node] {
                *active = egui_dock::TabIndex(0);
            }
            continue;
        }
        let size = p.size.unwrap_or(0.25).clamp(0.05, 0.95);
        let node = if let Some(parent) = p.below.as_deref().and_then(|b| placed.get(b)) {
            let fraction = p.fraction.unwrap_or(0.5).clamp(0.05, 0.95);
            let [_, new] = tree.split_below(*parent, fraction, tab);
            new
        } else {
            match p.spot.as_str() {
                "bottom" => {
                    let [old, new] = tree.split_below(center, 1.0 - size, tab);
                    center = old;
                    new
                }
                "left" => {
                    let [old, new] = tree.split_left(center, size, tab);
                    center = old;
                    new
                }
                _ => {
                    let [old, new] = tree.split_right(center, 1.0 - size, tab);
                    center = old;
                    new
                }
            }
        };
        placed.insert(&p.id, node);
    }
    state
}

pub fn default_state() -> DockState<DockTab> {
    build(config::layout())
}
