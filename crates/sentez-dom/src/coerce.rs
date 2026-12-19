//! Validates / converts a value to a property's declared type.

use crate::error::DomError;
use sentez_reflection::{ValueCategory, ValueType};
use sentez_types::{EnumValue, Variant};

fn mismatch(prop: &str, ty: &ValueType, v: &Variant) -> DomError {
    DomError::TypeMismatch {
        prop: prop.to_owned(),
        expected: ty.name.clone(),
        got: v.type_name().to_owned(),
    }
}

pub fn coerce(prop: &str, ty: &ValueType, v: Variant) -> Result<Variant, DomError> {
    match ty.category {
        ValueCategory::Class => match v {
            Variant::Ref(_) => Ok(v),
            Variant::Nil => Ok(Variant::Ref(None)),
            other => Err(mismatch(prop, ty, &other)),
        },
        ValueCategory::Enum => match v {
            Variant::Enum(ref e) if e.enum_name == ty.name => Ok(v),
            Variant::Enum(e) => Ok(Variant::Enum(EnumValue::new(ty.name.clone(), e.value))),
            other => Err(mismatch(prop, ty, &other)),
        },
        _ => match (ty.name.as_str(), v) {
            ("bool", v @ Variant::Bool(_)) => Ok(v),
            ("int" | "int64" | sentez_types::names::BrickColor, Variant::Int(i)) => {
                Ok(Variant::Int(i))
            }
            ("int" | "int64" | sentez_types::names::BrickColor, Variant::Float(f)) => {
                Ok(Variant::Int(f.round() as i64))
            }
            ("float" | "double", Variant::Float(f)) => Ok(Variant::Float(f)),
            ("float" | "double", Variant::Int(i)) => Ok(Variant::Float(i as f64)),
            ("string", Variant::String(s) | Variant::Content(s)) => Ok(Variant::String(s)),
            (
                "Content" | sentez_types::names::ContentId,
                Variant::String(s) | Variant::Content(s),
            ) => Ok(Variant::Content(s)),
            ("Vector2", v @ Variant::Vector2(_)) => Ok(v),
            ("Vector3", v @ Variant::Vector3(_)) => Ok(v),
            (sentez_types::names::CFrame, v @ Variant::CFrame(_)) => Ok(v),
            (sentez_types::names::Color3, v @ Variant::Color3(_)) => Ok(v),
            ("UDim", v @ Variant::UDim(_)) => Ok(v),
            ("UDim2", v @ Variant::UDim2(_)) => Ok(v),
            ("PhysicalProperties", v @ Variant::PhysicalProperties(_)) => Ok(v),
            ("PhysicalProperties", Variant::Nil) => Ok(Variant::PhysicalProperties(None)),
            ("NumberRange", v @ Variant::NumberRange(_)) => Ok(v),
            ("NumberSequence", v @ Variant::NumberSequence(_)) => Ok(v),
            ("ColorSequence", v @ Variant::ColorSequence(_)) => Ok(v),
            ("Rect", v @ Variant::Rect(_)) => Ok(v),
            ("Ray", v @ Variant::Ray(_)) => Ok(v),
            (sentez_types::names::Faces, v @ Variant::Faces(_)) => Ok(v),
            (sentez_types::names::Axes, v @ Variant::Axes(_)) => Ok(v),
            (
                sentez_types::names::Font | "ProtectedString" | "SharedString",
                Variant::String(s),
            ) => Ok(Variant::String(s)),
            // Types the engine doesn't model yet are stored verbatim so nothing is lost.
            (
                "bool"
                | "int"
                | "int64"
                | sentez_types::names::BrickColor
                | "float"
                | "double"
                | "string"
                | "Content"
                | sentez_types::names::ContentId
                | "Vector2"
                | "Vector3"
                | sentez_types::names::CFrame
                | sentez_types::names::Color3
                | "UDim"
                | "UDim2"
                | "NumberRange"
                | "NumberSequence"
                | "ColorSequence"
                | "Rect"
                | "Ray"
                | sentez_types::names::Faces
                | sentez_types::names::Axes
                | sentez_types::names::Font
                | "ProtectedString"
                | "SharedString",
                other,
            ) => Err(mismatch(prop, ty, &other)),
            (_, other) => Ok(other),
        },
    }
}
