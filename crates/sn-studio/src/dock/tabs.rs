use serde::{Deserialize, Serialize};
use sn_types::InstanceId;

/// Script tabs are runtime-only: they depend on instance ids and are never written to the layout file.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DockTab {
    Viewport,
    #[serde(skip)]
    Script(InstanceId),
    Panel(String),
}
