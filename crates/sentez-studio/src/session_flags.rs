use crate::session::EditorSession;
use sentez_types::Variant;

impl EditorSession {
    /// Flips a boolean property (Anchored, Locked) on the selection; all objects follow the first one.
    pub fn toggle_flag_on_selection(&mut self, prop: &str) {
        let ids = self.selection.clone();
        let result = self.edit(
            &format!("Toggle {prop}"),
            None,
            |dm| -> Result<(), String> {
                let target = ids.iter().find_map(|i| match dm.property(*i, prop) {
                    Some(Variant::Bool(b)) => Some(!b),
                    _ => None,
                });
                let Some(target) = target else { return Ok(()) };
                for i in ids {
                    if dm.property(i, prop).is_some() {
                        dm.set_property(i, prop, Variant::Bool(target))
                            .map_err(|e| e.to_string())?;
                    }
                }
                Ok(())
            },
        );
        if let Err(e) = result {
            self.error(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_anchored_is_undoable() {
        let mut s = EditorSession::new();
        s.insert("Part");
        let id = s.primary().expect("inserted part is selected");
        let anchored = |s: &EditorSession| s.dm.borrow().property(id, "Anchored");
        let before = anchored(&s);
        s.toggle_flag_on_selection("Anchored");
        assert_ne!(anchored(&s), before);
        s.undo();
        assert_eq!(anchored(&s), before);
    }
}
