//! Tooltip text for the identifier under the pointer.

use super::analysis::{Analysis, LocalKind};
use super::infer::{eval, receiver_type, Ty};
use super::lexer::Kind;
use super::members;
use crate::config;
use sentez_reflection::ClassDb;

pub fn hover_text(a: &Analysis, pos: usize, db: &ClassDb) -> Option<String> {
    let (idx, tok) = a.token_at(pos)?;
    if tok.kind != Kind::Ident {
        return a
            .diagnostics
            .iter()
            .find(|d| d.start <= pos && pos < d.end)
            .map(|d| d.message.clone());
    }
    let name = tok.text(&a.chars);
    let diag = a
        .diagnostics
        .iter()
        .find(|d| d.start <= pos && pos < d.end)
        .map(|d| d.message.clone());
    let info = describe(a, idx, &tok.text(&a.chars), tok.start, db, &name);
    match (info, diag) {
        (Some(i), Some(d)) => Some(format!("{i}\n\n{d}")),
        (Some(i), None) => Some(i),
        (None, d) => d,
    }
}

fn describe(
    a: &Analysis,
    idx: usize,
    name: &str,
    start: usize,
    db: &ClassDb,
    _w: &str,
) -> Option<String> {
    let prev = idx.checked_sub(1).map(|i| a.tokens[i]);
    if let Some(sep) =
        prev.filter(|p| p.kind == Kind::Punct && matches!(p.text(&a.chars).as_str(), "." | ":"))
    {
        return match receiver_type(a, sep.start, db) {
            Ty::Class(c) => db
                .find_member(&c, name)
                .map(|(owner, m)| members::describe(&owner.name, m)),
            Ty::Enum(e) => db
                .enum_info(&e)?
                .by_name(name)
                .map(|i| format!("(enum item) Enum.{e}.{name} = {}", i.value)),
            Ty::EnumRoot => db
                .enum_info(name)
                .map(|e| format!("(enum) Enum.{name}  ({} items)", e.items.len())),
            Ty::Lib(l) => config::script_types()
                .lib
                .get(&l)?
                .iter()
                .find(|e| e.starts_with(name))
                .map(|e| format!("(library) {l}.{e}")),
            Ty::Unknown => None,
        };
    }
    if let Some(l) = a
        .lookup(name, idx + 1)
        .or_else(|| a.locals.iter().find(|l| l.decl == idx))
    {
        return Some(match l.kind {
            LocalKind::Function => format!("(local function) {}({})", l.name, l.params.join(", ")),
            _ => {
                let ty = l
                    .rhs
                    .as_deref()
                    .map(|r| eval(r, l.decl, a, db, 0))
                    .unwrap_or(Ty::Unknown);
                let shown = match ty {
                    Ty::Class(c) => c,
                    Ty::Enum(e) => format!("Enum.{e}"),
                    Ty::EnumRoot => "Enum".into(),
                    Ty::Lib(l) => l,
                    Ty::Unknown => "any".into(),
                };
                format!("(local) {}: {shown}", l.name)
            }
        });
    }
    let st = config::script_types();
    if let Some(g) = st.global.iter().find(|g| g.name == name) {
        return Some(format!(
            "(global) {name}: {}",
            if g.ty.is_empty() { "any" } else { &g.ty }
        ));
    }
    if let Some(f) = st.function.iter().find(|f| f.name == name) {
        return Some(format!("(function) {}", f.sig));
    }
    if st.lib.contains_key(name) {
        return Some(format!("(library) {name}"));
    }
    if let Some(c) = db.class(name) {
        let kind = if db.is_service(name) {
            "service"
        } else {
            "class"
        };
        return Some(format!(
            "({kind}) {name}{}",
            c.superclass
                .as_ref()
                .map(|s| format!(" : {s}"))
                .unwrap_or_default()
        ));
    }
    let _ = start;
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_editor::analysis::analyze;

    fn hover(src: &str, at: &str, nth: usize) -> Option<String> {
        let db = sentez_reflection::embedded();
        let a = analyze(src, &db);
        let pos = src.match_indices(at).nth(nth).unwrap().0;
        let chars_pos = src[..pos].chars().count() + 1;
        hover_text(&a, chars_pos, &db)
    }

    #[test]
    fn members_locals_and_globals_have_type_information() {
        let src = "local part = Instance.new(\"Part\")\npart.Anchored = true\nprint(workspace)";
        let m = hover(src, "Anchored", 0).unwrap();
        assert!(m.contains("(property) BasePart.Anchored: bool"), "{m}");
        assert_eq!(hover(src, "part", 1).unwrap(), "(local) part: Part");
        assert_eq!(
            hover(src, "workspace", 0).unwrap(),
            "(global) workspace: Workspace"
        );
    }

    #[test]
    fn methods_show_their_signature() {
        let m = hover("workspace:FindFirstChild(\"a\")", "FindFirstChild", 0).unwrap();
        assert!(
            m.contains("(method)") && m.contains("FindFirstChild("),
            "{m}"
        );
    }
}
