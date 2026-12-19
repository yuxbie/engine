use crate::app::StudioApp;
use crate::cli::Args;
use sentez_types::InstanceId;

fn find_by_name(app: &StudioApp, name: &str) -> Option<InstanceId> {
    let dm = app.session.dm.borrow();
    let mut stack = vec![dm.root()];
    while let Some(id) = stack.pop() {
        if dm.name(id) == name && id != dm.root() {
            return Some(id);
        }
        stack.extend(dm.children(id).iter().rev());
    }
    None
}

fn expand_with_ancestors(app: &mut StudioApp, id: InstanceId) {
    let mut chain = Vec::new();
    {
        let dm = app.session.dm.borrow();
        let mut cur = dm.parent(id);
        while let Some(p) = cur {
            chain.push(p);
            cur = dm.parent(p);
        }
    }
    for p in chain {
        app.panels.explorer.expand(p);
    }
}

/// Applies the screenshot options that change editor state before the first frame.
pub fn prepare(app: &mut StudioApp, args: &Args) {
    if let Some(path) = &args.open_script {
        if let Some(id) = app.session.find_script(path) {
            expand_with_ancestors(app, id);
            app.session.open_script(id);
        }
    }
    if let Some(tab) = &args.tab {
        let index = crate::config::ribbon()
            .tab
            .iter()
            .position(|t| t.name.eq_ignore_ascii_case(tab));
        app.ui_state.tab = index.unwrap_or(0);
    }
    if args.play_seconds > 0.0 {
        app.session.play();
        let steps = (args.play_seconds * 60.0) as usize;
        for _ in 0..steps {
            app.session.tick(1.0 / 60.0);
        }
        app.frozen = true;
    }
    for name in &args.expand {
        if let Some(id) = find_by_name(app, name) {
            app.panels.explorer.expand(id);
            expand_with_ancestors(app, id);
        }
    }
    if let Some(tool) = args
        .tool
        .as_deref()
        .and_then(|t| crate::gizmo::Tool::from_action(&format!("tool.{t}")))
    {
        app.session.tool = tool;
    }
    if let Some(p) = args.pivot.as_deref() {
        app.session.pivot = crate::gizmo::Pivot::parse(p);
    }
    if let Some(id) = args.select.as_deref().and_then(|n| find_by_name(app, n)) {
        expand_with_ancestors(app, id);
        app.session.select(id, false);
    }
}

#[cfg(test)]
mod document_tests {
    use super::*;
    #[test]
    fn script_uses_the_viewport_leaf() {
        let mut app = StudioApp::new(None);
        app.session.insert("Script");
        let id = app.session.primary().unwrap();
        let path = app.session.dm.borrow().full_name(id);
        let args = crate::cli::parse(["--open-script".to_string(), path].into_iter()).unwrap();
        prepare(&mut app, &args);
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let _ = ctx.run(Default::default(), |ctx| app.ui(ctx));
        use crate::dock::DockTab;
        let (s, n, _) = app.dock.find_tab(&DockTab::Viewport).unwrap();
        let (ss, nn, _) = app.dock.find_tab(&DockTab::Script(id)).unwrap();
        assert_eq!((s, n), (ss, nn));
        assert_eq!(app.session.tab, crate::session::Tab::Script(id));
    }
}
