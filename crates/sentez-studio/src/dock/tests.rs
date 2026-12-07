use super::*;
use crate::config;
use egui::{pos2, Rect};
use sentez_types::InstanceId;

fn screen() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1360.0, 820.0))
}

#[test]
fn default_layout_holds_viewport_and_every_panel() {
    let state = default_state();
    assert!(state.find_tab(&DockTab::Viewport).is_some());
    for p in config::layout() {
        assert!(panel_open(&state, &p.id), "{} missing", p.id);
    }
}

#[test]
fn toggling_a_panel_closes_and_reopens_it() {
    let mut state = default_state();
    toggle_panel(&mut state, "output");
    assert!(!panel_open(&state, "output"));
    toggle_panel(&mut state, "output");
    assert!(panel_open(&state, "output"));
}

#[test]
fn floating_a_panel_moves_it_to_a_window_and_redock_brings_it_back() {
    let mut state = default_state();
    let tab = DockTab::Panel("output".into());
    apply_command(&mut state, DockCommand::Float(tab.clone()), screen());
    let (surface, _, _) = state.find_tab(&tab).unwrap();
    assert!(!surface.is_main());
    apply_command(&mut state, DockCommand::Redock(tab.clone()), screen());
    let (surface, _, _) = state.find_tab(&tab).unwrap();
    assert!(surface.is_main());
}

#[test]
fn closing_a_floating_panel_and_reopening_it_works() {
    let mut state = default_state();
    let tab = DockTab::Panel("explorer".into());
    apply_command(&mut state, DockCommand::Float(tab.clone()), screen());
    apply_command(&mut state, DockCommand::Close(tab), screen());
    assert!(!panel_open(&state, "explorer"));
    toggle_panel(&mut state, "explorer");
    assert!(panel_open(&state, "explorer"));
}

#[test]
fn layout_round_trips_including_floating_windows() {
    let mut state = default_state();
    let tab = DockTab::Panel("properties".into());
    apply_command(&mut state, DockCommand::Float(tab.clone()), screen());
    let text = persist::serialize(&state).unwrap();
    let restored = persist::deserialize(&text).unwrap();
    let (surface, _, _) = restored.find_tab(&tab).unwrap();
    assert!(!surface.is_main());
    assert_eq!(persist::serialize(&restored).unwrap(), text);
}

#[test]
fn script_tabs_are_not_persisted() {
    let mut state = default_state();
    sync_scripts(&mut state, &[InstanceId(7)]);
    assert!(state.find_tab(&DockTab::Script(InstanceId(7))).is_some());
    let restored = persist::deserialize(&persist::serialize(&state).unwrap()).unwrap();
    assert!(restored.find_tab(&DockTab::Script(InstanceId(7))).is_none());
}

#[test]
fn corrupt_or_viewportless_layouts_are_rejected() {
    assert!(persist::deserialize("not json").is_none());
    let no_viewport = default_state().filter_tabs(|t| !matches!(t, DockTab::Viewport));
    let text = persist::serialize(&no_viewport).unwrap();
    assert!(persist::deserialize(&text).is_none());
}

#[test]
fn unknown_panels_are_dropped_on_load() {
    let mut state = default_state();
    state.push_to_focused_leaf(DockTab::Panel("ghost".into()));
    let text = persist::serialize(&state).unwrap();
    let restored = persist::deserialize(&text).unwrap();
    assert!(!panel_open(&restored, "ghost"));
}

#[test]
fn saved_file_survives_a_disk_round_trip() {
    let dir = std::env::temp_dir().join(format!("sentez-layout-test-{}", std::process::id()));
    std::env::set_var("SENTEZ_STUDIO_CONFIG_DIR", &dir);
    let mut state = default_state();
    toggle_panel(&mut state, "output");
    persist::save(&persist::serialize(&state).unwrap()).unwrap();
    let loaded = persist::load().unwrap();
    assert!(!panel_open(&loaded, "output"));
    std::env::remove_var("SENTEZ_STUDIO_CONFIG_DIR");
    let _ = std::fs::remove_dir_all(dir);
}
