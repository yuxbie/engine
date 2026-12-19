//! Script tab: Luau editor with highlighting, folding, multi-cursor editing, find / replace,
//! autocomplete, signature help, hover documentation and diagnostics. Source edits go through
//! `EditorSession::set_property`, so they are undoable and reach the instance immediately.

mod actions;
mod analysis;
mod buffer;
mod completion;
mod find;
mod fold;
mod hover;
mod infer;
mod input;
mod lexer;
mod members;
mod popup;
mod signature;
mod view;

use crate::config;
use crate::session::EditorSession;
use crate::ui::{rgb, widgets};
use analysis::{analyze, Analysis, Severity};
use buffer::{Buffer, Cursor};
use egui::{pos2, vec2, EventFilter, FontId, Id, Pos2, Rect, Sense, TextEdit, Ui};
use find::FindState;
use input::CompletionKey;
use popup::CompletionState;
use sentez_types::{InstanceId, Variant};
use std::collections::BTreeSet;
use view::Metrics;

#[derive(Clone)]
struct EditorState {
    buf: Buffer,
    analysis: Analysis,
    text: String,
    analyzed: bool,
    folded: BTreeSet<usize>,
    find: FindState,
    completion: Option<CompletionState>,
    reveal: bool,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    fn new() -> Self {
        Self {
            buf: Buffer::new(""),
            analysis: Analysis::default(),
            text: String::new(),
            analyzed: false,
            folded: BTreeSet::new(),
            find: FindState::default(),
            completion: None,
            reveal: false,
        }
    }

    fn reanalyze(&mut self) {
        self.analysis = analyze(&self.text, &sentez_reflection::embedded());
        self.analyzed = true;
        let n = self.analysis.folds.len();
        self.folded.retain(|l| {
            self.analysis
                .folds
                .iter()
                .take(n)
                .any(|f| f.start_line == *l)
        });
    }
}

pub(crate) fn source_of(s: &EditorSession, id: InstanceId) -> String {
    match s.dm.borrow().property(id, sentez_types::names::Source) {
        Some(Variant::String(t)) => t,
        _ => String::new(),
    }
}

pub fn show(ui: &mut Ui, s: &mut EditorSession, id: InstanceId) {
    let key = Id::new(("script_editor", id, s.documents.epoch));
    if s.documents.keyboard == Some(id) {
        ui.memory_mut(|m| m.request_focus(key));
        s.documents.keyboard = None;
    }
    let mut st: EditorState = ui.data_mut(|d| d.remove_temp(key)).unwrap_or_default();
    let source = source_of(s, id);
    s.documents
        .baseline
        .entry(id)
        .or_insert_with(|| source.clone());
    let fresh = !st.analyzed;
    if source != st.text || !st.analyzed {
        st.completion = None;
        st.buf.set_text(&source);
        st.text = source;
        st.reanalyze();
    }
    if fresh {
        if let Some(view) = s.documents.views.get(&id) {
            st.buf.cursors = vec![Cursor::at(view.caret.min(st.text.chars().count()))];
        }
    }
    if let Some((target, line)) = s.goto_line {
        if target == id {
            s.goto_line = None;
            let pos = st.buf.line_start_of(line.saturating_sub(1));
            st.buf.cursors = vec![Cursor::at(pos)];
            st.folded.clear();
            st.reveal = true;
            ui.memory_mut(|m| m.request_focus(key));
        }
    }
    find_bar(ui, &mut st);
    code_area(ui, s, id, &mut st, key);
    if let Some(c) = st.buf.cursors.first() {
        s.documents.views.entry(id).or_default().caret = c.head;
    }
    ui.data_mut(|d| d.insert_temp(key, st));
}

