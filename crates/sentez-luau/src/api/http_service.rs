//! `HttpService`: JSON, GUIDs and URL encoding work locally. Network requests never leave the
//! machine: with `HttpEnabled` off they fail like Roblox, with it on they fail with `ConnectFail`.

use super::args::*;
use super::{ret, Registry};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue, Table, Value};
use serde_json::Value as Json;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

type R = mlua::Result<MultiValue>;

const JSON_ENCODE_ERROR: &str = "Can't convert to JSON";

fn to_json(v: &Value, depth: usize) -> mlua::Result<Json> {
    if depth > 128 {
        return Err(mlua::Error::runtime(JSON_ENCODE_ERROR));
    }
    Ok(match v {
        Value::Nil => Json::Null,
        Value::Boolean(b) => Json::Bool(*b),
        Value::Integer(i) => Json::from(*i as i64),
        Value::Number(n) => serde_json::Number::from_f64(*n)
            .map(Json::Number)
            .ok_or_else(|| mlua::Error::runtime(JSON_ENCODE_ERROR))?,
        Value::String(s) => Json::String(s.to_str()?.to_string()),
        Value::Table(t) => table_to_json(t, depth)?,
        _ => return Err(mlua::Error::runtime(JSON_ENCODE_ERROR)),
    })
}

fn table_to_json(t: &Table, depth: usize) -> mlua::Result<Json> {
    let len = t.raw_len();
    let pairs: Vec<(Value, Value)> = t
        .clone()
        .pairs::<Value, Value>()
        .collect::<Result<_, _>>()?;
    if pairs.len() == len {
        return Ok(Json::Array(
            (1..=len)
                .map(|i| to_json(&t.raw_get::<Value>(i)?, depth + 1))
                .collect::<mlua::Result<_>>()?,
        ));
    }
    let mut map = serde_json::Map::new();
    for (k, v) in pairs {
        let Value::String(k) = k else {
            return Err(mlua::Error::runtime(JSON_ENCODE_ERROR));
        };
        map.insert(k.to_str()?.to_string(), to_json(&v, depth + 1)?);
    }
    Ok(Json::Object(map))
}

fn from_json(lua: &Lua, v: &Json) -> mlua::Result<Value> {
    Ok(match v {
        Json::Null => Value::Nil,
        Json::Bool(b) => Value::Boolean(*b),
        Json::Number(n) => Value::Number(n.as_f64().unwrap_or(0.0)),
        Json::String(s) => Value::String(lua.create_string(s)?),
        Json::Array(a) => {
            let t = lua.create_table()?;
            for (i, x) in a.iter().enumerate() {
                t.raw_set(i + 1, from_json(lua, x)?)?;
            }
            Value::Table(t)
        }
        Json::Object(o) => {
            let t = lua.create_table()?;
            for (k, x) in o {
                t.raw_set(k.as_str(), from_json(lua, x)?)?;
            }
            Value::Table(t)
        }
    })
}

fn json_encode(lua: &Lua, _: &InstanceRef, args: MultiValue) -> R {
    let v = args.front().cloned().unwrap_or(Value::Nil);
    ret(lua, to_json(&v, 0)?.to_string())
}

fn json_decode(lua: &Lua, _: &InstanceRef, args: MultiValue) -> R {
    let text = string(&args, 0, "JSONDecode")?;
    let parsed: Json =
        serde_json::from_str(&text).map_err(|_| mlua::Error::runtime("Can't parse JSON"))?;
    ret(lua, from_json(lua, &parsed)?)
}

fn url_encode(lua: &Lua, _: &InstanceRef, args: MultiValue) -> R {
    let input = string(&args, 0, "UrlEncode")?;
    let mut out = String::new();
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    ret(lua, out)
}

fn generate_guid(lua: &Lua, _: &InstanceRef, args: MultiValue) -> R {
    let braces = !matches!(args.front(), Some(Value::Boolean(false)));
    let random = || {
        let mut h = RandomState::new().build_hasher();
        h.write_u8(1);
        h.finish()
    };
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&random().to_le_bytes());
    bytes[8..].copy_from_slice(&random().to_le_bytes());
    bytes[6] = (bytes[6] & 0x0F) | 0x40;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02X}")).collect();
    let g = format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    );
    ret(lua, if braces { format!("{{{g}}}") } else { g })
}

fn enabled(this: &InstanceRef) -> bool {
    this.shared
        .dm
        .borrow()
        .property(this.id, sentez_types::names::HttpEnabled)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn get_http_enabled(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, enabled(this))
}

fn request(_: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    if !enabled(this) {
        return Err(mlua::Error::runtime(
            "Http requests are not enabled. Enable via game settings",
        ));
    }
    Err(mlua::Error::runtime("HttpError: ConnectFail"))
}

pub fn register(r: &mut Registry) {
    for (name, f) in [
        ("JSONEncode", json_encode as super::MethodFn),
        ("JSONEncodeAsync", json_encode),
        ("JSONDecode", json_decode),
        ("JSONDecodeAsync", json_decode),
        ("UrlEncode", url_encode),
        ("GenerateGUID", generate_guid),
        ("GetHttpEnabled", get_http_enabled),
        ("GetAsync", request),
        ("PostAsync", request),
        ("RequestAsync", request),
    ] {
        r.method(sentez_types::names::HttpService, name, f);
    }
}
