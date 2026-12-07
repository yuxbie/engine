//! Syntax check with the real Luau compiler front end, reported the way Roblox shows parse errors.

use mlua::{Error, Lua};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxIssue {
    pub line: usize,
    pub message: String,
}

thread_local! {
    static CHECKER: Lua = Lua::new();
}

/// `None` when `source` parses. Luau stops at the first error, so there is at most one issue.
pub fn check_syntax(source: &str) -> Option<SyntaxIssue> {
    CHECKER.with(
        |lua| match lua.load(source).set_name("=script").into_function() {
            Ok(_) => None,
            Err(Error::SyntaxError { message, .. }) => Some(parse_message(&message)),
            Err(other) => Some(SyntaxIssue {
                line: 1,
                message: other.to_string(),
            }),
        },
    )
}

fn parse_message(raw: &str) -> SyntaxIssue {
    let rest = raw.strip_prefix("script:").unwrap_or(raw);
    let (line, message) = rest.split_once(':').unwrap_or(("1", rest));
    SyntaxIssue {
        line: line.trim().parse().unwrap_or(1),
        message: message.trim().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_source_has_no_issue() {
        assert_eq!(check_syntax("local x = 1\nprint(x)"), None);
    }

    #[test]
    fn errors_carry_a_line_and_luau_wording() {
        let issue = check_syntax("local x = 1\nif x then\nprint(x)\n").unwrap();
        assert!(issue.line >= 3, "{issue:?}");
        assert!(issue.message.contains("'end'"), "{issue:?}");
    }
}
