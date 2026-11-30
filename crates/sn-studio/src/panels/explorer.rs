use super::Panel;
use crate::config;
use crate::session::EditorSession;
use egui::{Color32, RichText};
use sn_types::InstanceId;

#[derive(Default)]
pub struct Explorer {
    filter: String,
}

struct Row {
    name: String,
    class: String,
    children: Vec<InstanceId>,
}

fn badge(db: &sn_reflection::ClassDb, class: &str) -> (&'static str, [u8; 3]) {
    for c in db.ancestry(class) {
        if let Some(rule) = config::icons().iter().find(|r| r.class == c.name) {
            return (&rule.badge, rule.color);
        }
    }
    ("·", [170, 170, 170])
}

impl Explorer {
    fn node(&self, ui: &mut egui::Ui, s: &mut EditorSession, id: InstanceId, depth: usize) {
        let row = {
            let dm = s.dm.borrow();
            let Some(inst) = dm.instance(id) else { return };
            Row {
                name: inst.name().to_owned(),
                class: inst.class.clone(),
                children: inst.children.clone(),
            }
        };
        let filter = self.filter.to_lowercase();
        if !filter.is_empty()
            && row.children.is_empty()
            && !row.name.to_lowercase().contains(&filter)
        {
            return;
        }
        let (glyph, color) = badge(&sn_reflection::embedded(), &row.class);
        let selected = s.selection.contains(&id);

        let mut draw_row = |ui: &mut egui::Ui, s: &mut EditorSession| {
            ui.label(
                RichText::new(glyph)
                    .color(Color32::from_rgb(color[0], color[1], color[2]))
                    .monospace()
                    .strong(),
            );
            let r = ui.selectable_label(selected, &row.name);
            if r.clicked() {
                let additive = ui.input(|i| i.modifiers.command);
                s.select(id, additive);
            }
            if r.double_clicked() {
                s.open_script(id);
            }
            r.context_menu(|ui| {
                if ui.button("Duplicate").clicked() {
                    s.select(id, false);
                    s.duplicate_selection();
                    ui.close_menu();
                }
                if ui.button("Delete").clicked() {
                    s.select(id, false);
                    s.delete_selection();
                    ui.close_menu();
                }
                ui.menu_button("Insert Object", |ui| {
                    for ins in config::insertables() {
                        if ui.button(&ins.class).clicked() {
                            s.select(id, false);
                            s.insert(&ins.class);
                            ui.close_menu();
                        }
                    }
                });
            });
        };

        if row.children.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(ui.spacing().indent);
                draw_row(ui, s);
            });
        } else {
            let cid = ui.make_persistent_id(("explorer", id));
            egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                cid,
                depth == 0 && false,
            )
            .show_header(ui, |ui| draw_row(ui, s))
            .body(|ui| {
                for c in &row.children {
                    self.node(ui, s, *c, depth + 1);
                }
            });
        }
    }
}

impl Panel for Explorer {
    fn id(&self) -> &'static str {
        "explorer"
    }
    fn title(&self) -> &'static str {
        "Explorer"
    }
    fn ui(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("Filter workspace (Ctrl+Shift+X)")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(2.0);
        let roots: Vec<InstanceId> = {
            let dm = s.dm.borrow();
            dm.children(dm.root()).to_vec()
        };
        for r in roots {
            self.node(ui, s, r, 0);
        }
    }
}
