use super::*;
use egui::{Button, ScrollArea, Ui};
#[derive(serde::Deserialize)]
pub(super) struct Layout {
    pub min: f32,
    pub max: f32,
    pub queue_capacity: usize,
    pub max_image_side: u32,
    pub initial: f32,
    sidebar: f32,
    details: f32,
    pub filters: [String; 4],
    actions: [String; 4],
}
pub(super) static L: std::sync::LazyLock<Layout> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../../../data/theme/assets.toml")).unwrap()
});
pub(super) fn kind(id: &str) -> usize {
    match id
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" | "png" => 1,
        "wav" => 2,
        "obj" => 3,
        _ => 0,
    }
}
fn folders(ids: &[String]) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for id in ids {
        if let Some((scheme, path)) = id.split_once("://") {
            let mut base = format!("{scheme}://");
            for part in path.split('/').take(path.matches('/').count()) {
                base.push_str(part);
                base.push('/');
                out.insert(base.clone());
            }
        }
    }
    out
}
impl Assets {
    fn select(&mut self, s: &EditorSession, id: &str) {
        self.selected = id.into();
        self.rename = id.rsplit('/').next().unwrap_or_default().into();
        self.confirm = false;
        self.preview = self.thumbs.get(id).cloned().flatten();
        self.size = sentez_render::BUILTINS
            .iter()
            .find(|b| b.0 == id)
            .map(|b| b.2.len())
            .or_else(|| {
                fs::metadata(path(&root(s)?, id)?)
                    .ok()
                    .map(|m| m.len() as usize)
            });
        self.usages = uses(s, id);
    }
    fn browse(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let query = self.query.to_lowercase();
        let ids: Vec<_> = self
            .list
            .iter()
            .filter(|id| {
                id.starts_with(&self.scope)
                    && (self.filter == 0 || kind(id) == self.filter)
                    && id.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();
        if ids.is_empty() {
            ui.weak("No matching assets");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for id in ids {
                let name = id.rsplit('/').next().unwrap_or_default();
                let size = if self.rows {
                    egui::vec2(ui.max_rect().width().max(self.zoom), 30.)
                } else {
                    egui::vec2(self.zoom, self.zoom + 24.)
                };
                if self.rows {
                    ui.end_row();
                }
                let (r, res) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
                if !ui.is_rect_visible(r) {
                    continue;
                }
                if kind(&id) == 1 && !self.thumbs.contains_key(&id) {
                    if ui
                        .ctx()
                        .data(|d| d.get_temp::<bool>(egui::Id::new("snapshot_assets")))
                        .unwrap_or(false)
                    {
                        let image = thumbnails::decode(&id, root(s).as_deref());
                        self.thumbs
                            .insert(id.clone(), thumbnails::upload(ui.ctx(), &id, image));
                    } else {
                        let worker = self
                            .worker
                            .get_or_insert_with(|| thumbnails::Worker::new(ui.ctx().clone()));
                        if worker.submit(&id, root(s)) {
                            self.thumbs.insert(id.clone(), None);
                        }
                    }
                }
                let texture = self.thumbs.get(&id).and_then(Option::as_ref);
                let v = ui.style().interact_selectable(&res, self.selected == id);
                let p = ui.painter_at(r);
                p.rect_filled(r, 4., v.weak_bg_fill);
                let edge = if self.rows { r.height() } else { r.width() };
                let img = egui::Rect::from_min_size(r.min, egui::Vec2::splat(edge)).shrink(3.);
                if let Some(t) = texture {
                    egui::Image::new(t).paint_at(ui, img);
                } else {
                    p.text(
                        img.center(),
                        egui::Align2::CENTER_CENTER,
                        &L.filters[kind(&id)],
                        egui::FontId::default(),
                        v.text_color(),
                    );
                }
                let pos = if self.rows {
                    r.left_center() + egui::vec2(edge + 5., 0.)
                } else {
                    r.left_bottom()
                        + egui::vec2(
                            sentez_render::ui_data::ASSET_LABEL_X,
                            sentez_render::ui_data::ASSET_LABEL_Y,
                        )
                };
                p.text(
                    pos,
                    egui::Align2::LEFT_CENTER,
                    name,
                    egui::TextStyle::Body.resolve(ui.style()),
                    v.text_color(),
                );
                if res.clicked() || res.secondary_clicked() {
                    self.select(s, &id);
                }
                res.dnd_set_drag_payload(AssetPath(id.clone()));
                res.context_menu(|ui| {
                    for (i, label) in L.actions.iter().enumerate() {
                        if ui
                            .add_enabled(
                                i >= 2 || (!s.is_playing() && id.starts_with("project://")),
                                Button::new(label),
                            )
                            .clicked()
                        {
                            self.select(s, &id);
                            match i {
                                0 => self.focus_rename = true,
                                1 => self.confirm = true,
                                2 => ui.ctx().copy_text(id.clone()),
                                _ => self.find(s),
                            }
                            ui.close_menu();
                        }
                    }
                });
                res.on_hover_text(id);
            }
        });
    }
    pub(super) fn find(&mut self, s: &mut EditorSession) {
        self.usages = uses(s, &self.selected);
        s.selection = self.usages.iter().map(|v| v.0).collect();
        s.selection.sort_by_key(|id| id.0);
        s.selection.dedup();
        self.status = format!(
            "{} properties on {} objects",
            self.usages.len(),
            s.selection.len()
        );
    }
    pub(super) fn panes(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let w = ui.available_width();
        let left = L.sidebar.min(w * 0.2);
        let right = L.details.min(w * 0.3);
        let h = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(left);
                    ScrollArea::vertical().id_salt("folders").show(ui, |ui| {
                        ui.selectable_value(&mut self.scope, String::new(), "All assets");
                        let paths = folders(&self.list);
                        for (id, label) in [("builtin://", "Built-in"), ("project://", "Project")] {
                            ui.selectable_value(&mut self.scope, id.into(), label);
                            for f in paths.iter().filter(|f| f.starts_with(id)) {
                                ui.indent(f, |ui| {
                                    ui.selectable_value(
                                        &mut self.scope,
                                        f.clone(),
                                        f.trim_start_matches(id).trim_end_matches('/'),
                                    );
                                });
                            }
                        }
                    });
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2((w - left - right - 42.).max(self.zoom), h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_salt("grid")
                        .show(ui, |ui| self.browse(ui, s));
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2(right, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(right);
                    ScrollArea::vertical()
                        .id_salt("detail")
                        .show(ui, |ui| self.details(ui, s));
                },
            );
        });
    }
}
#[test]
fn nested_catalog() {
    assert_eq!(kind("project://a.WAV"), 2);
    assert_eq!(kind("project://x.obj"), 3);
    assert_eq!(folders(&["project://a/b/c.png".into()]).len(), 2);
}
#[test]
fn render_populated_browser() {
    let mut panel = Assets::default();
    let mut session = EditorSession::new();
    let ctx = egui::Context::default();
    for rows in [false, true] {
        panel.rows = rows;
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| panel.show(ui, &mut session));
        });
        assert!(!panel.list.is_empty());
    }
}