fn find_bar(ui: &mut Ui, st: &mut EditorState) {
    if !st.find.open {
        return;
    }
    let c = &config::theme().colors;
    egui::Frame::none()
        .fill(rgb(c.panel_alt))
        .inner_margin(4.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(
                    TextEdit::singleline(&mut st.find.query)
                        .hint_text("Find")
                        .desired_width(220.0),
                );
                if st.find.focus {
                    r.request_focus();
                    st.find.focus = false;
                }
                let found = find::matches(&st.buf.chars, &st.find.query, st.find.case_sensitive);
                ui.toggle_value(&mut st.find.case_sensitive, "Aa")
                    .on_hover_text("Match case");
                let step = |st: &mut EditorState, forward: bool| {
                    let found =
                        find::matches(&st.buf.chars, &st.find.query, st.find.case_sensitive);
                    let head = st.buf.cursors[0].range();
                    let from = if forward { head.1 } else { head.0 };
                    if let Some(i) = find::next_from(&found, from, forward) {
                        st.find.current = i;
                        st.buf.cursors = vec![Cursor {
                            anchor: found[i].0,
                            head: found[i].1,
                        }];
                        st.reveal = true;
                    }
                };
                if widgets::icon_button(ui, "chevron-up", 22.0, "Previous match (Shift+Enter)")
                    .clicked()
                {
                    step(st, false);
                }
                if widgets::icon_button(ui, "chevron-down", 22.0, "Next match (Enter)").clicked() {
                    step(st, true);
                }
                if r.lost_focus()
                    && ui.input(|i| i.key_pressed(sentez_render::ui_data::SCRIPT_ACCEPT))
                {
                    let back = ui.input(|i| i.modifiers.shift);
                    step(st, !back);
                    r.request_focus();
                }
                ui.label(if found.is_empty() {
                    "No results".to_owned()
                } else {
                    format!("{} matches", found.len())
                });
                ui.toggle_value(&mut st.find.replace, "Replace").clicked();
                if widgets::icon_button(ui, "x", 22.0, "Close (Esc)").clicked()
                    || (r.has_focus()
                        && ui.input(|i| i.key_pressed(sentez_render::ui_data::SCRIPT_CANCEL)))
                {
                    st.find.open = false;
                }
            });
            if st.find.replace {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut st.find.with)
                            .hint_text("Replace with")
                            .desired_width(220.0),
                    );
                    if ui.button("Replace").clicked() {
                        let found =
                            find::matches(&st.buf.chars, &st.find.query, st.find.case_sensitive);
                        let sel = st.buf.cursors[0].range();
                        if let Some(m) = found.iter().find(|m| **m == sel) {
                            let with = st.find.with.clone();
                            st.buf.replace_range(m.0, m.1, &with);
                        }
                    }
                    if ui.button("Replace All").clicked() {
                        let found =
                            find::matches(&st.buf.chars, &st.find.query, st.find.case_sensitive);
                        let text = find::replace_all(&st.buf.chars, &found, &st.find.with);
                        st.buf.set_text(&text);
                    }
                });
            }
        });
}

