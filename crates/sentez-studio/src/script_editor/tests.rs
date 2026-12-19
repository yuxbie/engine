use super::*;
use egui::{Event, RawInput};

fn frame(ctx: &egui::Context, s: &mut EditorSession, id: InstanceId, events: Vec<Event>) {
    let input = RawInput {
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| show(ui, s, id));
    });
}

fn script(s: &mut EditorSession, source: &str) -> InstanceId {
    s.insert("Script");
    let id = s.primary().unwrap();
    s.set_property(id, "Source", Variant::String(source.into()));
    id
}

#[test]
fn editor_draws_source_with_errors_and_folds() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "local x = 1\nfunction f()\n  print(y\nend\n");
    frame(&ctx, &mut s, id, vec![]);
    frame(&ctx, &mut s, id, vec![]);
}

#[test]
fn typing_reaches_the_instance_and_is_undoable() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "print(1)");
    s.goto_line = Some((id, 1));
    frame(&ctx, &mut s, id, vec![]);
    frame(&ctx, &mut s, id, vec![Event::Text("x".into())]);
    let src = source_of(&s, id);
    assert_eq!(src, "xprint(1)");
    s.undo();
    assert_ne!(source_of(&s, id), "xprint(1)");
}

#[test]
fn external_changes_replace_the_buffer() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "a");
    frame(&ctx, &mut s, id, vec![]);
    s.set_property(id, "Source", Variant::String("b = 2".into()));
    frame(&ctx, &mut s, id, vec![]);
    let st: EditorState = ctx
        .data_mut(|d| d.get_temp(Id::new(("script_editor", id, s.documents.epoch))))
        .unwrap();
    assert_eq!(st.buf.text(), "b = 2");
}
