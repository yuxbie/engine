use crate::config;
use crate::ui::rgb;
use egui::text::{CCursor, CCursorRange};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Margin, Rect, Sense, TextEdit, Ui};

pub enum CellEvent {
    Idle,
    /// Editing finished (Enter or focus lost) with this text.
    Commit(String),
    /// Horizontal drag in pixels, for number scrubbing.
    Scrub(f32),
}

fn buffer_id(id: Id) -> Id {
    id.with("buffer")
}

/// A text cell that turns into a text box on click. With `scrub` a horizontal drag reports
/// `CellEvent::Scrub`. Escape cancels an edit.
pub fn cell(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    text: &str,
    color: Color32,
    enabled: bool,
    scrub: bool,
) -> CellEvent {
    let t = config::theme();
    let font = FontId::proportional(t.metrics.properties_font_size);
    let edit_id = id.with("edit");
    let buffer = ui.memory(|m| m.data.get_temp::<String>(buffer_id(id)));
    if let Some(mut buf) = buffer {
        let started = ui.memory(|m| m.data.get_temp::<bool>(id.with("started")).is_some());
        let r = ui.put(
            rect,
            TextEdit::singleline(&mut buf)
                .id(edit_id)
                .frame(false)
                .font(font)
                .text_color(rgb(t.colors.text))
                .margin(Margin::symmetric(5.0, 2.0))
                .desired_width(rect.width()),
        );
        ui.painter()
            .rect_stroke(rect, 0.0, egui::Stroke::new(1.0_f32, rgb(t.colors.select)));
        if !started {
            r.request_focus();
            let mut state = TextEdit::load_state(ui.ctx(), edit_id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(0),
                CCursor::new(buf.chars().count()),
            )));
            state.store(ui.ctx(), edit_id);
            ui.memory_mut(|m| m.data.insert_temp(id.with("started"), true));
        }
        let escape =
            r.has_focus() && ui.input(|i| i.key_pressed(sentez_render::ui_data::CELL_CANCEL));
        let finished = r.lost_focus() || escape;
        if finished {
            ui.memory_mut(|m| {
                m.data.remove::<String>(buffer_id(id));
                m.data.remove::<bool>(id.with("started"));
            });
            return if escape {
                CellEvent::Idle
            } else {
                CellEvent::Commit(buf)
            };
        }
        ui.memory_mut(|m| m.data.insert_temp(buffer_id(id), buf));
        return CellEvent::Idle;
    }

    let sense = match (enabled, scrub) {
        (false, _) => Sense::hover(),
        (true, true) => Sense::click_and_drag(),
        (true, false) => Sense::click(),
    };
    let resp = ui.interact(rect, id, sense);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, rgb(t.colors.hover_bg));
        if scrub {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
    }
    ui.painter().with_clip_rect(rect).text(
        egui::pos2(rect.min.x + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
    if enabled && resp.clicked() {
        ui.memory_mut(|m| m.data.insert_temp(buffer_id(id), text.to_owned()));
    }
    if scrub && resp.dragged() && resp.drag_delta().x != 0.0 {
        return CellEvent::Scrub(resp.drag_delta().x);
    }
    CellEvent::Idle
}
