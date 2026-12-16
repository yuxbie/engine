use crate::session::EditorSession;
use sentez_types::InstanceId;

pub struct ReferenceTarget {
    pub property: String,
    pub expected_class: String,
    pub query: String,
}

impl ReferenceTarget {
    pub fn new(property: &str, expected_class: &str) -> Self {
        Self {
            property: property.to_owned(),
            expected_class: expected_class.to_owned(),
            query: String::new(),
        }
    }
}

pub struct Candidate {
    pub id: InstanceId,
    pub name: String,
    pub class: String,
}

pub fn candidates(s: &EditorSession, expected_class: &str, query: &str) -> Vec<Candidate> {
    let dm = s.dm.borrow();
    let query = query.to_lowercase();
    std::iter::once(dm.root())
        .chain(dm.descendants(dm.root()))
        .filter(|&id| dm.is_a(id, expected_class))
        .filter(|&id| {
            query.is_empty()
                || dm.name(id).to_lowercase().contains(&query)
                || dm
                    .class(id)
                    .is_some_and(|class| class.to_lowercase().contains(&query))
        })
        .map(|id| Candidate {
            id,
            name: dm.name(id).to_owned(),
            class: dm.class(id).unwrap_or("").to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_candidates_respect_class_and_text_filters() {
        let session = EditorSession::new();
        let workspace = session
            .dm
            .borrow()
            .find_first_child_of_class(session.dm.borrow().root(), "Workspace");
        assert!(workspace.is_some());
        let all = candidates(&session, "Instance", "work");
        assert!(all.iter().any(|candidate| candidate.class == "Workspace"));
        let parts = candidates(&session, "BasePart", "work");
        assert!(parts.is_empty());
    }
}
