use sn_studio::config::{layout, menus, rgb, ribbon, theme, MenuEntry};
use sn_studio::dock::{self, Tab};
use sn_studio::icons;
use sn_studio::shot;
use sn_studio::state::StudioState;

fn menu_actions(items: &[MenuEntry], out: &mut Vec<(String, bool)>) {
    for e in items {
        if let Some(action) = &e.action {
            out.push((action.clone(), e.planned));
        }
        menu_actions(e.items.as_deref().unwrap_or(&[]), out);
    }
}

fn all_actions() -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for m in menus() {
        menu_actions(&m.items, &mut out);
    }
    for tab in &ribbon().tabs {
        for b in tab.groups.iter().flatten() {
            if b.classes.is_none() {
                out.push((b.action.clone(), b.planned));
            }
        }
    }
    out.extend(
        ribbon()
            .run_types
            .iter()
            .map(|t| (t.action.clone(), t.planned)),
    );
    out
}

#[test]
fn every_non_planned_action_is_handled() {
    let mut st = StudioState::new(None);
    for (action, planned) in all_actions().into_iter().filter(|(_, planned)| !planned) {
        assert!(
            st.run_action(&action),
            "{action} is listed in data/ui but nothing handles it (planned={planned})"
        );
        st.core.dialog = None;
        st.run_action("stop");
    }
}

#[test]
fn planned_actions_are_not_handled() {
    let mut st = StudioState::new(None);
    for (action, _) in all_actions()
        .into_iter()
        .filter(|(a, planned)| *planned && !a.starts_with("panel_"))
    {
        assert!(
            !st.run_action(&action),
            "{action} is handled; remove `planned = true` from data/ui"
        );
    }
}

#[test]
fn every_ribbon_icon_exists_in_the_icon_font() {
    for b in ribbon().tabs.iter().flat_map(|t| t.groups.iter().flatten()) {
        assert!(icons::glyph(&b.icon).is_some(), "unknown icon {}", b.icon);
    }
    for glyph in [
        "caret-down-filled",
        "caret-right-filled",
        "player-play-filled",
        "player-pause-filled",
        "player-stop-filled",
        "check",
    ] {
        assert!(icons::glyph(glyph).is_some(), "unknown icon {glyph}");
    }
}

#[test]
fn default_layout_holds_the_studio_panels() {
    let dock = dock::build();
    for spec in &layout().panel {
        assert!(
            dock::is_open(&dock, &spec.key),
            "{} missing from the default layout",
            spec.key
        );
    }
    let mut dock = dock;
    dock::toggle(&mut dock, "output");
    assert!(!dock::is_open(&dock, "output"));
    dock::toggle(&mut dock, "output");
    assert!(dock.find_tab(&Tab::panel("output")).is_some());
}

#[test]
fn screenshot_uses_the_theme_colours() {
    let mut st = StudioState::new(None);
    let canvas = shot::render(&mut st, 1280, 891, 1.0);
    let c = &theme().colors;
    assert_eq!(canvas.pixel(900, 2), c.menu_bar, "menu bar");
    assert_eq!(canvas.pixel(2, 880), c.panel_dark, "status bar");
    let accent = rgb(c.accent);
    let play_button = (96..118).flat_map(|x| (28..48).map(move |y| (x, y)));
    assert!(
        play_button
            .into_iter()
            .any(|(x, y)| canvas.pixel(x, y) == [accent.r(), accent.g(), accent.b()]),
        "play button is accent blue"
    );
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("studio-test.png");
    shot::write_png(&canvas, &out).unwrap();
    assert!(std::fs::metadata(out).unwrap().len() > 10_000);
}
