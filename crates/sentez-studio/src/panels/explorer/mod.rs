//! Explorer panel: the instance tree with search, multi-select, rename, drag-and-drop reparenting,
//! context menu, keyboard navigation and the "+" Insert Object popup.

mod actions;
mod context_menu;
mod drag;
mod drop_zone;
mod flatten;
mod insert_popup;
mod keys;
mod row;
mod selection;

use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::search_clear;
use actions::TreeAction;
use egui::{Rect, Sense, TextEdit, Ui};
use flatten::Row;
use insert_popup::{InsertPopup, PopupResult};
use sentez_reflection::ClassDb;
use sentez_types::InstanceId;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

struct Rename {
    id: InstanceId,
    text: String,
    fresh: bool,
}

pub struct Explorer {
    filter: String,
    expanded: HashSet<InstanceId>,
    renaming: Option<Rename>,
    anchor: Option<InstanceId>,
    focused: bool,
    drag: Option<Vec<InstanceId>>,
    drag_hover: Option<(InstanceId, Instant)>,
    insert: Option<InsertPopup>,
    scroll_to: Option<InstanceId>,
    last_primary: Option<InstanceId>,
    offset: f32,
    view_height: f32,
    rows: flatten::RowCache,
    db: Arc<ClassDb>,
}

impl Default for Explorer {
    fn default() -> Self {
        Self {
            filter: String::new(),
            expanded: HashSet::new(),
            renaming: None,
            anchor: None,
            focused: false,
            drag: None,
            drag_hover: None,
            insert: None,
            scroll_to: None,
            last_primary: None,
            offset: 0.0,
            view_height: 0.0,
            rows: flatten::RowCache::default(),
            db: sentez_reflection::embedded(),
        }
    }
}

impl Explorer {
    pub fn expand(&mut self, id: InstanceId) {
        self.expanded.insert(id);
    }

    fn expand_ancestors(&mut self, s: &EditorSession, id: InstanceId) {
        let dm = s.dm.borrow();
        let mut cur = dm.parent(id);
        while let Some(p) = cur {
            self.expanded.insert(p);
            cur = dm.parent(p);
        }
    }

    /// A selection made elsewhere (viewport click, paste) is revealed and scrolled into view.
    fn reveal_external_selection(&mut self, s: &EditorSession) {
        let primary = s.primary();
        if primary != self.last_primary {
            if let Some(id) = primary {
                self.expand_ancestors(s, id);
                self.scroll_to = Some(id);
            }
        }
    }

