use super::ActionContext;
#[cfg(test)]
use crate::config;
use egui::{Key, KeyboardShortcut, Modifiers};

fn key_for(name: &str) -> Option<Key> {
    Some(match name {
        "Del" => Key::Delete,
        "=" => Key::Equals,
        "-" => Key::Minus,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        "/" => Key::Slash,
        other => Key::from_name(other)?,
    })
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
            k if key.is_none() => key = Some(key_for(k)?),
            _ => return None,
        }
    }
    key.map(|k| KeyboardShortcut::new(mods, k))
}

fn modifier_count(m: &Modifiers) -> u8 {
    u8::from(m.command) + u8::from(m.shift) + u8::from(m.alt)
}

/// First action whose shortcut was pressed this frame; most specific shortcuts win.
pub fn handle_shortcuts(
    ctx: &egui::Context,
    actions: &ActionContext,
    bindings: &crate::shortcuts::Keys,
) -> Option<String> {
    if ctx.wants_keyboard_input() {
        return None;
    }
    let mut candidates: Vec<_> = bindings
        .iter()
        .filter_map(|(id, k)| {
            let sc = parse_shortcut(k)?;
            actions.state(id).enabled.then_some((sc, id.as_str()))
        })
        .collect();
    candidates.sort_by_key(|(s, _)| std::cmp::Reverse(modifier_count(&s.modifiers)));
    candidates
        .into_iter()
        .find(|(s, _)| ctx.input_mut(|i| i.consume_shortcut(s)))
        .map(|(_, a)| a.to_owned())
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
        assert_eq!(
            parse_shortcut("Ctrl+]").unwrap().logical_key,
            Key::CloseBracket
        );
    }

    #[test]
    fn every_extra_shortcut_parses() {
        for x in config::extra_shortcuts() {
            assert!(parse_shortcut(&x.keys).is_some(), "{}", x.keys);
        }
    }

    #[test]
    fn every_menu_shortcut_parses() {
        for item in config::menus().leaves() {
            if let Some(sc) = &item.shortcut {
                assert!(parse_shortcut(sc).is_some(), "bad shortcut {sc}");
            }
        }
    }
}
