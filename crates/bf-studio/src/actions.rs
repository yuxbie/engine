//! Action ids understood by `StudioApp::run_action`, and shortcut parsing.
//! Menu / toolbar entries in `data/config/ribbon.toml` refer to these ids by string.

use egui::{Key, KeyboardShortcut, Modifiers};

/// `"Ctrl+Shift+S"` → shortcut. `Ctrl` maps to the platform command key.
pub fn parse_shortcut(text: &str) -> Option<KeyboardShortcut> {
    let mut mods = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+') {
        match part.trim() {
            "Ctrl" | "Cmd" => mods = mods | Modifiers::COMMAND,
            "Shift" => mods = mods | Modifiers::SHIFT,
            "Alt" => mods = mods | Modifiers::ALT,
            k => key = Key::from_name(k),
        }
    }
    key.map(|k| KeyboardShortcut::new(mods, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modified_and_plain_keys() {
        let s = parse_shortcut("Ctrl+Shift+S").unwrap();
        assert_eq!(s.logical_key, Key::S);
        assert!(s.modifiers.shift && s.modifiers.command);
        assert_eq!(parse_shortcut("F5").unwrap().logical_key, Key::F5);
        assert_eq!(parse_shortcut("Delete").unwrap().logical_key, Key::Delete);
    }

    #[test]
    fn every_ribbon_shortcut_parses() {
        for m in &crate::config::ribbon().menu {
            for i in &m.items {
                if let Some(sc) = &i.shortcut {
                    assert!(parse_shortcut(sc).is_some(), "bad shortcut {sc}");
                }
            }
        }
    }
}
