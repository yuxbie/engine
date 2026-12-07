use serde::{Deserialize, Serialize};

/// A member of an `Enum.*` table. The name is resolved through `sentez-reflection`
/// when needed; only the numeric value is authoritative (that is what files store).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EnumValue {
    pub enum_name: String,
    pub value: i32,
}

impl EnumValue {
    pub fn new(enum_name: impl Into<String>, value: i32) -> Self {
        Self {
            enum_name: enum_name.into(),
            value,
        }
    }
}
