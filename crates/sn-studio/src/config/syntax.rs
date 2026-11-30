use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct SyntaxColors {
    pub keyword: [u8; 3],
    pub builtin: [u8; 3],
    pub string: [u8; 3],
    pub number: [u8; 3],
    pub comment: [u8; 3],
    pub default: [u8; 3],
}

#[derive(Deserialize)]
pub struct Syntax {
    pub keywords: Vec<String>,
    pub builtins: Vec<String>,
    pub colors: SyntaxColors,
}

pub fn syntax() -> &'static Syntax {
    static C: OnceLock<Syntax> = OnceLock::new();
    C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/theme/luau_syntax.toml"),
            "data/theme/luau_syntax.toml",
        )
    })
}
