use crate::state::StudioState;
use crate::{appearance, frame, icons};
use std::path::PathBuf;

pub struct StudioApp {
    state: StudioState,
}

impl StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> Self {
        icons::install(&cc.egui_ctx);
        appearance::apply(&cc.egui_ctx);
        StudioApp {
            state: StudioState::new(open),
        }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        frame::draw(&mut self.state, ctx);
    }
}
