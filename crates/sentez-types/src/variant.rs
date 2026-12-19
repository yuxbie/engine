use crate::{
    Axes, CFrame, Color3, ColorSequence, EnumValue, Faces, InstanceId, NumberRange, NumberSequence,
    PhysicalProps, Ray, Rect, UDim, UDim2, Vector2, Vector3,
};
use serde::{Deserialize, Serialize};

/// Dynamically typed property / attribute value.
///
/// One arm per Roblox property type the engine understands. Unknown types from API
/// dumps are kept as `Unsupported(type_name)` so files round-trip without data loss.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Variant {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    /// `Content` / asset URI (`rbxasset://`, local paths). Never fetched from Roblox.
    Content(String),
    Vector2(Vector2),
    Vector3(Vector3),
    CFrame(CFrame),
    Color3(Color3),
    UDim(UDim),
    UDim2(UDim2),
    Enum(EnumValue),
    Ref(Option<InstanceId>),
    /// `None` is Roblox's `Default` (use the material's values).
    PhysicalProperties(Option<PhysicalProps>),
    NumberRange(NumberRange),
    NumberSequence(NumberSequence),
    ColorSequence(ColorSequence),
    Rect(Rect),
    Ray(Ray),
    Faces(Faces),
    Axes(Axes),
    Unsupported(String),
}

impl Variant {
    /// Luau-facing type name as returned by `typeof()`.
    pub fn type_name(&self) -> &str {
        match self {
            Variant::Nil => "nil",
            Variant::Bool(_) => "boolean",
            Variant::Int(_) | Variant::Float(_) => "number",
            Variant::String(_) => "string",
            Variant::Content(_) => "Content",
            Variant::Vector2(_) => "Vector2",
            Variant::Vector3(_) => "Vector3",
            Variant::CFrame(_) => crate::names::CFrame,
            Variant::Color3(_) => crate::names::Color3,
            Variant::UDim(_) => "UDim",
            Variant::UDim2(_) => "UDim2",
            Variant::Enum(_) => "EnumItem",
            Variant::Ref(_) => crate::names::Instance,
            Variant::PhysicalProperties(_) => "PhysicalProperties",
            Variant::NumberRange(_) => "NumberRange",
            Variant::NumberSequence(_) => "NumberSequence",
            Variant::ColorSequence(_) => "ColorSequence",
            Variant::Rect(_) => "Rect",
            Variant::Ray(_) => "Ray",
            Variant::Faces(_) => crate::names::Faces,
            Variant::Axes(_) => crate::names::Axes,
            Variant::Unsupported(t) => t,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Variant::Int(i) => Some(*i as f64),
            Variant::Float(f) => Some(*f),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Variant::Bool(b) = self {
            Some(*b)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Variant::String(s) | Variant::Content(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_vector3(&self) -> Option<Vector3> {
        if let Variant::Vector3(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_cframe(&self) -> Option<CFrame> {
        if let Variant::CFrame(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_color3(&self) -> Option<Color3> {
        if let Variant::Color3(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    pub fn as_enum_value(&self) -> Option<i32> {
        if let Variant::Enum(e) = self {
            Some(e.value)
        } else {
            None
        }
    }
}
