//! Which classes may be inserted under which parents, and how the Insert Object list is grouped.
//! The rules are data (`data/config/insertables.toml`); the class hierarchy comes from the API dump.

use crate::config;
use sentez_reflection::ClassDb;
use std::collections::BTreeMap;

pub fn allowed(db: &ClassDb, class: &str, parent: &str) -> bool {
    if db.is_service(class) || db.class(class).is_none() || db.class(parent).is_none() {
        return false;
    }
    let rules = config::insert_rules();
    let restricted_ok = rules
        .restrict
        .iter()
        .filter(|r| db.is_a(class, &r.class_is_a))
        .all(|r| r.parent_is_a.iter().any(|p| db.is_a(parent, p)));
    let only_ok = rules
        .only
        .iter()
        .filter(|o| db.is_a(parent, &o.parent_is_a))
        .all(|o| o.class_is_a.iter().any(|c| db.is_a(class, c)));
    restricted_ok && only_ok
}

pub fn category(db: &ClassDb, class: &str) -> String {
    let rules = config::insert_rules();
    if let Some(i) = config::insertables().iter().find(|i| i.class == class) {
        if !i.category.is_empty() {
            return i.category.clone();
        }
    }
    rules
        .category_rule
        .iter()
        .find(|r| db.is_a(class, &r.class_is_a))
        .map_or_else(|| rules.fallback_category.clone(), |r| r.category.clone())
}

pub fn insertable(db: &ClassDb, class: &str) -> bool {
    let tags = &config::insert_rules().exclude_tags;
    db.class(class)
        .is_some_and(|c| !c.tags.iter().any(|t| tags.contains(t)))
}

/// (category, classes) pairs for the classes that may go under `parent`, in display order.
pub fn candidates(db: &ClassDb, parent: &str) -> Vec<(String, Vec<String>)> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for info in db.classes() {
        if insertable(db, &info.name) && allowed(db, &info.name, parent) {
            groups
                .entry(category(db, &info.name))
                .or_default()
                .push(info.name.clone());
        }
    }
    let order = &config::insert_rules().category_order;
    let rank = |name: &str| order.iter().position(|o| o == name).unwrap_or(order.len());
    let mut out: Vec<(String, Vec<String>)> = groups.into_iter().collect();
    for (_, classes) in &mut out {
        classes.sort();
    }
    out.sort_by_key(|(name, _)| (rank(name), name.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(parent: &str) -> Vec<String> {
        let db = sentez_reflection::embedded();
        candidates(&db, parent)
            .into_iter()
            .flat_map(|(_, c)| c)
            .collect()
    }

    #[test]
    fn workspace_takes_parts_and_scripts_but_not_gui() {
        let n = names("Workspace");
        assert!(n.contains(&"Part".to_owned()) && n.contains(&"Script".to_owned()));
        assert!(!n.contains(&"Frame".to_owned()) && !n.contains(&"ScreenGui".to_owned()));
    }

    #[test]
    fn lighting_takes_effects_only() {
        let n = names("Lighting");
        assert!(n.contains(&"Sky".to_owned()) && n.contains(&"BloomEffect".to_owned()));
        assert!(!n.contains(&"Part".to_owned()));
    }

    #[test]
    fn services_and_abstract_classes_are_never_listed() {
        let n = names("Workspace");
        assert!(!n.contains(&"Workspace".to_owned()) && !n.contains(&"BasePart".to_owned()));
    }

    #[test]
    fn categories_follow_the_data_order() {
        let db = sentez_reflection::embedded();
        let cats: Vec<String> = candidates(&db, "Workspace")
            .into_iter()
            .map(|(c, _)| c)
            .collect();
        assert_eq!(cats.first().map(String::as_str), Some("Parts"));
        assert!(cats.contains(&"Constraints".to_owned()));
    }

    #[test]
    fn screen_gui_only_goes_under_starter_gui() {
        let db = sentez_reflection::embedded();
        assert!(allowed(&db, "ScreenGui", "StarterGui"));
        assert!(!allowed(&db, "ScreenGui", "Workspace"));
        assert!(allowed(&db, "Frame", "ScreenGui"));
    }
}
