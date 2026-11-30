//! Small modal windows: Open, Save As and About.

use crate::state::Core;
use egui::{Align2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    Open,
    SaveAs,
    About,
}

pub struct Dialog {
    pub kind: DialogKind,
    pub path: String,
}

pub fn show(ctx: &egui::Context, core: &mut Core) {
    let Some(mut dialog) = core.dialog.take() else {
        return;
    };
    let title = match dialog.kind {
        DialogKind::Open => "Open from File",
        DialogKind::SaveAs => "Save to File As",
        DialogKind::About => "About Sentez Engine",
    };
    let mut keep = true;
    let mut confirmed = false;
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            match dialog.kind {
                DialogKind::About => {
                    ui.label(format!(
                        "Sentez Engine Studio {}",
                        env!("CARGO_PKG_VERSION")
                    ));
                    ui.label("Rust + egui + wgpu + Luau. No Roblox services.");
                }
                _ => {
                    ui.label("Path to a .snplace file:");
                    ui.add(egui::TextEdit::singleline(&mut dialog.path).desired_width(360.0));
                }
            }
            ui.horizontal(|ui| {
                let ok = if dialog.kind == DialogKind::About {
                    "Close"
                } else {
                    "OK"
                };
                confirmed = ui.button(ok).clicked();
                if dialog.kind != DialogKind::About && ui.button("Cancel").clicked() {
                    keep = false;
                }
            });
        });
    if confirmed {
        let path = std::path::PathBuf::from(dialog.path.trim());
        match dialog.kind {
            DialogKind::Open => core.session.open(path),
            DialogKind::SaveAs => core.session.save_to(path),
            DialogKind::About => {}
        }
        keep = false;
    }
    if keep {
        core.dialog = Some(dialog);
    }
}
