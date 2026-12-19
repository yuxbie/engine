//! Parses hand-written property values using the property's declared type.
//!
//! | Declared type | Written as                         |
//! |---------------|------------------------------------|
//! | bool/number/string | native TOML                   |
//! | Vector2/3     | `[x, y, z]`                        |
//! | Color3        | `[r, g, b]` in 0..=255             |
//! | UDim2         | `[xs, xo, ys, yo]`                 |
//! | Enum          | the item name, e.g. `"Plastic"`    |
//! | CFrame        | `[x, y, z]` or the 12 numbers `x y z R00 R01 R02 R10 R11 R12 R20 R21 R22` |

use sentez_reflection::{ClassDb, ValueCategory};
use sentez_types::glam::{Mat3, Vec3};
use sentez_types::{CFrame, Color3, EnumValue, UDim2, Variant, Vector2, Vector3};

fn nums(v: &toml::Value) -> Option<Vec<f32>> {
    v.as_array()?
        .iter()
        .map(|x| {
            x.as_float()
                .or_else(|| x.as_integer().map(|i| i as f64))
                .map(|f| f as f32)
        })
        .collect()
}

pub fn parse(db: &ClassDb, class: &str, prop: &str, raw: &toml::Value) -> Result<Variant, String> {
    let ty = db
        .property_type(class, prop)
        .ok_or_else(|| format!("{class}.{prop} does not exist"))?;
    let bad = || format!("{class}.{prop}: cannot read {raw} as {}", ty.name);
    if ty.category == ValueCategory::Enum {
        let name = raw.as_str().ok_or_else(bad)?;
        let item = db
            .enum_info(&ty.name)
            .and_then(|e| e.by_name(name))
            .ok_or_else(|| format!("Enum.{}.{name} does not exist", ty.name))?;
        return Ok(Variant::Enum(EnumValue::new(ty.name.clone(), item.value)));
    }
    Ok(match ty.name.as_str() {
        "bool" => Variant::Bool(raw.as_bool().ok_or_else(bad)?),
        "int" | "int64" => Variant::Int(raw.as_integer().ok_or_else(bad)?),
        "float" | "double" => Variant::Float(
            raw.as_float()
                .or_else(|| raw.as_integer().map(|i| i as f64))
                .ok_or_else(bad)?,
        ),
        "string" | "ProtectedString" => Variant::String(raw.as_str().ok_or_else(bad)?.to_owned()),
        "Content" | sentez_types::names::ContentId => {
            Variant::Content(raw.as_str().ok_or_else(bad)?.to_owned())
        }
        "Vector3" => {
            let n = nums(raw).filter(|n| n.len() == 3).ok_or_else(bad)?;
            Variant::Vector3(Vector3::new(n[0], n[1], n[2]))
        }
        "Vector2" => {
            let n = nums(raw).filter(|n| n.len() == 2).ok_or_else(bad)?;
            Variant::Vector2(Vector2::new(n[0], n[1]))
        }
        sentez_types::names::Color3 => {
            let n = nums(raw).filter(|n| n.len() == 3).ok_or_else(bad)?;
            Variant::Color3(Color3::from_rgb(n[0] as u8, n[1] as u8, n[2] as u8))
        }
        "UDim2" => {
            let n = nums(raw).filter(|n| n.len() == 4).ok_or_else(bad)?;
            Variant::UDim2(UDim2::new(n[0], n[1] as i32, n[2], n[3] as i32))
        }
        sentez_types::names::CFrame => {
            let n = nums(raw)
                .filter(|n| n.len() == 3 || n.len() == 12)
                .ok_or_else(bad)?;
            let position = Vector3::new(n[0], n[1], n[2]);
            if n.len() == 3 {
                Variant::CFrame(CFrame::from_position(position))
            } else {
                let col = |i: usize| Vec3::new(n[3 + i], n[6 + i], n[9 + i]);
                Variant::CFrame(CFrame {
                    position,
                    rotation: Mat3::from_cols(col(0), col(1), col(2)),
                })
            }
        }
        other => {
            return Err(format!(
                "{class}.{prop}: type {other} cannot be written in text yet"
            ))
        }
    })
}
