//! Data-driven UI configuration loaded from `data/`. Nothing visual is hard-coded in Rust.

macro_rules! embedded_toml {
    ($name:ident, $ty:ty, $path:literal) => {
        pub fn $name() -> &'static $ty {
            static CELL: std::sync::OnceLock<$ty> = std::sync::OnceLock::new();
            CELL.get_or_init(|| {
                toml::from_str(include_str!($path)).expect(concat!($path, " is valid"))
            })
        }
    };
}

mod class_icons;
mod explorer;
mod gizmo;
mod icon_colors;
mod insertables;
mod layout;
mod menus;
mod properties;
mod property_editors;
mod ribbon;
mod script_types;
mod settings;
mod shortcuts;
mod syntax;
mod theme;
#[cfg(test)]
mod validate;

pub use class_icons::class_icon;
pub use explorer::explorer;
pub use gizmo::gizmo;
pub use icon_colors::ribbon_icon_color;
pub use insertables::{insert_rules, insertables};
pub use layout::{layout, PanelSpec};
pub use menus::{menus, MenuItem};
pub use properties::properties_layout;
pub use property_editors::property_editors;
pub use ribbon::ribbon;
pub use script_types::script_types;
pub use settings::settings_labels;
pub use shortcuts::extra_shortcuts;
pub use syntax::{syntax, SyntaxColors};
pub use theme::theme;

#[cfg(test)]
pub use class_icons::all_icon_names;
