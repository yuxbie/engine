//! Clickable error lines: `Path.To.Script:12: message` in the Output opens that script at that line.

use crate::session::EditorSession;
use sentez_types::InstanceId;

/// Extracts `(script path, line)` from an output line.
pub fn parse_location(text: &str) -> Option<(String, usize)> {
    let mut search = 0;
    while let Some(i) = text[search..].find(':') {
        let colon = search + i;
        let digits: String = text[colon + 1..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let after = colon + 1 + digits.len();
        if !digits.is_empty()
            && text[after..].starts_with(|c: char| c == ':' || c == ' ' || c == ')')
            || (!digits.is_empty() && after == text.len())
        {
            let path_start = text[..colon]
                .rfind(|c: char| c.is_whitespace() || c == '[' || c == '(')
                .map_or(0, |p| p + 1);
            let path = text[path_start..colon].trim_matches(|c| c == '"' || c == '\'');
            if path.chars().any(|c| c.is_alphabetic()) {
                return digits.parse().ok().map(|line| (path.to_owned(), line));
            }
        }
        search = colon + 1;
    }
    None
}

impl EditorSession {
    pub fn find_script(&self, path: &str) -> Option<InstanceId> {
        let dm = self.dm.borrow();
        let root = dm.root();
        dm.descendants(root).into_iter().find(|id| {
            dm.is_a(*id, "LuaSourceContainer")
                && (dm.full_name(*id) == path
                    || dm
                        .full_name(*id)
                        .strip_prefix("game.")
                        .is_some_and(|p| p == path))
        })
    }

    pub fn open_script_at(&mut self, path: &str, line: usize) -> bool {
        let Some(id) = self.find_script(path) else {
            return false;
        };
        self.open_script(id);
        self.goto_line = Some((id, line));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_roblox_style_locations() {
        assert_eq!(
            parse_location("ServerScriptService.Script:3: attempt to index nil"),
            Some(("ServerScriptService.Script".into(), 3))
        );
        assert_eq!(parse_location("  Script 'Workspace.Door', Line 4"), None);
        assert_eq!(
            parse_location("Workspace.Door:12"),
            Some(("Workspace.Door".into(), 12))
        );
        assert_eq!(parse_location("Started at 12:30 today"), None);
        assert_eq!(parse_location("plain text"), None);
    }

    #[test]
    fn opening_a_location_opens_the_script_and_requests_the_line() {
        let mut s = EditorSession::new();
        s.insert("Script");
        let id = s.primary().unwrap();
        let path = s.dm.borrow().full_name(id);
        assert!(s.open_script_at(&path, 5));
        assert_eq!(s.goto_line, Some((id, 5)));
        assert!(s.open_scripts.contains(&id));
        assert!(!s.open_script_at("Nope.Missing", 1));
    }
}
