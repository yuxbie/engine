mod files;
use crate::session::EditorSession;
use files::*;
use sentez_types::Variant;
use std::{fs, io};
#[derive(Default)]
pub struct Assets {
    query: String,
    selected: String,
    rename: String,
    status: String,
    epoch: u64,
    list: Vec<String>,
    preview: Option<egui::TextureHandle>,
    confirm: bool,
}
fn bytes(s: &EditorSession, id: &str) -> Option<Vec<u8>> {
    if let Some(b) = sentez_render::BUILTINS.iter().find(|x| x.0 == id) {
        return Some(b.2.to_vec());
    }
    fs::read(path(&root(s)?, id)?).ok()
}
impl Assets {
    fn refresh(&mut self, s: &EditorSession) {
        self.list = entries(s);
        self.epoch = s.documents.epoch;
        self.selected.clear();
        self.preview = None;
        self.confirm = false;
    }
    fn apply(&mut self, s: &mut EditorSession, result: io::Result<()>) {
        match result {
            Ok(()) => {
                self.status = "Asset updated".into();
                self.refresh(s);
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        if self.epoch != s.documents.epoch || self.list.is_empty() {
            self.refresh(s);
        }
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search assets")
                    .desired_width(135.),
            );
            if ui.button("Refresh").clicked() {
                self.refresh(s);
            }
            if ui
                .add_enabled(
                    root(s).is_some() && !s.is_playing(),
                    egui::Button::new("Import…"),
                )
                .clicked()
            {
                if let (Some(dir), Some(p)) = (
                    root(s),
                    rfd::FileDialog::new()
                        .add_filter("Assets", &["png", "jpg", "jpeg", "obj", "wav"])
                        .pick_file(),
                ) {
                    let result = fs::read(&p).and_then(|b| {
                        import(
                            &dir,
                            p.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
                            &b,
                        )
                    });
                    self.apply(s, result);
                }
            }
        });
        if root(s).is_none() {
            ui.label("Save as Project Folder to manage local files.");
        }
        ui.label(&self.status);
        ui.columns(2, |cols| {
            let query = self.query.to_lowercase();
            egui::ScrollArea::vertical()
                .id_salt("catalog")
                .show(&mut cols[0], |ui| {
                    for id in &self.list {
                        if id.to_lowercase().contains(&query)
                            && ui.selectable_label(self.selected == *id, id).clicked()
                        {
                            self.selected = id.clone();
                            self.confirm = false;
                            self.rename = id.rsplit('/').next().unwrap_or_default().to_owned();
                            self.preview = bytes(s, id)
                                .and_then(|b| image::load_from_memory(&b).ok())
                                .map(|im| {
                                    let p = im.thumbnail(100, 100).into_rgba8();
                                    ui.ctx().load_texture(
                                        id,
                                        egui::ColorImage::from_rgba_unmultiplied(
                                            [p.width() as usize, p.height() as usize],
                                            &p,
                                        ),
                                        Default::default(),
                                    )
                                });
                        }
                    }
                });
            egui::ScrollArea::vertical()
                .id_salt("asset details")
                .show(&mut cols[1], |ui| self.details(ui, s));
        });
    }
    fn details(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let id = self.selected.clone();
        if id.is_empty() {
            ui.label("Select an asset");
            return;
        }
        if let Some(t) = &self.preview {
            ui.image(t);
        }
        ui.label(&id);
        if ui.button("Copy ID").clicked() {
            ui.ctx().copy_text(id.clone());
        }
        if ui.button("Find uses").clicked() {
            let found = uses(s, &id);
            s.selection = found.iter().map(|v| v.0).collect();
            s.selection.sort_by_key(|id| id.0);
            s.selection.dedup();
            self.status = format!(
                "{} properties on {} objects",
                found.len(),
                s.selection.len()
            );
        }
        let Some(dir) = root(s) else {
            return;
        };
        if s.is_playing() {
            return;
        }
        if let Some((_, name, b)) = sentez_render::BUILTINS.iter().find(|x| x.0 == id) {
            if ui.button("Copy to project").clicked() {
                self.apply(s, import(&dir, name, b));
            }
            return;
        }
        let Some(p) = path(&dir, &id) else {
            ui.label("File missing");
            return;
        };
        ui.text_edit_singleline(&mut self.rename);
        if ui.button("Rename").clicked() {
            let new = self.rename.clone();
            let result = fs::read(&p)
                .and_then(|b| import(p.parent().unwrap(), &new, &b))
                .and_then(|_| fs::remove_file(&p));
            if result.is_ok() {
                let target = format!("{}/{new}", id.rsplit_once('/').unwrap().0);
                let refs = uses(s, &id);
                s.edit("Rename asset", None, |dm| {
                    for (obj, key) in refs {
                        let _ = dm.set_property(obj, &key, Variant::Content(target.clone()));
                    }
                });
            }
            self.apply(s, result);
            return;
        }
        if ui
            .button(if self.confirm {
                "Confirm delete"
            } else {
                "Delete"
            })
            .clicked()
        {
            if !uses(s, &id).is_empty() {
                self.status = "Remove references before deleting".into();
            } else if self.confirm {
                self.apply(s, fs::remove_file(p));
            } else {
                self.confirm = true;
            }
        }
    }
}
pub fn picker(ui: &mut egui::Ui, rect: egui::Rect, s: &EditorSession) -> Option<String> {
    let mut selected = None;
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.menu_button("…", |ui| {
            egui::ScrollArea::vertical()
                .max_height(240.)
                .show(ui, |ui| {
                    for id in entries(s) {
                        if ui.button(&id).clicked() {
                            selected = Some(id);
                            ui.close_menu();
                        }
                    }
                });
        });
    });
    selected
}
