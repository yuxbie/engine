use super::drop_zone::{zone, Zone};
use super::flatten::Row;
use super::Explorer;
use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{drag_label, drop_marker};
use egui::{Rect, Ui};
use sentez_types::InstanceId;
use std::time::Instant;

impl Explorer {
    /// Where the pointer would drop the dragged rows: (new parent, row to mark, zone).
    fn drop_target(
        &self,
        s: &EditorSession,
        rows: &[Row],
        rects: &[(InstanceId, Rect)],
        y: f32,
        x: f32,
    ) -> Option<(InstanceId, InstanceId, Zone, Rect)> {
        let dragged = self.drag.as_ref()?;
        let (id, rect) = rects
            .iter()
            .find(|(_, r)| r.min.y <= y && y < r.max.y && r.min.x <= x && x <= r.max.x)?;
        let row = rows.iter().find(|r| r.id == *id)?;
        let z = zone(*rect, y);
        let parent = match z {
            Zone::Into => Some(*id),
            _ => row.parent,
        }?;
        s.can_drop(dragged, parent)
            .then_some((parent, *id, z, *rect))
    }

    /// Draws the drop marker and the drag label, auto-expands / auto-scrolls, and performs the drop.
    pub(super) fn drag_overlay(
        &mut self,
        ui: &mut Ui,
        s: &mut EditorSession,
        rows: &[Row],
        rects: &[(InstanceId, Rect)],
    ) {
        let Some(dragged) = self.drag.clone() else {
            return;
        };
        let (pos, released, escape) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.any_released() || !i.pointer.any_down(),
                i.key_pressed(sentez_render::ui_data::TREE_CANCEL),
            )
        });
        if escape {
            self.drag = None;
            self.drag_hover = None;
            return;
        }
        let Some(pos) = pos else {
            self.drag = None;
            return;
        };
        ui.ctx().request_repaint();
        let target = self.drop_target(s, rows, rects, pos.y, pos.x);
        if let Some((parent, row, z, rect)) = target {
            drop_marker(ui, rect, z);
            let hovering_collapsed = z == Zone::Into
                && rows
                    .iter()
                    .any(|r| r.id == row && r.has_children && !r.open);
            match self.drag_hover {
                Some((h, since)) if h == row => {
                    if hovering_collapsed
                        && since.elapsed().as_secs_f32() > config::explorer().auto_expand_seconds
                    {
                        self.expanded.insert(row);
                    }
                }
                _ => self.drag_hover = Some((row, Instant::now())),
            }
            if released {
                s.reparent(&dragged, parent);
                self.expanded.insert(parent);
            }
        } else {
            self.drag_hover = None;
        }
        let edge = config::explorer().auto_scroll_edge;
        let view = ui.clip_rect();
        if pos.y < view.min.y + edge {
            ui.scroll_with_delta(egui::vec2(
                sentez_render::ui_data::TREE_SCROLL_UP_X,
                sentez_render::ui_data::TREE_SCROLL_UP_Y,
            ));
        } else if pos.y > view.max.y - edge {
            ui.scroll_with_delta(egui::vec2(
                sentez_render::ui_data::TREE_SCROLL_DOWN_X,
                sentez_render::ui_data::TREE_SCROLL_DOWN_Y,
            ));
        }
        let label = if dragged.len() == 1 {
            s.dm.borrow().name(dragged[0]).to_owned()
        } else {
            format!("{} items", dragged.len())
        };
        drag_label(ui, pos, &label, target.is_some());
        if released {
            self.drag = None;
            self.drag_hover = None;
        }
    }
}
