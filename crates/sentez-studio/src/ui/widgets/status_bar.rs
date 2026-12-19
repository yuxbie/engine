use crate::config;
use crate::ui::rgb;
use egui::{RichText, Ui};

pub struct StatusBarState<'a> {
    pub mode: &'a str,
    pub tool: &'a str,
    pub selection: usize,
    pub parts: Option<usize>,
    pub eye: [f32; 3],
    pub snap: &'a str,
    pub pivot: &'a str,
}

pub fn status_bar(ui: &mut Ui, state: &StatusBarState) {
    let c = &config::theme().colors;
    ui.horizontal_centered(|ui| {
        if state.mode == "Play" {
            ui.label(
                RichText::new(format!("● {}", state.mode))
                    .color(rgb(c.error))
                    .strong(),
            );
            ui.separator();
        }
        ui.label(RichText::new(format!("{} tool", state.tool)).color(rgb(c.accent)));
        ui.separator();
        ui.label(selection(state.selection));
        ui.separator();
        if let Some(parts) = state.parts {
            ui.label(format!("{parts} parts"));
            ui.separator();
            let [x, y, z] = state.eye;
            ui.label(format!("Camera {x:.1}, {y:.1}, {z:.1}"));
            ui.separator();
            ui.label(format!("Snap {}", state.snap));
            ui.separator();
            ui.label(state.pivot);
        }
    });
}
fn selection(n: usize) -> String {
    format!("{n} selected")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_count() {
        assert_eq!(selection(0), "0 selected");
        assert_eq!(selection(2), "2 selected");
    }
}
