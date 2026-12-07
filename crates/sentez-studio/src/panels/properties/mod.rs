//! The Properties panel: search, collapsible categories, name/value columns and typed editors.

mod collect;
mod components;
mod editors;
mod format;

use crate::config;
use crate::session::EditorSession;
use crate::ui::rgb;
use crate::ui::widgets::{column_splitter, icon_button, section_header};
use collect::Row;
use editors::Edit;
use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, Vec2};
use sentez_types::InstanceId;
use std::collections::HashSet;

pub struct Properties {
    filter: String,
    closed: HashSet<String>,
    expanded: HashSet<String>,
    selected_row: Option<String>,
    split: f32,
    seeded: bool,
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            filter: String::new(),
            closed: HashSet::new(),
            expanded: HashSet::new(),
            selected_row: None,
            split: config::properties_layout().name_column_fraction,
            seeded: false,
        }
    }
}

fn apply(s: &mut EditorSession, ids: &[InstanceId], name: &str, edit: Edit) {
    let key = format!("{}.{name}", ids[0]);
    let error = s.edit(&format!("Set {name}"), Some(key), |dm| {
        let mut first_error = None;
        for &id in ids {
            let value = match &edit {
                Edit::Whole(v) => Some(v.clone()),
                Edit::Component(i, x) => dm
                    .property(id, name)
                    .and_then(|cur| components::set(&cur, *i, *x)),
            };
            if let Some(v) = value {
                if let Err(e) = dm.set_property(id, name, v) {
                    first_error.get_or_insert(e.to_string());
                }
            }
        }
        first_error
    });
    if let Some(e) = error {
        s.error(e);
    }
}

impl Properties {
    pub fn title(&self, s: &EditorSession) -> String {
        match s.selection.len() {
            0 => "Properties".into(),
            1 => {
                let id = s.selection[0];
                let dm = s.dm.borrow();
                format!(
                    "Properties - {} \"{}\"",
                    dm.class(id).unwrap_or("?"),
                    dm.name(id)
                )
            }
            n => format!("Properties - {n} selected"),
        }
    }

    fn search_box(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let clear = !self.filter.is_empty();
            let width = ui.available_width() - if clear { 26.0 } else { 0.0 };
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Filter Properties (Ctrl+Shift+P)")
                    .desired_width(width),
            );
            if clear && icon_button(ui, "x", 22.0, "Clear filter").clicked() {
                self.filter.clear();
            }
        });
        ui.add_space(2.0);
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if !std::mem::replace(&mut self.seeded, true) {
            self.closed
                .extend(config::properties_layout().collapsed.iter().cloned());
        }
        self.search_box(ui);
        let ids: Vec<InstanceId> = s.selection.clone();
        if ids.is_empty() {
            return;
        }
        let needle = self.filter.to_lowercase();
        let groups = collect::collect(s, &ids);
        let body = ui.available_rect_before_wrap();
        let mut edits: Vec<(String, Edit)> = Vec::new();
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (category, rows) in &groups {
                    let rows: Vec<&Row> = rows
                        .iter()
                        .filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle))
                        .collect();
                    if rows.is_empty() {
                        continue;
                    }
                    let open = !needle.is_empty() || !self.closed.contains(category);
                    if section_header(ui, category, open) && !self.closed.remove(category) {
                        self.closed.insert(category.clone());
                    }
                    if !open {
                        continue;
                    }
                    for row in rows {
                        self.row(ui, row, &mut edits);
                    }
                }
            });
        column_splitter(ui, ui.id().with("props_split"), body, &mut self.split);
        for (name, edit) in edits {
            apply(s, &ids, &name, edit);
        }
    }

    fn row(&mut self, ui: &mut Ui, row: &Row, edits: &mut Vec<(String, Edit)>) {
        let compound = components::labels(row.first()).is_some();
        let open = compound && self.expanded.contains(&row.name);
        let rect = self.row_frame(
            ui,
            &row.name,
            0,
            compound.then_some(open),
            row.read_only,
            &row.ty.name,
        );
        if let Some(r) = rect {
            let (_, value_rect) = self.columns(r);
            if let Some(e) = editors::value(ui, value_rect, row) {
                edits.push((row.name.clone(), e));
            }
        }
        if open {
            let labels = components::labels(row.first()).unwrap_or(&[]);
            for (i, label) in labels.iter().enumerate() {
                let key = format!("{}.{label}", row.name);
                if let Some(r) = self.row_frame(ui, &key, 1, None, row.read_only, label) {
                    let (_, value_rect) = self.columns(r);
                    if let Some(e) = editors::component(ui, value_rect, row, i) {
                        edits.push((row.name.clone(), e));
                    }
                }
            }
        }
    }

    fn columns(&self, rect: Rect) -> (Rect, Rect) {
        let x = rect.min.x + rect.width() * self.split;
        (
            Rect::from_min_max(rect.min, egui::pos2(x, rect.max.y)),
            Rect::from_min_max(egui::pos2(x + 1.0, rect.min.y), rect.max),
        )
    }

    /// Paints one row's background, name and expander; returns its rect, or None for no row.
    /// `compound` is `Some(open)` when the row can be expanded. `key` identifies the row for
    /// selection and expansion; for child rows the label is `tip`.
    fn row_frame(
        &mut self,
        ui: &mut Ui,
        key: &str,
        depth: usize,
        compound: Option<bool>,
        read_only: bool,
        tip: &str,
    ) -> Option<Rect> {
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), m.properties_row_height),
            Sense::click(),
        );
        let selected = self.selected_row.as_deref() == Some(key);
        let hovered = ui.rect_contains_pointer(rect);
        let fill = if selected {
            Some(c.select_bg)
        } else if hovered {
            Some(c.hover_bg)
        } else {
            None
        };
        if let Some(f) = fill {
            ui.painter().rect_filled(rect, 0.0, rgb(f));
        }
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, rgb(c.panel_dark)),
        );
        let (name_rect, _) = self.columns(rect);
        let indent = 10.0 + depth as f32 * 14.0;
        if let Some(open) = compound {
            crate::ui::icons::paint(
                ui.painter(),
                Rect::from_center_size(
                    egui::pos2(rect.min.x + indent + 2.0, rect.center().y),
                    Vec2::splat(12.0),
                ),
                if open {
                    "chevron-down"
                } else {
                    "chevron-right"
                },
                rgb(c.text_dim),
            );
        }
        let label = key.rsplit('.').next().unwrap_or(key);
        let ink = if read_only { c.text_dim } else { c.text };
        ui.painter().with_clip_rect(name_rect).text(
            egui::pos2(
                rect.min.x + indent + if compound.is_some() { 14.0 } else { 4.0 },
                rect.center().y,
            ),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(m.properties_font_size),
            rgb(ink),
        );
        let on_name = resp
            .interact_pointer_pos()
            .is_some_and(|p| name_rect.contains(p));
        if resp.clicked() && on_name {
            self.selected_row = Some(key.to_owned());
            if let Some(open) = compound {
                if open {
                    self.expanded.remove(key);
                } else {
                    self.expanded.insert(key.to_owned());
                }
            }
        }
        if ui.rect_contains_pointer(name_rect) {
            egui::show_tooltip_text(
                ui.ctx(),
                ui.layer_id(),
                resp.id.with("tip"),
                format!("{label}: {tip}"),
            );
        }
        Some(rect)
    }
}
