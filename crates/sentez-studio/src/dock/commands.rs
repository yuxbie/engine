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

fn bounded(rect: Rect, screen: Rect) -> Rect {
    let min: Vec2 = crate::config::theme().metrics.float_min.into();
    let size = rect.size().max(min).min(screen.size());
    Rect::from_min_size(rect.min.max(screen.min).min(screen.max - size), size)
}
pub fn constrain(state: &mut DockState<DockTab>, screen: Rect) {
    for index in 1..state.surfaces_count() {
        if let Some(w) = state.get_window_state_mut(egui_dock::SurfaceIndex(index)) {
            let r = w.rect();
            if !r.is_finite() || !r.is_positive() || w.dragged() {
                continue;
            }
            let next = bounded(r, screen);
            if next.min != r.min {
                w.set_position(next.min);
            }
            if (next.size() - r.size()).length() > f32::EPSILON {
                w.set_size(next.size());
            }
        }
    }
}
pub fn apply(state: &mut DockState<DockTab>, command: DockCommand, screen: Rect) {
    match command {
        DockCommand::Float(tab) => {
            let Some(location) = state.find_tab(&tab) else {
                return;
            };
            if !location.0.is_main() {
                return;
            }
            let m = &crate::config::theme().metrics;
            let size: Vec2 = m.float_size.into();
            let stagger = m.float_stagger * state.surfaces_count() as f32;
            let origin = Pos2::new(
                screen.center().x - size.x / 2.0 + stagger,
                screen.center().y - size.y / 2.0 + stagger,
            );
            if tab == DockTab::Viewport {
                return;
            }
            let r = bounded(Rect::from_min_size(origin, size), screen);
            state.detach_tab(location, Rect::from_min_size(r.min, r.size() / 0.8));
        }
        DockCommand::Redock(tab) => {
            let Some((surface, node, index)) = state.find_tab(&tab) else {
                return;
            };
            if surface.is_main() {
                return;
            }
            if let Some(tab) = state.remove_tab((surface, node, index)) {
                if matches!(tab, DockTab::Script(_)) {
                    if let Some((s, n, _)) = state.find_tab(&DockTab::Viewport) {
                        state.set_focused_node_and_surface((s, n));
                    }
                    state.push_to_focused_leaf(tab);
                } else {
                    state.push_to_first_leaf(tab);
                }
            }
        }
        DockCommand::Close(tab) => {
            if let Some(location) = state.find_tab(&tab) {
                state.remove_tab(location);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clamp_to_small_and_offset_screens() {
        let screen = Rect::from_min_size(Pos2::new(50., 30.), Vec2::new(600., 400.));
        let tiny = Rect::from_min_size(Pos2::new(-200., 900.), Vec2::splat(12.));
        let b = bounded(tiny, screen);
        assert!(screen.contains_rect(b));
        assert_eq!(
            b.size(),
            Vec2::from(crate::config::theme().metrics.float_min)
        );
        assert_eq!(bounded(screen, tiny), tiny);
    }
}
