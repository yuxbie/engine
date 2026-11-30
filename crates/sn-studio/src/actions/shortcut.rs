use egui::{Key, KeyboardShortcut, Modifiers};

fn key_of(name: &str) -> Option<Key> {
    match name {
        "Del" => Some(Key::Delete),
        "=" => Some(Key::Equals),
        "-" => Some(Key::Minus),
        "/" => Some(Key::Slash),
        "[" => Some(Key::OpenBracket),
        "]" => Some(Key::CloseBracket),
        other => Key::from_name(other),
    }
}

/// `"Ctrl+Shift+S"` → shortcut. `Ctrl` maps to the platform command key.
pub fn parse_shortcut(text: &str) -> Option<KeyboardShortcut> {
    let mut mods = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+') {
        match part.trim() {
            "Ctrl" | "Cmd" => mods = mods | Modifiers::COMMAND,
            "Shift" => mods = mods | Modifiers::SHIFT,
            "Alt" => mods = mods | Modifiers::ALT,
            k => key = key_of(k),
        }
    }
    key.map(|k| KeyboardShortcut::new(mods, k))
}

fn specificity(m: &Modifiers) -> usize {
    [m.command, m.shift, m.alt].iter().filter(|b| **b).count()
}

/// Every shortcut of an implemented action, most modifiers first so `Ctrl+Shift+S` wins over `Ctrl+S`.
pub fn bindings() -> &'static [(KeyboardShortcut, String)] {
    static B: std::sync::OnceLock<Vec<(KeyboardShortcut, String)>> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let mut out = Vec::new();
        let mut walk = |entries: &[crate::config::MenuEntry]| {
            let mut stack: Vec<&crate::config::MenuEntry> = entries.iter().collect();
            while let Some(e) = stack.pop() {
                stack.extend(e.items.iter().flatten());
                if let (false, Some(action), Some(sc)) = (
                    e.planned,
                    &e.action,
                    e.shortcut.as_deref().and_then(parse_shortcut),
                ) {
                    out.push((sc, action.clone()));
                }
            }
        };
        for menu in crate::config::menus() {
            walk(&menu.items);
        }
        out.sort_by_key(|(sc, _)| std::cmp::Reverse(specificity(&sc.modifiers)));
        out
    })
}

/// Actions whose shortcut was pressed this frame.
pub fn pressed(ctx: &egui::Context) -> Vec<String> {
    if ctx.wants_keyboard_input() {
        return Vec::new();
    }
    let mut fired = Vec::new();
    for (sc, action) in bindings() {
        if ctx.input_mut(|i| i.consume_shortcut(sc)) {
            fired.push(action.clone());
        }
    }
    fired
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
        assert_eq!(parse_shortcut("Del").unwrap().logical_key, Key::Delete);
        assert_eq!(parse_shortcut("Ctrl+=").unwrap().logical_key, Key::Equals);
    }

    #[test]
    fn every_implemented_menu_shortcut_parses() {
        let mut stack: Vec<&crate::config::MenuEntry> = crate::config::menus()
            .iter()
            .flat_map(|m| &m.items)
            .collect();
        while let Some(e) = stack.pop() {
            stack.extend(e.items.iter().flatten());
            if let (false, Some(sc)) = (e.planned, &e.shortcut) {
                assert!(parse_shortcut(sc).is_some(), "bad shortcut {sc}");
            }
        }
    }
}
