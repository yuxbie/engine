use serde::Deserialize;

#[derive(Deserialize)]
pub struct SyntaxColors {
    pub keyword: [u8; 3],
    pub builtin: [u8; 3],
    pub string: [u8; 3],
    pub number: [u8; 3],
    pub comment: [u8; 3],
    pub default: [u8; 3],
    pub error: [u8; 3],
    pub warning: [u8; 3],
    pub function: [u8; 3],
    pub property: [u8; 3],
    pub match_bracket: [u8; 3],
    pub current_line: [u8; 3],
    pub selection: [u8; 3],
    pub gutter: [u8; 3],
    pub gutter_active: [u8; 3],
}

#[derive(Deserialize)]
pub struct Syntax {
    pub keywords: Vec<String>,
    pub builtins: Vec<String>,
    pub colors: SyntaxColors,
}

embedded_toml!(syntax, Syntax, "../../../../data/theme/luau_syntax.toml");
