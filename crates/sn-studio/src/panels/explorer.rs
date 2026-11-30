use super::Panel;
use crate::config::{class_icon, insertables, rgb, theme};
use crate::icons;
use crate::session::EditorSession;
use egui::{Align2, FontId, Pos2, Rect, Sense, Vec2};
use sn_dom::DataModel;
use sn_types::InstanceId;
use std::collections::HashSet;

const TRIANGLE_HIT: f32 = 14.0;
const SEED_EXPANDED: &str = "Workspace";

#[derive(Default)]
pub struct Explorer {
    filter: String,
    expanded: HashSet<InstanceId>,
    seeded: bool,
}

struct Row {
    id: InstanceId,
    depth: usize,
    has_children: bool,
}

fn matches(dm: &DataModel, id: InstanceId, filter: &str) -> bool {
    dm.name(id).to_lowercase().contains(filter)
        || dm.children(id).iter().any(|c| matches(dm, *c, filter))
}

fn collect(
    dm: &DataModel,
    id: InstanceId,
    depth: usize,
    expanded: &HashSet<InstanceId>,
    filter: &str,
    out: &mut Vec<Row>,
) {
    for &child in dm.children(id) {
        if !filter.is_empty() && !matches(dm, child, filter) {
            continue;
        }
        let has_children = !dm.children(child).is_empty();
        out.push(Row {
            id: child,
            depth,
            has_children,
        });
        if has_children && (expanded.contains(&child) || !filter.is_empty()) {
            collect(dm, child, depth + 1, expanded, filter, out);
        }
    }
}

impl Explorer {
    fn seed(&mut self, s: &EditorSession) {
        self.seeded = true;
        let dm = s.dm.borrow();
        self.expanded.extend(
            dm.children(dm.root())
                .iter()
                .copied()
                .filter(|c| dm.name(*c) == SEED_EXPANDED),
        );
    }

    fn row(
        &mut self,
        ui: &mut egui::Ui,
        s: &mut EditorSession,
        db: &sn_reflection::ClassDb,
        row: &Row,
    ) {
        let (c, m) = (&theme().colors, &theme().metrics);
        let (name, class) = {
            let dm = s.dm.borrow();
            (
                dm.name(row.id).to_owned(),
                dm.class(row.id).unwrap_or("?").to_owned(),
            )
        };
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), m.explorer_row_height),
            Sense::click(),
        );
        let painter = ui.painter_at(rect);
        let selected = s.selection.contains(&row.id);
        if selected {
            painter.rect_filled(rect, 0.0, rgb(c.select_bg));
        } else if resp.hovered() {
            painter.rect_filled(rect, 0.0, rgb(c.hover_bg));
        }
        let x0 = rect.min.x + 4.0 + row.depth as f32 * m.explorer_indent;
        let cy = rect.center().y;
        let expanded = self.expanded.contains(&row.id);
        if row.has_children {
            let glyph = if expanded {
                "caret-down-filled"
            } else {
                "caret-right-filled"
            };
            icons::paint(
                &painter,
                Rect::from_center_size(Pos2::new(x0 + 6.0, cy), Vec2::splat(12.0)),
                glyph,
                rgb(c.text_dim),
            );
        }
        let icon = class_icon(db, &class);
        icons::paint(
            &painter,
            Rect::from_center_size(Pos2::new(x0 + 22.0, cy), Vec2::splat(m.explorer_icon_size)),
            icon.glyph,
            icon.color,
        );
        let text_color = if selected {
            egui::Color32::WHITE
        } else {
            rgb(c.text)
        };
        painter.text(
            Pos2::new(x0 + 34.0, cy),
            Align2::LEFT_CENTER,
            &name,
            FontId::proportional(m.body_font),
            text_color,
        );

        if resp.clicked() {
            let on_triangle = resp
                .interact_pointer_pos()
                .is_some_and(|p| p.x >= x0 && p.x <= x0 + TRIANGLE_HIT);
            if row.has_children && on_triangle {
                if !self.expanded.remove(&row.id) {
                    self.expanded.insert(row.id);
                }
            } else {
                s.select(row.id, ui.input(|i| i.modifiers.command));
            }
        }
        if resp.double_clicked() {
            s.open_script(row.id);
        }
        resp.context_menu(|ui| context_menu(ui, s, row.id));
    }
}

fn context_menu(ui: &mut egui::Ui, s: &mut EditorSession, id: InstanceId) {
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
        for ins in insertables() {
            if ui.button(&ins.class).clicked() {
                s.select(id, false);
                s.insert(&ins.class);
                ui.close_menu();
            }
        }
    });
}

impl Panel for Explorer {
    fn ui(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        if !self.seeded {
            self.seed(s);
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.filter)
                .hint_text("Filter workspace (Ctrl+Shift+X)")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(2.0);
        let filter = self.filter.trim().to_lowercase();
        let mut rows = Vec::new();
        {
            let dm = s.dm.borrow();
            collect(&dm, dm.root(), 0, &self.expanded, &filter, &mut rows);
        }
        let db = sn_reflection::embedded();
        let height = theme().metrics.explorer_row_height;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show_rows(ui, height, rows.len(), |ui, range| {
                    for row in &rows[range] {
                        self.row(ui, s, &db, row);
                    }
                });
        });
    }
}