    fn search_box(&mut self, ui: &mut Ui) {
        let r = ui.add(
            TextEdit::singleline(&mut self.filter)
                .hint_text("Search")
                .desired_width(f32::INFINITY),
        );
        if !self.filter.is_empty() && search_clear(ui, &r, egui::Id::new("explorer_search_clear")) {
            self.filter.clear();
        }
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        ui.collapsing("Built-in defaults", |ui| {
            for &(name, src) in sentez_luau::GAMEPLAY_DEFAULTS {
                ui.collapsing(name, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("Copy").clicked() {
                            ui.ctx().copy_text(src.to_owned());
                        }
                        if ui
                            .add_enabled(!s.is_playing(), egui::Button::new("Fork / edit"))
                            .clicked()
                        {
                            match s.edit("Fork default", None, |dm| {
                                sentez_luau::fork_default(dm, name)
                            }) {
                                Ok(id) => {
                                    s.select(id, false);
                                    s.open_script(id);
                                }
                                Err(e) => s.error(e),
                            }
                        }
                    });
                    egui::ScrollArea::both().max_height(180.).show(ui, |ui| {
                        ui.monospace(src);
                    });
                });
            }
        });
        self.search_box(ui);
        ui.add_space(2.0);
        self.reveal_external_selection(s);
        let mut cache = std::mem::take(&mut self.rows);
        if cache.epoch != s.documents.epoch {
            cache = Default::default();
            cache.epoch = s.documents.epoch;
        }
        cache.get(&s.dm.borrow(), &self.expanded, &self.filter);
        let rows = cache.rows();
        let order = cache.order();
        let panel = ui.available_rect_before_wrap();
        if let Some(p) = ui.input(|i| {
            i.pointer
                .any_pressed()
                .then(|| i.pointer.press_origin())
                .flatten()
        }) {
            self.focused = panel.contains(p) || self.insert.is_some();
        }
        let mut out: Vec<TreeAction> = Vec::new();
        self.handle_keys(ui, s, rows, &mut out);

        let row_h = config::theme().metrics.explorer_row_height;
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = egui::ScrollArea::vertical().auto_shrink([false, false]);
        if let Some(target) = self.scroll_to.take() {
            if let Some(i) = order.iter().position(|r| *r == target) {
                let top = i as f32 * row_h;
                if top < self.offset || top + row_h > self.offset + self.view_height {
                    area = area.vertical_scroll_offset((top - self.view_height / 2.0).max(0.0));
                }
            }
        }
        let mut rects: Vec<(InstanceId, Rect)> = Vec::new();
        let output = area.show_rows(ui, row_h, rows.len(), |ui, range| {
            for r in &rows[range] {
                let rect = self.row(ui, s, r, order, &mut out);
                rects.push((r.id, rect));
            }
            self.drag_overlay(ui, s, rows, &rects);
            let free = ui.available_rect_before_wrap();
            if free.height() > 1.0 {
                let r = ui.allocate_rect(free, Sense::click());
                if r.clicked() {
                    s.clear_selection();
                }
            }
        });
        self.offset = output.state.offset.y;
        self.view_height = output.inner_rect.height();

        self.rows = cache;
        self.apply(ui.ctx(), s, out);
        self.insert_popup(ui.ctx(), s);
        self.last_primary = s.primary();
    }

    fn handle_keys(
        &mut self,
        ui: &Ui,
        s: &mut EditorSession,
        rows: &[Row],
        out: &mut Vec<TreeAction>,
    ) {
        if !self.focused || self.renaming.is_some() || self.insert.is_some() {
            return;
        }
        if ui.ctx().wants_keyboard_input() {
            return;
        }
        let pressed = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
        let shift_pressed = |k| ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, k));
        if pressed(egui::Key::F2) {
            if let Some(id) = s.primary() {
                out.push(TreeAction::StartRename(id));
            }
            return;
        }
        let navs = [
            (egui::Key::ArrowUp, keys::Nav::Up),
            (egui::Key::ArrowDown, keys::Nav::Down),
            (egui::Key::ArrowLeft, keys::Nav::Left),
            (egui::Key::ArrowRight, keys::Nav::Right),
            (egui::Key::Home, keys::Nav::Home),
            (egui::Key::End, keys::Nav::End),
        ];
        for (key, nav) in navs {
            let extend = shift_pressed(key);
            if !extend && !pressed(key) {
                continue;
            }
            match keys::navigate(rows, s.primary(), nav) {
                keys::Move::Select(id) => {
                    let order: Vec<InstanceId> = rows.iter().map(|r| r.id).collect();
                    selection::click(
                        &mut s.selection,
                        &mut self.anchor,
                        &order,
                        id,
                        false,
                        extend,
                    );
                    self.scroll_to = Some(id);
                }
                keys::Move::Expand(id) => {
                    self.expanded.insert(id);
                }
                keys::Move::Collapse(id) => {
                    self.expanded.remove(&id);
                }
                keys::Move::Nothing => {}
            }
            return;
        }
    }

    fn apply(&mut self, ctx: &egui::Context, s: &mut EditorSession, actions: Vec<TreeAction>) {
        for action in actions {
            match action {
                TreeAction::Cut => s.cut_selection(),
                TreeAction::Copy => s.copy_selection(),
                TreeAction::Paste { into } => s.paste(into),
                TreeAction::Duplicate => s.duplicate_selection(),
                TreeAction::Delete => s.delete_selection(),
                TreeAction::Group(class) => s.group_selection(class),
                TreeAction::Ungroup => s.ungroup_selection(),
                TreeAction::SaveAs => s.request_save_model = true,
                TreeAction::OpenScript(id) => s.open_script(id),
                TreeAction::StartRename(id) => {
                    let text = s.dm.borrow().name(id).to_owned();
                    self.renaming = Some(Rename {
                        id,
                        text,
                        fresh: true,
                    });
                }
                TreeAction::Rename(id, text) => s.rename(id, &text),
                TreeAction::InsertPopup(id, pos) => {
                    let class = s.dm.borrow().class(id).unwrap_or("").to_owned();
                    self.insert = Some(InsertPopup::new(&self.db, id, &class, pos));
                    ctx.request_repaint();
                }
            }
        }
    }

    fn insert_popup(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        let Some(popup) = self.insert.as_mut() else {
            return;
        };
        match popup.show(ctx, &self.db) {
            PopupResult::Open => {}
            PopupResult::Close => self.insert = None,
            PopupResult::Pick(class) => {
                let parent = popup.parent;
                self.insert = None;
                if let Some(new) = s.insert_into(&class, parent) {
                    self.expanded.insert(parent);
                    self.anchor = Some(new);
                    self.scroll_to = Some(new);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
