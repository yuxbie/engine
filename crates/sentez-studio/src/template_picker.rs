use crate::session::EditorSession;
#[derive(Default)]
pub struct Picker {
    pub open: bool,
    query: String,
    confirm: Option<usize>,
}
impl Picker {
    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if !self.open {
            self.confirm = None;
            return;
        }
        let mut picked = None;
        let list = sentez_project::templates::builtin();
        egui::Window::new("New from template")
            .open(&mut self.open)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .constrain_to(ctx.screen_rect())
            .show(ctx, |ui| {
                if let Some(i) = self.confirm {
                    ui.label("Discard unsaved changes?");
                    if ui.button("Discard and create").clicked() {
                        picked = Some(i)
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm = None
                    }
                    return;
                }
                ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Find a template"));
                for (i, t) in list.iter().enumerate() {
                    if t.name.to_lowercase().contains(&self.query.to_lowercase()) {
                        ui.group(|ui| {
                            if ui.button(&t.name).clicked() {
                                if s.dirty {
                                    self.confirm = Some(i)
                                } else {
                                    picked = Some(i)
                                }
                            }
                            ui.label(&t.description);
                        });
                    }
                }
            });
        if let Some(i) = picked {
            s.new_place(&list[i]);
            *self = Self::default()
        }
    }
}
#[test]
fn creates_each_local_place() {
    let mut s = EditorSession::new();
    for t in sentez_project::templates::builtin() {
        s.dirty = true;
        s.new_place(&t);
        assert!(!s.dirty && s.path.is_none() && s.selection.is_empty());
    }
}
