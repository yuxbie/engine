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

mod acceptance {
    use super::*;
    use egui::Key::*;
    fn key(key: egui::Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }
    }
    fn text(t: &str) -> Event {
        Event::Text(t.into())
    }
    struct Rig(egui::Context, EditorSession, InstanceId);
    impl Rig {
        fn new(initial: &str) -> Self {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            let mut s = EditorSession::new();
            let id = script(&mut s, initial);
            s.goto_line = Some((id, 1));
            frame(&ctx, &mut s, id, vec![]);
            Self(ctx, s, id)
        }
        fn send(&mut self, e: Vec<Event>) -> String {
            frame(&self.0, &mut self.1, self.2, e);
            source_of(&self.1, self.2)
        }
        fn state(&self) -> EditorState {
            self.0
                .data_mut(|d| {
                    d.get_temp(Id::new(("script_editor", self.2, self.1.documents.epoch)))
                })
                .unwrap()
        }
        fn typed(t: &str) -> Self {
            let mut r = Self::new("");
            r.send(vec![text(t)]);
            r
        }
        fn check(&mut self, want: &str) {
            assert_eq!(self.send(vec![key(Tab), text("\t")]), want);
            assert_eq!(self.send(vec![]), want);
            assert!(self.state().completion.is_none());
        }
    }
    #[test]
    fn global() {
        Rig::typed("local x = wor").check("local x = workspace");
    }
    #[test]
    fn method() {
        Rig::typed("game:GetS").check("game:GetService");
    }
    #[test]
    fn service() {
        Rig::typed("game:GetService(\"Work").check("game:GetService(\"Workspace\")");
    }
    #[test]
    fn class() {
        Rig::typed("Instance.new(\"Pa").check("Instance.new(\"Pants\")");
    }
    #[test]
    fn middle() {
        let mut r = Rig::new("ace!");
        r.send(vec![text("worksp")]);
        r.check("workspace!");
        assert_eq!(r.state().buf.cursors[0].head, 9);
    }
    #[test]
    fn arrows() {
        let mut r = Rig::typed("game:Get");
        let items = r.state().completion.unwrap().completion.items;
        r.send(vec![key(ArrowDown), key(ArrowDown), key(ArrowUp)]);
        r.check(&format!("game:{}", items[1].label));
    }
    #[test]
    fn filtering() {
        let mut r = Rig::typed("wo");
        r.send(vec![text("rksp")]);
        r.check("workspace");
    }
    #[test]
    fn immediate() {
        let mut r = Rig::typed("wor");
        assert_eq!(r.send(vec![key(Tab), text(" ")]), "workspace ");
        assert!(r.state().completion.is_none());
        assert_eq!(r.send(vec![text("=")]), "workspace =");
    }
    #[test]
    fn enter() {
        assert_eq!(
            Rig::typed("wor").send(vec![key(Enter), text("\n")]),
            "workspace"
        );
    }
    #[test]
    fn indent() {
        Rig::new("").check("    ");
    }
    #[test]
    fn multi() {
        let mut r = Rig::new("a\na");
        let mut st = r.state();
        st.buf.add_cursor(2);
        let id = Id::new(("script_editor", r.2, r.1.documents.epoch));
        r.0.data_mut(|d| d.insert_temp(id, st));
        r.send(vec![text("wor")]);
        r.check("wor a\nwor a");
    }
    #[test]
    fn comment() {
        Rig::typed("-- wor").check("-- wor  ");
    }
    #[test]
    fn string() {
        Rig::typed("\"wor").check("\"wor    \"");
    }
    #[test]
    fn rapid() {
        let mut r = Rig::typed("wor");
        assert_eq!(r.send(vec![key(Tab), key(Tab)]), "workspace   ");
    }
    #[test]
    fn undo() {
        let mut r = Rig::typed("wor");
        r.check("workspace");
        r.1.undo();
        assert_eq!(r.send(vec![]), "wor");
    }
}
