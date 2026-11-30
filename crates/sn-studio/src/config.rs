//! Data-driven UI configuration loaded from `data/`. Nothing visual is hard-coded in Rust.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct Colors {
    pub window: [u8; 3],
    pub panel: [u8; 3],
    pub header: [u8; 3],
    pub widget: [u8; 3],
    pub widget_hover: [u8; 3],
    pub text: [u8; 3],
    pub text_weak: [u8; 3],
    pub accent: [u8; 3],
    pub selection: [u8; 3],
    pub error: [u8; 3],
    pub warning: [u8; 3],
    pub info: [u8; 3],
}
#[derive(Deserialize)]
pub struct Metrics {
    pub rounding: f32,
    pub item_spacing: [f32; 2],
    pub indent: f32,
    pub panel_header_height: f32,
    pub default_font_size: f32,
    pub code_font_size: f32,
}
#[derive(Deserialize)]
pub struct Theme {
    pub colors: Colors,
    pub metrics: Metrics,
}

#[derive(Deserialize)]
pub struct MenuItem {
    pub id: Option<String>,
    pub label: Option<String>,
    pub shortcut: Option<String>,
    #[serde(default)]
    pub separator: bool,
}
#[derive(Deserialize)]
pub struct Menu {
    pub name: String,
    pub items: Vec<MenuItem>,
}
#[derive(Deserialize)]
pub struct Ribbon {
    pub menu: Vec<Menu>,
    pub toolbar: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct IconRule {
    pub class: String,
    pub badge: String,
    pub color: [u8; 3],
}
#[derive(Deserialize)]
struct Icons {
    icon: Vec<IconRule>,
}

#[derive(Deserialize, Clone)]
pub struct Insertable {
    pub class: String,
    pub category: String,
    pub parent: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize)]
struct Insertables {
    insertable: Vec<Insertable>,
}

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

macro_rules! cfg {
    ($name:ident, $ty:ty, $path:literal) => {
        pub fn $name() -> &'static $ty {
            static C: OnceLock<$ty> = OnceLock::new();
            C.get_or_init(|| {
                toml::from_str(include_str!($path)).expect(concat!($path, " is valid"))
            })
        }
    };
}

cfg!(theme, Theme, "../../../data/theme/studio_dark.toml");
cfg!(ribbon, Ribbon, "../../../data/config/ribbon.toml");
cfg!(syntax, Syntax, "../../../data/theme/luau_syntax.toml");
cfg!(icons_raw, Icons, "../../../data/theme/class_icons.toml");
cfg!(
    insertables_raw,
    Insertables,
    "../../../data/config/insertables.toml"
);

pub fn icons() -> &'static [IconRule] {
    &icons_raw().icon
}
pub fn insertables() -> &'static [Insertable] {
    &insertables_raw().insertable
}
