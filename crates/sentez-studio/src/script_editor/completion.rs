//! Autocomplete: class / property / method / event / enum members from the API dump, service and class
//! names inside string arguments, locals in scope, keywords and globals.

use super::analysis::{Analysis, LocalKind};
use super::infer::{receiver_type, Ty};
use super::members;
use crate::{config, parenting};
use sentez_reflection::{ClassDb, MemberKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemKind {
    Local,
    Function,
    Property,
    Method,
    Event,
    Enum,
    EnumItem,
    Service,
    Class,
    Global,
    Keyword,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub kind: ItemKind,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Completion {
    pub start: usize,
    pub items: Vec<Item>,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn item(label: impl Into<String>, kind: ItemKind, detail: impl Into<String>) -> Item {
    Item {
        label: label.into(),
        kind,
        detail: detail.into(),
    }
}

fn string_arg_items(a: &Analysis, quote_at: usize, db: &ClassDb) -> Option<Vec<Item>> {
    let mut i = quote_at;
    while i > 0 && a.chars[i - 1] == ' ' {
        i -= 1;
    }
    if i == 0 || a.chars[i - 1] != '(' {
        return None;
    }
    i -= 1;
    let end = i;
    while i > 0 && is_word(a.chars[i - 1]) {
        i -= 1;
    }
    let method: String = a.chars[i..end].iter().collect();
    let receiver: String = if i > 0 && matches!(a.chars[i - 1], '.' | ':') {
        let r_end = i - 1;
        let r_start = super::infer::receiver_start(&a.chars, r_end);
        a.chars[r_start..r_end].iter().collect()
    } else {
        String::new()
    };
    let rule = config::script_types()
        .string_arg
        .iter()
        .find(|r| r.method == method && (r.receiver.is_empty() || r.receiver == receiver))?;
    let mut out = Vec::new();
    for c in db.classes() {
        if !parenting::insertable(db, &c.name) && !db.is_service(&c.name) {
            continue;
        }
        let ok = match rule.set.as_str() {
            "services" => db.is_service(&c.name),
            "creatable" => db.is_creatable(&c.name) && !db.is_service(&c.name),
            _ => true,
        };
        if ok {
            let kind = if db.is_service(&c.name) {
                ItemKind::Service
            } else {
                ItemKind::Class
            };
            out.push(item(
                c.name.clone(),
                kind,
                c.superclass.clone().unwrap_or_default(),
            ));
        }
    }
    Some(out)
}

fn member_items(ty: &Ty, method_only: bool, db: &ClassDb) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    match ty {
        Ty::Class(c) => {
            for info in db.ancestry(c) {
                for m in &info.members {
                    if !m.is_scriptable()
                        || m.has_tag(sentez_types::names::Deprecated)
                        || out.iter().any(|o| o.label == m.name)
                    {
                        continue;
                    }
                    let kind = match m.kind {
                        MemberKind::Property { .. } => ItemKind::Property,
                        MemberKind::Function { .. } => ItemKind::Method,
                        MemberKind::Event { .. } => ItemKind::Event,
                        MemberKind::Callback { .. } => ItemKind::Property,
                    };
                    if method_only && kind != ItemKind::Method {
                        continue;
                    }
                    out.push(item(m.name.clone(), kind, members::detail(m)));
                }
            }
        }
        Ty::EnumRoot if !method_only => {
            out.extend(
                db.enums()
                    .map(|e| item(e.name.clone(), ItemKind::Enum, "Enum")),
            );
        }
        Ty::Enum(n) if !method_only => {
            if let Some(e) = db.enum_info(n) {
                out.extend(e.items.iter().map(|i| {
                    item(
                        i.name.clone(),
                        ItemKind::EnumItem,
                        format!("Enum.{n}.{} = {}", i.name, i.value),
                    )
                }));
            }
        }
        Ty::Lib(l) => {
            for entry in config::script_types().lib.get(l).into_iter().flatten() {
                let name: String = entry.chars().take_while(|c| is_word(*c)).collect();
                let is_fn = entry.contains('(');
                if method_only && !is_fn {
                    continue;
                }
                out.push(item(
                    name,
                    if is_fn {
                        ItemKind::Function
                    } else {
                        ItemKind::Global
                    },
                    entry.clone(),
                ));
            }
        }
        _ => {}
    }
    out
}

fn identifier_items(a: &Analysis, caret: usize) -> Vec<Item> {
    let st = config::script_types();
    let mut out: Vec<Item> = Vec::new();
    for l in a.visible_locals(a.token_index_at(caret)) {
        let kind = if l.kind == LocalKind::Function {
            ItemKind::Function
        } else {
            ItemKind::Local
        };
        let detail = if l.kind == LocalKind::Function {
            format!("({})", l.params.join(", "))
        } else {
            l.rhs.clone().unwrap_or_default()
        };
        out.push(item(l.name.clone(), kind, detail));
    }
    out.extend(
        config::syntax()
            .keywords
            .iter()
            .map(|k| item(k.clone(), ItemKind::Keyword, "keyword")),
    );
    out.extend(
        st.global
            .iter()
            .map(|g| item(g.name.clone(), ItemKind::Global, g.ty.clone())),
    );
    out.extend(
        st.function
            .iter()
            .map(|f| item(f.name.clone(), ItemKind::Function, f.sig.clone())),
    );
    out.extend(
        st.lib
            .keys()
            .map(|k| item(k.clone(), ItemKind::Global, "library")),
    );
    out.push(item("Enum", ItemKind::Global, "Enum"));
    out.extend(
        config::syntax()
            .builtins
            .iter()
            .map(|b| item(b.clone(), ItemKind::Global, "builtin")),
    );
    out
}

fn score(label: &str, prefix: &str) -> Option<u8> {
    if prefix.is_empty() {
        return Some(0);
    }
    let (l, p) = (label.to_lowercase(), prefix.to_lowercase());
    if l.starts_with(&p) {
        Some(if label.starts_with(prefix) { 0 } else { 1 })
    } else if l.contains(&p) {
        Some(2)
    } else {
        let mut it = l.chars();
        p.chars().all(|c| it.any(|x| x == c)).then_some(3)
    }
}

pub fn complete(a: &Analysis, caret: usize, db: &ClassDb, forced: bool) -> Option<Completion> {
    let mut ws = caret;
    while ws > 0 && is_word(a.chars[ws - 1]) {
        ws -= 1;
    }
    let prefix: String = a.chars[ws..caret].iter().collect();
    let before = if ws > 0 { Some(a.chars[ws - 1]) } else { None };
    let (mut items, need_prefix) = match before {
        Some(q) if q == '"' || q == '\'' => (string_arg_items(a, ws - 1, db)?, false),
        Some(sep @ ('.' | ':')) if !(sep == '.' && ws > 1 && a.chars[ws - 2] == '.') => {
            let ty = receiver_type(a, ws - 1, db);
            (member_items(&ty, sep == ':', db), false)
        }
        _ => (identifier_items(a, caret), true),
    };
    if need_prefix && prefix.is_empty() && !forced {
        return None;
    }
    if a.token_at(caret.saturating_sub(1)).is_some_and(|(_, t)| {
        matches!(t.kind, super::lexer::Kind::Comment)
            || (t.kind == super::lexer::Kind::Str && before != Some('"') && before != Some('\''))
    }) && !matches!(before, Some('"' | '\''))
    {
        return None;
    }
    let kind_rank = |k: ItemKind| match k {
        ItemKind::Local | ItemKind::Function => 0,
        ItemKind::Property
        | ItemKind::Method
        | ItemKind::Event
        | ItemKind::EnumItem
        | ItemKind::Enum
        | ItemKind::Service
        | ItemKind::Class => 1,
        ItemKind::Global => 2,
        ItemKind::Keyword => 3,
    };
    let mut scored: Vec<(u8, u8, Item)> = items
        .drain(..)
        .filter_map(|i| score(&i.label, &prefix).map(|s| (s, kind_rank(i.kind), i)))
        .collect();
    scored.sort_by(|x, y| (x.0, x.1, &x.2.label).cmp(&(y.0, y.1, &y.2.label)));
    scored.dedup_by(|x, y| x.2.label == y.2.label);
    let items: Vec<Item> = scored.into_iter().map(|(_, _, i)| i).take(5000).collect();
    if items.is_empty() || (items.len() == 1 && items[0].label == prefix) {
        return None;
    }
    Some(Completion { start: ws, items })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_editor::analysis::analyze;

    fn labels(src: &str) -> Vec<String> {
        let db = sentez_reflection::embedded();
        let a = analyze(src, &db);
        complete(&a, a.chars.len(), &db, true)
            .map(|c| c.items.into_iter().map(|i| i.label).collect())
            .unwrap_or_default()
    }

    #[test]
    fn members_of_a_typed_local_come_from_the_api_dump() {
        let l = labels("local p = Instance.new(\"Part\")\np.");
        assert!(
            l.contains(&"Anchored".into())
                && l.contains(&"Touched".into())
                && l.contains(&"Name".into()),
            "{l:?}"
        );
        let m = labels("local p = Instance.new(\"Part\")\np:");
        assert!(
            m.contains(&"Destroy".into()) && !m.contains(&"Anchored".into()),
            "{m:?}"
        );
    }

    #[test]
    fn get_service_offers_service_names_only() {
        let l = labels("local s = game:GetService(\"Wor");
        assert!(
            l.contains(&"Workspace".into()) && !l.contains(&"Part".into()),
            "{l:?}"
        );
    }

    #[test]
    fn instance_new_offers_creatable_classes() {
        let l = labels("Instance.new(\"Pa");
        assert!(
            l.contains(&"Part".into()) && !l.contains(&"Workspace".into()),
            "{l:?}"
        );
    }

    #[test]
    fn enums_and_enum_items_complete() {
        assert!(labels("Enum.").contains(&"Material".into()));
        assert!(labels("Enum.Material.").contains(&"Plastic".into()));
    }

    #[test]
    fn identifiers_include_locals_keywords_and_globals() {
        let l = labels("local counter = 0\nlocal function helper() end\nc");
        assert!(l.contains(&"counter".into()), "{l:?}");
        let l = labels("local counter = 0\nlocal function helper() end\nh");
        assert_eq!(l.first().map(String::as_str), Some("helper"));
        assert!(labels("wor").contains(&"workspace".into()));
        assert!(labels("loc").contains(&"local".into()));
    }

    #[test]
    fn library_members_and_no_popup_inside_comments() {
        assert!(labels("math.").contains(&"floor".into()));
        assert!(labels("-- game.").is_empty() || !labels("-- game.").contains(&"Workspace".into()));
    }
}
