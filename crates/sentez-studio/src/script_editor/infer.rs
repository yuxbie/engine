//! Receiver type inference for completion, signature help and hover: follows member chains through the
//! API dump and through `local x = <expression>` declarations.

use super::analysis::Analysis;
use super::lexer::{tokenize, Kind};
use crate::config;
use sentez_reflection::{ClassDb, MemberKind, ValueCategory};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ty {
    Class(String),
    EnumRoot,
    Enum(String),
    Lib(String),
    Unknown,
}

/// Start of the dotted expression that ends right before `end` (e.g. `game.Workspace`, `a:B("x")`).
pub fn receiver_start(chars: &[char], end: usize) -> usize {
    let mut i = end;
    while i > 0 {
        let c = chars[i - 1];
        if c == ')' || c == ']' {
            let (open, close) = if c == ')' { ('(', ')') } else { ('[', ']') };
            let mut depth = 0;
            while i > 0 {
                i -= 1;
                if chars[i] == close {
                    depth += 1;
                } else if chars[i] == open {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if c.is_alphanumeric() || c == '_' || c == '.' || c == ':' {
            i -= 1;
        } else {
            break;
        }
    }
    i
}

fn string_literal(arg: &str) -> Option<String> {
    let t = arg.trim();
    let q = t.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    t.strip_prefix(q)?.strip_suffix(q).map(str::to_owned)
}

fn value_to_ty(db: &ClassDb, cat: ValueCategory, name: &str) -> Ty {
    match cat {
        ValueCategory::Class if db.class(name).is_some() => Ty::Class(name.to_owned()),
        ValueCategory::Enum => Ty::Enum(name.to_owned()),
        _ => Ty::Unknown,
    }
}

/// Type of the expression `text`, read at token index `at` of the analysed document.
pub fn eval(text: &str, at: usize, a: &Analysis, db: &ClassDb, depth: usize) -> Ty {
    if depth > 4 {
        return Ty::Unknown;
    }
    let chars: Vec<char> = text.chars().collect();
    let tokens = tokenize(&chars);
    let Some(first) = tokens
        .first()
        .filter(|t| t.kind == Kind::Ident || t.kind == Kind::Keyword)
    else {
        return Ty::Unknown;
    };
    let name = first.text(&chars);
    let st = config::script_types();
    let mut ty = if let Some(local) = a.lookup(&name, at) {
        match &local.rhs {
            Some(rhs) => eval(rhs, local.decl, a, db, depth + 1),
            None => Ty::Unknown,
        }
    } else if name == "Enum" {
        Ty::EnumRoot
    } else if let Some(g) = st.global.iter().find(|g| g.name == name) {
        if db.class(&g.ty).is_some() {
            Ty::Class(g.ty.clone())
        } else {
            Ty::Unknown
        }
    } else if st.lib.contains_key(&name) {
        Ty::Lib(name.clone())
    } else {
        Ty::Unknown
    };
    let mut i = 1;
    let mut pending: Option<String> = None;
    while i < tokens.len() {
        let t = tokens[i];
        let word = t.text(&chars);
        match (t.kind, word.as_str()) {
            (Kind::Punct, "." | ":") => {}
            (Kind::Ident | Kind::Keyword, _) => {
                if let Some(m) = pending.take() {
                    ty = member_value(&ty, &m, db);
                }
                pending = Some(word);
            }
            (Kind::Punct, "(") => {
                let mut depth_p = 0;
                let mut j = i;
                while j < tokens.len() {
                    let w = tokens[j].text(&chars);
                    if w == "(" {
                        depth_p += 1;
                    } else if w == ")" {
                        depth_p -= 1;
                        if depth_p == 0 {
                            break;
                        }
                    }
                    j += 1;
                }
                let end = if j < tokens.len() {
                    tokens[j].start
                } else {
                    chars.len()
                };
                let args: String = chars[(t.end).min(end)..end].iter().collect();
                let method = pending.take().unwrap_or_default();
                ty = call_result(&ty, &method, &args, db);
                i = j;
            }
            (Kind::Punct, "[") => return Ty::Unknown,
            _ => return Ty::Unknown,
        }
        i += 1;
    }
    if let Some(m) = pending {
        ty = member_value(&ty, &m, db);
    }
    ty
}

fn member_value(ty: &Ty, name: &str, db: &ClassDb) -> Ty {
    match ty {
        Ty::EnumRoot => Ty::Enum(name.to_owned()),
        Ty::Class(c) => match db.find_member(c, name) {
            Some((_, m)) => match &m.kind {
                MemberKind::Property { ty, .. } => value_to_ty(db, ty.category, &ty.name),
                _ => Ty::Unknown,
            },
            None => Ty::Unknown,
        },
        _ => Ty::Unknown,
    }
}

fn call_result(recv: &Ty, method: &str, args: &str, db: &ClassDb) -> Ty {
    let st = config::script_types();
    match recv {
        Ty::Lib(l) if l == "Instance" && method == "new" => {
            string_literal(args.split(',').next().unwrap_or(""))
                .filter(|c| db.is_creatable(c))
                .map_or(Ty::Class("Instance".into()), Ty::Class)
        }
        Ty::Class(c) => {
            if st.class_from_string_arg.iter().any(|m| m == method) {
                if let Some(cls) = string_literal(args.split(',').next().unwrap_or(""))
                    .filter(|c| db.class(c).is_some())
                {
                    return Ty::Class(cls);
                }
            }
            if st.same_type_methods.iter().any(|m| m == method) {
                return Ty::Class(c.clone());
            }
            match db.find_member(c, method) {
                Some((_, m)) => match &m.kind {
                    MemberKind::Function { returns, .. } => {
                        value_to_ty(db, returns.category, &returns.name)
                    }
                    _ => Ty::Unknown,
                },
                None => Ty::Unknown,
            }
        }
        _ => Ty::Unknown,
    }
}

/// Type of the receiver whose expression ends right before char position `end`.
pub fn receiver_type(a: &Analysis, end: usize, db: &ClassDb) -> Ty {
    let start = receiver_start(&a.chars, end);
    if start >= end {
        return Ty::Unknown;
    }
    let text: String = a.chars[start..end].iter().collect();
    eval(&text, a.token_index_at(end), a, db, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_editor::analysis::analyze;

    fn ty_before(src: &str, marker: &str) -> Ty {
        let db = sentez_reflection::embedded();
        let a = analyze(src, &db);
        let pos = src.find(marker).unwrap();
        receiver_type(&a, pos, &db)
    }

    #[test]
    fn globals_and_member_chains_resolve_through_the_api() {
        assert_eq!(
            ty_before("workspace.CurrentCamera.", "."),
            Ty::Class("Workspace".into())
        );
        assert_eq!(
            ty_before("workspace.CurrentCamera.X", ".X"),
            Ty::Class("Camera".into())
        );
    }

    #[test]
    fn locals_follow_their_initialiser() {
        let src = "local players = game:GetService(\"Players\")\nlocal part = Instance.new(\"Part\")\nlocal c = part:Clone()\nc.X";
        assert_eq!(ty_before(src, ".X"), Ty::Class("Part".into()));
        assert_eq!(
            ty_before(&format!("{src}\nplayers.Y"), ".Y"),
            Ty::Class("Players".into())
        );
    }

    #[test]
    fn parent_property_and_enum_chains() {
        assert_eq!(
            ty_before("local p = Instance.new(\"Part\")\np.Parent.Z", ".Z"),
            Ty::Class("Instance".into())
        );
        assert_eq!(
            ty_before("Enum.Material.X", ".X"),
            Ty::Enum("Material".into())
        );
        assert_eq!(ty_before("Enum.X", ".X"), Ty::EnumRoot);
    }
}
