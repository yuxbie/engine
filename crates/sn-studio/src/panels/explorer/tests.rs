use super::*;
use crate::session::EditorSession;

fn run(explorer: &mut Explorer, s: &mut EditorSession, ctx: &egui::Context) {
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| explorer.show(ui, s));
    });
}

#[test]
fn panel_draws_with_expanded_workspace_and_a_selection() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    explorer.expand(ws);
    s.selection = vec![ws];
    run(&mut explorer, &mut s, &ctx);
    run(&mut explorer, &mut s, &ctx);
}

#[test]
fn external_selection_is_revealed() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let model = s.insert_into("Model", ws).unwrap();
    let part = s.insert_into("Part", model).unwrap();
    run(&mut explorer, &mut s, &ctx);
    s.selection = vec![part];
    run(&mut explorer, &mut s, &ctx);
    assert!(explorer.expanded.contains(&ws) && explorer.expanded.contains(&model));
}

#[test]
fn actions_edit_the_session_through_undo_aware_calls() {
    let ctx = egui::Context::default();
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let part = s.insert_into("Part", ws).unwrap();
    s.selection = vec![part];
    explorer.apply(&ctx, &mut s, vec![TreeAction::Rename(part, "Floor".into())]);
    assert_eq!(s.dm.borrow().name(part), "Floor");
    explorer.apply(&ctx, &mut s, vec![TreeAction::Group("Model")]);
    let group = s.primary().unwrap();
    assert_eq!(s.dm.borrow().children(group), [part]);
    s.undo();
    s.undo();
    assert_eq!(s.dm.borrow().name(part), "Part");
    explorer.apply(&ctx, &mut s, vec![TreeAction::StartRename(part)]);
    assert!(explorer.renaming.is_some());
}

#[test]
fn insert_popup_inserts_the_picked_class_into_its_parent() {
    let ctx = egui::Context::default();
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    explorer.apply(
        &ctx,
        &mut s,
        vec![TreeAction::InsertPopup(ws, egui::pos2(10.0, 10.0))],
    );
    let popup = explorer.insert.as_ref().unwrap();
    assert_eq!(popup.parent_class, "Workspace");
}
