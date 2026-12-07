//! Painting of the code area: gutter, folds, selections, highlighted text, diagnostics, brackets, caret.

use super::analysis::{Analysis, Severity};
use super::buffer::Buffer;
use super::lexer::Kind;
use crate::config;
use crate::ui::{icons, rgb};
use egui::text::{CCursor, LayoutJob, TextFormat};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use std::collections::BTreeSet;
use std::sync::Arc;

pub struct Metrics {
    pub font: FontId,
    pub line_h: f32,
    pub char_w: f32,
    pub gutter_w: f32,
}

pub fn line_starts(chars: &[char]) -> Vec<usize> {
    let mut v = vec![0];
    v.extend(
        chars
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '\n')
            .map(|(i, _)| i + 1),
    );
    v
}

/// Lines that stay visible once the folded regions are collapsed.
pub fn visible_lines(a: &Analysis, folded: &BTreeSet<usize>, total: usize) -> Vec<usize> {
    let mut hidden = vec![false; total];
    for r in a.folds.iter().filter(|r| folded.contains(&r.start_line)) {
        let (first, last) = (r.start_line + 1, r.end_line.min(total.saturating_sub(1)));
        if first <= last {
            hidden[first..=last].fill(true);
        }
    }
    (0..total).filter(|l| !hidden[*l]).collect()
}

fn line_job(a: &Analysis, ls: usize, le: usize, font: &FontId) -> LayoutJob {
    let syn = config::syntax();
    let col = &syn.colors;
    let mut job = LayoutJob::default();
    let fmt = |c: [u8; 3]| TextFormat {
        font_id: font.clone(),
        color: rgb(c),
        ..Default::default()
    };
    let mut at = ls;
    let first = a.tokens.partition_point(|t| t.end <= ls);
    for (idx, t) in a.tokens.iter().enumerate().skip(first) {
        if t.start >= le {
            break;
        }
        let (s, e) = (t.start.max(ls), t.end.min(le));
        if s > at {
            job.append(
                &a.chars[at..s].iter().collect::<String>(),
                0.0,
                fmt(col.default),
            );
        }
        let text: String = a.chars[s..e].iter().collect();
        let word = t.text(&a.chars);
        let prev_member = idx > 0
            && a.tokens[idx - 1].kind == Kind::Punct
            && matches!(a.tokens[idx - 1].text(&a.chars).as_str(), "." | ":");
        let call = a.tokens.get(idx + 1).is_some_and(|n| n.is(&a.chars, "("));
        let color = match t.kind {
            Kind::Keyword => col.keyword,
            Kind::Number => col.number,
            Kind::Str => col.string,
            Kind::Comment => col.comment,
            Kind::Ident if call => col.function,
            Kind::Ident if prev_member => col.property,
            Kind::Ident if syn.builtins.contains(&word) => col.builtin,
            _ => col.default,
        };
        job.append(&text, 0.0, fmt(color));
        at = e;
    }
    if at < le {
        job.append(
            &a.chars[at..le].iter().collect::<String>(),
            0.0,
            fmt(col.default),
        );
    }
    if job.text.is_empty() {
        job.append(" ", 0.0, fmt(col.default));
    }
    job
}

pub fn layout(ui: &Ui, a: &Analysis, ls: usize, le: usize, font: &FontId) -> Arc<egui::Galley> {
    ui.fonts(|f| f.layout_job(line_job(a, ls, le, font)))
}

