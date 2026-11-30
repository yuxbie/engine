//! Luau tokenizer for highlighting, folding, bracket matching and analysis. Positions are char indices.

use crate::config;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Keyword,
    Ident,
    Number,
    Str,
    Comment,
    Punct,
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn text(&self, chars: &[char]) -> String {
        chars[self.start..self.end].iter().collect()
    }
    pub fn is(&self, chars: &[char], s: &str) -> bool {
        self.end - self.start == s.chars().count()
            && s.chars()
                .zip(&chars[self.start..self.end])
                .all(|(a, b)| a == *b)
    }
}

const PUNCT3: [&str; 2] = ["...", "//="];
const PUNCT2: [&str; 17] = [
    "==", "~=", "<=", ">=", "..", "::", "->", "+=", "-=", "*=", "/=", "%=", "^=", "//", "..", "=>",
    "<>",
];

fn long_bracket_level(chars: &[char], i: usize) -> Option<usize> {
    if chars.get(i) != Some(&'[') {
        return None;
    }
    let mut j = i + 1;
    while chars.get(j) == Some(&'=') {
        j += 1;
    }
    (chars.get(j) == Some(&'[')).then_some(j - i - 1)
}

fn long_bracket_end(chars: &[char], from: usize, level: usize) -> usize {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == ']' {
            let mut j = i + 1;
            while chars.get(j) == Some(&'=') {
                j += 1;
            }
            if j - i - 1 == level && chars.get(j) == Some(&']') {
                return j + 1;
            }
        }
        i += 1;
    }
    chars.len()
}

pub fn tokenize(chars: &[char]) -> Vec<Token> {
    let keywords = &config::syntax().keywords;
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let kind = if c == '-' && chars.get(i + 1) == Some(&'-') {
            i += 2;
            match long_bracket_level(chars, i) {
                Some(level) => i = long_bracket_end(chars, i + level + 2, level),
                None => {
                    while i < chars.len() && chars[i] != '\n' {
                        i += 1;
                    }
                }
            }
            Kind::Comment
        } else if c == '"' || c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != c && chars[i] != '\n' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            Kind::Str
        } else if c == '`' {
            i += 1;
            while i < chars.len() && chars[i] != '`' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            Kind::Str
        } else if let Some(level) = long_bracket_level(chars, i) {
            i = long_bracket_end(chars, i + level + 2, level);
            Kind::Str
        } else if c.is_ascii_digit()
            || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            i += 1;
            while i < chars.len() {
                let d = chars[i];
                let exp_sign = (d == '+' || d == '-') && matches!(chars[i - 1], 'e' | 'E');
                if d.is_ascii_alphanumeric()
                    || d == '_'
                    || d == '.' && chars.get(i + 1) != Some(&'.')
                    || exp_sign
                {
                    i += 1;
                } else {
                    break;
                }
            }
            Kind::Number
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if keywords.contains(&word) {
                Kind::Keyword
            } else {
                Kind::Ident
            }
        } else {
            let rest: String = chars[i..(i + 3).min(chars.len())].iter().collect();
            let len = if PUNCT3.iter().any(|p| rest.starts_with(p)) {
                3
            } else if PUNCT2.iter().any(|p| rest.starts_with(p)) {
                2
            } else {
                1
            };
            i += len;
            Kind::Punct
        };
        out.push(Token {
            kind,
            start,
            end: i,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(Kind, String)> {
        let chars: Vec<char> = src.chars().collect();
        tokenize(&chars)
            .into_iter()
            .map(|t| (t.kind, t.text(&chars)))
            .collect()
    }

    #[test]
    fn splits_keywords_identifiers_numbers_and_strings() {
        let t = kinds("local x = 0x1F + 2.5e-3 .. \"a\\\"b\"");
        assert_eq!(t[0], (Kind::Keyword, "local".into()));
        assert_eq!(t[3], (Kind::Number, "0x1F".into()));
        assert_eq!(t[5], (Kind::Number, "2.5e-3".into()));
        assert_eq!(t[6], (Kind::Punct, "..".into()));
        assert_eq!(t[7], (Kind::Str, "\"a\\\"b\"".into()));
    }

    #[test]
    fn long_comments_and_strings_span_lines() {
        let t = kinds("--[==[ a\nb ]==] x [[l1\nl2]] --line\ny");
        assert_eq!(t[0].0, Kind::Comment);
        assert_eq!(t[1], (Kind::Ident, "x".into()));
        assert_eq!(t[2].0, Kind::Str);
        assert_eq!(t[3], (Kind::Comment, "--line".into()));
        assert_eq!(t[4], (Kind::Ident, "y".into()));
    }

    #[test]
    fn range_dots_are_not_part_of_numbers() {
        let t = kinds("1..2");
        assert_eq!(t.len(), 3);
    }
}
