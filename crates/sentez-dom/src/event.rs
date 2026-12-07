use sentez_types::InstanceId;

/// Something that happened to the tree. Consumers (Luau signals, editor panels,
/// replication) translate these into their own notifications.
#[derive(Clone, Debug, PartialEq)]
pub enum DomEvent {
    ChildAdded {
        parent: InstanceId,
        child: InstanceId,
    },
    ChildRemoved {
        parent: InstanceId,
        child: InstanceId,
    },
    /// `new_parent` is where `id` ended up (its own parent, not a descendant's).
    AncestryChanged {
        id: InstanceId,
        new_parent: Option<InstanceId>,
    },
    PropertyChanged {
        id: InstanceId,
        name: String,
    },
    AttributeChanged {
        id: InstanceId,
        name: String,
    },
    Destroying {
        id: InstanceId,
    },
}
