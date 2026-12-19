//! Keyboard and clipboard handling for the editor (only runs while it has focus).

use super::buffer::{Buffer, Motion};

use egui::{Event, Key, Modifiers, Ui};

#[derive(Default)]
pub struct Outcome {
    pub edited: bool,
    pub moved: bool,
    pub typed_trigger: bool,
    pub forced_completion: bool,
    pub open_find: Option<bool>,
    pub undo: bool,
    pub redo: bool,
    pub fold: Option<bool>,
    pub completion_key: Option<CompletionKey>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompletionKey {
    Up,
    Down,
    Accept,
    Close,
}

pub fn handle(
    ui: &Ui,
    buf: &mut Buffer,
    popup_open: bool,
    page_lines: usize,
    ev: Event,
) -> Outcome {
    let mut out = Outcome::default();
    match ev {
        Event::Text(t) => {
            for ch in t.chars().filter(|c| !c.is_control()) {
                buf.type_char(ch);
                out.edited = true;
                out.typed_trigger =
                    ch.is_alphanumeric() || matches!(ch, '_' | '.' | ':' | '"' | '\'' | '(' | ',');
            }
        }
        Event::Paste(t) => {
            buf.insert(&t.replace("\r\n", "\n"));
            out.edited = true;
        }
        Event::Copy => ui.ctx().copy_text(buf.selected_text()),
        Event::Cut => {
            ui.ctx().copy_text(buf.selected_text());
            if buf.cursors.iter().all(|c| c.is_empty()) {
                super::actions::select_current_lines(buf);
            }
            buf.insert("");
            out.edited = true;
        }
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => key_event(buf, key, modifiers, popup_open, page_lines, &mut out),
        _ => {}
    }
    out
}

fn key_event(
    buf: &mut Buffer,
    key: Key,
    m: Modifiers,
    popup_open: bool,
    page: usize,
    out: &mut Outcome,
) {
    if popup_open {
        let k = match key {
            sentez_render::ui_data::SCRIPT_ARROWUP => Some(CompletionKey::Up),
            sentez_render::ui_data::SCRIPT_ARROWDOWN => Some(CompletionKey::Down),
            sentez_render::ui_data::SCRIPT_ACCEPT | sentez_render::ui_data::SCRIPT_TAB => {
                Some(CompletionKey::Accept)
            }
            sentez_render::ui_data::SCRIPT_CANCEL => Some(CompletionKey::Close),
            _ => None,
        };
        if k.is_some() {
            out.completion_key = k;
            return;
        }
    }
    let cmd = m.command;
    let motion = |mo: Motion, buf: &mut Buffer, out: &mut Outcome| {
        buf.move_cursors(mo, m.shift);
        out.moved = true;
    };
    match key {
        sentez_render::ui_data::SCRIPT_ARROWLEFT => {
            motion(if cmd { Motion::WordLeft } else { Motion::Left }, buf, out)
        }
        sentez_render::ui_data::SCRIPT_ARROWRIGHT => motion(
            if cmd {
                Motion::WordRight
            } else {
                Motion::Right
            },
            buf,
            out,
        ),
        sentez_render::ui_data::SCRIPT_ARROWUP if m.alt => {
            super::actions::move_lines(buf, true);
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_ARROWDOWN if m.alt => {
            super::actions::move_lines(buf, false);
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_ARROWUP => motion(Motion::Up, buf, out),
        sentez_render::ui_data::SCRIPT_ARROWDOWN => motion(Motion::Down, buf, out),
        sentez_render::ui_data::SCRIPT_HOME => {
            motion(if cmd { Motion::DocStart } else { Motion::Home }, buf, out)
        }
        sentez_render::ui_data::SCRIPT_END => {
            motion(if cmd { Motion::DocEnd } else { Motion::End }, buf, out)
        }
        sentez_render::ui_data::SCRIPT_PAGEUP => motion(Motion::PageUp(page), buf, out),
        sentez_render::ui_data::SCRIPT_PAGEDOWN => motion(Motion::PageDown(page), buf, out),
        sentez_render::ui_data::SCRIPT_ACCEPT => {
            buf.newline();
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_BACKSPACE => {
            buf.backspace();
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_DELETE => {
            buf.delete();
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_TAB => {
            buf.tab(m.shift);
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_SELECT_ALL if cmd => {
            buf.select_all();
            out.moved = true;
        }
        sentez_render::ui_data::SCRIPT_DUPLICATE if cmd => {
            buf.select_next_occurrence();
            out.moved = true;
        }
        sentez_render::ui_data::SCRIPT_COMMENT if cmd => {
            buf.toggle_comment();
            out.edited = true;
        }
        sentez_render::ui_data::SCRIPT_UNDO if cmd && m.shift => out.redo = true,
        sentez_render::ui_data::SCRIPT_UNDO if cmd => out.undo = true,
        sentez_render::ui_data::SCRIPT_REDO if cmd => out.redo = true,
        sentez_render::ui_data::SCRIPT_FIND if cmd => out.open_find = Some(false),
        sentez_render::ui_data::SCRIPT_REPLACE if cmd => out.open_find = Some(true),
        sentez_render::ui_data::SCRIPT_COMPLETE if cmd => out.forced_completion = true,
        sentez_render::ui_data::SCRIPT_FOLD if cmd && m.shift => out.fold = Some(true),
        sentez_render::ui_data::SCRIPT_UNFOLD if cmd && m.shift => out.fold = Some(false),
        _ => {}
    }
}
