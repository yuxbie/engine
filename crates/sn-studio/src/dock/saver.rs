use super::{persist, DockTab};
use egui_dock::DockState;

/// Writes the layout whenever it changes and nothing is being dragged.
#[derive(Default)]
pub struct LayoutSaver {
    last: String,
}

impl LayoutSaver {
    pub fn remember(&mut self, state: &DockState<DockTab>) {
        self.last = persist::serialize(state).unwrap_or_default();
    }

    pub fn tick(&mut self, ctx: &egui::Context, state: &DockState<DockTab>) {
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let Some(now) = persist::serialize(state) else {
            return;
        };
        if now != self.last {
            if persist::save(&now).is_ok() {
                self.last = now;
            }
        }
    }
}
