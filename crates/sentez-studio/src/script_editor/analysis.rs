//! Lightweight Luau analysis: tokens, scopes, locals, folds and diagnostics (Luau parse errors plus
//! Luau-style lint warnings). Not a type checker; `infer.rs` adds receiver types on top.

use super::fold::{self, FoldRange};
use super::lexer::{tokenize, Kind, Token};
use crate::config;
use sentez_reflection::ClassDb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub line: usize,
    pub start: usize,
    pub end: usize,
    pub severity: Severity,
    pub message: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LocalKind {
    Variable,
    Function,
    Param,
    Loop,
}

#[derive(Clone, Debug)]
pub struct Local {
    pub name: String,
    pub kind: LocalKind,
    pub decl: usize,
    pub scope: usize,
    pub rhs: Option<String>,
    pub params: Vec<String>,
    pub used: bool,
}

#[derive(Clone, Debug)]
pub struct Scope {
    pub start: usize,
    pub end: usize,
}

#[derive(Default, Clone)]
pub struct Analysis {
    pub chars: Vec<char>,
    pub tokens: Vec<Token>,
    pub locals: Vec<Local>,
    pub scopes: Vec<Scope>,
    pub folds: Vec<FoldRange>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Analysis {
    pub fn token_index_at(&self, pos: usize) -> usize {
        self.tokens.partition_point(|t| t.start < pos)
    }

    pub fn token_at(&self, pos: usize) -> Option<(usize, Token)> {
        self.tokens
            .iter()
            .enumerate()
            .find(|(_, t)| t.start <= pos && pos < t.end)
            .map(|(i, t)| (i, *t))
    }

    /// The innermost visible declaration of `name` before token `at`.
    pub fn lookup(&self, name: &str, at: usize) -> Option<&Local> {
        self.locals
            .iter()
            .filter(|l| {
                l.name == name
                    && l.decl < at
                    && self.scopes[l.scope].start <= at
                    && at <= self.scopes[l.scope].end
            })
            .max_by_key(|l| l.decl)
    }

    pub fn visible_locals(&self, at: usize) -> Vec<&Local> {
        let mut seen: Vec<&Local> = Vec::new();
        for l in self.locals.iter().filter(|l| {
            l.decl < at && self.scopes[l.scope].start <= at && at <= self.scopes[l.scope].end
        }) {
            seen.retain(|s| s.name != l.name);
            seen.push(l);
        }
        seen
    }

    pub fn line_of(&self, pos: usize) -> usize {
        self.chars[..pos.min(self.chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
    }
}

struct Walker<'a> {
    chars: &'a [char],
    tokens: &'a [Token],
    locals: Vec<Local>,
    scopes: Vec<Scope>,
    stack: Vec<usize>,
    usages: Vec<usize>,
    assigned: Vec<String>,
}

impl<'a> Walker<'a> {
    fn text(&self, i: usize) -> String {
        self.tokens[i].text(self.chars)
    }
    fn is(&self, i: usize, s: &str) -> bool {
        self.tokens.get(i).is_some_and(|t| t.is(self.chars, s))
    }
    fn push_scope(&mut self, start: usize) -> usize {
        self.scopes.push(Scope {
            start,
            end: self.tokens.len(),
        });
        self.stack.push(self.scopes.len() - 1);
        self.scopes.len() - 1
    }
    fn pop_scope(&mut self, at: usize) {
        if self.stack.len() > 1 {
            let s = self.stack.pop().expect("scope");
            self.scopes[s].end = at;
        }
    }
    fn declare(&mut self, name_tok: usize, kind: LocalKind, scope: usize, rhs: Option<String>) {
        self.locals.push(Local {
            name: self.text(name_tok),
            kind,
            decl: name_tok,
            scope,
            rhs,
            params: Vec::new(),
            used: false,
        });
    }

    fn rhs_text(&self, from: usize) -> Option<String> {
        let first = self.tokens.get(from)?;
        let line_end = self.chars[first.start..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(self.chars.len(), |p| first.start + p);
        let text: String = self.chars[first.start..line_end].iter().collect();
        Some(text.trim().to_owned())
    }

    fn skip_type(&self, mut i: usize) -> usize {
        let mut depth = 0i32;
        while i < self.tokens.len() {
            let t = self.text(i);
            match t.as_str() {
                "(" | "{" | "<" => depth += 1,
                ")" | "}" | ">" => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                "," | "=" if depth == 0 => break,
                _ => {}
            }
            if depth == 0
                && self.tokens[i].kind == Kind::Keyword
                && !matches!(t.as_str(), "nil" | "typeof")
            {
                break;
            }
            i += 1;
        }
        i
    }

    fn params(&mut self, open: usize, scope: usize) -> (usize, Vec<String>) {
        let mut i = open + 1;
        let mut names = Vec::new();
        while i < self.tokens.len() && !self.is(i, ")") {
            if self.tokens[i].kind == Kind::Ident {
                self.declare(i, LocalKind::Param, scope, None);
                let mut label = self.text(i);
                if self.is(i + 1, ":") {
                    let end = self.skip_type(i + 2);
                    let ty: String = self.chars[self.tokens[i + 2].start..self.tokens[end - 1].end]
                        .iter()
                        .collect();
                    label = format!("{label}: {ty}");
                    i = end;
                } else {
                    i += 1;
                }
                names.push(label);
            } else if self.is(i, "...") {
                names.push("...".into());
                i += 1;
            } else {
                i += 1;
            }
        }
        (i, names)
    }

    fn run(&mut self) {
        self.push_scope(0);
        let mut expect_then = false;
        let mut pending_loop: Vec<usize> = Vec::new();
        let mut i = 0;
        while i < self.tokens.len() {
            let t = self.tokens[i];
            let text = self.text(i);
            match (t.kind, text.as_str()) {
                (Kind::Keyword, "local") => {
                    if self.is(i + 1, "function")
                        && self
                            .tokens
                            .get(i + 2)
                            .is_some_and(|n| n.kind == Kind::Ident)
                    {
                        let scope = *self.stack.last().expect("scope");
                        self.declare(i + 2, LocalKind::Function, scope, None);
                        let fn_idx = self.locals.len() - 1;
                        let body = self.push_scope(i + 1);
                        if self.is(i + 3, "(") {
                            let (end, names) = self.params(i + 3, body);
                            self.locals[fn_idx].params = names;
                            i = end;
                        } else {
                            i += 2;
                        }
                    } else {
                        let mut j = i + 1;
                        let mut names = Vec::new();
                        while j < self.tokens.len() && self.tokens[j].kind == Kind::Ident {
                            names.push(j);
                            j += 1;
                            if self.is(j, ":") {
                                j = self.skip_type(j + 1);
                            }
                            if self.is(j, ",") {
                                j += 1;
                            } else {
                                break;
                            }
                        }
                        let rhs = if names.len() == 1 && self.is(j, "=") {
                            self.rhs_text(j + 1)
                        } else {
                            None
                        };
                        let scope = *self.stack.last().expect("scope");
                        for (k, n) in names.iter().enumerate() {
                            self.declare(
                                *n,
                                LocalKind::Variable,
                                scope,
                                if k == 0 { rhs.clone() } else { None },
                            );
                        }
                        i = j.saturating_sub(1).max(i);
                    }
                }
                (Kind::Keyword, "function") => {
                    let mut j = i + 1;
                    if self.tokens.get(j).is_some_and(|n| n.kind == Kind::Ident) {
                        let first = j;
                        let simple = !self.is(j + 1, ".") && !self.is(j + 1, ":");
                        while self.tokens.get(j).is_some_and(|n| n.kind == Kind::Ident)
                            && (self.is(j + 1, ".") || self.is(j + 1, ":"))
                        {
                            j += 2;
                        }
                        if simple {
                            self.usages.push(first);
                            self.assigned.push(self.text(first));
                        } else {
                            self.usages.push(first);
                        }
                        j += 1;
                    }
                    let body = self.push_scope(i);
                    if self.is(j, "(") {
                        let (end, _) = self.params(j, body);
                        i = end;
                    } else {
                        i = j.saturating_sub(1).max(i);
                    }
                }
                (Kind::Keyword, "for") => {
                    let mut j = i + 1;
                    pending_loop.clear();
                    while self.tokens.get(j).is_some_and(|n| n.kind == Kind::Ident) {
                        pending_loop.push(j);
                        j += 1;
                        if self.is(j, ",") {
                            j += 1;
                        }
                    }
                    i = j.saturating_sub(1).max(i);
                }
                (Kind::Keyword, "do") => {
                    let scope = self.push_scope(i);
                    for n in std::mem::take(&mut pending_loop) {
                        self.declare(n, LocalKind::Loop, scope, None);
                    }
                }
                (Kind::Keyword, "repeat") => {
                    self.push_scope(i);
                }
                (Kind::Keyword, "if") => expect_then = true,
                (Kind::Keyword, "then") if expect_then => {
                    expect_then = false;
                    self.push_scope(i);
                }
                (Kind::Keyword, "else" | "elseif") => {
                    self.pop_scope(i);
                    if text == "else" {
                        self.push_scope(i);
                    } else {
                        expect_then = true;
                    }
                }
                (Kind::Keyword, "end" | "until") => self.pop_scope(i),
                (Kind::Keyword, "type")
                    if self
                        .tokens
                        .get(i + 1)
                        .is_some_and(|n| n.kind == Kind::Ident)
                        && self.is(i + 2, "=") =>
                {
                    i += 1;
                }
                (Kind::Ident, _) => {
                    let after_member = i > 0 && (self.is(i - 1, ".") || self.is(i - 1, ":"));
                    let after_type = i > 0 && (self.is(i - 1, "::") || self.is(i - 1, "->"));
                    if !after_member && !after_type {
                        if self.is(i + 1, "=") {
                            self.assigned.push(text.clone());
                        }
                        self.usages.push(i);
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

pub fn analyze(text: &str, db: &ClassDb) -> Analysis {
    let _ = db;
    let chars: Vec<char> = text.chars().collect();
    let tokens = tokenize(&chars);
    let mut w = Walker {
        chars: &chars,
        tokens: &tokens,
        locals: Vec::new(),
        scopes: Vec::new(),
        stack: Vec::new(),
        usages: Vec::new(),
        assigned: Vec::new(),
    };
    w.run();
    let Walker {
        mut locals,
        scopes,
        usages,
        assigned,
        ..
    } = w;
    let mut diagnostics = Vec::new();
    let mut analysis = Analysis {
        chars: chars.clone(),
        tokens: tokens.clone(),
        locals: Vec::new(),
        scopes,
        folds: fold::ranges(&chars, &tokens),
        diagnostics: Vec::new(),
    };
    let globals = &config::script_types().global;
    let builtins = &config::syntax().builtins;
    let declared_names: Vec<usize> = locals.iter().map(|l| l.decl).collect();
    for u in usages {
        if declared_names.contains(&u) {
            continue;
        }
        let name = tokens[u].text(&chars);
        let found = locals
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                l.name == name
                    && l.decl < u
                    && analysis.scopes[l.scope].start <= u
                    && u <= analysis.scopes[l.scope].end
            })
            .max_by_key(|(_, l)| l.decl)
            .map(|(i, _)| i);
        match found {
            Some(i) => locals[i].used = true,
            None => {
                let known = globals.iter().any(|g| g.name == name)
                    || builtins.contains(&name)
                    || config::script_types()
                        .function
                        .iter()
                        .any(|f| f.name == name)
                    || config::script_types().lib.contains_key(&name)
                    || assigned.contains(&name)
                    || name == "self"
                    || name == "unpack";
                let next_is_assign = tokens.get(u + 1).is_some_and(|n| n.is(&chars, "="));
                let is_type_ctx = tokens.get(u.wrapping_sub(1)).is_some_and(|p| {
                    p.is(&chars, ":") || p.is(&chars, "|") || p.is(&chars, "&") || p.is(&chars, "<")
                });
                if !known
                    && !next_is_assign
                    && !is_type_ctx
                    && db.class(&name).is_none()
                    && db.enum_info(&name).is_none()
                {
                    diagnostics.push(Diagnostic {
                        line: analysis.line_of(tokens[u].start),
                        start: tokens[u].start,
                        end: tokens[u].end,
                        severity: Severity::Warning,
                        message: format!("Unknown global '{name}'"),
                    });
                }
            }
        }
    }
    for l in &locals {
        if !l.used
            && matches!(l.kind, LocalKind::Variable | LocalKind::Function)
            && !l.name.starts_with('_')
        {
            let t = tokens[l.decl];
            diagnostics.push(Diagnostic {
                line: analysis.line_of(t.start),
                start: t.start,
                end: t.end,
                severity: Severity::Warning,
                message: format!(
                    "Variable '{}' is never used; prefix with '_' to silence",
                    l.name
                ),
            });
        }
    }
    if let Some(issue) = sentez_luau::check_syntax(text) {
        let line = issue.line.saturating_sub(1);
        let (mut start, mut end) = (chars.len(), chars.len());
        let mut seen = 0;
        for (i, c) in chars.iter().enumerate() {
            if seen == line {
                start = i;
                end = chars[i..]
                    .iter()
                    .position(|c| *c == '\n')
                    .map_or(chars.len(), |p| i + p);
                break;
            }
            if *c == '\n' {
                seen += 1;
            }
        }
        if seen < line {
            start = chars.len().saturating_sub(1);
        }
        while start < end && chars[start].is_whitespace() {
            start += 1;
        }
        diagnostics.push(Diagnostic {
            line,
            start,
            end: end.max(start + 1).min(chars.len().max(1)),
            severity: Severity::Error,
            message: issue.message,
        });
    }
    diagnostics.sort_by_key(|d| (d.line, d.start));
    analysis.locals = locals;
    analysis.diagnostics = diagnostics;
    analysis
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Analysis {
        analyze(src, &sentez_reflection::embedded())
    }

    fn messages(a: &Analysis) -> Vec<String> {
        a.diagnostics.iter().map(|d| d.message.clone()).collect()
    }

    #[test]
    fn clean_code_has_no_diagnostics() {
        let a = run("local Players = game:GetService(\"Players\")\nlocal function greet(name)\n  print(\"hi \" .. name)\nend\nfor i = 1, 3 do greet(i) end\nPlayers.PlayerAdded:Connect(function(p) greet(p.Name) end)\n");
        assert!(messages(&a).is_empty(), "{:?}", messages(&a));
    }

    #[test]
    fn syntax_errors_use_luau_wording_and_point_at_the_line() {
        let a = run("local x = 1\nif x then\n  print(x)\n");
        let e = a
            .diagnostics
            .iter()
            .find(|d| d.severity == Severity::Error)
            .unwrap();
        assert!(e.message.contains("'end'") && e.line >= 2, "{e:?}");
    }

    #[test]
    fn unused_locals_and_unknown_globals_warn() {
        let a = run("local unused = 1\nlocal _skip = 2\nprint(missing)\n");
        let m = messages(&a);
        assert!(
            m.contains(&"Variable 'unused' is never used; prefix with '_' to silence".to_owned()),
            "{m:?}"
        );
        assert!(m.contains(&"Unknown global 'missing'".to_owned()), "{m:?}");
        assert_eq!(m.len(), 2, "{m:?}");
    }

    #[test]
    fn scopes_hide_locals_after_their_block() {
        let a = run("do\n  local inner = 1\n  print(inner)\nend\nprint(inner)\n");
        assert!(messages(&a).contains(&"Unknown global 'inner'".to_owned()));
    }

    #[test]
    fn params_loop_variables_and_assigned_globals_are_known() {
        let a = run("function Add(a, b) return a + b end\ncounter = 0\nfor k, v in pairs({}) do print(k, v, counter, Add) end\n");
        assert!(messages(&a).is_empty(), "{:?}", messages(&a));
    }

    #[test]
    fn visible_locals_follow_the_cursor_position() {
        let a = run("local a = 1\nlocal function f(x)\n  local y = 2\n  return x + y\nend\n");
        let at = a.tokens.len() - 3;
        let names: Vec<&str> = a
            .visible_locals(at)
            .iter()
            .map(|l| l.name.as_str())
            .collect();
        assert!(
            names.contains(&"a")
                && names.contains(&"f")
                && names.contains(&"x")
                && names.contains(&"y"),
            "{names:?}"
        );
    }
}
