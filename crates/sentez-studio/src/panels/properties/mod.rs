//! The Properties panel: search, collapsible categories, name/value columns and typed editors.

mod collect;
mod components;
mod editors;
mod format;
mod reference;
#[cfg(test)]
mod reflected_tests;

pub(crate) use reference::Candidate;

use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{
    column_splitter, icon_button, property_row, reference_picker, section_header, ReferenceChoice,
};
use collect::Row;
use editors::Edit;
use egui::{Rect, Ui};
use reference::ReferenceTarget;
use sentez_types::{InstanceId, Variant};
use std::collections::HashSet;

#[derive(Default)]
struct Collected {
    epoch: u64,
    revision: u64,
    selection: Vec<InstanceId>,
    groups: Vec<(String, Vec<Row>)>,
}
pub struct Properties {
    collected: Collected,
    filter: String,
    closed: HashSet<String>,
    expanded: HashSet<String>,
    selected_row: Option<String>,
    split: f32,
    seeded: bool,
    reference: Option<ReferenceTarget>,
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            collected: Default::default(),
            filter: String::new(),
            closed: HashSet::new(),
            expanded: HashSet::new(),
            selected_row: None,
            split: config::properties_layout().name_column_fraction,
            seeded: false,
            reference: None,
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
                Edit::Reset => dm
                    .class(id)
                    .and_then(|class| dm.db().default_value(class, name)),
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
            let filter = ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Filter Properties (Ctrl+Shift+P)")
                    .desired_width(width),
            );
            if ui.input_mut(|i| {
                i.consume_key(
                    egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
                    sentez_render::ui_data::PROPERTIES_FILTER,
                )
            }) {
                filter.request_focus();
            }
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
        let revision = s.dm.borrow().revision();
        if self.collected.epoch != s.documents.epoch
            || self.collected.revision != revision
            || self.collected.selection != ids
        {
            self.collected = Collected {
                epoch: s.documents.epoch,
                revision,
                selection: ids.clone(),
                groups: collect::collect(s, &ids),
            };
        }
        let groups = std::mem::take(&mut self.collected.groups);
        let body = ui.available_rect_before_wrap();
        let mut edits: Vec<(String, Edit)> = Vec::new();
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (category, rows) in &groups {
                    let mut rows = rows
                        .iter()
                        .filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle))
                        .peekable();
                    if rows.peek().is_none() {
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
                        self.row(ui, row, &mut edits, s);
                    }
                }
            });
        self.collected.groups = groups;
        if self.reference.is_some() {
            let target = self.reference.as_mut().expect("checked above");
            let candidates = reference::candidates(s, &target.expected_class, &target.query);
            let mut open = true;
            let choice = reference_picker(
                ui.ctx(),
                &mut open,
                &target.expected_class,
                &mut target.query,
                &candidates,
            );
            let property = target.property.clone();
            if let Some(choice) = choice {
                let reference = match choice {
                    ReferenceChoice::Clear => None,
                    ReferenceChoice::Set(id) => Some(id),
                };
                edits.push((property, Edit::Whole(Variant::Ref(reference))));
                self.reference = None;
            } else if !open {
                self.reference = None;
            }
        }
        column_splitter(ui, ui.id().with("props_split"), body, &mut self.split);
        for (name, edit) in edits {
            apply(s, &ids, &name, edit);
        }
    }

    fn row(
        &mut self,
        ui: &mut Ui,
        row: &Row,
        edits: &mut Vec<(String, Edit)>,
        session: &EditorSession,
    ) {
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
        if let Some((r, reset)) = rect {
            if reset {
                edits.push((row.name.clone(), Edit::Reset));
            }
            let (_, value_rect) = self.columns(r);
            let mut reference_request = false;
            if let Some(e) = editors::value(ui, value_rect, row, session, &mut reference_request) {
                edits.push((row.name.clone(), e));
            }
            if reference_request {
                self.reference = Some(ReferenceTarget::new(&row.name, &row.ty.name));
            }
        }
        if open {
            let labels = components::labels(row.first()).unwrap_or(&[]);
            for (i, label) in labels.iter().enumerate() {
                let key = format!("{}.{label}", row.name);
                if let Some((r, _)) = self.row_frame(ui, &key, 1, None, row.read_only, label) {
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
    ) -> Option<(Rect, bool)> {
        let selected = self.selected_row.as_deref() == Some(key);
        let can_reset = depth == 0 && !read_only;
        let row = property_row(
            ui, key, depth, self.split, selected, compound, read_only, can_reset, tip,
        );
        let on_name = row
            .response
            .interact_pointer_pos()
            .is_some_and(|p| row.name_rect.contains(p));
        if row.response.clicked() && on_name {
            self.selected_row = Some(key.to_owned());
            if let Some(open) = compound {
                if open {
                    self.expanded.remove(key);
                } else {
                    self.expanded.insert(key.to_owned());
                }
            }
        }
        Some((row.rect, row.reset_clicked))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_uses_each_instances_reflection_default() {
        let mut session = EditorSession::new();
        session.insert("Part");
        let part = session.primary().expect("insert selects the new Part");
        session
            .dm
            .borrow_mut()
            .set_property(part, "Transparency", Variant::Float(0.75))
            .unwrap();
        apply(&mut session, &[part], "Transparency", Edit::Reset);
        assert_eq!(
            session.dm.borrow().property(part, "Transparency"),
            Some(Variant::Float(0.0))
        );
        assert!(session.history.undo(&mut session.dm.borrow_mut()));
        assert_eq!(
            session.dm.borrow().property(part, "Transparency"),
            Some(Variant::Float(0.75))
        );
    }
}
