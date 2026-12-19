use egui::Pos2;
use sentez_types::InstanceId;

/// What a click, key or menu entry in the Explorer asks for. Collected while drawing, applied afterwards.
pub enum TreeAction {
    Cut,
    Copy,
    Paste { into: bool },
    Duplicate,
    Delete,
    Group(&'static str),
    Ungroup,
    InsertPopup(InstanceId, Pos2),
    SaveAs,
    StartRename(InstanceId),
    Rename(InstanceId, String),
    Defaults(InstanceId),
    OpenScript(InstanceId),
}