pub fn match_bracket(a: &Analysis, buf: &Buffer) -> Option<(usize, usize)> {
    let head = buf.cursors.first()?.head;
    let pairs = [('(', ')'), ('[', ']'), ('{', '}')];
    let punct: Vec<(usize, char)> = a
        .tokens
        .iter()
        .filter(|t| t.kind == Kind::Punct && t.end - t.start == 1)
        .map(|t| (t.start, a.chars[t.start]))
        .collect();
    for pos in [head, head.wrapping_sub(1)] {
        let Some(&(p, c)) = punct.iter().find(|(p, _)| *p == pos) else {
            continue;
        };
        for (o, cl) in pairs {
            if c == o {
                let mut depth = 0;
                for (q, d) in punct.iter().filter(|(q, _)| *q >= p) {
                    if *d == o {
                        depth += 1;
                    } else if *d == cl {
                        depth -= 1;
                        if depth == 0 {
                            return Some((p, *q));
                        }
                    }
                }
            } else if c == cl {
                let mut depth = 0;
                for (q, d) in punct.iter().filter(|(q, _)| *q <= p).rev() {
                    if *d == cl {
                        depth += 1;
                    } else if *d == o {
                        depth -= 1;
                        if depth == 0 {
                            return Some((*q, p));
                        }
                    }
                }
            }
        }
    }
    None
}

fn wavy(painter: &Painter, x0: f32, x1: f32, y: f32, color: Color32) {
    let mut pts = Vec::new();
    let mut x = x0;
    let mut up = false;
    while x < x1 {
        pts.push(Pos2::new(x, if up { y - 1.5 } else { y }));
        x += 2.0;
        up = !up;
    }
    pts.push(Pos2::new(x1, y));
    if pts.len() > 1 {
        painter.add(egui::Shape::line(pts, Stroke::new(1.0_f32, color)));
    }
}

pub struct Frame<'a> {
    pub a: &'a Analysis,
    pub buf: &'a Buffer,
    pub m: &'a Metrics,
    pub origin: Pos2,
    pub visible: &'a [usize],
    pub starts: &'a [usize],
    pub folded: &'a BTreeSet<usize>,
    pub found: &'a [(usize, usize)],
    pub focused: bool,
    pub time: f64,
}

