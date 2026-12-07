//! Conversion of rbx-dom style default values (`{"Float32": 1.0}`) into `Variant`s,
//! and the zero value used when a property has no recorded default.

use crate::model::{ValueCategory, ValueType};
use sentez_types::{CFrame, Color3, EnumValue, UDim, UDim2, Variant, Vector2, Vector3};
use serde_json::Value;

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn vec3(v: &Value) -> Vector3 {
    Vector3::new(f(&v[0]), f(&v[1]), f(&v[2]))
}

fn udim(v: &Value) -> UDim {
    UDim::new(f(&v[0]), v[1].as_i64().unwrap_or(0) as i32)
}

/// `ty` is the declared property type; needed to name `Enum` defaults.
pub fn convert(raw: &Value, ty: &ValueType) -> Option<Variant> {
    let (kind, v) = raw.as_object()?.iter().next()?;
    Some(match kind.as_str() {
        "Bool" => Variant::Bool(v.as_bool()?),
        "Int32" | "Int64" | "BrickColor" | "SecurityCapabilities" => Variant::Int(v.as_i64()?),
        "Float32" | "Float64" => Variant::Float(v.as_f64()?),
        "String" => Variant::String(v.as_str()?.to_owned()),
        "Content" => Variant::Content(match v.as_str()? {
            "None" => String::new(),
            other => other.to_owned(),
        }),
        "Vector2" => Variant::Vector2(Vector2::new(f(&v[0]), f(&v[1]))),
        "Vector3" => Variant::Vector3(vec3(v)),
        "Color3" => Variant::Color3(Color3::new(f(&v[0]), f(&v[1]), f(&v[2]))),
        "Color3uint8" => Variant::Color3(Color3::from_rgb(
            v[0].as_u64()? as u8,
            v[1].as_u64()? as u8,
            v[2].as_u64()? as u8,
        )),
        "UDim" => Variant::UDim(udim(v)),
        "UDim2" => Variant::UDim2(UDim2 {
            x: udim(&v[0]),
            y: udim(&v[1]),
        }),
        "Enum" => Variant::Enum(EnumValue::new(ty.name.clone(), v.as_i64()? as i32)),
        "PhysicalProperties" => Variant::PhysicalProperties(None),
        "CFrame" => {
            let o = &v["orientation"];
            let col =
                |c: usize| sentez_types::glam::Vec3::new(f(&o[0][c]), f(&o[1][c]), f(&o[2][c]));
            Variant::CFrame(CFrame {
                position: vec3(&v["position"]),
                rotation: sentez_types::glam::Mat3::from_cols(col(0), col(1), col(2)),
            })
        }
        _ => return None,
    })
}

/// Fallback when the defaults table is silent. Mirrors Roblox's "zero-initialised" behaviour.
pub fn zero_value(ty: &ValueType) -> Variant {
    match ty.category {
        ValueCategory::Class => Variant::Ref(None),
        ValueCategory::Enum => Variant::Enum(EnumValue::new(ty.name.clone(), 0)),
        _ => match ty.name.as_str() {
            "bool" => Variant::Bool(false),
            "int" | "int64" | "BrickColor" => Variant::Int(0),
            "float" | "double" => Variant::Float(0.0),
            "string" | "Font" | "ProtectedString" | "SharedString" => {
                Variant::String(String::new())
            }
            "Content" | "ContentId" => Variant::Content(String::new()),
            "Vector2" => Variant::Vector2(Vector2::ZERO),
            "Vector3" => Variant::Vector3(Vector3::ZERO),
            "CFrame" => Variant::CFrame(CFrame::IDENTITY),
            "Color3" => Variant::Color3(Color3::new(0.0, 0.0, 0.0)),
            "UDim" => Variant::UDim(UDim::default()),
            "UDim2" => Variant::UDim2(UDim2::default()),
            "PhysicalProperties" => Variant::PhysicalProperties(None),
            other => Variant::Unsupported(other.to_owned()),
        },
    }
}
