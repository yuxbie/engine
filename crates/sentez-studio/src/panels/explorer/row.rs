use super::actions::TreeAction;
use super::flatten::Row;
use super::{context_menu, selection, Explorer, Rename};
use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{tree_row, TreeRowSpec};
use egui::{Rect, TextEdit, Ui, Vec2};

impl Explorer {
    pub(super) fn row(
        &mut self,
        ui: &mut Ui,
        s: &mut EditorSession,
        row: &Row,
        order: &[sentez_types::InstanceId],
        out: &mut Vec<TreeAction>,
    ) -> Rect {
        let (name, class, is_service, is_script) = {
            let dm = s.dm.borrow();
            let class = dm.class(row.id).unwrap_or("").to_owned();
            (
                dm.name(row.id).to_owned(),
                class.clone(),
                dm.db().is_service(&class),
                dm.is_a(row.id, sentez_types::names::LuaSourceContainer),
            )
        };
        let selected = s.selection.contains(&row.id);
        let renaming = self.renaming.as_ref().is_some_and(|r| r.id == row.id);
        let (icon, color) = config::class_icon(&self.db, &class);
        let label = if name.is_empty() {
            format!("({class})")
        } else {
            name
        };
        let visual = tree_row(
            ui,
            &TreeRowSpec {
                id: row.id,
                label: &label,
                icon,
                icon_color: color,
                depth: row.depth,
                has_children: row.has_children,
                open: row.open,
                selected,
                dragging: self.drag.is_some(),
                renaming,
            },
        );
        let rect = visual.rect;
        if renaming {
            self.rename_editor(ui, rect, visual.text_x, out);
        }
        if visual.insert.as_ref().is_some_and(|r| r.clicked()) {
            out.push(TreeAction::InsertPopup(row.id, visual.insert_position));
            return rect;
        }
        let resp = &visual.response;
        if resp.clicked() {
            self.focused = true;
            let on_arrow = resp
                .interact_pointer_pos()
                .is_some_and(|p| visual.arrow.contains(p));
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
            TextEdit::singleline(text).margin(Vec2::new(
                sentez_render::ui_data::TREE_INPUT_PADDING_X,
                sentez_render::ui_data::TREE_INPUT_PADDING_Y,
            )),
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
                i.key_pressed(sentez_render::ui_data::TREE_ACCEPT),
                i.key_pressed(sentez_render::ui_data::TREE_CANCEL),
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
