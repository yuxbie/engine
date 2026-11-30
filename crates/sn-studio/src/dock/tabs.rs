use sn_types::InstanceId;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum DockTab {
    Viewport,
    Script(InstanceId),
    Panel(String),
}
