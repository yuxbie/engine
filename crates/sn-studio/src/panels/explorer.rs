use crate::config;
use crate::session::EditorSession;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Rect, Sense, TextEdit, Ui};
use sn_reflection::ClassDb;
use sn_types::InstanceId;
use std::collections::HashSet;
use std::sync::Arc;

struct Row {
    id: InstanceId,
    depth: usize,
    has_children: bool,
}

pub struct Explorer {
    filter: String,
    expanded: HashSet<InstanceId>,
    db: Arc<ClassDb>,
}

impl Default for Explorer {
    fn default() -> Self {
        Self {
            filter: String::new(),
            expanded: HashSet::new(),
            db: sn_reflection::embedded(),
        }
    }
}

impl Explorer {
    pub fn expand(&mut self, id: InstanceId) {
        self.expanded.insert(id);
    }

    fn matches(&self, s: &EditorSession, id: InstanceId, needle: &str) -> bool {
        let dm = s.dm.borrow();
        dm.name(id).to_lowercase().contains(needle)
            || dm
                .class(id)
                .is_some_and(|c| c.to_lowercase().contains(needle))
    }

    fn collect(
        &self,
        s: &EditorSession,
        id: InstanceId,
        depth: usize,
        needle: &str,
        out: &mut Vec<Row>,
    ) -> bool {
        let children: Vec<InstanceId> = s.dm.borrow().children(id).to_vec();
        let filtering = !needle.is_empty();
        let start = out.len();
        out.push(Row {
            id,
            depth,
            has_children: !children.is_empty(),
        });
        let open = filtering || self.expanded.contains(&id);
        let mut any_child = false;
        if open {
            for c in children {
                any_child |= self.collect(s, c, depth + 1, needle, out);
            }
        }
        let keep = !filtering || any_child || self.matches(s, id, needle);
        if !keep {
            out.truncate(start);
        }
        keep
    }

    fn rows(&self, s: &EditorSession) -> Vec<Row> {
        let needle = self.filter.to_lowercase();
        let root = s.dm.borrow().root();
        let children: Vec<InstanceId> = s.dm.borrow().children(root).to_vec();
        let mut out = Vec::new();
        for c in children {
            self.collect(s, c, 0, &needle, &mut out);
        }
        out
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        ui.add(
            TextEdit::singleline(&mut self.filter)
                .hint_text("Search")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(2.0);
        let rows = self.rows(s);
        let row_h = config::theme().metrics.explorer_row_height;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, row_h, rows.len(), |ui, range| {
                for row in &rows[range] {
                    self.row(ui, s, row);
                }
            });
    }

    fn row(&mut self, ui: &mut Ui, s: &mut EditorSession, row: &Row) {
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let (name, class) = {
            let dm = s.dm.borrow();
            (
                dm.name(row.id).to_owned(),
                dm.class(row.id).unwrap_or("").to_owned(),
            )
        };
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), m.explorer_row_height),
            Sense::click(),
        );
        let selected = s.selection.contains(&row.id);
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 0.0, rgb(c.select_bg));
        } else if resp.hovered() {
            painter.rect_filled(rect, 0.0, rgb(c.hover_bg));
        }
        let x = rect.min.x + 4.0 + row.depth as f32 * 12.0;
        let arrow = Rect::from_min_size(egui::pos2(x, rect.min.y), egui::vec2(14.0, rect.height()));
        if row.has_children {
            let open = self.expanded.contains(&row.id) || !self.filter.is_empty();
            let glyph = if open {
                "chevron-down"
            } else {
                "chevron-right"
            };
            icons::paint(&painter, arrow.shrink(2.0), glyph, rgb(c.text_dim));
        }
        let (icon, color) = config::class_icon(&self.db, &class);
        let icon_rect = Rect::from_center_size(
            egui::pos2(x + 14.0 + m.explorer_icon_size / 2.0, rect.center().y),
            egui::Vec2::splat(m.explorer_icon_size),
        );
        icons::paint(&painter, icon_rect, icon, rgb(color));
        painter.text(
            egui::pos2(icon_rect.max.x + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(m.explorer_font_size),
            rgb(c.text),
        );
        if resp.clicked() {
            let on_arrow = resp
                .interact_pointer_pos()
                .is_some_and(|p| arrow.contains(p));
            if row.has_children && on_arrow {
                if !self.expanded.remove(&row.id) {
                    self.expanded.insert(row.id);
                }
            } else {
                let additive = ui.input(|i| i.modifiers.command || i.modifiers.shift);
                s.select(row.id, additive);
            }
        }
        if resp.double_clicked() && s.dm.borrow().is_a(row.id, "LuaSourceContainer") {
            s.open_script(row.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_start_collapsed_and_expand_on_demand() {
        let s = EditorSession::new();
        let mut explorer = Explorer::default();
        let collapsed = explorer.rows(&s);
        assert!(collapsed.iter().all(|r| r.depth == 0));
        let workspace = {
            let dm = s.dm.borrow();
            dm.children(dm.root())
                .iter()
                .copied()
                .find(|id| dm.class(*id) == Some("Workspace"))
                .unwrap()
        };
        explorer.expand(workspace);
        assert!(explorer.rows(&s).len() > collapsed.len());
    }

    #[test]
    fn search_keeps_matches_with_their_ancestors() {
        let s = EditorSession::new();
        let mut explorer = Explorer::default();
        explorer.filter = "baseplate".into();
        let rows = explorer.rows(&s);
        let dm = s.dm.borrow();
        let names: Vec<&str> = rows.iter().map(|r| dm.name(r.id)).collect();
        assert_eq!(names, ["Workspace", "Baseplate"]);
    }
}
