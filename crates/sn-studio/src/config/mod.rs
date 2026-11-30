//! Typed views of the TOML files under `data/`. Nothing visual lives in Rust.

mod class_icons;
mod insertables;
mod layout;
mod menus;
mod ribbon;
mod syntax;
mod theme;

pub use class_icons::{class_icon, ClassIcon};
pub use insertables::{insertables, Insertable};
pub use layout::{layout, PanelSpec};
pub use menus::{menus, MenuEntry};
pub use ribbon::{ribbon, Button, RibbonTab, RunTypeEntry};
pub use syntax::syntax;
pub use theme::{rgb, theme};

fn parse<T: serde::de::DeserializeOwned>(text: &str, name: &str) -> T {
    toml::from_str(text).unwrap_or_else(|e| panic!("{name} is invalid: {e}"))
}
