use super::DockTab;
use egui::{Pos2, Rect, Vec2};
use egui_dock::DockState;

/// Layout changes requested from inside the dock UI; applied once the dock is no longer borrowed.
#[derive(Clone, Debug, PartialEq)]
pub enum DockCommand {
    Float(DockTab),
    Redock(DockTab),
    Close(DockTab),
}

const FLOAT_SIZE: Vec2 = Vec2::new(320.0, 380.0);

pub fn apply(state: &mut DockState<DockTab>, command: DockCommand, screen: Rect) {
    match command {
        DockCommand::Float(tab) => {
            let Some(location) = state.find_tab(&tab) else {
                return;
            };
            if !location.0.is_main() {
                return;
            }
            let stagger = 24.0 * state.surfaces_count() as f32;
            let origin = Pos2::new(
                screen.center().x - FLOAT_SIZE.x / 2.0 + stagger,
                screen.center().y - FLOAT_SIZE.y / 2.0 + stagger,
            );
            state.detach_tab(location, Rect::from_min_size(origin, FLOAT_SIZE / 0.8));
        }
        DockCommand::Redock(tab) => {
            let Some((surface, node, index)) = state.find_tab(&tab) else {
                return;
            };
            if surface.is_main() {
                return;
            }
            if let Some(tab) = state.remove_tab((surface, node, index)) {
                state.push_to_first_leaf(tab);
            }
        }
        DockCommand::Close(tab) => {
            if let Some(location) = state.find_tab(&tab) {
                state.remove_tab(location);
            }
        }
    }
}
