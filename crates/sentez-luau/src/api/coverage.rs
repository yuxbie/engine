//! API parity report: which reflected functions have an implementation.
//! This is the project's compass: `cargo run -p sentez-cli -- parity`.

use crate::runtime::LuauRuntime;
use sentez_reflection::MemberKind;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ClassCoverage {
    pub implemented: Vec<String>,
    pub missing: Vec<String>,
}

pub struct CoverageReport {
    pub by_class: BTreeMap<String, ClassCoverage>,
    pub total_functions: usize,
    pub implemented_functions: usize,
}

/// Counts every scriptable, non-deprecated function in the API dump.
pub fn coverage_report() -> CoverageReport {
    let db = sentez_reflection::embedded();
    let implemented = LuauRuntime::implemented_members();
    let mut by_class: BTreeMap<String, ClassCoverage> = BTreeMap::new();
    let (mut total, mut done) = (0, 0);
    for class in db.classes() {
        for m in &class.members {
            let MemberKind::Function { .. } = m.kind else {
                continue;
            };
            if !m.is_scriptable() || m.has_tag(sentez_types::names::Deprecated) {
                continue;
            }
            total += 1;
            let entry = by_class.entry(class.name.clone()).or_default();
            if implemented.contains(&(class.name.clone(), m.name.clone())) {
                done += 1;
                entry.implemented.push(m.name.clone());
            } else {
                entry.missing.push(m.name.clone());
            }
        }
    }
    for c in by_class.values_mut() {
        c.implemented.sort();
        c.missing.sort();
    }
    CoverageReport {
        by_class,
        total_functions: total,
        implemented_functions: done,
    }
}
