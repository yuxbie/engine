use crate::session::EditorSession;
use sentez_luau::{LuauRuntime, RunMode};
#[derive(Default)]
pub struct CommandBar {
    pub open: bool,
    text: String,
    history: Vec<String>,
    saved: Vec<String>,
}
fn run(s: &mut EditorSession, text: &str) {
    if let Some(p) = &s.play {
        let _ = p.runtime.run_source(text, "Command Bar", None);
        return;
    }
    let rt = match LuauRuntime::new(s.dm.clone(), s.log.clone(), RunMode::Edit) {
        Ok(rt) => rt,
        Err(e) => {
            s.error(e.to_string());
            return;
        }
    };
    s.dm.borrow_mut().begin_recording();
    let _ = rt.run_source(text, "Command Bar", None);
    rt.shutdown();
    let ops = s.dm.borrow_mut().end_recording();
    if !ops.is_empty() {
        s.history.commit("Command Bar", ops);
        s.dirty = true;
        s.prune()
    }
}
impl CommandBar {
    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if !self.open {
            return;
        }
        egui::TopBottomPanel::bottom("commands")
            .resizable(true)
            .default_height(crate::config::theme().metrics.command_height)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (title, entries) in [("History", &self.history), ("Saved", &self.saved)] {
                        ui.menu_button(title, |ui| {
                            if entries.is_empty() {
                                ui.weak("Empty");
                            }
                            for cmd in entries.iter().rev() {
                                if ui.button(cmd).clicked() {
                                    self.text.clone_from(cmd);
                                    ui.close_menu()
                                }
                            }
                        });
                    }
                    let r = ui.add_sized(
                        [
                            (ui.available_width() - 150.).max(80.),
                            ui.available_height(),
                        ],
                        egui::TextEdit::multiline(&mut self.text)
                            .code_editor()
                            .desired_rows(1)
                            .hint_text("Run Luau")
                            .return_key(Some(egui::KeyboardShortcut::new(
                                egui::Modifiers::SHIFT,
                                sentez_render::ui_data::COMMAND_BAR_ACCEPT,
                            ))),
                    );
                    let enter = r.has_focus()
                        && ui.input_mut(|i| {
                            i.consume_key(
                                egui::Modifiers::NONE,
                                sentez_render::ui_data::COMMAND_BAR_ACCEPT,
                            )
                        });
                    let cmd = self.text.trim().to_owned();
                    if (ui.button("Run").clicked() || enter) && !cmd.is_empty() {
                        s.info(format!("> {cmd}"));
                        run(s, &cmd);
                        self.history.retain(|v| v != &cmd);
                        self.history.push(cmd.clone());
                        if self.history.len() > 100 {
                            self.history.remove(0);
                        }
                        self.text.clear();
                        r.request_focus()
                    }
                    if ui
                        .button(if self.saved.contains(&cmd) {
                            "Unsave"
                        } else {
                            "Save"
                        })
                        .clicked()
                        && !cmd.is_empty()
                    {
                        if self.saved.contains(&cmd) {
                            self.saved.retain(|v| v != &cmd)
                        } else {
                            self.saved.push(cmd)
                        }
                    }
                    if ui.button("×").clicked() {
                        self.open = false
                    }
                });
            });
    }
}
#[test]
fn command_is_undoable() {
    let mut s = EditorSession::new();
    run(&mut s, "workspace.Name = 'Edited'");
    assert!(s.history.can_undo());
    s.undo();
    assert!(s.history.can_redo());
}