fn sync_source(s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    let text_now = st.buf.text();
    if text_now != st.text {
        st.text = text_now.clone();
        s.set_property(id, sentez_types::names::Source, Variant::String(text_now));
        st.reanalyze();
    }
}
fn code_area(ui: &mut Ui, s: &mut EditorSession, id: InstanceId, st: &mut EditorState, key: Id) {
    let t = config::theme();
    let syn = &config::syntax().colors;
    let font = FontId::monospace(t.metrics.code_font_size);
    let line_h = ui.fonts(|f| f.row_height(&font)) + 3.0;
    let char_w = ui.fonts(|f| f.glyph_width(&font, '0'));
    let focused = ui.memory(|m| m.has_focus(key));
    let page = ((ui.available_height() / line_h) as usize).max(1);

    sync_source(s, id, st);
    let mut reveal_input = false;
    if focused {
        for event in ui.input(|i| i.events.clone()) {
            let mut out = input::handle(ui, &mut st.buf, st.completion.is_some(), page, event);
            if out.undo {
                s.undo();
            }
            if out.redo {
                s.redo();
            }
            if let Some(replace) = out.open_find.take() {
                st.find.open = true;
                st.find.replace = replace;
                st.find.focus = true;
                let (a, b) = st.buf.cursors[0].range();
                if a != b && st.buf.line_of(a) == st.buf.line_of(b) {
                    st.find.query = st.buf.chars[a..b].iter().collect();
                }
            }
            if let Some(fold_it) = out.fold {
                let line = st.buf.line_of(st.buf.cursors[0].head);
                let target = st
                    .analysis
                    .folds
                    .iter()
                    .filter(|f| f.start_line <= line && line <= f.end_line)
                    .max_by_key(|f| f.start_line)
                    .map(|f| f.start_line);
                if let Some(l) = target {
                    if fold_it {
                        st.folded.insert(l);
                    } else {
                        st.folded.remove(&l);
                    }
                }
            }
            let db = sentez_reflection::embedded();
            match out.completion_key.take() {
                Some(CompletionKey::Close) => st.completion = None,
                Some(k) => {
                    if let Some(c) = st.completion.as_mut() {
                        let n = c.completion.items.len().max(1);
                        match k {
                            CompletionKey::Up => c.selected = (c.selected + n - 1) % n,
                            CompletionKey::Down => c.selected = (c.selected + 1) % n,
                            _ => {}
                        }
                    }
                    if k == CompletionKey::Accept {
                        if let Some(c) = st.completion.take() {
                            accept(s, id, st, &c, c.selected);
                            out.edited = true;
                        }
                    }
                }
                None => {}
            }
            if out.edited {
                sync_source(s, id, st);
            }
            if out.edited || out.moved || out.forced_completion {
                let caret = st.buf.cursors.last().map_or(0, |c| c.head);
                let previous = st
                    .completion
                    .as_ref()
                    .filter(|c| c.selected != 0)
                    .and_then(|c| c.completion.items.get(c.selected));
                let want = out.forced_completion
                    || out.typed_trigger
                    || (st.completion.is_some() && out.edited);
                st.completion = if want && st.buf.cursors.len() == 1 {
                    completion::complete(&st.analysis, caret, &db, out.forced_completion).map(|c| {
                        CompletionState {
                            selected: previous
                                .and_then(|p| c.items.iter().position(|i| i.label == p.label))
                                .unwrap_or_default(),
                            completion: c,
                        }
                    })
                } else {
                    None
                };
            }

            reveal_input |= out.edited || out.moved;
        }
    }
    let db = sentez_reflection::embedded();
    let caret = st
        .buf
        .cursors
        .last()
        .map_or(0, |c| c.head)
        .min(st.buf.chars.len());
    if reveal_input {
        st.reveal = true;
        let line = st.buf.line_of(caret);
        let hidden: Vec<usize> = st
            .analysis
            .folds
            .iter()
            .filter(|f| f.start_line < line && line <= f.end_line)
            .map(|f| f.start_line)
            .collect();
        for h in hidden {
            st.folded.remove(&h);
        }
    }
    let total = st.buf.line_count();
    let starts = view::line_starts(&st.buf.chars);
    let visible = view::visible_lines(&st.analysis, &st.folded, total);
    let digits = total.to_string().len().max(2);
    let m = Metrics {
        font: font.clone(),
        line_h,
        char_w,
        gutter_w: digits as f32 * char_w + 40.0,
    };
    let max_len = starts
        .iter()
        .enumerate()
        .map(|(i, s)| starts.get(i + 1).map_or(st.buf.chars.len(), |n| n - 1) - s)
        .max()
        .unwrap_or(0);
    let found = if st.find.open {
        find::matches(&st.buf.chars, &st.find.query, st.find.case_sensitive)
    } else {
        Vec::new()
    };
    let avail = ui.available_rect_before_wrap();
    let content_w = (m.gutter_w + max_len as f32 * char_w + 80.0).max(avail.width());
    let content_h = visible.len() as f32 * line_h + 40.0;
    let time = ui.input(|i| i.time);
    let mut caret_screen: Option<Pos2> = None;
    let mut picked: Option<usize> = None;
    let mut hover: Option<String> = None;
    let mut reveal = std::mem::take(&mut st.reveal);
    let mut acts: Vec<Act> = Vec::new();

    let offset = s.documents.views.entry(id).or_default().scroll;
    let scroll = egui::ScrollArea::both()
        .id_salt(key.with("scroll"))
        .scroll_offset(offset.into())
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                vec2(content_w, content_h.max(viewport.height())),
                Sense::hover(),
            );
            let resp = ui.interact(rect, key, Sense::click_and_drag());
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    key,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: true,
                        escape: false,
                    },
                )
            });
            let frame = view::Frame {
                a: &st.analysis,
                buf: &st.buf,
                m: &m,
                origin: rect.min,
                visible: &visible,
                starts: &starts,
                folded: &st.folded,
                found: &found,
                focused,
                time,
            };
            let first_row = (viewport.min.y / line_h).floor().max(0.0) as usize;
            let last_row = ((viewport.max.y / line_h).ceil() as usize + 1).min(visible.len());
            let painter = ui.painter_at(ui.clip_rect());
            painter.rect_filled(ui.clip_rect(), 0.0, rgb(config::theme().colors.panel_dark));
            frame.paint(ui, &painter, first_row..last_row, content_w);
            caret_screen = frame.pos_of(ui, caret);
            if reveal {
                if let Some(p) = caret_screen {
                    ui.scroll_to_rect(
                        Rect::from_min_size(p, vec2(char_w, line_h))
                            .expand2(vec2(sentez_render::ui_data::SCRIPT_SCROLL_MARGIN_X, line_h)),
                        None,
                    );
                }
                reveal = false;
            }
            let index_at = |ui: &Ui, pos: Pos2| -> Option<(usize, bool)> {
                let row = ((pos.y - rect.min.y) / line_h).floor();
                if row < 0.0 {
                    return None;
                }
                let line = *visible.get((row as usize).min(visible.len() - 1))?;
                let (ls, le) = (starts[line], frame.line_end(line));
                let x = pos.x - rect.min.x - m.gutter_w;
                let g = view::layout(ui, &st.analysis, ls, le, &font);
                let idx = ls + g.cursor_from_pos(vec2(x, 0.0)).ccursor.index.min(le - ls);
                Some((idx, x <= g.size().x + char_w))
            };
            let mods = ui.input(|i| i.modifiers);
            if let Some(pos) = resp.interact_pointer_pos() {
                let gutter = pos.x < rect.min.x + m.gutter_w;
                let line_hit = index_at(ui, pos);
                if resp.drag_started() || resp.clicked() {
                    resp.request_focus();
                    if gutter && pos.x > rect.min.x + m.gutter_w - 20.0 {
                        if let Some((idx, _)) = line_hit {
                            acts.push(Act::Fold(idx));
                        }
                    } else if let Some((idx, _)) = line_hit {
                        acts.push(if mods.alt {
                            Act::Add(idx)
                        } else if mods.shift {
                            Act::Extend(idx)
                        } else {
                            Act::Set(idx)
                        });
                    }
                } else if resp.dragged() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Extend(idx));
                    }
                }
                if resp.double_clicked() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Word(idx));
                    }
                }
            }
            if resp.hovered() && !resp.dragged() {
                if let Some(pos) = resp.hover_pos() {
                    if let Some((idx, inside)) = index_at(ui, pos) {
                        if inside {
                            hover = hover::hover_text(&st.analysis, idx, &db);
                        }
                    }
                }
            }
            if let Some(text) = hover.take() {
                resp.on_hover_text(text);
            }
        });

    s.documents.views.entry(id).or_default().scroll = scroll.state.offset.into();
    apply_mouse(st, acts);
    scroll_markers(ui, st, avail, total, &found, syn);
    if focused {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
        if let Some(p) = caret_screen {
            if let Some(c) = st.completion.as_mut() {
                picked = popup::show_completion(
                    ui.ctx(),
                    p + vec2(sentez_render::ui_data::SCRIPT_COMPLETION_OFFSET_X, line_h),
                    c,
                    &font,
                )
                .and_then(|it| c.completion.items.iter().position(|x| x.label == it.label));
            } else if let Some(sig) = signature::signature_at(&st.analysis, caret, &db) {
                popup::show_signature(
                    ui.ctx(),
                    p - vec2(
                        sentez_render::ui_data::SCRIPT_SIGNATURE_OFFSET_X,
                        sentez_render::ui_data::SCRIPT_SIGNATURE_OFFSET_Y,
                    ),
                    &sig,
                    &font,
                );
            }
        }
    }
    if let Some((i, c)) = picked.and_then(|i| st.completion.take().map(|c| (i, c))) {
        accept(s, id, st, &c, i);
    }
}

