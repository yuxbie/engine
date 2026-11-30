//! Text buffer with multiple cursors and the editing rules of a code editor (pairs, indentation, comments).

use crate::config;

pub const INDENT: &str = "    ";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cursor {
    pub anchor: usize,
    pub head: usize,
}

impl Cursor {
    pub fn at(pos: usize) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }
    pub fn range(&self) -> (usize, usize) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    WordLeft,
    WordRight,
    DocStart,
    DocEnd,
    PageUp(usize),
    PageDown(usize),
}

struct Edit {
    start: usize,
    end: usize,
    text: Vec<char>,
    caret: usize,
}

#[derive(Clone)]
pub struct Buffer {
    pub chars: Vec<char>,
    pub cursors: Vec<Cursor>,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn closer(open: char) -> Option<char> {
    Some(match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '"' => '"',
        '\'' => '\'',
        _ => return None,
    })
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            cursors: vec![Cursor::at(0)],
        }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn set_text(&mut self, text: &str) {
        self.chars = text.chars().collect();
        let n = self.chars.len();
        for c in &mut self.cursors {
            c.anchor = c.anchor.min(n);
            c.head = c.head.min(n);
        }
    }

    pub fn line_count(&self) -> usize {
        self.chars.iter().filter(|c| **c == '\n').count() + 1
    }

    pub fn line_of(&self, pos: usize) -> usize {
        self.chars[..pos.min(self.chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
    }

    pub fn line_start(&self, pos: usize) -> usize {
        let mut p = pos.min(self.chars.len());
        while p > 0 && self.chars[p - 1] != '\n' {
            p -= 1;
        }
        p
    }

    pub fn line_end(&self, pos: usize) -> usize {
        let mut p = pos.min(self.chars.len());
        while p < self.chars.len() && self.chars[p] != '\n' {
            p += 1;
        }
        p
    }

    pub fn line_start_of(&self, line: usize) -> usize {
        let mut seen = 0;
        for (i, c) in self.chars.iter().enumerate() {
            if seen == line {
                return self.line_start(i);
            }
            if *c == '\n' {
                seen += 1;
            }
        }
        if seen == line {
            self.chars.len()
        } else {
            self.chars.len()
        }
    }

    pub fn normalize(&mut self) {
        self.cursors.sort_by_key(|c| c.range());
        let mut out: Vec<Cursor> = Vec::new();
        for c in self.cursors.drain(..) {
            match out.last_mut() {
                Some(last)
                    if c.range().0 < last.range().1
                        || (c.range().0 == last.range().1 && c.is_empty() && last.is_empty()) =>
                {
                    let (a, b) = (last.range().0, last.range().1.max(c.range().1));
                    *last = Cursor { anchor: a, head: b };
                }
                _ => out.push(c),
            }
        }
        self.cursors = out;
    }

    pub fn selected_text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for c in &self.cursors {
            let (a, b) = c.range();
            if a != b {
                parts.push(self.chars[a..b].iter().collect());
            }
        }
        if parts.is_empty() {
            let c = self.cursors[0];
            let (s, e) = (self.line_start(c.head), self.line_end(c.head));
            return format!("{}\n", self.chars[s..e].iter().collect::<String>());
        }
        parts.join("\n")
    }

    fn apply(&mut self, edits: Vec<Edit>) {
        let mut out: Vec<char> = Vec::with_capacity(self.chars.len());
        let mut carets = Vec::with_capacity(edits.len());
        let mut at = 0;
        for e in &edits {
            out.extend_from_slice(&self.chars[at..e.start]);
            carets.push(out.len() + e.caret);
            out.extend_from_slice(&e.text);
            at = e.end;
        }
        out.extend_from_slice(&self.chars[at..]);
        self.chars = out;
        self.cursors = carets.into_iter().map(Cursor::at).collect();
    }

    fn per_cursor(&mut self, f: impl Fn(&Buffer, Cursor) -> Edit) {
        self.normalize();
        let edits: Vec<Edit> = self.cursors.iter().map(|c| f(self, *c)).collect();
        self.apply(edits);
    }

    pub fn insert(&mut self, s: &str) {
        let text: Vec<char> = s.chars().collect();
        self.per_cursor(|_, c| {
            let (a, b) = c.range();
            Edit {
                start: a,
                end: b,
                caret: text.len(),
                text: text.clone(),
            }
        });
    }

    pub fn type_char(&mut self, ch: char) {
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let next = b.chars.get(e).copied();
            let prev = if a > 0 {
                b.chars.get(a - 1).copied()
            } else {
                None
            };
            let is_quote = ch == '"' || ch == '\'';
            if a != e {
                if let Some(close) = closer(ch) {
                    let mut text = vec![ch];
                    text.extend_from_slice(&b.chars[a..e]);
                    text.push(close);
                    let caret = text.len();
                    return Edit {
                        start: a,
                        end: e,
                        text,
                        caret,
                    };
                }
            } else if (ch == ')' || ch == ']' || ch == '}' || is_quote) && next == Some(ch) {
                return Edit {
                    start: a,
                    end: a + 1,
                    text: vec![ch],
                    caret: 1,
                };
            } else if let Some(close) = closer(ch) {
                let boundary = next.map_or(true, |n| {
                    n.is_whitespace() || ")]}".contains(n) || n == ',' || n == ';'
                });
                let word_before = prev.is_some_and(|p| is_word(p) || p == ch);
                if boundary && !(is_quote && word_before) {
                    return Edit {
                        start: a,
                        end: e,
                        text: vec![ch, close],
                        caret: 1,
                    };
                }
            }
            Edit {
                start: a,
                end: e,
                text: vec![ch],
                caret: 1,
            }
        });
    }

    fn indent_of_line(&self, pos: usize) -> Vec<char> {
        let s = self.line_start(pos);
        self.chars[s..]
            .iter()
            .take_while(|c| **c == ' ' || **c == '\t')
            .copied()
            .collect()
    }

    pub fn newline(&mut self) {
        let openers = &config::script_types().indent_openers;
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let mut indent = b.indent_of_line(a);
            let before: String = b.chars[b.line_start(a)..a].iter().collect();
            let trimmed = before.trim_end();
            let opens = openers.iter().any(|o| {
                trimmed.ends_with(o.as_str())
                    && (!o.chars().all(is_word)
                        || !trimmed[..trimmed.len() - o.len()].ends_with(is_word))
            }) || (trimmed.contains("function") && trimmed.ends_with(')'));
            let between = a > 0
                && matches!(
                    (b.chars[a - 1], b.chars.get(e)),
                    ('{', Some('}')) | ('(', Some(')')) | ('[', Some(']'))
                );
            let mut text = vec!['\n'];
            text.extend(&indent);
            if opens {
                text.extend(INDENT.chars());
            }
            let caret = text.len();
            if between {
                text.push('\n');
                text.append(&mut indent);
            }
            Edit {
                start: a,
                end: e,
                text,
                caret,
            }
        });
    }

    pub fn backspace(&mut self) {
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            if a != e {
                return Edit {
                    start: a,
                    end: e,
                    text: vec![],
                    caret: 0,
                };
            }
            if a == 0 {
                return Edit {
                    start: 0,
                    end: 0,
                    text: vec![],
                    caret: 0,
                };
            }
            let pair = closer(b.chars[a - 1]).is_some_and(|cl| b.chars.get(a) == Some(&cl));
            if pair {
                return Edit {
                    start: a - 1,
                    end: a + 1,
                    text: vec![],
                    caret: 0,
                };
            }
            let ls = b.line_start(a);
            let col = a - ls;
            if col >= INDENT.len()
                && col % INDENT.len() == 0
                && b.chars[ls..a].iter().all(|c| *c == ' ')
            {
                return Edit {
                    start: a - INDENT.len(),
                    end: a,
                    text: vec![],
                    caret: 0,
                };
            }
            Edit {
                start: a - 1,
                end: a,
                text: vec![],
                caret: 0,
            }
        });
    }

    pub fn delete(&mut self) {
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let end = if a == e {
                (e + 1).min(b.chars.len())
            } else {
                e
            };
            Edit {
                start: a,
                end,
                text: vec![],
                caret: 0,
            }
        });
    }

    fn lines_touched(&self) -> Vec<usize> {
        let mut starts: Vec<usize> = Vec::new();
        for c in &self.cursors {
            let (a, b) = c.range();
            let last = if b > a && b > 0 && self.chars[b - 1] == '\n' {
                b - 1
            } else {
                b
            };
            let mut p = self.line_start(a);
            loop {
                if !starts.contains(&p) {
                    starts.push(p);
                }
                let end = self.line_end(p);
                if end >= last || end >= self.chars.len() {
                    break;
                }
                p = end + 1;
            }
        }
        starts.sort();
        starts
    }

    fn edit_lines(&mut self, starts: Vec<usize>, f: impl Fn(&[char]) -> (usize, Vec<char>)) {
        let edits: Vec<(usize, usize, Vec<char>)> = starts
            .iter()
            .map(|s| {
                let e = self.line_end(*s);
                let (remove, insert) = f(&self.chars[*s..e]);
                (*s, *s + remove, insert)
            })
            .collect();
        let map = |pos: usize| {
            let mut delta: isize = 0;
            for (s, e, ins) in &edits {
                if pos < *s {
                    break;
                }
                if pos >= *e {
                    delta += ins.len() as isize - (*e - *s) as isize;
                } else {
                    return (*s as isize + delta + ins.len() as isize) as usize;
                }
            }
            (pos as isize + delta) as usize
        };
        let cursors: Vec<Cursor> = self
            .cursors
            .iter()
            .map(|c| Cursor {
                anchor: map(c.anchor),
                head: map(c.head),
            })
            .collect();
        let mut out = Vec::with_capacity(self.chars.len());
        let mut at = 0;
        for (s, e, ins) in &edits {
            out.extend_from_slice(&self.chars[at..*s]);
            out.extend_from_slice(ins);
            at = *e;
        }
        out.extend_from_slice(&self.chars[at..]);
        self.chars = out;
        self.cursors = cursors;
    }

    pub fn tab(&mut self, outdent: bool) {
        let multi = self
            .cursors
            .iter()
            .any(|c| !c.is_empty() && self.line_of(c.range().0) != self.line_of(c.range().1));
        if outdent || multi {
            let starts = self.lines_touched();
            if outdent {
                self.edit_lines(starts, |line| {
                    let n = line
                        .iter()
                        .take(INDENT.len())
                        .take_while(|c| **c == ' ')
                        .count();
                    let n = if n == 0 && line.first() == Some(&'\t') {
                        1
                    } else {
                        n
                    };
                    (n, vec![])
                });
            } else {
                self.edit_lines(starts, |_| (0, INDENT.chars().collect()));
            }
        } else {
            self.per_cursor(|b, c| {
                let (a, e) = c.range();
                let col = a - b.line_start(a);
                let n = INDENT.len() - col % INDENT.len();
                Edit {
                    start: a,
                    end: e,
                    text: vec![' '; n],
                    caret: n,
                }
            });
        }
    }

    pub fn toggle_comment(&mut self) {
        let starts = self.lines_touched();
        let all = starts.iter().all(|s| {
            let e = self.line_end(*s);
            let line: String = self.chars[*s..e].iter().collect();
            line.trim().is_empty() || line.trim_start().starts_with("--")
        });
        if all {
            self.edit_lines(starts, |line| {
                let ws = line.iter().take_while(|c| c.is_whitespace()).count();
                if line.get(ws) == Some(&'-') && line.get(ws + 1) == Some(&'-') {
                    let strip = if line.get(ws + 2) == Some(&' ') { 3 } else { 2 };
                    let mut keep: Vec<char> = line[..ws].to_vec();
                    keep.extend_from_slice(&line[ws + strip..]);
                    (line.len(), keep)
                } else {
                    (0, vec![])
                }
            });
        } else {
            self.edit_lines(starts, |line| {
                if line.iter().all(|c| c.is_whitespace()) {
                    return (0, vec![]);
                }
                let ws = line.iter().take_while(|c| c.is_whitespace()).count();
                let mut text: Vec<char> = line[..ws].to_vec();
                text.extend("-- ".chars());
                text.extend_from_slice(&line[ws..]);
                (line.len(), text)
            });
        }
    }

    pub fn move_cursors(&mut self, motion: Motion, extend: bool) {
        for i in 0..self.cursors.len() {
            let c = self.cursors[i];
            let (a, b) = c.range();
            let head = c.head;
            let collapse = !extend && a != b && matches!(motion, Motion::Left | Motion::Right);
            let target = if collapse {
                if motion == Motion::Left {
                    a
                } else {
                    b
                }
            } else {
                self.target(head, motion)
            };
            self.cursors[i] = if extend {
                Cursor {
                    anchor: c.anchor,
                    head: target,
                }
            } else {
                Cursor::at(target)
            };
        }
        self.normalize();
    }

    fn target(&self, head: usize, motion: Motion) -> usize {
        let n = self.chars.len();
        let col = head - self.line_start(head);
        match motion {
            Motion::Left => head.saturating_sub(1),
            Motion::Right => (head + 1).min(n),
            Motion::Up | Motion::PageUp(_) => {
                let lines = if let Motion::PageUp(k) = motion { k } else { 1 };
                let mut p = head;
                for _ in 0..lines {
                    let ls = self.line_start(p);
                    if ls == 0 {
                        return 0;
                    }
                    let prev_start = self.line_start(ls - 1);
                    p = prev_start + col.min(ls - 1 - prev_start);
                }
                p
            }
            Motion::Down | Motion::PageDown(_) => {
                let lines = if let Motion::PageDown(k) = motion {
                    k
                } else {
                    1
                };
                let mut p = head;
                for _ in 0..lines {
                    let le = self.line_end(p);
                    if le >= n {
                        return n;
                    }
                    let next_start = le + 1;
                    p = next_start + col.min(self.line_end(next_start) - next_start);
                }
                p
            }
            Motion::Home => {
                let ls = self.line_start(head);
                let first = ls
                    + self.chars[ls..]
                        .iter()
                        .take_while(|c| **c == ' ' || **c == '\t')
                        .count();
                if head == first {
                    ls
                } else {
                    first.min(self.line_end(head))
                }
            }
            Motion::End => self.line_end(head),
            Motion::WordLeft => {
                let mut p = head;
                while p > 0 && !is_word(self.chars[p - 1]) && self.chars[p - 1] != '\n' {
                    p -= 1;
                }
                while p > 0 && is_word(self.chars[p - 1]) {
                    p -= 1;
                }
                if p == head && p > 0 {
                    p - 1
                } else {
                    p
                }
            }
            Motion::WordRight => {
                let mut p = head;
                while p < n && is_word(self.chars[p]) {
                    p += 1;
                }
                while p < n && !is_word(self.chars[p]) && self.chars[p] != '\n' {
                    p += 1;
                }
                if p == head && p < n {
                    p + 1
                } else {
                    p
                }
            }
            Motion::DocStart => 0,
            Motion::DocEnd => n,
        }
    }

    pub fn select_all(&mut self) {
        self.cursors = vec![Cursor {
            anchor: 0,
            head: self.chars.len(),
        }];
    }

    pub fn add_cursor(&mut self, pos: usize) {
        self.cursors.push(Cursor::at(pos.min(self.chars.len())));
        self.normalize();
    }

    pub fn word_range(&self, pos: usize) -> (usize, usize) {
        let (mut a, mut b) = (pos.min(self.chars.len()), pos.min(self.chars.len()));
        while a > 0 && is_word(self.chars[a - 1]) {
            a -= 1;
        }
        while b < self.chars.len() && is_word(self.chars[b]) {
            b += 1;
        }
        (a, b)
    }

    /// Ctrl+D: selects the word under the last cursor, then each next occurrence of the selection.
    pub fn select_next_occurrence(&mut self) {
        let last = *self.cursors.last().expect("at least one cursor");
        if last.is_empty() {
            let (a, b) = self.word_range(last.head);
            if a != b {
                *self.cursors.last_mut().expect("cursor") = Cursor { anchor: a, head: b };
            }
            return;
        }
        let (a, b) = last.range();
        let needle: Vec<char> = self.chars[a..b].to_vec();
        let n = self.chars.len();
        for step in 1..=n {
            let from = (b + step - 1) % n;
            if from + needle.len() <= n && self.chars[from..from + needle.len()] == needle[..] {
                if self
                    .cursors
                    .iter()
                    .all(|c| c.range() != (from, from + needle.len()))
                {
                    self.cursors.push(Cursor {
                        anchor: from,
                        head: from + needle.len(),
                    });
                    self.normalize();
                }
                return;
            }
        }
    }

    pub fn replace_range(&mut self, a: usize, b: usize, with: &str) {
        let mut chars = self.chars[..a].to_vec();
        chars.extend(with.chars());
        chars.extend_from_slice(&self.chars[b..]);
        self.chars = chars;
        self.cursors = vec![Cursor::at(a + with.chars().count())];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(text: &str, at: usize) -> Buffer {
        let mut b = Buffer::new(text);
        b.cursors = vec![Cursor::at(at)];
        b
    }

    #[test]
    fn brackets_and_quotes_auto_close_and_overtype() {
        let mut b = buf("", 0);
        b.type_char('(');
        assert_eq!(b.text(), "()");
        b.type_char(')');
        assert_eq!(b.text(), "()");
        assert_eq!(b.cursors[0].head, 2);
        let mut b = buf("", 0);
        b.type_char('"');
        b.insert("hi");
        b.type_char('"');
        assert_eq!(b.text(), "\"hi\"");
        let mut b = buf("it", 2);
        b.type_char('\'');
        assert_eq!(b.text(), "it'", "no pair after a word character");
    }

    #[test]
    fn backspace_removes_empty_pairs() {
        let mut b = buf("()", 1);
        b.backspace();
        assert_eq!(b.text(), "");
    }

    #[test]
    fn newline_keeps_and_adds_indentation() {
        let mut b = buf("  local x = 1", 13);
        b.newline();
        assert_eq!(b.text(), "  local x = 1\n  ");
        let mut b = buf("if x then", 9);
        b.newline();
        assert_eq!(b.text(), "if x then\n    ");
        let mut b = buf("t = {}", 5);
        b.newline();
        assert_eq!(b.text(), "t = {\n    \n}");
        assert_eq!(b.cursors[0].head, 10);
    }

    #[test]
    fn identifiers_ending_in_keywords_do_not_indent() {
        let mut b = buf("redo", 4);
        b.newline();
        assert_eq!(b.text(), "redo\n");
    }

    #[test]
    fn comment_toggle_round_trips_over_selected_lines() {
        let mut b = buf("a\n  b\n\nc", 0);
        b.cursors = vec![Cursor { anchor: 0, head: 7 }];
        b.toggle_comment();
        assert_eq!(b.text(), "-- a\n  -- b\n\nc");
        b.toggle_comment();
        assert_eq!(b.text(), "a\n  b\n\nc");
    }

    #[test]
    fn tab_indents_selection_and_shift_tab_outdents() {
        let mut b = buf("a\nb", 0);
        b.cursors = vec![Cursor { anchor: 0, head: 3 }];
        b.tab(false);
        assert_eq!(b.text(), "    a\n    b");
        b.tab(true);
        assert_eq!(b.text(), "a\nb");
        let mut b = buf("x", 1);
        b.tab(false);
        assert_eq!(b.text(), "x   ");
    }

    #[test]
    fn multiple_cursors_edit_together() {
        let mut b = buf("a b c", 0);
        b.cursors = vec![Cursor::at(1), Cursor::at(3), Cursor::at(5)];
        b.insert("!");
        assert_eq!(b.text(), "a! b! c!");
        assert_eq!(
            b.cursors.iter().map(|c| c.head).collect::<Vec<_>>(),
            [2, 5, 8]
        );
        b.backspace();
        assert_eq!(b.text(), "a b c");
    }

    #[test]
    fn ctrl_d_selects_next_occurrences() {
        let mut b = buf("foo bar foo foo", 1);
        b.select_next_occurrence();
        assert_eq!(b.cursors[0].range(), (0, 3));
        b.select_next_occurrence();
        b.select_next_occurrence();
        assert_eq!(b.cursors.len(), 3);
        b.insert("x");
        assert_eq!(b.text(), "x bar x x");
    }

    #[test]
    fn motions_and_word_jumps() {
        let mut b = buf("hello world\nxy", 0);
        b.move_cursors(Motion::WordRight, false);
        assert_eq!(b.cursors[0].head, 6);
        b.move_cursors(Motion::Down, false);
        assert_eq!(b.cursors[0].head, 14);
        b.move_cursors(Motion::Home, true);
        assert_eq!(b.cursors[0].range(), (12, 14));
        b.move_cursors(Motion::DocStart, false);
        assert_eq!(b.cursors[0].head, 0);
    }
}
