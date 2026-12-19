use super::{sync_scripts, DockTab};
use crate::session::{EditorSession, Tab};
use egui_dock::{DockState, Node};
use sentez_types::InstanceId;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
type State = DockState<DockTab>;
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct View {
    pub caret: usize,
    pub scroll: [f32; 2],
}
#[derive(Clone)]
pub struct Documents {
    pub focus: Option<Tab>,
    pub keyboard: Option<InstanceId>,
    pub baseline: HashMap<InstanceId, String>,
    pub views: HashMap<InstanceId, View>,
    pub epoch: u64,
}
impl Default for Documents {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            epoch: NEXT.fetch_add(1, Ordering::Relaxed),
            focus: None,
            keyboard: None,
            views: Default::default(),
            baseline: Default::default(),
        }
    }
}
fn document(t: &DockTab) -> Option<Tab> {
    match t {
        DockTab::Viewport => Some(Tab::Viewport),
        DockTab::Script(i) => Some(Tab::Script(*i)),
        _ => None,
    }
}
fn order(state: &State) -> Vec<Tab> {
    state
        .iter_all_tabs()
        .filter_map(|(_, t)| document(t))
        .collect()
}
fn active(state: &State) -> Option<Tab> {
    let (s, n, _) = state.find_tab(&DockTab::Viewport)?;
    if let Node::Leaf { tabs, active, .. } = &state[s][n] {
        tabs.get(active.0).and_then(document)
    } else {
        None
    }
}
fn activate(state: &mut State, s: &mut EditorSession, t: Tab) {
    let tab = match t {
        Tab::Viewport => DockTab::Viewport,
        Tab::Script(i) => DockTab::Script(i),
    };
    if let Some(loc) = state.find_tab(&tab) {
        state.set_active_tab(loc);
        state.set_focused_node_and_surface((loc.0, loc.1));
        s.tab = t;
        s.documents.keyboard = if let Tab::Script(i) = t {
            Some(i)
        } else {
            None
        };
    }
}
pub fn navigate(ctx: &egui::Context, state: &mut State, s: &mut EditorSession, enabled: bool) {
    if let Some(t) = active(state) {
        s.tab = t;
    }
    if let Some(t) = s.documents.focus.take() {
        activate(state, s, t);
    }
    if !enabled {
        return;
    }
    let (cycle, close) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::CTRL, sentez_render::ui_data::DOCUMENTS_TAB),
            i.consume_key(
                egui::Modifiers::CTRL,
                sentez_render::ui_data::DOCUMENTS_CLOSE_TAB,
            ),
        )
    });
    if cycle {
        let list = order(state);
        if let Some(n) = list.iter().position(|t| *t == s.tab) {
            activate(state, s, list[(n + 1) % list.len()]);
        }
    }
    if close {
        if let Tab::Script(id) = s.tab {
            s.open_scripts.retain(|i| *i != id);
            sync_scripts(state, &s.open_scripts);
            activate(state, s, active(state).unwrap_or(Tab::Viewport));
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Snapshot {
    place: PathBuf,
    tabs: Vec<Option<(String, View)>>,
    active: usize,
}
fn capture(state: &State, s: &EditorSession) -> Option<Snapshot> {
    let place = s.path.clone()?;
    let list = order(state);
    let current = active(state).unwrap_or(s.tab);
    let active = list.iter().position(|t| *t == current)?;
    let dm = s.dm.borrow();
    let tabs = list
        .into_iter()
        .map(|t| match t {
            Tab::Viewport => None,
            Tab::Script(i) => Some((
                dm.full_name(i),
                s.documents.views.get(&i).cloned().unwrap_or_default(),
            )),
        })
        .collect();
    Some(Snapshot {
        place,
        tabs,
        active,
    })
}
pub fn serialize(state: &State, s: &EditorSession) -> Option<String> {
    let mut value: serde_json::Value =
        serde_json::from_str(&super::persist::serialize(state)?).ok()?;
    value["documents"] = serde_json::to_value(capture(state, s)).ok()?;
    serde_json::to_string(&value).ok()
}
fn restore(text: &str, s: &mut EditorSession) -> Option<State> {
    let mut state = super::persist::deserialize(text)?;
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    if let Ok(saved) = serde_json::from_value::<Snapshot>(value["documents"].clone()) {
        if s.path.as_ref() == Some(&saved.place) {
            s.open_scripts.clear();
            s.documents = Default::default();
            let mut target = Tab::Viewport;
            let mut position = 0;
            for (n, item) in saved.tabs.into_iter().enumerate() {
                if let Some((path, view)) = item {
                    if let Some(i) = s.find_script(&path) {
                        if !s.open_scripts.contains(&i) {
                            s.open_scripts.push(i);
                            s.documents.views.insert(i, view);
                            if saved.active == n {
                                target = Tab::Script(i);
                            }
                        }
                    }
                } else {
                    position = s.open_scripts.len();
                }
            }
            sync_scripts(&mut state, &s.open_scripts);
            if let Some((surf, node, idx)) = state.find_tab(&DockTab::Viewport) {
                if let Some(tabs) = state[surf][node].tabs_mut() {
                    let end = idx.0 + position;
                    if end < tabs.len() {
                        tabs[idx.0..=end].rotate_left(1);
                    }
                }
            }
            activate(&mut state, s, target);
        }
    }
    Some(state)
}
pub fn load(s: &mut EditorSession) -> Option<State> {
    restore(&std::fs::read_to_string(super::persist::path()?).ok()?, s)
}
fn strip(state: &State) -> Option<egui::Rect> {
    let (surface, node, _) = state.find_tab(&DockTab::Viewport)?;
    if let Node::Leaf { rect, .. } = &state[surface][node] {
        Some(*rect)
    } else {
        None
    }
}
pub fn menu(ui: &mut egui::Ui, state: &State, s: &mut EditorSession) {
    if s.open_scripts.is_empty() {
        return;
    }
    let Some(rect) = strip(state) else {
        return;
    };
    let h = crate::config::theme().metrics.dock_tab_bar_height;
    let button =
        egui::Rect::from_min_size(rect.right_top() - egui::vec2(h, 0.), egui::Vec2::splat(h));
    let response = ui.put(
        button,
        egui::Button::new("+").fill(crate::ui::rgb(crate::config::theme().colors.panel_dark)),
    );
    let popup = response.id.with("documents");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    egui::popup_below_widget(
        ui,
        popup,
        &response,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for t in order(state) {
                    let title = match t {
                        Tab::Viewport => s.title(),
                        Tab::Script(i) => s.dm.borrow().name(i).to_owned(),
                    };
                    if ui.selectable_label(t == s.tab, title).clicked() {
                        s.documents.focus = Some(t);
                        ui.ctx().request_repaint();
                    }
                }
            });
        },
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reopen_focus_close_and_delete() {
        let mut s = EditorSession::new();
        s.insert("Script");
        let i = s.primary().unwrap();
        let mut state = super::super::default_state();
        s.open_script(i);
        sync_scripts(&mut state, &s.open_scripts);
        activate(&mut state, &mut s, Tab::Viewport);
        s.open_script(i);
        navigate(&egui::Context::default(), &mut state, &mut s, true);
        assert_eq!(active(&state), Some(Tab::Script(i)));
        assert_eq!(order(&state).len(), 2);
        s.delete_selection();
        s.prune();
        sync_scripts(&mut state, &s.open_scripts);
        assert_eq!(order(&state), vec![Tab::Viewport]);
    }
    #[test]
    fn layout_restores_document_and_position_only_for_same_place() {
        let mut s = EditorSession::new();
        s.path = Some("a.snplace".into());
        s.insert("Script");
        let i = s.primary().unwrap();
        s.open_script(i);
        let mut state = super::super::default_state();
        sync_scripts(&mut state, &s.open_scripts);
        activate(&mut state, &mut s, Tab::Script(i));
        s.documents.views.insert(
            i,
            View {
                caret: 7,
                scroll: [2., 30.],
            },
        );
        let text = serialize(&state, &s).unwrap();
        s.open_scripts.clear();
        s.documents = Default::default();
        let loaded = restore(&text, &mut s).unwrap();
        assert_eq!(active(&loaded), Some(Tab::Script(i)));
        assert_eq!(s.documents.views[&i].caret, 7);
        assert_eq!(s.documents.views[&i].scroll, [2., 30.]);
        s.path = Some("b.snplace".into());
        assert_eq!(order(&restore(&text, &mut s).unwrap()), vec![Tab::Viewport]);
    }
    #[test]
    fn keyboard_cycle_and_close_keep_the_viewport() {
        let mut session = EditorSession::new();
        session.insert("Script");
        let id = session.primary().unwrap();
        session.open_script(id);
        let mut state = super::super::default_state();
        sync_scripts(&mut state, &session.open_scripts);
        let ctx = egui::Context::default();
        for (key, expected) in [
            (egui::Key::Tab, Tab::Viewport),
            (egui::Key::Tab, Tab::Script(id)),
            (egui::Key::W, Tab::Viewport),
        ] {
            let input = egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::CTRL,
                }],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| navigate(ctx, &mut state, &mut session, true));
            assert_eq!(active(&state), Some(expected));
        }
        assert!(session.open_scripts.is_empty());
    }
    #[test]
    fn no_document_strip_without_viewport() {
        let panels = State::new(vec![DockTab::Panel(String::new())]);
        assert!(strip(&panels).is_none());
        assert!(strip(&super::super::default_state()).is_some());
    }
}