enum Act {
    Fold(usize),
    Add(usize),
    Extend(usize),
    Set(usize),
    Word(usize),
}

fn apply_mouse(st: &mut EditorState, acts: Vec<Act>) {
    for act in acts {
        st.completion = None;
        match act {
            Act::Fold(idx) => {
                let line = st.buf.line_of(idx);
                if st.analysis.folds.iter().any(|f| f.start_line == line)
                    && !st.folded.remove(&line)
                {
                    st.folded.insert(line);
                }
            }
            Act::Add(idx) => st.buf.add_cursor(idx),
            Act::Extend(idx) => {
                let last = st.buf.cursors.len() - 1;
                st.buf.cursors[last].head = idx;
            }
            Act::Set(idx) => {
                st.buf.cursors = vec![Cursor::at(idx)];
                st.completion = None;
            }
            Act::Word(idx) => {
                let (a, b) = st.buf.word_range(idx);
                st.buf.cursors = vec![Cursor { anchor: a, head: b }];
            }
        }
    }
}

fn accept(
    s: &mut EditorSession,
    id: InstanceId,
    st: &mut EditorState,
    c: &CompletionState,
    index: usize,
) {
    let Some(item) = c.completion.items.get(index) else {
        return;
    };
    let caret = st.buf.cursors[0].head;
    let end = caret
        + st.buf.chars[caret..]
            .iter()
            .take_while(|ch| ch.is_alphanumeric() || **ch == '_')
            .count();
    st.buf.replace_range(c.completion.start, end, &item.label);
    st.text = st.buf.text();
    if let Err(e) = s.edit("Accept completion", None, |dm| {
        dm.set_property(
            id,
            sentez_types::names::Source,
            Variant::String(st.text.clone()),
        )
    }) {
        s.error(e.to_string());
    }
    st.reanalyze();
    st.reveal = true;
}

