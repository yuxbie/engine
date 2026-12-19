use crate::config;
use crate::session::EditorSession;
use sentez_reflection::{MemberKind, ValueType};
use sentez_types::{InstanceId, Variant};

/// One property row, merged over every selected instance that has it.
pub struct Row {
    pub name: String,
    pub category: String,
    pub ty: ValueType,
    pub read_only: bool,
    /// Current value on each selected instance, in selection order.
    pub values: Vec<Variant>,
}

impl Row {
    pub fn first(&self) -> &Variant {
        &self.values[0]
    }

    pub fn mixed(&self) -> bool {
        self.values.iter().skip(1).any(|v| v != self.first())
    }
}

fn rows_of(s: &EditorSession, id: InstanceId) -> Vec<Row> {
    let layout = config::properties_layout();
    let dm = s.dm.borrow();
    let Some(class) = dm.class(id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for m in dm.db().properties(class) {
        let MemberKind::Property {
            ty,
            read_only,
            category,
            studio_readable: true,
            ..
        } = &m.kind
        else {
            continue;
        };
        let hidden = ["Hidden", "NotBrowsable", sentez_types::names::Deprecated]
            .iter()
            .any(|t| m.has_tag(t));
        if hidden || layout.hidden.contains(&m.name) {
            continue;
        }
        let Some(value) = dm.property(id, &m.name) else {
            continue;
        };
        let category = layout
            .category_override
            .get(&m.name)
            .cloned()
            .unwrap_or_else(|| category.clone());
        out.push(Row {
            name: m.name.clone(),
            category,
            ty: ty.clone(),
            read_only: *read_only,
            values: vec![value],
        });
    }
    out
}

fn category_rank(category: &str) -> (usize, String) {
    let order = &config::properties_layout().category_order;
    match order.iter().position(|c| c == category) {
        Some(i) => (i, String::new()),
        None => (order.len(), category.to_lowercase()),
    }
}

fn row_rank(name: &str) -> (usize, String) {
    let priority = &config::properties_layout().priority;
    (
        priority
            .iter()
            .position(|p| p == name)
            .unwrap_or(priority.len()),
        name.to_lowercase(),
    )
}

/// Properties shared by the whole selection, grouped in Studio's category order.
pub fn collect(s: &EditorSession, ids: &[InstanceId]) -> Vec<(String, Vec<Row>)> {
    let Some((&first, rest)) = ids.split_first() else {
        return Vec::new();
    };
    let mut rows = rows_of(s, first);
    for &id in rest {
        let other = rows_of(s, id);
        rows.retain_mut(|row| {
            match other
                .iter()
                .find(|o| o.name == row.name && o.ty.name == row.ty.name)
            {
                Some(o) => {
                    row.values.push(o.values[0].clone());
                    row.read_only |= o.read_only;
                    true
                }
                None => false,
            }
        });
    }
    rows.sort_by_key(|r| (category_rank(&r.category), row_rank(&r.name)));
    let mut groups: Vec<(String, Vec<Row>)> = Vec::new();
    for row in rows {
        match groups.last_mut() {
            Some((c, list)) if *c == row.category => list.push(row),
            _ => groups.push((row.category.clone(), vec![row])),
        }
    }
    groups
}
