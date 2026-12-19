use super::actions::TreeAction;
use crate::session::EditorSession;
use crate::ui::widgets::context_menu_entry;
use egui::Ui;
use sentez_types::InstanceId;

/// Right-click menu of an Explorer row (the row is already part of the selection).
pub fn show(ui: &mut Ui, s: &EditorSession, id: InstanceId, out: &mut Vec<TreeAction>) {
    let (is_service, groupable) = {
        let dm = s.dm.borrow();
        let class = dm.class(id).unwrap_or("");
        (
            dm.db().is_service(class),
            dm.is_a(id, sentez_types::names::Model) || dm.is_a(id, sentez_types::names::Folder),
        )
    };
    let entry = context_menu_entry;
    if [false, true]
        .into_iter()
        .any(|ch| sentez_dom::starters::container(&s.dm.borrow(), ch) == Some(id))
        && entry(
            ui,
            &sentez_dom::starters::CONFIG.insert,
            "",
            !s.is_playing(),
        )
    {
        out.push(TreeAction::Defaults(id));
    }
    let m = &crate::config::theme().metrics;
    if s.dm.borrow().is_a(id, &m.document_class) && entry(ui, &m.open_document, "", true) {
        out.push(TreeAction::OpenScript(id));
    }
    ui.set_min_width(m.menu_min_width);
    if entry(ui, "Cut", "Ctrl+X", !is_service) {
        out.push(TreeAction::Cut);
    }
    if entry(ui, "Copy", "Ctrl+C", !is_service) {
        out.push(TreeAction::Copy);
    }
    if entry(ui, "Paste Into", "Ctrl+Shift+V", !s.clipboard.is_empty()) {
        out.push(TreeAction::Paste { into: true });
    }
    if entry(ui, "Duplicate", "Ctrl+D", !is_service) {
        out.push(TreeAction::Duplicate);
    }
    if entry(ui, "Delete", "Del", !is_service) {
        out.push(TreeAction::Delete);
    }
    ui.separator();
    if entry(ui, "Group", "Ctrl+G", !is_service) {
        out.push(TreeAction::Group(sentez_types::names::Model));
    }
    if entry(ui, "Group as Folder", "Ctrl+Alt+G", !is_service) {
        out.push(TreeAction::Group(sentez_types::names::Folder));
    }
    if entry(ui, "Ungroup", "Ctrl+U", groupable) {
        out.push(TreeAction::Ungroup);
    }
    ui.separator();
    let pos = ui.min_rect().left_top();
    if entry(ui, "Insert Object", "", true) {
        out.push(TreeAction::InsertPopup(id, pos));
    }
    if entry(ui, "Rename", sentez_types::names::F2, !is_service) {
        out.push(TreeAction::StartRename(id));
    }
    if entry(ui, "Save as...", "", !is_service) {
        out.push(TreeAction::SaveAs);
    }
}
