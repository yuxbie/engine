//! Keyboard and clipboard handling for the editor (only runs while it has focus).

use super::buffer::{Buffer, Motion};
use super::fold::FoldRange;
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
    _folds: &[FoldRange],
) -> Outcome {
    let mut out = Outcome::default();
    let events = ui.input(|i| i.events.clone());
    for ev in events {
        match ev {
            Event::Text(t) => {
                for ch in t.chars().filter(|c| !c.is_control()) {
                    buf.type_char(ch);
                    out.edited = true;
                    out.typed_trigger = ch.is_alphanumeric()
                        || matches!(ch, '_' | '.' | ':' | '"' | '\'' | '(' | ',');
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
            Key::ArrowUp => Some(CompletionKey::Up),
            Key::ArrowDown => Some(CompletionKey::Down),
            Key::Enter | Key::Tab => Some(CompletionKey::Accept),
            Key::Escape => Some(CompletionKey::Close),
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
        Key::ArrowLeft => motion(if cmd { Motion::WordLeft } else { Motion::Left }, buf, out),
        Key::ArrowRight => motion(
            if cmd {
                Motion::WordRight
            } else {
                Motion::Right
            },
            buf,
            out,
        ),
        Key::ArrowUp if m.alt => {
            super::actions::move_lines(buf, true);
            out.edited = true;
        }
        Key::ArrowDown if m.alt => {
            super::actions::move_lines(buf, false);
            out.edited = true;
        }
        Key::ArrowUp => motion(Motion::Up, buf, out),
        Key::ArrowDown => motion(Motion::Down, buf, out),
        Key::Home => motion(if cmd { Motion::DocStart } else { Motion::Home }, buf, out),
        Key::End => motion(if cmd { Motion::DocEnd } else { Motion::End }, buf, out),
        Key::PageUp => motion(Motion::PageUp(page), buf, out),
        Key::PageDown => motion(Motion::PageDown(page), buf, out),
        Key::Enter => {
            buf.newline();
            out.edited = true;
        }
        Key::Backspace => {
            buf.backspace();
            out.edited = true;
        }
        Key::Delete => {
            buf.delete();
            out.edited = true;
        }
        Key::Tab => {
            buf.tab(m.shift);
            out.edited = true;
        }
        Key::A if cmd => {
            buf.select_all();
            out.moved = true;
        }
        Key::D if cmd => {
            buf.select_next_occurrence();
            out.moved = true;
        }
        Key::Slash if cmd => {
            buf.toggle_comment();
            out.edited = true;
        }
        Key::Z if cmd && m.shift => out.redo = true,
        Key::Z if cmd => out.undo = true,
        Key::Y if cmd => out.redo = true,
        Key::F if cmd => out.open_find = Some(false),
        Key::H if cmd => out.open_find = Some(true),
        Key::Space if cmd => out.forced_completion = true,
        Key::OpenBracket if cmd && m.shift => out.fold = Some(true),
        Key::CloseBracket if cmd && m.shift => out.fold = Some(false),
        _ => {}
    }
}
