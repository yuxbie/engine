use super::lexer::{Kind, Token};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FoldRange {
    pub start_line: usize,
    pub end_line: usize,
}

/// Foldable regions: blocks closed by `end` / `until`, table constructors and multi-line comments.
pub fn ranges(chars: &[char], tokens: &[Token]) -> Vec<FoldRange> {
    let line_of = |pos: usize| chars[..pos].iter().filter(|c| **c == '\n').count();
    let mut out = Vec::new();
    let mut stack: Vec<(usize, &str)> = Vec::new();
    let mut expect_then = false;
    for t in tokens {
        let text: String = chars[t.start..t.end].iter().collect();
        match (t.kind, text.as_str()) {
            (Kind::Comment, _) | (Kind::Str, _) => {
                let (a, b) = (line_of(t.start), line_of(t.end.saturating_sub(1)));
                if t.kind == Kind::Comment && b > a {
                    out.push(FoldRange {
                        start_line: a,
                        end_line: b,
                    });
                }
            }
            (Kind::Keyword, "if") => expect_then = true,
            (Kind::Keyword, "then") if expect_then => {
                expect_then = false;
                stack.push((line_of(t.start), "end"));
            }
            (Kind::Keyword, "function" | "do" | "repeat") => stack.push((
                line_of(t.start),
                if text == "repeat" { "until" } else { "end" },
            )),
            (Kind::Keyword, "end" | "until") => {
                if let Some((start, _)) = stack.pop() {
                    let end = line_of(t.start);
                    if end > start {
                        out.push(FoldRange {
                            start_line: start,
                            end_line: end,
                        });
                    }
                }
            }
            (Kind::Punct, "{") => stack.push((line_of(t.start), "}")),
            (Kind::Punct, "}") => {
                if let Some((start, "}")) = stack.pop() {
                    let end = line_of(t.start);
                    if end > start {
                        out.push(FoldRange {
                            start_line: start,
                            end_line: end,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    out.sort_by_key(|r| (r.start_line, std::cmp::Reverse(r.end_line)));
    out.dedup_by_key(|r| r.start_line);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_editor::lexer::tokenize;

    fn fold(src: &str) -> Vec<(usize, usize)> {
        let chars: Vec<char> = src.chars().collect();
        ranges(&chars, &tokenize(&chars))
            .into_iter()
            .map(|r| (r.start_line, r.end_line))
            .collect()
    }

    #[test]
    fn functions_ifs_and_tables_fold() {
        let src = "local function f()\n  if x then\n    y()\n  else\n    z()\n  end\nend\nlocal t = {\n  1,\n}\n";
        assert_eq!(fold(src), [(0, 6), (1, 5), (7, 9)]);
    }

    #[test]
    fn elseif_does_not_open_a_second_block_and_comments_fold() {
        let src = "if a then\n  1\nelseif b then\n  2\nend\n--[[\nx\n]]\n";
        assert_eq!(fold(src), [(0, 4), (5, 7)]);
    }

    #[test]
    fn single_line_blocks_do_not_fold() {
        assert!(fold("local t = {1, 2}\nif a then b() end\n").is_empty());
    }
}
