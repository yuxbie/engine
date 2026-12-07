//! Signature help while typing call arguments.

use super::analysis::Analysis;
use super::infer::{receiver_start, receiver_type, Ty};
use super::members;
use crate::config;
use sentez_reflection::{ClassDb, MemberKind};

#[derive(Debug, Clone)]
pub struct Signature {
    pub label: String,
    pub params: Vec<String>,
    pub active: usize,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn signature_at(a: &Analysis, caret: usize, db: &ClassDb) -> Option<Signature> {
    let mut depth = 0i32;
    let mut commas = 0usize;
    let mut i = caret;
    let open = loop {
        if i == 0 {
            return None;
        }
        i -= 1;
        match a.chars[i] {
            ')' | '}' | ']' => depth += 1,
            '(' if depth == 0 => break i,
            '{' | '[' if depth == 0 => commas = 0,
            '(' | '{' | '[' => depth -= 1,
            ',' if depth == 0 => commas += 1,
            '\n' if a.chars[..i].iter().rev().take(1).all(|c| *c == '\n') && false => return None,
            _ => {}
        }
    };
    let mut end = open;
    while end > 0 && a.chars[end - 1] == ' ' {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_word(a.chars[start - 1]) {
        start -= 1;
    }
    if start == end {
        return None;
    }
    let name: String = a.chars[start..end].iter().collect();
    if matches!(
        name.as_str(),
        "function" | "if" | "while" | "for" | "until" | "return"
    ) {
        return None;
    }
    let has_receiver = start > 0 && matches!(a.chars[start - 1], '.' | ':');
    let (label, params) = if has_receiver {
        let ty = receiver_type(a, start - 1, db);
        let _ = receiver_start;
        match ty {
            Ty::Class(c) => {
                let (owner, m) = db.find_member(&c, &name)?;
                match &m.kind {
                    MemberKind::Function { params, returns } => {
                        let labels = members::params_label(params);
                        (
                            format!(
                                "{}:{}({}): {}",
                                owner.name,
                                m.name,
                                labels.join(", "),
                                returns.name
                            ),
                            labels,
                        )
                    }
                    MemberKind::Callback { params, .. } => {
                        let labels = members::params_label(params);
                        (
                            format!("{}.{}({})", owner.name, m.name, labels.join(", ")),
                            labels,
                        )
                    }
                    _ => return None,
                }
            }
            Ty::Lib(l) => {
                let sig = config::script_types()
                    .lib
                    .get(&l)?
                    .iter()
                    .find(|e| e.starts_with(&format!("{name}(")))?;
                (format!("{l}.{sig}"), members::parse_sig_params(sig))
            }
            _ => return None,
        }
    } else if let Some(local) = a
        .lookup(&name, a.token_index_at(caret))
        .filter(|l| l.kind == super::analysis::LocalKind::Function)
    {
        (
            format!("{}({})", local.name, local.params.join(", ")),
            local.params.clone(),
        )
    } else {
        let f = config::script_types()
            .function
            .iter()
            .find(|f| f.name == name)?;
        (f.sig.clone(), members::parse_sig_params(&f.sig))
    };
    let active = if params.is_empty() {
        0
    } else {
        commas.min(params.len() - 1)
    };
    Some(Signature {
        label,
        params,
        active,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_editor::analysis::analyze;

    fn sig(src: &str) -> Option<Signature> {
        let db = sentez_reflection::embedded();
        let a = analyze(src, &db);
        signature_at(&a, a.chars.len(), &db)
    }

    #[test]
    fn api_methods_show_their_parameters_and_active_index() {
        let s = sig("local p = Instance.new(\"Part\")\np:FindFirstChild(\"x\", ").unwrap();
        assert!(
            s.label.contains("FindFirstChild") && s.params.len() == 2,
            "{s:?}"
        );
        assert_eq!(s.active, 1);
    }

    #[test]
    fn local_functions_and_library_functions_have_signatures() {
        let s = sig("local function add(a, b)\nend\nadd(1, 2, ").unwrap();
        assert_eq!(s.params, ["a", "b"]);
        assert_eq!(s.active, 1);
        let s = sig("math.clamp(").unwrap();
        assert_eq!(s.params.len(), 3);
        assert!(sig("local x = 1 + ").is_none());
    }
}
