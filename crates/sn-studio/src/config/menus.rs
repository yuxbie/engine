use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct MenuItem {
    pub label: Option<String>,
    pub shortcut: Option<String>,
    pub action: Option<String>,
    pub dynamic: Option<String>,
    #[serde(default)]
    pub separator: bool,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub sub: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct Menu {
    pub name: String,
    #[serde(default)]
    pub item: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct Menus {
    pub menu: Vec<Menu>,
}

impl Menus {
    /// Every leaf item of every menu, submenus flattened.
    pub fn leaves(&self) -> Vec<&MenuItem> {
        fn walk<'a>(items: &'a [MenuItem], out: &mut Vec<&'a MenuItem>) {
            for i in items {
                if i.sub.is_empty() {
                    out.push(i);
                } else {
                    walk(&i.sub, out);
                }
            }
        }
        let mut out = Vec::new();
        for m in &self.menu {
            walk(&m.item, &mut out);
        }
        out
    }
}

embedded_toml!(menus, Menus, "../../../../data/config/menus.toml");