impl Frame<'_> {
    pub fn line_end(&self, line: usize) -> usize {
        self.starts
            .get(line + 1)
            .map_or(self.a.chars.len(), |s| s - 1)
    }

    pub fn row_y(&self, row: usize) -> f32 {
        self.origin.y + row as f32 * self.m.line_h
    }

    /// Screen position of a char index, if its line is currently visible.
    pub fn pos_of(&self, ui: &Ui, pos: usize) -> Option<Pos2> {
        let line = self.starts.partition_point(|s| *s <= pos).saturating_sub(1);
        let row = self.visible.iter().position(|l| *l == line)?;
        let (ls, le) = (self.starts[line], self.line_end(line));
        let g = layout(ui, self.a, ls, le, &self.m.font);
        let r = g.pos_from_ccursor(CCursor::new((pos - ls).min(le - ls)));
        Some(Pos2::new(
            self.origin.x + self.m.gutter_w + r.min.x,
            self.row_y(row),
        ))
    }

    pub fn paint(
        &self,
        ui: &Ui,
        painter: &Painter,
        rows: std::ops::Range<usize>,
        width: f32,
    ) -> Vec<(usize, Rect)> {
        let syn = config::syntax();
        let col = &syn.colors;
        let m = self.m;
        let text_x = self.origin.x + m.gutter_w;
        let bracket = match_bracket(self.a, self.buf);
        let caret_lines: Vec<usize> = self
            .buf
            .cursors
            .iter()
            .map(|c| self.buf.line_of(c.head))
            .collect();
        let mut line_rects = Vec::new();
        let blink = self.focused && ((self.time * 2.0) as i64 % 2 == 0);
        for row in rows {
            let Some(&line) = self.visible.get(row) else {
                break;
            };
            let (ls, le) = (self.starts[line], self.line_end(line));
            let y = self.row_y(row);
            let line_rect =
                Rect::from_min_size(Pos2::new(self.origin.x, y), Vec2::new(width, m.line_h));
            line_rects.push((line, line_rect));
            if caret_lines.contains(&line) && self.focused {
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(text_x, y),
                        Vec2::new(width - m.gutter_w, m.line_h),
                    ),
                    0.0,
                    rgb(col.current_line),
                );
            }
            let galley = layout(ui, self.a, ls, le, &m.font);
            let x_of = |p: usize| {
                galley
                    .pos_from_ccursor(CCursor::new(p.saturating_sub(ls).min(le - ls)))
                    .min
                    .x
            };
            let span = |painter: &Painter, a: usize, b: usize, color: Color32| {
                let (a, b) = (a.max(ls), b.min(le + 1));
                if a >= b {
                    return;
                }
                let x0 = text_x + x_of(a);
                let x1 = text_x + x_of(b.min(le)) + if b > le { m.char_w } else { 0.0 };
                painter.rect_filled(
                    Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x1.max(x0 + 1.0), y + m.line_h)),
                    0.0,
                    color,
                );
            };
            for (a, b) in self.found {
                span(
                    painter,
                    *a,
                    *b,
                    Color32::from_rgba_unmultiplied(220, 170, 60, 70),
                );
            }
            for c in &self.buf.cursors {
                let (a, b) = c.range();
                if a != b {
                    span(painter, a, b, rgb(col.selection));
                }
            }
            if let Some((p, q)) = bracket {
                for b in [p, q] {
                    if b >= ls && b < le {
                        span(painter, b, b + 1, rgb(col.match_bracket));
                    }
                }
            }
            painter.galley(
                Pos2::new(text_x, y + (m.line_h - galley.size().y) / 2.0),
                galley.clone(),
                Color32::WHITE,
            );
            if self.folded.contains(&line) {
                let x = text_x + galley.size().x + 6.0;
                painter.rect_stroke(
                    Rect::from_min_size(Pos2::new(x, y + 3.0), Vec2::new(22.0, m.line_h - 6.0)),
                    3.0,
                    Stroke::new(1.0_f32, rgb(col.gutter)),
                );
                painter.text(
                    Pos2::new(x + 11.0, y + m.line_h / 2.0),
                    Align2::CENTER_CENTER,
                    "...",
                    m.font.clone(),
                    rgb(col.gutter),
                );
            }
            for d in self.a.diagnostics.iter().filter(|d| d.line == line) {
                let color = rgb(if d.severity == Severity::Error {
                    col.error
                } else {
                    col.warning
                });
                let (a, b) = (d.start.max(ls), d.end.min(le).max(d.start.max(ls) + 1));
                wavy(
                    painter,
                    text_x + x_of(a),
                    text_x + x_of(b.min(le)).max(text_x + x_of(a) + m.char_w),
                    y + m.line_h - 2.0,
                    color,
                );
                painter.circle_filled(
                    Pos2::new(self.origin.x + 6.0, y + m.line_h / 2.0),
                    3.0,
                    color,
                );
            }
            if blink {
                for c in self
                    .buf
                    .cursors
                    .iter()
                    .filter(|c| c.head >= ls && c.head <= le)
                {
                    let x = text_x + x_of(c.head);
                    painter.line_segment(
                        [Pos2::new(x, y + 1.0), Pos2::new(x, y + m.line_h - 1.0)],
                        Stroke::new(1.5_f32, Color32::WHITE),
                    );
                }
            }
            let active = caret_lines.contains(&line);
            painter.text(
                Pos2::new(self.origin.x + m.gutter_w - 24.0, y + m.line_h / 2.0),
                Align2::RIGHT_CENTER,
                (line + 1).to_string(),
                m.font.clone(),
                rgb(if active {
                    col.gutter_active
                } else {
                    col.gutter
                }),
            );
            if let Some(r) = self.a.folds.iter().find(|r| r.start_line == line) {
                let glyph = if self.folded.contains(&line) {
                    "chevron-right"
                } else {
                    "chevron-down"
                };
                let _ = r;
                icons::paint(
                    painter,
                    Rect::from_center_size(
                        Pos2::new(self.origin.x + m.gutter_w - 10.0, y + m.line_h / 2.0),
                        Vec2::splat(11.0),
                    ),
                    glyph,
                    rgb(col.gutter),
                );
            }
        }
        line_rects
    }
}
