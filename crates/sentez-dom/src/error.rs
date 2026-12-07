use sentez_types::InstanceId;

#[derive(Debug, thiserror::Error)]
pub enum DomError {
    #[error("{0} is not a valid Instance type")]
    UnknownClass(String),
    #[error("Unable to create an Instance of type \"{0}\"")]
    NotCreatable(String),
    #[error("{0} is not a valid member of {1}")]
    UnknownMember(String, String),
    #[error("Unable to assign property {0}. Property is read only")]
    ReadOnly(String),
    #[error("Unable to assign property {prop}. {expected} expected, got {got}")]
    TypeMismatch {
        prop: String,
        expected: String,
        got: String,
    },
    #[error("Attempt to set {0} as its own ancestor")]
    Cycle(InstanceId),
    #[error("instance {0} no longer exists")]
    Missing(InstanceId),
}
