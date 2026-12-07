use super::actions::TreeAction;
use super::flatten::Row;
use super::{context_menu, selection, Explorer, Rename};
use crate::config;
use crate::session::EditorSession;
use crate::ui::{icons, rgb};
use egui::{Align2, Color32, FontId, Rect, Sense, TextEdit, Ui, Vec2};

impl Explorer {
    pub(super) fn row(
        &mut self,
        ui: &mut Ui,
        s: &mut EditorSession,
        row: &Row,
        order: &[sentez_types::InstanceId],
        out: &mut Vec<TreeAction>,
    ) -> Rect {
        let t = config::theme();
        let (c, m) = (&t.colors, &t.metrics);
        let (name, class, is_service, is_script) = {
            let dm = s.dm.borrow();
            let class = dm.class(row.id).unwrap_or("").to_owned();
            (
                dm.name(row.id).to_owned(),
                class.clone(),
                dm.db().is_service(&class),
                dm.is_a(row.id, "LuaSourceContainer"),
            )
        };
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), m.explorer_row_height),
            Sense::click_and_drag(),
        );
        let selected = s.selection.contains(&row.id);
        let renaming = self.renaming.as_ref().is_some_and(|r| r.id == row.id);
        let painter = ui.painter_at(rect);
        if selected {
            painter.rect_filled(rect, 0.0, rgb(c.select_bg));
        } else if resp.hovered() && self.drag.is_none() {
            painter.rect_filled(rect, 0.0, rgb(c.hover_bg));
        }
        let x = rect.min.x + 4.0 + row.depth as f32 * config::explorer().indent;
        let arrow = Rect::from_min_size(egui::pos2(x, rect.min.y), Vec2::new(14.0, rect.height()));
        if row.has_children {
            let glyph = if row.open {
                "chevron-down"
            } else {
                "chevron-right"
            };
            icons::paint(&painter, arrow.shrink(2.0), glyph, rgb(c.text_dim));
        }
        let (icon, color) = config::class_icon(&self.db, &class);
        let icon_rect = Rect::from_center_size(
            egui::pos2(x + 14.0 + m.explorer_icon_size / 2.0, rect.center().y),
            Vec2::splat(m.explorer_icon_size),
        );
        icons::paint(&painter, icon_rect, icon, rgb(color));
        let text_pos = egui::pos2(icon_rect.max.x + 4.0, rect.center().y);
        let font = FontId::proportional(m.explorer_font_size);
        let label = if name.is_empty() {
            format!("({class})")
        } else {
            name
        };
        let name_w = ui.fonts(|f| {
            f.layout_no_wrap(label.clone(), font.clone(), Color32::WHITE)
                .size()
                .x
        });
        if renaming {
            self.rename_editor(ui, rect, text_pos.x, out);
        } else {
            painter.text(text_pos, Align2::LEFT_CENTER, &label, font, rgb(c.text));
        }

        let hot = ui.rect_contains_pointer(rect) && self.drag.is_none() && !renaming;
        if hot {
            let plus_x = (text_pos.x + name_w + 14.0).min(rect.max.x - 10.0);
            let plus =
                Rect::from_center_size(egui::pos2(plus_x, rect.center().y), Vec2::splat(16.0));
            let r = ui.interact(
                plus,
                egui::Id::new(("explorer_plus", row.id)),
                Sense::click(),
            );
            if r.hovered() {
                painter.rect_filled(plus.expand(1.0), 3.0, rgb(c.panel_alt));
            }
            icons::paint(
                &painter,
                plus.shrink(1.0),
                "plus",
                rgb(if r.hovered() { c.text } else { c.text_dim }),
            );
            if r.on_hover_text("Insert Object").clicked() {
                out.push(TreeAction::InsertPopup(row.id, plus.left_bottom()));
                return rect;
            }
        }

        if resp.clicked() {
            self.focused = true;
            let on_arrow = resp
                .interact_pointer_pos()
                .is_some_and(|p| arrow.contains(p));
            if row.has_children && on_arrow {
                if !self.expanded.remove(&row.id) {
                    self.expanded.insert(row.id);
                }
            } else {
                let mods = ui.input(|i| i.modifiers);
                selection::click(
                    &mut s.selection,
                    &mut self.anchor,
                    order,
                    row.id,
                    mods.command,
                    mods.shift,
                );
            }
        }
        if resp.secondary_clicked() && !selected {
            s.selection = vec![row.id];
            self.anchor = Some(row.id);
        }
        if resp.double_clicked() {
            if is_script {
                out.push(TreeAction::OpenScript(row.id));
            } else if !is_service {
                out.push(TreeAction::StartRename(row.id));
            }
        }
        if resp.drag_started() && !is_service {
            if !selected {
                s.selection = vec![row.id];
                self.anchor = Some(row.id);
            }
            self.drag = Some(s.selection.clone());
        }
        let id = row.id;
        resp.context_menu(|ui| context_menu::show(ui, s, id, out));
        rect
    }

    fn rename_editor(&mut self, ui: &mut Ui, rect: Rect, text_x: f32, out: &mut Vec<TreeAction>) {
        let Some(Rename { id, text, fresh }) = self.renaming.as_mut() else {
            return;
        };
        let edit_rect = Rect::from_min_max(
            egui::pos2(text_x, rect.min.y + 1.0),
            egui::pos2(rect.max.x - 4.0, rect.max.y - 1.0),
        );
        let edit = ui.put(
            edit_rect,
            TextEdit::singleline(text).margin(Vec2::new(2.0, 0.0)),
        );
        if *fresh {
            edit.request_focus();
            let mut state = TextEdit::load_state(ui.ctx(), edit.id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(text.chars().count()),
                )));
            state.store(ui.ctx(), edit.id);
            *fresh = false;
        }
        let (enter, esc) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        let id = *id;
        if esc {
            self.renaming = None;
        } else if enter || edit.lost_focus() {
            out.push(TreeAction::Rename(id, text.clone()));
            self.renaming = None;
        }
    }
}
