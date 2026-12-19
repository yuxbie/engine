mod browser;
mod thumbnails;
use browser::L;
pub(super) struct AssetPath(pub String);
mod files;
use crate::session::EditorSession;
use files::*;
use sentez_types::Variant;
use std::{fs, io};
#[derive(Default)]
pub struct Assets {
    worker: Option<thumbnails::Worker>,
    query: String,
    thumbs: std::collections::HashMap<String, Option<egui::TextureHandle>>,
    filter: usize,
    scope: String,
    rows: bool,
    zoom: f32,
    focus_rename: bool,
    size: Option<usize>,
    usages: Vec<(sentez_types::InstanceId, String)>,
    selected: String,
    rename: String,
    status: String,
    epoch: u64,
    list: Vec<String>,
    preview: Option<egui::TextureHandle>,
    confirm: bool,
}
impl Assets {
    pub(super) fn import_file(&mut self, s: &mut EditorSession) {
        if root(s).is_none() {
            s.error("Save as Project Folder before importing");
            return;
        }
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
            if let Err(e) = &result {
                s.error(e.to_string());
            } else {
                s.info("Asset imported");
            }
            self.apply(s, result);
        }
    }
    fn refresh(&mut self, s: &EditorSession) {
        self.worker = None;
        self.thumbs.clear();
        self.usages.clear();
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
        if let Some(worker) = &self.worker {
            while let Ok((id, image)) = worker.replies.try_recv() {
                let handle = thumbnails::upload(ui.ctx(), &id, image);
                if id == self.selected {
                    self.preview = handle.clone();
                }
                self.thumbs.insert(id, handle);
            }
        }
        if self.zoom == 0. {
            self.zoom = L.initial;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search assets")
                    .desired_width(135.),
            );
            egui::ComboBox::from_id_salt("asset_kind")
                .selected_text(&L.filters[self.filter])
                .show_ui(ui, |ui| {
                    for (i, t) in L.filters.iter().enumerate() {
                        ui.selectable_value(&mut self.filter, i, t);
                    }
                });
            ui.selectable_value(&mut self.rows, false, "Grid");
            ui.selectable_value(&mut self.rows, true, "List");
            ui.add(
                egui::Slider::new(&mut self.zoom, L.min..=L.max)
                    .show_value(false)
                    .text("Preview"),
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
                self.import_file(s);
            }
        });
        if root(s).is_none() {
            ui.label("Save as Project Folder to manage local files.");
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
        ui.separator();
        self.panes(ui, s);
    }
    fn details(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let id = self.selected.clone();
        if id.is_empty() {
            ui.label("Select an asset");
            return;
        }
        if let Some(t) = &self.preview {
            ui.add(egui::Image::new(t).max_width(ui.available_width()));
        }
        ui.label(&id);
        if let Some(size) = self.size {
            ui.weak(format!(
                "{} · {size} bytes",
                id.rsplit('.').next().unwrap_or_default().to_uppercase()
            ));
        }
        for (obj, k) in &self.usages {
            let path = s.dm.borrow().full_name(*obj);
            if ui.link(format!("{path}.{k}")).clicked() {
                s.select(*obj, false);
            }
        }
        if ui.button("Copy ID").clicked() {
            ui.ctx().copy_text(id.clone());
        }
        if ui.button("Find uses").clicked() {
            self.find(s);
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
        let response = ui.text_edit_singleline(&mut self.rename);
        if std::mem::take(&mut self.focus_rename) {
            response.request_focus();
            response.scroll_to_me(None);
        }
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
