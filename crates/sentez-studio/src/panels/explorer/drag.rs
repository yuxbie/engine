use super::drop_zone::{zone, Zone};
use super::flatten::Row;
use super::Explorer;
use crate::config;
use crate::session::EditorSession;
use crate::ui::rgb;
use egui::{Align2, FontId, Id, LayerId, Order, Rect, Stroke, Ui};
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
        let c = &config::theme().colors;
        let (pos, released, escape) = ui.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.any_released() || !i.pointer.any_down(),
                i.key_pressed(egui::Key::Escape),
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
            let accent = rgb(c.accent);
            let painter = ui.painter();
            match z {
                Zone::Into => {
                    painter.rect_stroke(rect.shrink(0.5), 2.0, Stroke::new(1.5_f32, accent));
                }
                Zone::Above => {
                    painter.hline(rect.x_range(), rect.min.y, Stroke::new(2.0_f32, accent));
                }
                Zone::Below => {
                    painter.hline(rect.x_range(), rect.max.y, Stroke::new(2.0_f32, accent));
                }
            }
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
            ui.scroll_with_delta(egui::vec2(0.0, 8.0));
        } else if pos.y > view.max.y - edge {
            ui.scroll_with_delta(egui::vec2(0.0, -8.0));
        }
        let layer = LayerId::new(Order::Tooltip, Id::new("explorer_drag_label"));
        let label = if dragged.len() == 1 {
            s.dm.borrow().name(dragged[0]).to_owned()
        } else {
            format!("{} items", dragged.len())
        };
        ui.ctx().layer_painter(layer).text(
            pos + egui::vec2(14.0, 10.0),
            Align2::LEFT_TOP,
            label,
            FontId::proportional(config::theme().metrics.explorer_font_size),
            rgb(if target.is_some() { c.text } else { c.text_dim }),
        );
        if released {
            self.drag = None;
            self.drag_hover = None;
        }
    }
}
