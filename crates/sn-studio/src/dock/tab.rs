use sn_types::InstanceId;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Tab {
    Panel(String),
    Script(InstanceId),
}

impl Tab {
    pub fn panel(key: &str) -> Tab {
        Tab::Panel(key.to_owned())
    }
}
