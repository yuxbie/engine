//! `Variant` <-> Luau value conversion. The single place that knows both worlds' types.

use crate::datatypes::{
    LCFrame, LColor3, LEnumItem, LPhysicalProperties, LUDim, LUDim2, LVector2, LVector3,
};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use mlua::{Lua, Value};
use sentez_reflection::{ValueCategory, ValueType};
use sentez_types::{EnumValue, Variant};
use std::rc::Rc;

pub fn variant_to_lua(lua: &Lua, shared: &Rc<Shared>, v: &Variant) -> mlua::Result<Value> {
    Ok(match v {
        Variant::Nil
        | Variant::Unsupported(_)
        | Variant::NumberRange(_)
        | Variant::NumberSequence(_)
        | Variant::ColorSequence(_)
        | Variant::Rect(_)
        | Variant::Faces(_)
        | Variant::Axes(_) => Value::Nil,
        Variant::Bool(b) => Value::Boolean(*b),
        Variant::Int(i) => Value::Number(*i as f64),
        Variant::Float(f) => Value::Number(*f),
        Variant::String(s) | Variant::Content(s) => Value::String(lua.create_string(s)?),
        Variant::Ray(x) => Value::UserData(lua.create_userdata(crate::datatypes::LRay(*x))?),
        Variant::Vector2(x) => Value::UserData(lua.create_userdata(LVector2(*x))?),
        Variant::Vector3(x) => Value::UserData(lua.create_userdata(LVector3(*x))?),
        Variant::CFrame(x) => Value::UserData(lua.create_userdata(LCFrame(*x))?),
        Variant::Color3(x) => Value::UserData(lua.create_userdata(LColor3(*x))?),
        Variant::UDim(x) => Value::UserData(lua.create_userdata(LUDim(*x))?),
        Variant::UDim2(x) => Value::UserData(lua.create_userdata(LUDim2(*x))?),
        Variant::Enum(e) => Value::UserData(lua.create_userdata(LEnumItem::lookup(
            &shared.db,
            &e.enum_name,
            e.value,
        ))?),
        Variant::PhysicalProperties(None) => Value::Nil,
        Variant::PhysicalProperties(Some(p)) => {
            Value::UserData(lua.create_userdata(LPhysicalProperties(*p))?)
        }
        Variant::Ref(None) => Value::Nil,
        Variant::Ref(Some(id)) => instance_to_lua(lua, shared, *id)?,
    })
}

/// `expected` is the declared property type when known; it disambiguates `nil`.
pub fn lua_to_variant(v: &Value, expected: Option<&ValueType>) -> mlua::Result<Variant> {
    Ok(match v {
        Value::Nil => match expected {
            Some(t) if t.category == ValueCategory::Class => Variant::Ref(None),
            Some(t) if t.name == "PhysicalProperties" => Variant::PhysicalProperties(None),
            _ => Variant::Nil,
        },
        Value::Boolean(b) => Variant::Bool(*b),
        Value::Integer(i) => Variant::Int(*i as i64),
        Value::Number(n) => Variant::Float(*n),
        Value::String(s) => Variant::String(s.to_str()?.to_string()),
        Value::UserData(u) => {
            if let Ok(x) = u.borrow::<LVector3>() {
                Variant::Vector3(x.0)
            } else if let Ok(x) = u.borrow::<crate::datatypes::LRay>() {
                Variant::Ray(x.0)
            } else if let Ok(x) = u.borrow::<LVector2>() {
                Variant::Vector2(x.0)
            } else if let Ok(x) = u.borrow::<LCFrame>() {
                Variant::CFrame(x.0)
            } else if let Ok(x) = u.borrow::<LColor3>() {
                Variant::Color3(x.0)
            } else if let Ok(x) = u.borrow::<LUDim2>() {
                Variant::UDim2(x.0)
            } else if let Ok(x) = u.borrow::<LUDim>() {
                Variant::UDim(x.0)
            } else if let Ok(x) = u.borrow::<LPhysicalProperties>() {
                Variant::PhysicalProperties(Some(x.0))
            } else if let Ok(x) = u.borrow::<LEnumItem>() {
                Variant::Enum(EnumValue::new(x.enum_name.clone(), x.value))
            } else if let Ok(x) = u.borrow::<InstanceRef>() {
                Variant::Ref(Some(x.id))
            } else {
                return Err(mlua::Error::runtime(
                    "unsupported userdata for property value",
                ));
            }
        }
        other => {
            return Err(mlua::Error::runtime(format!(
                "{} cannot be stored in a property",
                other.type_name()
            )));
        }
    })
}
