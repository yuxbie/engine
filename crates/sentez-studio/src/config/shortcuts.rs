use serde::Deserialize;

#[derive(Deserialize)]
pub struct ShortcutSpec {
    pub keys: String,
    pub action: String,
}

#[derive(Deserialize)]
pub(crate) struct Shortcuts {
    shortcut: Vec<ShortcutSpec>,
}

embedded_toml!(
    shortcuts_raw,
    Shortcuts,
    "../../../../data/config/shortcuts.toml"
);

pub fn extra_shortcuts() -> &'static [ShortcutSpec] {
    &shortcuts_raw().shortcut
}
