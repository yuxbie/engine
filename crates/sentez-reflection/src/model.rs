//! Public, query-friendly data model of the API dump.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueCategory {
    Primitive,
    Class,
    Enum,
    DataType,
    Group,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueType {
    pub category: ValueCategory,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct ParamInfo {
    pub name: String,
    pub ty: ValueType,
    pub default: Option<String>,
}

#[derive(Clone, Debug)]
pub enum MemberKind {
    Property {
        ty: ValueType,
        read_only: bool,
        can_save: bool,
        studio_readable: bool,
        category: String,
    },
    Function {
        params: Vec<ParamInfo>,
        returns: ValueType,
    },
    Event {
        params: Vec<ParamInfo>,
    },
    Callback {
        params: Vec<ParamInfo>,
        returns: ValueType,
    },
}

#[derive(Clone, Debug)]
pub struct MemberInfo {
    pub name: String,
    pub kind: MemberKind,
    pub tags: Vec<String>,
}

impl MemberInfo {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
    /// Hidden from scripts entirely (`NotScriptable`).
    pub fn is_scriptable(&self) -> bool {
        !self.has_tag("NotScriptable")
    }
    pub fn is_property(&self) -> bool {
        matches!(self.kind, MemberKind::Property { .. })
    }
}

#[derive(Clone, Debug)]
pub struct ClassInfo {
    pub name: String,
    pub superclass: Option<String>,
    pub tags: Vec<String>,
    pub members: Vec<MemberInfo>,
}

impl ClassInfo {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
    pub fn member(&self, name: &str) -> Option<&MemberInfo> {
        self.members.iter().find(|m| m.name == name)
    }
}

#[derive(Clone, Debug)]
pub struct EnumItemInfo {
    pub name: String,
    pub value: i32,
}

#[derive(Clone, Debug)]
pub struct EnumInfo {
    pub name: String,
    pub items: Vec<EnumItemInfo>,
}

impl EnumInfo {
    pub fn by_name(&self, name: &str) -> Option<&EnumItemInfo> {
        self.items.iter().find(|i| i.name == name)
    }
    pub fn by_value(&self, value: i32) -> Option<&EnumItemInfo> {
        self.items.iter().find(|i| i.value == value)
    }
}
