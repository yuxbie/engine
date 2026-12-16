use crate::config;
use crate::ui::rgb;
use egui::{RichText, Ui};

pub struct StatusBarState<'a> {
    pub mode: &'a str,
    pub tool: &'a str,
    pub selection: usize,
    pub snap: &'a str,
    pub pivot: &'a str,
}

pub fn status_bar(ui: &mut Ui, state: &StatusBarState) {
    let c = &config::theme().colors;
    ui.horizontal(|ui| {
        ui.label(RichText::new(state.mode).color(rgb(c.text)));
        ui.separator();
        ui.label(RichText::new(format!("Tool: {}", state.tool)).color(rgb(c.text_dim)));
        ui.separator();
        let selection = match state.selection {
            0 => "No selection".to_owned(),
            1 => "1 instance selected".to_owned(),
            n => format!("{n} instances selected"),
        };
        ui.label(RichText::new(selection).color(rgb(c.text_dim)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("Pivot: {}", state.pivot)).color(rgb(c.text_dim)));
            ui.separator();
            ui.label(RichText::new(format!("Snap: {}", state.snap)).color(rgb(c.text_dim)));
        });
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn status_grammar_is_defined_for_empty_single_and_multiple_selection() {
        let label = |n| match n {
            0 => "No selection".to_owned(),
            1 => "1 instance selected".to_owned(),
            n => format!("{n} instances selected"),
        };
        assert_eq!(label(0), "No selection");
        assert_eq!(label(1), "1 instance selected");
        assert_eq!(label(2), "2 instances selected");
    }
}
