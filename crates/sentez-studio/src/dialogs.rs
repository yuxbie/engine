use crate::app::StudioApp;
use egui::Align2;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum DialogKind {
    Open,
    SaveAs,
    SaveModel,
    About,
}

pub struct Dialog {
    kind: DialogKind,
    path: String,
}

impl Dialog {
    pub fn open() -> Self {
        Self {
            kind: DialogKind::Open,
            path: String::new(),
        }
    }
    pub fn save_as(path: String) -> Self {
        Self {
            kind: DialogKind::SaveAs,
            path,
        }
    }
    pub fn save_model() -> Self {
        Self {
            kind: DialogKind::SaveModel,
            path: "Model.snmodel".into(),
        }
    }
    pub fn about() -> Self {
        Self {
            kind: DialogKind::About,
            path: String::new(),
        }
    }
}

impl StudioApp {
    pub fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.dialog else { return };
        let mut visible = true;
        let mut close = false;
        let mut submit: Option<(DialogKind, String)> = None;
        let title = match d.kind {
            DialogKind::Open => "Open place",
            DialogKind::SaveAs => "Save place as",
            DialogKind::SaveModel => "Save selection as",
            DialogKind::About => "About Sentez Engine",
        };
        egui::Window::new(title)
            .open(&mut visible)
            .constrain_to(ctx.screen_rect())
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                if d.kind == DialogKind::About {
                    ui.label("Sentez Engine Studio: an open, Roblox-API-compatible game engine.");
                    ui.label("No Roblox servers. Games ship as standalone executables.");
                    ui.label(
                        "API dump: Roblox public API. Icons: Tabler (MIT). Font: Inter (OFL).",
                    );
                } else {
                    ui.label(if d.kind == DialogKind::SaveModel {
                        "Path of the .snmodel file:"
                    } else {
                        "Path to a .snplace file:"
                    });
                    let r = ui.add(egui::TextEdit::singleline(&mut d.path).desired_width(360.0));
                    r.request_focus();
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit = Some((d.kind, d.path.clone()));
                    }
                }
                ui.horizontal(|ui| {
                    if d.kind != DialogKind::About && ui.button("OK").clicked() {
                        submit = Some((d.kind, d.path.clone()));
                    }
                    let label = if d.kind == DialogKind::About {
                        "Close"
                    } else {
                        "Cancel"
                    };
                    if ui.button(label).clicked() {
                        close = true;
                    }
                });
            });
        if let Some((kind, path)) = submit {
            let p = PathBuf::from(path.trim());
            match kind {
                DialogKind::Open => self.session.open(p),
                DialogKind::SaveAs => self.session.save_to(p),
                DialogKind::SaveModel => self.session.save_selection_to(p),
                DialogKind::About => {}
            }
            close = true;
        }
        if close || !visible {
            self.dialog = None;
        }
    }
}
