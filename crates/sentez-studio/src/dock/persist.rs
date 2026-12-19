use super::DockTab;
use crate::config;
use egui_dock::DockState;
use std::path::PathBuf;

const FILE_NAME: &str = "layout.json";

/// Layout text without script tabs; `None` when serialisation fails.
pub fn serialize(state: &DockState<DockTab>) -> Option<String> {
    let persistent = state.filter_tabs(|t| !matches!(t, DockTab::Script(_)));
    let mut value = serde_json::to_value(&persistent).ok()?;
    zero_unset_coordinates(&mut value);
    serde_json::to_string(&value).ok()
}

/// Rects that were never laid out hold NaN, which JSON cannot represent.
fn zero_unset_coordinates(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, v) in map.iter_mut() {
                if v.is_null() && (key == "x" || key == "y") {
                    *v = serde_json::json!(0.0);
                } else {
                    zero_unset_coordinates(v);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(zero_unset_coordinates),
        _ => {}
    }
}

/// Floating windows come back where they were, not where egui_dock would first place them.
fn restore_window_geometry(state: &mut DockState<DockTab>) {
    for index in 1..state.surfaces_count() {
        if let Some(window) = state.get_window_state_mut(egui_dock::SurfaceIndex(index)) {
            let rect = window.rect();
            if rect.is_finite() && rect.width() > 1.0 && rect.height() > 1.0 {
                window.set_position(rect.min);
                window.set_size(rect.size());
            }
        }
    }
}

/// Parses a saved layout and rejects anything that would leave the editor unusable.
pub fn deserialize(text: &str) -> Option<DockState<DockTab>> {
    let parsed: DockState<DockTab> = serde_json::from_str(text).ok()?;
    let mut state = parsed.filter_tabs(|t| match t {
        DockTab::Panel(id) => config::layout()
            .iter()
            .any(|p| p.id.as_str() == id.as_str()),
        _ => true,
    });
    let viewports = state
        .iter_all_tabs()
        .filter(|(_, t)| matches!(t, DockTab::Viewport))
        .count();
    let on_main = state.find_main_surface_tab(&DockTab::Viewport).is_some();
    restore_window_geometry(&mut state);
    (viewports == 1 && on_main).then_some(state)
}

/// `SENTEZ_STUDIO_CONFIG_DIR` wins, then the platform's per-user configuration directory.
pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("SENTEZ_STUDIO_CONFIG_DIR") {
        return Some(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.map(|b| b.join("sentez-engine"))
}

fn path() -> Option<PathBuf> {
    config_dir().map(|d| d.join(FILE_NAME))
}

pub fn save(text: &str) -> std::io::Result<()> {
    let path = path().ok_or_else(|| std::io::Error::other("no configuration directory"))?;
    save_at(&path, text)
}
pub(super) fn save_at(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}

pub fn load() -> Option<DockState<DockTab>> {
    load_at(&path()?)
}
pub(super) fn load_at(file: &std::path::Path) -> Option<DockState<DockTab>> {
    deserialize(&std::fs::read_to_string(file).ok()?)
}