fn scroll_markers(
    ui: &Ui,
    st: &EditorState,
    avail: Rect,
    total: usize,
    found: &[(usize, usize)],
    syn: &config::SyntaxColors,
) {
    let painter = ui.painter();
    let mark = |line: usize, color: egui::Color32, x: f32| {
        let y = avail.min.y + (line as f32 + 0.5) / total.max(1) as f32 * avail.height();
        painter.rect_filled(
            Rect::from_center_size(
                pos2(avail.max.x - x, y),
                vec2(
                    sentez_render::ui_data::SCRIPT_MARKER_X,
                    sentez_render::ui_data::SCRIPT_MARKER_Y,
                ),
            ),
            0.0,
            color,
        );
    };
    for (a, _) in found {
        mark(
            st.buf.line_of(*a),
            sentez_render::ui_data::DIAGNOSTIC_COLOR,
            11.0,
        );
    }
    for c in &st.buf.cursors {
        mark(st.buf.line_of(c.head), egui::Color32::from_gray(200), 7.0);
    }
    for d in &st.analysis.diagnostics {
        mark(
            d.line,
            rgb(if d.severity == Severity::Error {
                syn.error
            } else {
                syn.warning
            }),
            3.0,
        );
    }
}

#[cfg(test)]
mod tests;
