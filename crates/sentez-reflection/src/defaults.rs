//! Conversion of rbx-dom style default values (`{"Float32": 1.0}`) into `Variant`s,
//! and the zero value used when a property has no recorded default.

use crate::model::{ValueCategory, ValueType};
use sentez_types::{
    Axes, CFrame, Color3, ColorSequence, ColorSequenceKeypoint, EnumValue, Faces, NumberRange,
    NumberSequence, NumberSequenceKeypoint, Ray, Rect, UDim, UDim2, Variant, Vector2, Vector3,
};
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

fn vec2(v: &Value) -> Vector2 {
    Vector2::new(f(&v[0]), f(&v[1]))
}

fn names(v: &Value) -> Option<Vec<&str>> {
    v.as_array()?.iter().map(Value::as_str).collect()
}

/// `ty` is the declared property type; needed to name `Enum` defaults.
pub fn convert(raw: &Value, ty: &ValueType) -> Option<Variant> {
    let (kind, v) = raw.as_object()?.iter().next()?;
    Some(match kind.as_str() {
        "Bool" => Variant::Bool(v.as_bool()?),
        "Int32" | "Int64" | sentez_types::names::BrickColor | "SecurityCapabilities" => {
            Variant::Int(v.as_i64()?)
        }
        "Float32" | "Float64" => Variant::Float(v.as_f64()?),
        "String" => Variant::String(v.as_str()?.to_owned()),
        "Content" => Variant::Content(match v.as_str()? {
            "None" => String::new(),
            other => other.to_owned(),
        }),
        "Vector2" => Variant::Vector2(Vector2::new(f(&v[0]), f(&v[1]))),
        "Vector3" => Variant::Vector3(vec3(v)),
        sentez_types::names::Color3 => Variant::Color3(Color3::new(f(&v[0]), f(&v[1]), f(&v[2]))),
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
        "NumberRange" => Variant::NumberRange(NumberRange::new(f(&v[0]), f(&v[1]))),
        "NumberSequence" => {
            let keypoints = v["keypoints"]
                .as_array()?
                .iter()
                .map(|p| {
                    Some(NumberSequenceKeypoint {
                        time: f(&p["time"]),
                        value: f(&p["value"]),
                        envelope: f(&p["envelope"]),
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            Variant::NumberSequence(NumberSequence { keypoints }.normalized())
        }
        "ColorSequence" => {
            let keypoints = v["keypoints"]
                .as_array()?
                .iter()
                .map(|p| {
                    Some(ColorSequenceKeypoint {
                        time: f(&p["time"]),
                        color: Color3::new(f(&p["color"][0]), f(&p["color"][1]), f(&p["color"][2])),
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            Variant::ColorSequence(ColorSequence { keypoints }.normalized())
        }
        "Rect" => Variant::Rect(Rect::new(vec2(&v[0]), vec2(&v[1]))),
        "Ray" => Variant::Ray(Ray::new(vec3(&v["origin"]), vec3(&v["direction"]))),
        sentez_types::names::Faces => Variant::Faces(Faces::from_names(names(v)?)),
        sentez_types::names::Axes => Variant::Axes(Axes::from_names(names(v)?)),
        sentez_types::names::CFrame => {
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
            "int" | "int64" | sentez_types::names::BrickColor => Variant::Int(0),
            "float" | "double" => Variant::Float(0.0),
            "string" | sentez_types::names::Font | "ProtectedString" | "SharedString" => {
                Variant::String(String::new())
            }
            "Content" | sentez_types::names::ContentId => Variant::Content(String::new()),
            "Vector2" => Variant::Vector2(Vector2::ZERO),
            "Vector3" => Variant::Vector3(Vector3::ZERO),
            sentez_types::names::CFrame => Variant::CFrame(CFrame::IDENTITY),
            sentez_types::names::Color3 => Variant::Color3(Color3::new(0.0, 0.0, 0.0)),
            "UDim" => Variant::UDim(UDim::default()),
            "UDim2" => Variant::UDim2(UDim2::default()),
            "PhysicalProperties" => Variant::PhysicalProperties(None),
            "NumberRange" => Variant::NumberRange(NumberRange::default()),
            "NumberSequence" => Variant::NumberSequence(NumberSequence::default()),
            "ColorSequence" => Variant::ColorSequence(ColorSequence::default()),
            "Rect" => Variant::Rect(Rect::default()),
            "Ray" => Variant::Ray(Ray::default()),
            sentez_types::names::Faces => Variant::Faces(Faces::default()),
            sentez_types::names::Axes => Variant::Axes(Axes::default()),
            other => Variant::Unsupported(other.to_owned()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_datatypes_read_reflection_defaults() {
        let ty = ValueType {
            name: "NumberSequence".into(),
            category: ValueCategory::DataType,
        };
        let raw = serde_json::json!({"NumberSequence": {"keypoints": [
            {"time": 0.0, "value": 0.25, "envelope": 0.0},
            {"time": 1.0, "value": 0.75, "envelope": 0.0}
        ]}});
        let Some(Variant::NumberSequence(sequence)) = convert(&raw, &ty) else {
            panic!("NumberSequence default was not converted");
        };
        assert_eq!(sequence.keypoints.len(), 2);
        assert_eq!(sequence.keypoints[1].value, 0.75);
    }
}
