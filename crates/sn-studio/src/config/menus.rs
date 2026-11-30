use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct MenuEntry {
    pub label: Option<String>,
    pub action: Option<String>,
    pub shortcut: Option<String>,
    #[serde(default)]
    pub planned: bool,
    #[serde(default)]
    pub separator: bool,
    pub items: Option<Vec<MenuEntry>>,
}

#[derive(Deserialize)]
pub struct Menu {
    pub name: String,
    pub items: Vec<MenuEntry>,
}

#[derive(Deserialize)]
struct File {
    menu: Vec<Menu>,
}

pub fn menus() -> &'static [Menu] {
    static C: OnceLock<File> = OnceLock::new();
    &C.get_or_init(|| {
        super::parse(
            include_str!("../../../../data/ui/menus.toml"),
            "data/ui/menus.toml",
        )
    })
    .menu
}
