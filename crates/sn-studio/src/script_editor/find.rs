//! Find / replace state and match search.

#[derive(Clone, Default)]
pub struct FindState {
    pub open: bool,
    pub replace: bool,
    pub query: String,
    pub with: String,
    pub case_sensitive: bool,
    pub focus: bool,
    pub current: usize,
}

pub fn matches(chars: &[char], query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    let fold = |c: char| {
        if case_sensitive {
            c
        } else {
            c.to_lowercase().next().unwrap_or(c)
        }
    };
    let hay: Vec<char> = chars.iter().map(|c| fold(*c)).collect();
    let needle: Vec<char> = query.chars().map(fold).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        if hay[i..i + needle.len()] == needle[..] {
            out.push((i, i + needle.len()));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Index of the first match at or after `from`, wrapping around.
pub fn next_from(found: &[(usize, usize)], from: usize, forward: bool) -> Option<usize> {
    if found.is_empty() {
        return None;
    }
    if forward {
        Some(found.iter().position(|m| m.0 >= from).unwrap_or(0))
    } else {
        Some(
            found
                .iter()
                .rposition(|m| m.1 <= from)
                .unwrap_or(found.len() - 1),
        )
    }
}

pub fn replace_all(chars: &[char], found: &[(usize, usize)], with: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (a, b) in found {
        out.extend(&chars[at..*a]);
        out.push_str(with);
        at = *b;
    }
    out.extend(&chars[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_case_insensitively_and_replaces_all() {
        let chars: Vec<char> = "Foo foo FOO".chars().collect();
        let m = matches(&chars, "foo", false);
        assert_eq!(m, [(0, 3), (4, 7), (8, 11)]);
        assert_eq!(matches(&chars, "foo", true), [(4, 7)]);
        assert_eq!(replace_all(&chars, &m, "x"), "x x x");
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let m = [(0, 1), (5, 6)];
        assert_eq!(next_from(&m, 2, true), Some(1));
        assert_eq!(next_from(&m, 7, true), Some(0));
        assert_eq!(next_from(&m, 5, false), Some(0));
        assert_eq!(next_from(&m, 0, false), Some(1));
    }
}
